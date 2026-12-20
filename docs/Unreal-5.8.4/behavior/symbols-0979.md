# Записи 978001–979000

[По модулям](README.md) · [Предыдущий том](symbols-0978.md) · [Следующий том](symbols-0980.md)

<a id="sym-978001"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetSelectedTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 589 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetSelectedTimer(uint32 InTimerId)
```

AST · строки 589–610

```
591 Если (InTimerId != SelectedTimerId)
593   Записывает в SelectedTimerId значение InTimerId
595   Если (SelectedTimerId != InvalidTimerId)
597     Вызывает UpdateCallersAndCallees()
599     Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
600     Если (Wnd)
602       Объявляет — TSharedPtr<STimersView> TimersView = Wnd->GetTimersView();
603       Если (TimersView)
605         Вызывает TimersView->SelectTimerNode(InTimerId)
```

<a id="sym-978002"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ToggleTimingViewMainGraphEventSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 614 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ToggleTimingViewMainGraphEventSeries(uint32 InTimerId)
```

AST · строки 614–626

```
616 Объявляет — FTimerNodePtr NodePtr = GetTimerNode(InTimerId);
617 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
618 Если (Wnd && NodePtr)
620   Объявляет — TSharedPtr<STimersView> TimersView = Wnd->GetTimersView();
621   Если (TimersView)
623     Вызывает TimersView->ToggleTimingViewMainGraphEventSeries(NodePtr)
```

<a id="sym-978003"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::OnThreadFilterChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 630 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::OnThreadFilterChanged()
```

AST · строки 630–644

```
632 Вызывает UpdateCallersAndCallees()
633 Вызывает UpdateAggregatedCounterStats()
635 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
636 Если (Wnd)
638   Объявляет — TSharedPtr<STimersView> TimersView = Wnd->GetTimersView();
639   Если (TimersView)
641     Вызывает TimersView->OnTimingViewTrackListChanged()
```

<a id="sym-978004"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ResetCallersAndCallees

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 648 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ResetCallersAndCallees()
```

AST · строки 648–669

```
650 Вызывает TimerButterflyAggregator->Cancel()
651 Вызывает TimerButterflyAggregator->SetTimeInterval(0.0, 0.0)
653 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
654 Если (Wnd)
656   Объявляет — TSharedPtr<STimerTreeView> CallersTreeView = Wnd->GetCallersTreeView();
657   Объявляет — TSharedPtr<STimerTreeView> CalleesTreeView = Wnd->GetCalleesTreeView();
659   Если (CallersTreeView)
661     Вызывает CallersTreeView->Reset()
664   Если (CalleesTreeView)
666     Вызывает CalleesTreeView->Reset()
```

<a id="sym-978005"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::UpdateCallersAndCallees

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 673 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::UpdateCallersAndCallees()
```

AST · строки 673–702

```
675 Если (SelectionStartTime < SelectionEndTime && SelectedTimerId != InvalidTimerId)
677   Вызывает TimerButterflyAggregator->Cancel()
678   Вызывает TimerButterflyAggregator->SetTimeInterval(SelectionStartTime, SelectionEndTime)
680   Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
681   Если (Wnd)
683     Объявляет — TSharedPtr<STimerTreeView> CallersTreeView = Wnd->GetCallersTreeView();
684     Объявляет — TSharedPtr<STimerTreeView> CalleesTreeView = Wnd->GetCalleesTreeView();
686     Если (CallersTreeView)
688       Вызывает CallersTreeView->Reset()
691     Если (CalleesTreeView)
693       Вызывает CalleesTreeView->Reset()
696     Если (CallersTreeView || CalleesTreeView)
698       Вызывает TimerButterflyAggregator->Start()
```

<a id="sym-978006"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::UpdateAggregatedTimerStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 706 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::UpdateAggregatedTimerStats()
```

AST · строки 706–717

```
708 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
709 Если (Wnd)
711   Объявляет — TSharedPtr<STimersView> TimersView = Wnd->GetTimersView();
712   Если (TimersView)
714     Вызывает TimersView->UpdateStats(SelectionStartTime, SelectionEndTime)
```

<a id="sym-978007"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::UpdateAggregatedCounterStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 721 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::UpdateAggregatedCounterStats()
```

AST · строки 721–732

```
723 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
724 Если (Wnd)
726   Объявляет — TSharedPtr<SStatsView> StatsView = Wnd->GetStatsView();
727   Если (StatsView)
729     Вызывает StatsView->UpdateStats(SelectionStartTime, SelectionEndTime)
```

<a id="sym-978008"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 736 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::OnWindowClosedEvent()
```

AST · строки 736–747

```
738 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
739 Если (Wnd)
741   Объявляет — TSharedPtr<STimingView> TimingView = Wnd->GetTimingView();
742   Если (TimingView)
744     Вызывает TimingView->CloseQuickFindTab()
```

<a id="sym-978009"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::Exec

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 751 · function

```
bool UE::Insights::TimingProfiler::FTimingProfilerManager::Exec(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 751–1299

```
753 Если (FParse::Command(&Cmd, TEXT("TimingInsights.ExportThreads")))
755   Вызывает Ar.Logf(TEXT("TimingInsights.ExportThreads %s"), Cmd)
756   Вызывает check(FInsightsManager::Get().IsValid() && FInsightsManager::Get()->GetSession().IsValid())
757   Объявляет — FTimingExporter Exporter(*FInsightsManager::Get()->GetSession().Get());
758   Объявляет — FTimingExporter::FExportThreadsParams Params;
760   Объявляет — const bool bUseEscape = true;
761   Объявляет — FString Filename = FParse::Token(Cmd, bUseEscape);
762   Вызывает Filename.TrimQuotesInline()
763   Вызывает Ar.Logf(TEXT("  Filename: \"%s\""), *Filename)
765   Вызывает Exporter.ExportThreadsAsText(Filename, Params)
766   Возвращает true
769 Если (FParse::Command(&Cmd, TEXT("TimingInsights.ExportTimers")))
771   Вызывает Ar.Logf(TEXT("TimingInsights.ExportTimers %s"), Cmd)
772   Вызывает check(FInsightsManager::Get().IsValid() && FInsightsManager::Get()->GetSession().IsValid())
773   Объявляет — FTimingExporter Exporter(*FInsightsManager::Get()->GetSession().Get());
774   Объявляет — FTimingExporter::FExportTimersParams Params;
776   Объявляет — const bool bUseEscape = true;
777   Объявляет — FString Filename = FParse::Token(Cmd, bUseEscape);
778   Вызывает Filename.TrimQuotesInline()
779   Вызывает Ar.Logf(TEXT("  Filename: \"%s\""), *Filename)
781   Цикл с условием — while (Cmd && Cmd[0] != TEXT('\0'))
783     Объявляет — FString Token;
784     Если (FParse::Token(Cmd, Token, bUseEscape))
786       Вызывает Ar.Logf(TEXT("  Token: %s"), *Token)
788       Объявляет — static constexpr TCHAR ShowFormatInTimerNamesToken[] = TEXT("-ShowFormatInTimerNames=");
789       Если (Token.StartsWith(ShowFormatInTimerNamesToken))
791         Вызывает Token.RightChopInline(UE_ARRAY_COUNT(ShowFormatInTimerNamesToken) - 1)
792         Вызывает Token.TrimQuotesInline()
793         Записывает в Params.bShowFormatInTimerNames значение Token.ToBool()
798   Вызывает Exporter.ExportTimersAsText(Filename, Params)
799   Возвращает true
802 Если (FParse::Command(&Cmd, TEXT("TimingInsights.ExportTimingEvents")))
804   Вызывает Ar.Logf(TEXT("TimingInsights.ExportTimingEvents %s"), Cmd)
806   Вызывает check(FInsightsManager::Get().IsValid() && FInsightsManager::Get()->GetSession().IsValid())
807   Объявляет — FTimingExporter Exporter(*FInsightsManager::Get()->GetSession().Get());
808   Объявляет — FTimingExporter::FExportTimingEventsParams Params;
811   Объявляет — TArray<FName> Columns;
812   Объявляет — TSet<uint32> IncludedThreads;
813   Объявляет — TSet<uint32> IncludedTimers;
817   Объявляет — const bool bUseEscape = true;
818   Объявляет — FString Filename = FParse::Token(Cmd, bUseEscape);
819   Вызывает Filename.TrimQuotesInline()
820   Вызывает Ar.Logf(TEXT("  Filename: \"%s\""), *Filename)
823   Цикл с условием — while (Cmd && Cmd[0] != TEXT('\0'))
825     Объявляет — FString Token;
826     Если (FParse::Token(Cmd, Token, bUseEscape))
828       Вызывает Ar.Logf(TEXT("  Token: %s"), *Token)
830       Объявляет — static constexpr TCHAR ColumnsToken[] = TEXT("-columns=");
831       Объявляет — static constexpr TCHAR ThreadsToken[] = TEXT("-threads=");
832       Объявляет — static constexpr TCHAR TimersToken[] = TEXT("-timers=");
833       Объявляет — static constexpr TCHAR StartTimeToken[] = TEXT("-startTime=");
834       Объявляет — static constexpr TCHAR EndTimeToken[] = TEXT("-endTime=");
835       Объявляет — static constexpr TCHAR RegionToken[] = TEXT("-region=");
837       Если (Token.StartsWith(ColumnsToken))
842         Вызывает Token.RightChopInline(UE_ARRAY_COUNT(ColumnsToken) - 1)
843         Вызывает Token.TrimQuotesInline()
844         Вызывает Exporter.MakeExportTimingEventsColumnList(Token, Columns)
845         Записывает в Params.Columns значение &Columns
847       Иначе
847         Если (Token.StartsWith(ThreadsToken))
852           Вызывает Token.RightChopInline(UE_ARRAY_COUNT(ThreadsToken) - 1)
853           Вызывает Token.TrimQuotesInline()
854           Записывает в Params.ThreadFilter значение Exporter.MakeThreadFilterInclusive(Token, IncludedThreads)
856         Иначе
856           Если (Token.StartsWith(TimersToken))
861             Вызывает Token.RightChopInline(UE_ARRAY_COUNT(TimersToken) - 1)
862             Вызывает Token.TrimQuotesInline()
863             Записывает в Params.TimingEventFilter значение Exporter.MakeTimingEventFilterByTimersInclusive(Token, IncludedTimers)
865           Иначе
865             Если (Token.StartsWith(StartTimeToken))
869               Вызывает Token.RightChopInline(UE_ARRAY_COUNT(StartTimeToken) - 1)
870               Записывает в Params.IntervalStartTime значение FCString::Atof(*Token)
872             Иначе
872               Если (Token.StartsWith(EndTimeToken))
876                 Вызывает Token.RightChopInline(UE_ARRAY_COUNT(EndTimeToken) - 1)
877                 Записывает в Params.IntervalEndTime значение FCString::Atof(*Token)
879               Иначе
879                 Если (Token.StartsWith(RegionToken))
886                   Вызывает Token.RightChopInline(UE_ARRAY_COUNT(RegionToken) - 1)
887                   Вызывает Token.TrimQuotesInline()
888                   Записывает в Params.Region значение TCHAR_TO_ANSI(*Token)
890                 Иначе
892                   Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("Unknown Cmd Param: %s"), *Token)
899   Вызывает Exporter.ExportTimingEventsAsText(Filename, Params)
900   Возвращает true
903 Если (FParse::Command(&Cmd, TEXT("TimingInsights.ExportTimerStatistics")))
905   Вызывает Ar.Logf(TEXT("TimingInsights.ExportTimerStatistics %s"), Cmd)
907   Вызывает check(FInsightsManager::Get().IsValid() && FInsightsManager::Get()->GetSession().IsValid())
908   Объявляет — FTimingExporter Exporter(*FInsightsManager::Get()->GetSession().Get());
909   Объявляет — FTimingExporter::FExportTimerStatisticsParams Params;
912   Объявляет — TArray<FName> Columns;
913   Объявляет — TSet<uint32> IncludedThreads;
914   Объявляет — TSet<uint32> IncludedTimers;
918   Объявляет — const bool bUseEscape = true;
919   Объявляет — FString Filename = FParse::Token(Cmd, bUseEscape);
920   Вызывает Filename.TrimQuotesInline()
921   Вызывает Ar.Logf(TEXT("  Filename: \"%s\""), *Filename)
924   Цикл с условием — while (Cmd && Cmd[0] != TEXT('\0'))
926     Объявляет — FString Token;
927     Если (FParse::Token(Cmd, Token, bUseEscape))
929       Вызывает Ar.Logf(TEXT("  Token: %s"), *Token)
931       Объявляет — static constexpr TCHAR ColumnsToken[] = TEXT("-columns=");
932       Объявляет — static constexpr TCHAR ThreadsToken[] = TEXT("-threads=");
933       Объявляет — static constexpr TCHAR TimersToken[] = TEXT("-timers=");
934       Объявляет — static constexpr TCHAR StartTimeToken[] = TEXT("-startTime=");
935       Объявляет — static constexpr TCHAR EndTimeToken[] = TEXT("-endTime=");
936       Объявляет — static constexpr TCHAR RegionToken[] = TEXT("-region=");
937       Объявляет — static constexpr TCHAR MaxTimerCountToken[] = TEXT("-maxTimerCount=");
938       Объявляет — static constexpr TCHAR SortByToken[] = TEXT("-sortBy=");
939       Объявляет — static constexpr TCHAR SortOrderToken[] = TEXT("-sortOrder=");
941       Если (Token.StartsWith(ColumnsToken))
946         Вызывает Token.RightChopInline(UE_ARRAY_COUNT(ColumnsToken) - 1)
947         Вызывает Token.TrimQuotesInline()
948         Вызывает Exporter.MakeExportTimingEventsColumnList(Token, Columns)
949         Записывает в Params.Columns значение &Columns
951       Иначе
951         Если (Token.StartsWith(ThreadsToken))
956           Вызывает Token.RightChopInline(UE_ARRAY_COUNT(ThreadsToken) - 1)
957           Вызывает Token.TrimQuotesInline()
958           Записывает в Params.ThreadFilter значение Exporter.MakeThreadFilterInclusive(Token, IncludedThreads)
960         Иначе
960           Если (Token.StartsWith(TimersToken))
965             Вызывает Token.RightChopInline(UE_ARRAY_COUNT(TimersToken) - 1)
966             Вызывает Token.TrimQuotesInline()
967             Записывает в Params.TimingEventFilter значение Exporter.MakeTimingEventFilterByTimersInclusive(Token, IncludedTimers)
969           Иначе
969             Если (Token.StartsWith(StartTimeToken))
973               Вызывает Token.RightChopInline(UE_ARRAY_COUNT(StartTimeToken) - 1)
974               Записывает в Params.IntervalStartTime значение FCString::Atof(*Token)
976             Иначе
976               Если (Token.StartsWith(EndTimeToken))
980                 Вызывает Token.RightChopInline(UE_ARRAY_COUNT(EndTimeToken) - 1)
981                 Записывает в Params.IntervalEndTime значение FCString::Atof(*Token)
983               Иначе
983                 Если (Token.StartsWith(RegionToken))
990                   Вызывает Token.RightChopInline(UE_ARRAY_COUNT(RegionToken) - 1)
991                   Вызывает Token.TrimQuotesInline()
992                   Записывает в Params.Region значение TCHAR_TO_ANSI(*Token)
994                 Иначе
994                   Если (Token.StartsWith(MaxTimerCountToken))
998                     Вызывает Token.RightChopInline(UE_ARRAY_COUNT(MaxTimerCountToken) - 1)
999                     Записывает в Params.MaxExportedEvents значение FCString::Atoi(*Token)
1001                   Иначе
1001                     Если (Token.StartsWith(SortByToken))
1003                       Объявляет — static constexpr TCHAR TotalInclusiveTimeToken[] = TEXT("TotalInclusiveTime");
1007                       Вызывает Token.RightChopInline(UE_ARRAY_COUNT(SortByToken) - 1)
1008                       Вызывает Token.TrimQuotesInline()
1009                       Если (Token.Equals(TotalInclusiveTimeToken, ESearchCase::IgnoreCase))
1011                         Записывает в Params.SortBy значение FTimingExporter::FExportTimerStatisticsParams::ESortBy::TotalInclusiveTime
1013                         Если (Params.SortOrder == FTimingExporter::FExportTimerStatisticsParams::ESortOrder::DontSort)
1015                           Записывает в Params.SortOrder значение FTimingExporter::FExportTimerStatisticsParams::ESortOrder::Descending
1018                       Иначе
1020                         Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("Unsupported sortBy value: %s"), *Token)
1023                     Иначе
1023                       Если (Token.StartsWith(SortOrderToken))
1025                         Объявляет — static constexpr TCHAR DescendingToken[] = TEXT("Descending");
1026                         Объявляет — static constexpr TCHAR AscendingToken[] = TEXT("Ascending");
1030                         Вызывает Token.RightChopInline(UE_ARRAY_COUNT(SortOrderToken) - 1)
1031                         Вызывает Token.TrimQuotesInline()
1032                         Если (Token.Equals(DescendingToken, ESearchCase::IgnoreCase))
1034                           Записывает в Params.SortOrder значение FTimingExporter::FExportTimerStatisticsParams::ESortOrder::Descending
1036                         Иначе
1036                           Если (Token.Equals(AscendingToken, ESearchCase::IgnoreCase))
1038                             Записывает в Params.SortOrder значение FTimingExporter::FExportTimerStatisticsParams::ESortOrder::Ascending
1040                           Иначе
1042                             Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("Unsupported sortOrder value: %s"), *Token)
1045                       Иначе
1047                         Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("Unknown Cmd Param: %s"), *Token)
1054   Если (Params.ThreadFilter == nullptr)
1056     Записывает в Params.ThreadFilter значение [](unsigned int){ return true; }
1059   Вызывает Exporter.ExportTimerStatisticsAsText(Filename, Params)
1060   Возвращает true
1063 Если (FParse::Command(&Cmd, TEXT("TimingInsights.ExportTimerCallees")))
1065   Вызывает Ar.Logf(TEXT("TimingInsights.ExportTimerCallees %s"), Cmd)
1067   Вызывает check(FInsightsManager::Get().IsValid() && FInsightsManager::Get()->GetSession().IsValid())
1068   Объявляет — FTimingExporter Exporter(*FInsightsManager::Get()->GetSession().Get());
1069   Объявляет — FTimingExporter::FExportTimerCalleesParams Params;
1072   Объявляет — TSet<uint32> IncludedThreads;
1076   Объявляет — const bool bUseEscape = true;
1077   Объявляет — FString Filename = FParse::Token(Cmd, bUseEscape);
1078   Вызывает Filename.TrimQuotesInline()
1079   Вызывает Ar.Logf(TEXT("  Filename: \"%s\""), *Filename)
1082   Цикл с условием — while (Cmd && Cmd[0] != TEXT('\0'))
1084     Объявляет — FString Token;
1085     Если (FParse::Token(Cmd, Token, bUseEscape))
1087       Вызывает Ar.Logf(TEXT("  Token: %s"), *Token)
1089       Объявляет — static constexpr TCHAR ThreadsToken[] = TEXT("-threads=");
1090       Объявляет — static constexpr TCHAR TimersToken[] = TEXT("-timers=");
1091       Объявляет — static constexpr TCHAR StartTimeToken[] = TEXT("-startTime=");
1092       Объявляет — static constexpr TCHAR EndTimeToken[] = TEXT("-endTime=");
1093       Объявляет — static constexpr TCHAR RegionToken[] = TEXT("-region=");
1094       Объявляет — static constexpr TCHAR ShowFormatInTimerNamesToken[] = TEXT("-ShowFormatInTimerNames=");
1096       Если (Token.StartsWith(ThreadsToken))
1101         Вызывает Token.RightChopInline(UE_ARRAY_COUNT(ThreadsToken) - 1)
1102         Вызывает Token.TrimQuotesInline()
1103         Записывает в Params.ThreadFilter значение Exporter.MakeThreadFilterInclusive(Token, IncludedThreads)
1105       Иначе
1105         Если (Token.StartsWith(TimersToken))
1110           Вызывает Token.RightChopInline(UE_ARRAY_COUNT(TimersToken) - 1)
1111           Вызывает Token.TrimQuotesInline()
1112           Вызывает Exporter.MakeTimingEventFilterByTimersInclusive(Token, Params.TimerIds)
1114         Иначе
1114           Если (Token.StartsWith(StartTimeToken))
1118             Вызывает Token.RightChopInline(UE_ARRAY_COUNT(StartTimeToken) - 1)
1119             Записывает в Params.IntervalStartTime значение FCString::Atof(*Token)
1121           Иначе
1121             Если (Token.StartsWith(EndTimeToken))
1125               Вызывает Token.RightChopInline(UE_ARRAY_COUNT(EndTimeToken) - 1)
1126               Записывает в Params.IntervalEndTime значение FCString::Atof(*Token)
1128             Иначе
1128               Если (Token.StartsWith(RegionToken))
1135                 Вызывает Token.RightChopInline(UE_ARRAY_COUNT(RegionToken) - 1)
1136                 Вызывает Token.TrimQuotesInline()
1137                 Записывает в Params.Region значение TCHAR_TO_ANSI(*Token)
1139               Иначе
1139                 Если (Token.StartsWith(ShowFormatInTimerNamesToken))
1143                   Вызывает Token.RightChopInline(UE_ARRAY_COUNT(ShowFormatInTimerNamesToken) - 1)
1144                   Вызывает Token.TrimQuotesInline()
1145                   Записывает в Params.bShowFormatInTimerNames значение Token.ToBool()
1147                 Иначе
1149                   Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("Unknown Cmd Param: %s"), *Token)
1156   Если (Params.ThreadFilter == nullptr)
1158     Записывает в Params.ThreadFilter значение [](unsigned int) { return true; }
1161   Вызывает Exporter.ExportTimerCalleesAsText(Filename, Params)
1162   Возвращает true
1165 Если (FParse::Command(&Cmd, TEXT("TimingInsights.ExportCounters")))
1167   Вызывает Ar.Logf(TEXT("TimingInsights.ExportCounters %s"), Cmd)
1168   Вызывает check(FInsightsManager::Get().IsValid() && FInsightsManager::Get()->GetSession().IsValid())
1169   Объявляет — FTimingExporter Exporter(*FInsightsManager::Get()->GetSession().Get());
1170   Объявляет — FTimingExporter::FExportCountersParams Params;
1171   Вызывает Exporter.ExportCountersAsText(Cmd, Params)
1172   Возвращает true
1175 Если (FParse::Command(&Cmd, TEXT("TimingInsights.ExportCounterValues")))
1177   Вызывает Ar.Logf(TEXT("TimingInsights.ExportCounterValues %s"), Cmd)
1178   Вызывает check(FInsightsManager::Get().IsValid() && FInsightsManager::Get()->GetSession().IsValid())
1179   Объявляет — FTimingExporter Exporter(*FInsightsManager::Get()->GetSession().Get());
1180   Объявляет — FTimingExporter::FExportCounterParams Params;
1182   Объявляет — TArray<FString> Counters;
1185   Объявляет — TArray<FName> Columns;
1189   Объявляет — const bool bUseEscape = true;
1190   Объявляет — FString Filename = FParse::Token(Cmd, bUseEscape);
1191   Вызывает Filename.TrimQuotesInline()
1192   Вызывает Ar.Logf(TEXT("  Filename: \"%s\""), *Filename)
1196   Цикл с условием — while (Cmd && Cmd[0] != TEXT('\0'))
1198     Объявляет — FString Token;
1199     Если (FParse::Token(Cmd, Token, bUseEscape))
1201       Объявляет — static constexpr TCHAR CounterToken[] = TEXT("-counter=");
1202       Объявляет — static constexpr TCHAR ColumnsToken[] = TEXT("-columns=");
1203       Объявляет — static constexpr TCHAR StartTimeToken[] = TEXT("-startTime=");
1204       Объявляет — static constexpr TCHAR EndTimeToken[] = TEXT("-endTime=");
1205       Объявляет — static constexpr TCHAR RegionToken[] = TEXT("-region=");
1207       Если (Token.StartsWith(CounterToken))
1212         Вызывает Token.RightChopInline(UE_ARRAY_COUNT(CounterToken) - 1)
1213         Вызывает Token.TrimQuotesInline()
1214         Вызывает Token.ParseIntoArray(Counters, TEXT(","), true)
1216       Иначе
1216         Если (Token.StartsWith(ColumnsToken))
1221           Вызывает Token.RightChopInline(UE_ARRAY_COUNT(ColumnsToken) - 1)
1222           Вызывает Token.TrimQuotesInline()
1223           Вызывает Exporter.MakeExportTimingEventsColumnList(Token, Columns)
1224           Записывает в Params.Columns значение &Columns
1226         Иначе
1226           Если (Token.StartsWith(StartTimeToken))
1230             Вызывает Token.RightChopInline(UE_ARRAY_COUNT(StartTimeToken) - 1)
1231             Записывает в Params.IntervalStartTime значение FCString::Atof(*Token)
1233           Иначе
1233             Если (Token.StartsWith(EndTimeToken))
1237               Вызывает Token.RightChopInline(UE_ARRAY_COUNT(EndTimeToken) - 1)
1238               Записывает в Params.IntervalEndTime значение FCString::Atof(*Token)
1240             Иначе
1240               Если (Token.StartsWith(RegionToken))
1247                 Вызывает Token.RightChopInline(UE_ARRAY_COUNT(RegionToken) - 1)
1248                 Вызывает Token.TrimQuotesInline()
1249                 Записывает в Params.Region значение TCHAR_TO_ANSI(*Token)
1251               Иначе
1253                 Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("Unknown Cmd Param: %s"), *Token)
1258   Операция — struct FExportCounterInfo { uint32 Id; FString Name; }
1263   Объявляет — TArray<FExportCounterInfo> CountersToExport;
1265   Если (Counters.Num() > 0)
1267     Перебор — for (const FString& CounterWildcard : Counters)
1269       Вызывает Ar.Logf(TEXT("  Searching counters with name: \"%s\""), *CounterWildcard)
1271     Объявляет — const TraceServices::IAnalysisSession& Session = *FInsightsManager::Get()->GetSession().Get();
1272     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
1273     Объявляет — const TraceServices::ICounterProvider& CounterProvider = TraceServices::ReadCounterProvider(Session);
1274     Вызывает CounterProvider.EnumerateCounters([&Ar, &Counters, &CountersToExport](uint32 CounterId, const TraceServices::ICounter& Counter) { FString CounterName(Counter.GetName()); for (const FString& CounterWildcard : Counters) { if (CounterName.MatchesWildcard(CounterWildcard)) { CountersToExport.Add({ CounterId, CounterName }); break; } } })
1288   Вызывает Ar.Logf(TEXT("  Exporting values for %d counters..."), CountersToExport.Num())
1289   Перебор — for (const FExportCounterInfo& Counter : CountersToExport)
1291     Вызывает Ar.Logf(TEXT("  Exporting counter: \"%s\" (id=%d)"), *Counter.Name, Counter.Id)
1292     Вызывает Exporter.ExportCounterAsText(Filename, Counter.Id, Params)
1295   Возвращает true
1298 Возвращает false
```

<a id="sym-978010"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::Exec::__anona83256140202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 1056 · function

```
UE::Insights::TimingProfiler::FTimingProfilerManager::Exec::__anona83256140202(unsigned int)
```

Лямбда AST · строки 1056–1056

```
1056 Захват лямбды — []
1056 Возвращает true
```

<a id="sym-978011"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::Exec::__anona83256140302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 1158 · function

```
UE::Insights::TimingProfiler::FTimingProfilerManager::Exec::__anona83256140302(unsigned int)
```

Лямбда AST · строки 1158–1158

```
1158 Захват лямбды — []
1158 Возвращает true
```

<a id="sym-978012"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::Exec::__anona83256140402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 1275 · function

```
UE::Insights::TimingProfiler::FTimingProfilerManager::Exec::__anona83256140402(uint32 CounterId, const TraceServices::ICounter& Counter)
```

Лямбда AST · строки 1275–1285

```
1274 Захват лямбды — [&Ar, &Counters, &CountersToExport]
1276 Объявляет — FString CounterName(Counter.GetName());
1277 Перебор — for (const FString& CounterWildcard : Counters)
1279   Если (CounterName.MatchesWildcard(CounterWildcard))
1281     Вызывает CountersToExport.Add({ CounterId, CounterName })
1282     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-978013"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetEventDepthLimitMin

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 1303 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetEventDepthLimitMin(uint32 InEventDepthLimitMin)
```

AST · строки 1303–1310

```
1305 Записывает в EventDepthLimitMin значение FMath::Min<uint32>(InEventDepthLimitMin, MaxEventDepthLimitMin)
1308 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
1309 Вызывает Settings.SetAndSaveTimingTrackDepthLimitMin(static_cast<int32>(EventDepthLimitMin))
```

<a id="sym-978014"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetEventDepthLimitMax

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 1314 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetEventDepthLimitMax(uint32 InEventDepthLimitMax)
```

AST · строки 1314–1321

```
1316 Записывает в EventDepthLimitMax значение FMath::Clamp<uint32>(InEventDepthLimitMax, 1u, UnlimitedEventDepth)
1319 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
1320 Вызывает Settings.SetAndSaveTimingTrackDepthLimitMax(static_cast<int32>(EventDepthLimitMax))
```

<a id="sym-978015"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetUserAnnotationsExtender

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 1325 · function

```
FUserAnnotationsTimingViewExtender * UE::Insights::TimingProfiler::FTimingProfilerManager::GetUserAnnotationsExtender()
```

AST · строки 1325–1337

```
1327 Если (!CachedUserAnnotationsExtender)
1329   Объявляет — FTraceInsightsModule* Module = static_cast<FTraceInsightsModule*>( FModuleManager::GetModulePtr<IUnrealInsightsModule>("TraceInsights"));
1331   Если (Module)
1333     Записывает в CachedUserAnnotationsExtender значение &Module->GetUserAnnotationsExtender()
1336 Возвращает CachedUserAnnotationsExtender
```

<a id="sym-978016"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::FTimingProfilerManager

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 57 · prototype

```
UE::Insights::TimingProfiler::FTimingProfilerManager::FTimingProfilerManager(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0978.md#sym-977971)

Комментарий исходника

```
Creates the Timing Profiler manager, only one instance can exist.
```

<a id="sym-978017"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::~FTimingProfilerManager

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 60 · prototype

```
UE::Insights::TimingProfiler::FTimingProfilerManager::~FTimingProfilerManager()
```

[Разбор связанной реализации](symbols-0978.md#sym-977974)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-978018"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 63 · prototype

```
TSharedPtr<FTimingProfilerManager> UE::Insights::TimingProfiler::FTimingProfilerManager::CreateInstance()
```

[Разбор связанной реализации](symbols-0978.md#sym-977970)

Комментарий исходника

```
Creates an instance of the Timing Profiler manager.
```

<a id="sym-978019"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 72 · prototype

```
TSharedPtr<FTimingProfilerManager> UE::Insights::TimingProfiler::FTimingProfilerManager::Get()
```

[Разбор связанной реализации](symbols-0978.md#sym-977969)

Комментарий исходника

```
@return the global instance of the Timing Profiler manager.
This is an internal singleton and cannot be used outside TraceInsights.
For external use:
    IUnrealInsightsModule& Module = FModuleManager::Get().LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
    Module.GetTimingProfiler();
```

<a id="sym-978020"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::IsAvailable

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 74 · function

```
bool UE::Insights::TimingProfiler::FTimingProfilerManager::IsAvailable() const
```

AST · строки 74–74

```
74 Возвращает bIsAvailable
```

<a id="sym-978021"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 79 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0978.md#sym-977972)

<a id="sym-978022"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 80 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::Shutdown()
```

[Разбор связанной реализации](symbols-0978.md#sym-977973)

<a id="sym-978023"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 81 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0978.md#sym-977976)

<a id="sym-978024"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 82 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::UnregisterMajorTabs()
```

[Разбор связанной реализации](symbols-0978.md#sym-977977)

<a id="sym-978025"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 83 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::OnWindowClosedEvent()
```

[Разбор связанной реализации](symbols-0979.md#sym-978008)

<a id="sym-978026"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::Exec

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 84 · prototype

```
bool UE::Insights::TimingProfiler::FTimingProfilerManager::Exec(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0979.md#sym-978009)

<a id="sym-978027"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetCommandList

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 89 · prototype

```
const TSharedRef<FUICommandList> UE::Insights::TimingProfiler::FTimingProfilerManager::GetCommandList() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977981)

Комментарий исходника

```
@return UI command list for the Timing Profiler manager.
```

<a id="sym-978028"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 92 · prototype

```
const FTimingProfilerCommands & UE::Insights::TimingProfiler::FTimingProfilerManager::GetCommands()
```

[Разбор связанной реализации](symbols-0978.md#sym-977982)

Комментарий исходника

```
@return an instance of the Timing Profiler commands.
```

<a id="sym-978029"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetActionManager

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 95 · prototype

```
FTimingProfilerActionManager & UE::Insights::TimingProfiler::FTimingProfilerManager::GetActionManager()
```

[Разбор связанной реализации](symbols-0978.md#sym-977983)

Комментарий исходника

```
@return an instance of the Timing Profiler action manager.
```

<a id="sym-978030"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetProfilerWindow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 101 · function

```
TSharedPtr<STimingProfilerWindow> UE::Insights::TimingProfiler::FTimingProfilerManager::GetProfilerWindow() const
```

Возвращает результат ProfilerWindowWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает ProfilerWindowWeakPtr.Pin()
```

<a id="sym-978031"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetMajorTabId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 106 · function

```
const FName & UE::Insights::TimingProfiler::FTimingProfilerManager::GetMajorTabId() const
```

Границы Ctags · строки 106–106

```
106 Возвращает MajorTabId
```

<a id="sym-978032"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetLogListingName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 107 · function

```
const FName & UE::Insights::TimingProfiler::FTimingProfilerManager::GetLogListingName() const
```

Границы Ctags · строки 107–107

```
107 Возвращает LogListingName
```

<a id="sym-978033"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetLogFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 109 · function

```
const TSharedRef<FLogFilter> & UE::Insights::TimingProfiler::FTimingProfilerManager::GetLogFilter() const
```

Границы Ctags · строки 109–109

```
109 Возвращает Filter
```

<a id="sym-978034"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::IsFramesTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 115 · function

```
const bool UE::Insights::TimingProfiler::FTimingProfilerManager::IsFramesTrackVisible() const
```

AST · строки 115–115

```
115 Возвращает bIsFramesTrackVisible
```

<a id="sym-978035"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetFramesTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 116 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetFramesTrackVisible(const bool bIsVisible)
```

Выполняет присваивание bIsFramesTrackVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–116

```
116 Записывает в bIsFramesTrackVisible значение bIsVisible
```

<a id="sym-978036"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideFramesTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 117 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideFramesTrack(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0978.md#sym-977990)

<a id="sym-978037"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::IsTimingViewVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 120 · function

```
const bool UE::Insights::TimingProfiler::FTimingProfilerManager::IsTimingViewVisible() const
```

AST · строки 120–120

```
120 Возвращает bIsTimingViewVisible
```

<a id="sym-978038"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetTimingViewVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 121 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetTimingViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsTimingViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в bIsTimingViewVisible значение bIsVisible
```

<a id="sym-978039"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideTimingView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 122 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideTimingView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0978.md#sym-977991)

<a id="sym-978040"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::IsTimersViewVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 125 · function

```
const bool UE::Insights::TimingProfiler::FTimingProfilerManager::IsTimersViewVisible() const
```

AST · строки 125–125

```
125 Возвращает bIsTimersViewVisible
```

<a id="sym-978041"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetTimersViewVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 126 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetTimersViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsTimersViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–126

```
126 Записывает в bIsTimersViewVisible значение bIsVisible
```

<a id="sym-978042"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideTimersView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 127 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideTimersView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0978.md#sym-977992)

<a id="sym-978043"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::IsCallersTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 130 · function

```
const bool UE::Insights::TimingProfiler::FTimingProfilerManager::IsCallersTreeViewVisible() const
```

AST · строки 130–130

```
130 Возвращает bIsCallersTreeViewVisible
```

<a id="sym-978044"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetCallersTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 131 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetCallersTreeViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsCallersTreeViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–131

```
131 Записывает в bIsCallersTreeViewVisible значение bIsVisible
```

<a id="sym-978045"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideCallersTreeView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 132 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideCallersTreeView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0978.md#sym-977993)

<a id="sym-978046"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::IsCalleesTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 135 · function

```
const bool UE::Insights::TimingProfiler::FTimingProfilerManager::IsCalleesTreeViewVisible() const
```

AST · строки 135–135

```
135 Возвращает bIsCalleesTreeViewVisible
```

<a id="sym-978047"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetCalleesTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 136 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetCalleesTreeViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsCalleesTreeViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–136

```
136 Записывает в bIsCalleesTreeViewVisible значение bIsVisible
```

<a id="sym-978048"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideCalleesTreeView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 137 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideCalleesTreeView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0978.md#sym-977994)

<a id="sym-978049"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::IsStatsCountersViewVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 140 · function

```
const bool UE::Insights::TimingProfiler::FTimingProfilerManager::IsStatsCountersViewVisible() const
```

AST · строки 140–140

```
140 Возвращает bIsStatsCountersViewVisible
```

<a id="sym-978050"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetStatsCountersViewVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 141 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetStatsCountersViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsStatsCountersViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–141

```
141 Записывает в bIsStatsCountersViewVisible значение bIsVisible
```

<a id="sym-978051"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideStatsCountersView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 142 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideStatsCountersView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0978.md#sym-977995)

<a id="sym-978052"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::IsLogViewVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 145 · function

```
const bool UE::Insights::TimingProfiler::FTimingProfilerManager::IsLogViewVisible() const
```

AST · строки 145–145

```
145 Возвращает bIsLogViewVisible
```

<a id="sym-978053"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetLogViewVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 146 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetLogViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsLogViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–146

```
146 Записывает в bIsLogViewVisible значение bIsVisible
```

<a id="sym-978054"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideLogView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 147 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideLogView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0978.md#sym-977996)

<a id="sym-978055"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::IsModulesViewVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 150 · function

```
const bool UE::Insights::TimingProfiler::FTimingProfilerManager::IsModulesViewVisible() const
```

AST · строки 150–150

```
150 Возвращает bIsModulesViewVisible
```

<a id="sym-978056"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetModulesViewVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 151 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetModulesViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsModulesViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–151

```
151 Записывает в bIsModulesViewVisible значение bIsVisible
```

<a id="sym-978057"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideModulesView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 152 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideModulesView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0978.md#sym-977997)

<a id="sym-978058"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::IsUserAnnotationsViewVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 155 · function

```
const bool UE::Insights::TimingProfiler::FTimingProfilerManager::IsUserAnnotationsViewVisible() const
```

AST · строки 155–155

```
155 Возвращает bIsUserAnnotationsViewVisible
```

<a id="sym-978059"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetUserAnnotationsViewVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 156 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetUserAnnotationsViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsUserAnnotationsViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–156

```
156 Записывает в bIsUserAnnotationsViewVisible значение bIsVisible
```

<a id="sym-978060"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideUserAnnotationsView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 157 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideUserAnnotationsView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0978.md#sym-977998)

<a id="sym-978061"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ActivateMajorTab

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 161 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ActivateMajorTab()
```

[Разбор связанной реализации](symbols-0978.md#sym-977987)

<a id="sym-978062"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ActivateView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 162 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ActivateView()
```

[Разбор связанной реализации](symbols-0978.md#sym-977988)

<a id="sym-978063"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 164 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::OnSessionChanged()
```

[Разбор связанной реализации](symbols-0978.md#sym-977989)

<a id="sym-978064"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::IsValidTimeSelection

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 166 · function

```
bool UE::Insights::TimingProfiler::FTimingProfilerManager::IsValidTimeSelection() const
```

Результат определяет оператор < для левого операнда SelectionStartTime и правого операнда SelectionEndTime.

AST · строки 166–166

```
166 Возвращает SelectionStartTime < SelectionEndTime
```

<a id="sym-978065"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetSelectionStartTime

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 167 · function

```
double UE::Insights::TimingProfiler::FTimingProfilerManager::GetSelectionStartTime() const
```

AST · строки 167–167

```
167 Возвращает SelectionStartTime
```

<a id="sym-978066"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetSelectionEndTime

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 168 · function

```
double UE::Insights::TimingProfiler::FTimingProfilerManager::GetSelectionEndTime() const
```

AST · строки 168–168

```
168 Возвращает SelectionEndTime
```

<a id="sym-978067"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetSelectedTimeRange

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 169 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetSelectedTimeRange(double StartTime,double EndTime)
```

[Разбор связанной реализации](symbols-0978.md#sym-977999)

<a id="sym-978068"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 171 · prototype

```
TSharedPtr<FTimerNode> UE::Insights::TimingProfiler::FTimingProfilerManager::GetTimerNode(uint32 TimerId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-978069"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetInvalidTimerId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 172 · function

```
uint32 UE::Insights::TimingProfiler::FTimingProfilerManager::GetInvalidTimerId()
```

AST · строки 172–172

```
172 Возвращает InvalidTimerId
```

<a id="sym-978070"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::IsValidSelectedTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 173 · function

```
bool UE::Insights::TimingProfiler::FTimingProfilerManager::IsValidSelectedTimer() const
```

Результат определяет оператор != для левого операнда SelectedTimerId и правого операнда InvalidTimerId.

AST · строки 173–173

```
173 Возвращает SelectedTimerId != InvalidTimerId
```

<a id="sym-978071"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetSelectedTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 174 · function

```
uint32 UE::Insights::TimingProfiler::FTimingProfilerManager::GetSelectedTimer() const
```

AST · строки 174–174

```
174 Возвращает SelectedTimerId
```

<a id="sym-978072"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetSelectedTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 175 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetSelectedTimer(uint32 TimerId)
```

[Разбор связанной реализации](symbols-0979.md#sym-978001)

<a id="sym-978073"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ToggleTimingViewMainGraphEventSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 176 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ToggleTimingViewMainGraphEventSeries(uint32 InTimerId)
```

[Разбор связанной реализации](symbols-0979.md#sym-978002)

<a id="sym-978074"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::OnThreadFilterChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 178 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::OnThreadFilterChanged()
```

[Разбор связанной реализации](symbols-0979.md#sym-978003)

<a id="sym-978075"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ResetCallersAndCallees

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 180 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ResetCallersAndCallees()
```

[Разбор связанной реализации](symbols-0979.md#sym-978004)

<a id="sym-978076"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::UpdateCallersAndCallees

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 181 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::UpdateCallersAndCallees()
```

[Разбор связанной реализации](symbols-0979.md#sym-978005)

<a id="sym-978077"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetTimerButterflyAggregator

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 182 · function

```
TSharedRef<FTimerButterflyAggregator> UE::Insights::TimingProfiler::FTimingProfilerManager::GetTimerButterflyAggregator() const
```

AST · строки 182–182

```
182 Возвращает TimerButterflyAggregator
```

<a id="sym-978078"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::UpdateAggregatedTimerStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 184 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::UpdateAggregatedTimerStats()
```

[Разбор связанной реализации](symbols-0979.md#sym-978006)

<a id="sym-978079"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::UpdateAggregatedCounterStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 185 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::UpdateAggregatedCounterStats()
```

[Разбор связанной реализации](symbols-0979.md#sym-978007)

<a id="sym-978080"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetColoringMode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 187 · function

```
ETimingEventsColoringMode UE::Insights::TimingProfiler::FTimingProfilerManager::GetColoringMode() const
```

AST · строки 187–187

```
187 Возвращает ColoringMode
```

<a id="sym-978081"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetColoringMode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 188 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetColoringMode(ETimingEventsColoringMode InColoringMode)
```

Выполняет присваивание ColoringMode из InColoringMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–188

```
188 Записывает в ColoringMode значение InColoringMode
```

<a id="sym-978082"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetEventDepthLimitMin

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 190 · function

```
uint32 UE::Insights::TimingProfiler::FTimingProfilerManager::GetEventDepthLimitMin() const
```

AST · строки 190–190

```
190 Возвращает EventDepthLimitMin
```

<a id="sym-978083"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetEventDepthLimitMin

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 191 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetEventDepthLimitMin(uint32 InEventDepthLimit)
```

[Разбор связанной реализации](symbols-0979.md#sym-978013)

<a id="sym-978084"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetEventDepthLimitMax

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 193 · function

```
uint32 UE::Insights::TimingProfiler::FTimingProfilerManager::GetEventDepthLimitMax() const
```

AST · строки 193–193

```
193 Возвращает EventDepthLimitMax
```

<a id="sym-978085"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetEventDepthLimit

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 194 · function

```
uint32 UE::Insights::TimingProfiler::FTimingProfilerManager::GetEventDepthLimit() const
```

AST · строки 194–194

```
194 Возвращает EventDepthLimitMax
```

<a id="sym-978086"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetEventDepthLimitMax

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 195 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetEventDepthLimitMax(uint32 InEventDepthLimit)
```

[Разбор связанной реализации](symbols-0979.md#sym-978014)

<a id="sym-978087"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetUserAnnotationsExtender

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 199 · prototype

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender * UE::Insights::TimingProfiler::FTimingProfilerManager::GetUserAnnotationsExtender()
```

[Разбор связанной реализации](symbols-0979.md#sym-978015)

Комментарий исходника

```
Cached accessor for the annotations extender. Lookup happens once; pointer is stable
 for process lifetime (same assumption as STimingView::CachedAnnotationExtender).
```

<a id="sym-978088"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::BindCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 203 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::BindCommands()
```

[Разбор связанной реализации](symbols-0978.md#sym-977975)

Комментарий исходника

```
Binds our UI commands to delegates.
```

<a id="sym-978089"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SpawnTab

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 206 · prototype

```
TSharedRef<SDockTab> UE::Insights::TimingProfiler::FTimingProfilerManager::SpawnTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0978.md#sym-977978)

Комментарий исходника

```
Called to spawn the Timing Profiler major tab.
```

<a id="sym-978090"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::CanSpawnTab

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 208 · prototype

```
bool UE::Insights::TimingProfiler::FTimingProfilerManager::CanSpawnTab(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977979)

<a id="sym-978091"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::OnTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 211 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::OnTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

[Разбор связанной реализации](symbols-0978.md#sym-977980)

Комментарий исходника

```
Callback called when the Timing Profiler major tab is closed.
```

<a id="sym-978092"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 214 · prototype

```
bool UE::Insights::TimingProfiler::FTimingProfilerManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0978.md#sym-977984)

Комментарий исходника

```
Updates this manager, done through FCoreTicker.
```

<a id="sym-978093"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::FinishTimerButterflyAggregation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 216 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::FinishTimerButterflyAggregation()
```

[Разбор связанной реализации](symbols-0978.md#sym-977986)

<a id="sym-978094"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::AssignProfilerWindow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 218 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::AssignProfilerWindow(const TSharedRef<STimingProfilerWindow> & InProfilerWindow)
```

Выполняет присваивание ProfilerWindowWeakPtr из InProfilerWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 218–221

```
220 Записывает в ProfilerWindowWeakPtr значение InProfilerWindow
```

<a id="sym-978095"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::RemoveProfilerWindow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.h, строка 223 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::RemoveProfilerWindow()
```

Передаёт управление ProfilerWindowWeakPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает ProfilerWindowWeakPtr.Reset()
```

<a id="sym-978096"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/CpuStackSampleTimingTrack.cpp, строка 22 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FCpuStackSampleTimingTrack)
```

Границы Ctags · строки 22–41

```
28 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
29 Объявляет — const TraceServices::IStackSamplesProvider* StackSamplesProvider = TraceServices::ReadStackSamplesProvider(*Session.Get());
30 Если (StackSamplesProvider)
32   Объявляет — TraceServices::FProviderReadScopeLock _(*StackSamplesProvider);
33   Объявляет — const TraceServices::ITimingProfilerProvider::Timeline* Timeline = StackSamplesProvider->GetTimeline(GetTimelineIndex());
34   Если (Timeline)
36     Вызывает Callback(*Timeline)
37     Возвращает true
40 Возвращает false
```

<a id="sym-978097"></a>

## UE::Insights::TimingProfiler::FCpuStackSampleTimingTrack::FCpuStackSampleTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/CpuStackSampleTimingTrack.h, строка 20 · function

```
UE::Insights::TimingProfiler::FCpuStackSampleTimingTrack::FCpuStackSampleTimingTrack(FThreadTimingSharedState & InSharedState,const FString & InName,uint32 InSystemThreadId)
```

AST · строки 20–23

```
21 Инициализирует — : FThreadTimingTrackImpl(InSharedState, InName, nullptr, InSystemThreadId, InSystemThreadId)
22 Пустое тело функции.
```

<a id="sym-978098"></a>

## UE::Insights::TimingProfiler::FCpuStackSampleTimingTrack::ReadTimeline

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/CpuStackSampleTimingTrack.h, строка 26 · prototype

```
bool UE::Insights::TimingProfiler::FCpuStackSampleTimingTrack::ReadTimeline(TFunctionRef<void (const TraceServices::ITimingProfilerProvider::Timeline &)> Callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-978099"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/CpuTimingTrack.cpp, строка 26 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FCpuTimingTrack)
```

Границы Ctags с фрагментами · строки 26–123

```
32 Вызывает InOutTooltip.AddTextLine(FString::Printf(TEXT("-------- Task %" UINT64_FMT "%s --------"), Task.Id, Task.bTracked ? TEXT("") : TEXT(" (not tracked)")), FLinearColor::Green)
34 Если (Task.DebugName != nullptr)
36   Вызывает InOutTooltip.AddTextLine(FString::Printf(TEXT("%s"), Task.DebugName), FLinearColor::Green)
39 Объявляет — ENamedThreads::Type ThreadInfo = (ENamedThreads::Type)Task.ThreadToExecuteOn;
40 Объявляет — ENamedThreads::Type ThreadIndex = ENamedThreads::GetThreadIndex(ThreadInfo);
42 Объявляет — auto FormatTaskTimestamp = [](double Timestamp) -> FString { return (Timestamp != TraceServices::FTaskInfo::InvalidTimestamp) ? FString::SanitizeFloat(Timestamp) : TEXT("[not set]"); };
47 Объявляет — auto FormatTaskTime = [](double Time) -> FString { return FormatTimeAuto(Time, 2); };
52 Объявляет — auto GetTrackName = [this](uint32 InThreadId) -> FString { TSharedPtr<FCpuTimingTrack> Track = GetSharedState().GetCpuTrack(InThreadId); return Track.IsValid() ? Track->GetName() : TEXT("Unknown"); };
58 Объявляет — const TCHAR* TaskPri = ENamedThreads::GetTaskPriority(ThreadInfo) == ENamedThreads::NormalTaskPriority ? TEXT("Normal") : TEXT("High");
60 Если (ThreadIndex == ENamedThreads::AnyThread)
62   Объявляет — int32 ThreadPriIndex = ENamedThreads::GetThreadPriorityIndex(ThreadInfo);
63   Объявляет — const TCHAR* ThreadPriStrs[] = { TEXT("Normal"), TEXT("High"), TEXT("Low") };
64   Объявляет — const TCHAR* ThreadPri = ensure(ThreadPriIndex >= 0 && ThreadPriIndex < 3) ? ThreadPriStrs[ThreadPriIndex] : TEXT("Unknown");
66   Вызывает InOutTooltip.AddTextLine( FString::Printf(TEXT("%s Pri task on %s Pri worker (%s)"), TaskPri, ThreadPri, *GetTrackName(Task.StartedThreadId)), FLinearColor::Green)
70 Иначе
72   Объявляет — const TCHAR* QueueStr = ENamedThreads::GetQueueIndex(ThreadInfo) == ENamedThreads::MainQueue ? TEXT("Main") : TEXT("Local");
73   Вызывает InOutTooltip.AddTextLine( FString::Printf(TEXT("%s Pri task on %s (%s queue)"), TaskPri, *GetTrackName(Task.StartedThreadId), QueueStr), FLinearColor::Green)
78 Вызывает InOutTooltip.AddNameValueTextLine(TEXTVIEW("Created:"), FString::Printf(TEXT("%s on %s"), *FormatTaskTimestamp(Task.CreatedTimestamp), *GetTrackName(Task.CreatedThreadId)))
82 Вызывает InOutTooltip.AddNameValueTextLine(TEXTVIEW("Launched:"), FString::Printf(TEXT("%s (+%s) on %s"), *FormatTaskTimestamp(Task.LaunchedTimestamp), *FormatTaskTime(Task.LaunchedTimestamp - Task.CreatedTimestamp), *GetTrackName(Task.LaunchedThreadId)))
87 Вызывает InOutTooltip.AddNameValueTextLine(TEXTVIEW("Scheduled:"), FString::Printf(TEXT("%s (+%s) on %s"), *FormatTaskTimestamp(Task.ScheduledTimestamp), *FormatTaskTime(Task.ScheduledTimestamp - Task.LaunchedTimestamp), *GetTrackName(Task.ScheduledThreadId)))
92 Вызывает InOutTooltip.AddNameValueTextLine(TEXTVIEW("Started:"), FString::Printf(TEXT("%s (+%s)"), *FormatTaskTimestamp(Task.StartedTimestamp), *FormatTaskTime(Task.StartedTimestamp - Task.ScheduledTimestamp)))
96 Если (Task.FinishedTimestamp != TraceServices::FTaskInfo::InvalidTimestamp)
98   Вызывает InOutTooltip.AddNameValueTextLine(TEXTVIEW("Finished:"), FString::Printf(TEXT("%s (+%s)"), *FormatTaskTimestamp(Task.FinishedTimestamp), *FormatTaskTime(Task.FinishedTimestamp - Task.StartedTimestamp)))
102   Если (Task.CompletedTimestamp != TraceServices::FTaskInfo::InvalidTimestamp)
104     Вызывает InOutTooltip.AddNameValueTextLine(TEXTVIEW("Completed:"), FString::Printf(TEXT("%s (+%s) on %s"), *FormatTaskTimestamp(Task.CompletedTimestamp), *FormatTaskTime(Task.CompletedTimestamp - Task.FinishedTimestamp), *GetTrackName(Task.CompletedThreadId)))
109     Если (Task.DestroyedTimestamp != TraceServices::FTaskInfo::InvalidTimestamp)
111       Вызывает InOutTooltip.AddNameValueTextLine(TEXTVIEW("Destroyed:"), FString::Printf(TEXT("%s (+%s) on %s"), *FormatTaskTimestamp(Task.DestroyedTimestamp), *FormatTaskTime(Task.DestroyedTimestamp - Task.CompletedTimestamp), *GetTrackName(Task.DestroyedThreadId)))
119 Вызывает InOutTooltip.AddNameValueTextLine(TEXTVIEW("Prerequisite tasks:"), FString::Printf(TEXT("%d"), Task.Prerequisites.Num()))
120 Вызывает InOutTooltip.AddNameValueTextLine(TEXTVIEW("Subsequent tasks:"), FString::Printf(TEXT("%d"), Task.Subsequents.Num()))
121 Вызывает InOutTooltip.AddNameValueTextLine(TEXTVIEW("Parent tasks:"), FString::Printf(TEXT("%d"), Task.ParentTasks.Num()))
122 Вызывает InOutTooltip.AddNameValueTextLine(TEXTVIEW("Nested tasks:"), FString::Printf(TEXT("%d"), Task.NestedTasks.Num()))
```

<a id="sym-978100"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon3ffe918a0102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/CpuTimingTrack.cpp, строка 43 · function

```
FString UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon3ffe918a0102(double Timestamp)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — []
44 Возвращает (Timestamp != TraceServices::FTaskInfo::InvalidTimestamp) ? FString::SanitizeFloat(Timestamp) : TEXT("[not set]")
```

<a id="sym-978101"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon3ffe918a0202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/CpuTimingTrack.cpp, строка 48 · function

```
FString UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon3ffe918a0202(double Time)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — []
49 Возвращает FormatTimeAuto(Time, 2)
```

<a id="sym-978102"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon3ffe918a0302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/CpuTimingTrack.cpp, строка 53 · function

```
FString UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon3ffe918a0302(uint32 InThreadId)
```

Лямбда AST · строки 53–56

```
52 Захват лямбды — [this]
54 Объявляет — TSharedPtr<FCpuTimingTrack> Track = GetSharedState().GetCpuTrack(InThreadId);
55 Возвращает Track.IsValid() ? Track->GetName() : TEXT("Unknown")
```

<a id="sym-978103"></a>

## UE::Insights::TimingProfiler::FCpuTimingTrack::PostInitTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/CpuTimingTrack.cpp, строка 127 · function

```
void UE::Insights::TimingProfiler::FCpuTimingTrack::PostInitTooltip(FTooltipDrawState & InOutTooltip,const FThreadTrackEvent & TooltipEvent,const TraceServices::IAnalysisSession & Session,const TCHAR * TimerName) const
```

AST · строки 127–210

```
130 Объявляет — const TraceServices::ITasksProvider* TasksProvider = TraceServices::ReadTasksProvider(Session);
131 Если (TasksProvider != nullptr)
134   Объявляет — const TraceServices::FTaskInfo* Task = TasksProvider->TryGetTask(GetThreadId(), TooltipEvent.GetStartTime());
135   Если (Task != nullptr && Task->FinishedTimestamp >= TooltipEvent.GetEndTime())
137     Вызывает AddTaskInfo(InOutTooltip, *Task)
141   Объявляет — const TraceServices::FWaitingForTasks* Waiting = TasksProvider->TryGetWaiting(TimerName, GetThreadId(), TooltipEvent.GetStartTime());
142   Если (Waiting != nullptr && Waiting->Tasks.Num() > 0)
144     Вызывает InOutTooltip.AddTextLine(TEXT("-------- Waiting for tasks --------"), FLinearColor::Red)
145     Объявляет — constexpr int32 NumIdsOnRow = 4;
146     Объявляет — TStringBuilder<1024> StringBuilder;
149     Цикл — for (int32 Index = 0; Index < Waiting->Tasks.Num() && Index < NumIdsOnRow; ++Index)
151       Вызывает StringBuilder.Appendf(TEXT("%d, "), Waiting->Tasks[Index])
155     Если (Waiting->Tasks.Num() <= NumIdsOnRow)
157       Вызывает StringBuilder.RemoveSuffix(2)
159     Вызывает InOutTooltip.AddNameValueTextLine(FString::Printf(TEXT("Tasks[%d]:"), Waiting->Tasks.Num()), StringBuilder.ToView())
160     Вызывает StringBuilder.Reset()
163     Цикл — for (int32 Index = NumIdsOnRow; Index < Waiting->Tasks.Num(); ++Index)
165       Вызывает StringBuilder.Appendf(TEXT("%d, "), Waiting->Tasks[Index])
167       Если ((Index + 1) % NumIdsOnRow == 0)
169         Вызывает InOutTooltip.AddNameValueTextLine(TEXT(""), StringBuilder.ToView())
170         Вызывает StringBuilder.Reset()
173     Если (StringBuilder.Len() > 1)
175       Вызывает StringBuilder.RemoveSuffix(2)
176       Вызывает InOutTooltip.AddNameValueTextLine(TEXT(""), StringBuilder.ToView())
179     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Started waiting:"), FString::Printf(TEXT("%s"), *FString::SanitizeFloat(Waiting->StartedTimestamp)))
182     Если (Waiting->FinishedTimestamp != TraceServices::FTaskInfo::InvalidTimestamp)
184       Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Finished waiting:"), FString::Printf(TEXT("%s (+%s)"), *FString::SanitizeFloat(Waiting->FinishedTimestamp), *FormatTimeAuto(Waiting->FinishedTimestamp - Waiting->StartedTimestamp, 2)))
189     Иначе
191       Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Finished waiting:"), TEXT("[not set]"))
194     Объявляет — const int32 MaxWaitedTasksToList = 5;
195     Объявляет — int32 NumTasksToList = FMath::Min(Waiting->Tasks.Num(), MaxWaitedTasksToList);
196     Цикл — for (int32 TaskIndex = 0; TaskIndex != NumTasksToList; ++TaskIndex)
198       Объявляет — const TraceServices::FTaskInfo* WaitedTask = TasksProvider->TryGetTask(Waiting->Tasks[TaskIndex]);
199       Если (WaitedTask != nullptr)
201         Вызывает AddTaskInfo(InOutTooltip , *WaitedTask)
204     Если (NumTasksToList < Waiting->Tasks.Num())
206       Вызывает InOutTooltip.AddTextLine(TEXT("[...]"), FLinearColor::Green)
```

<a id="sym-978104"></a>

## UE::Insights::TimingProfiler::FCpuTimingTrack::FCpuTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/CpuTimingTrack.h, строка 25 · function

```
UE::Insights::TimingProfiler::FCpuTimingTrack::FCpuTimingTrack(FThreadTimingSharedState & InSharedState,const FString & InName,const TCHAR * InGroupName,uint32 InTimelineIndex,uint32 InThreadId)
```

AST · строки 25–28

```
26 Инициализирует — : FThreadTimingTrackImpl(InSharedState, InName, InGroupName, InTimelineIndex, InThreadId)
27 Пустое тело функции.
```

<a id="sym-978105"></a>

## UE::Insights::TimingProfiler::FCpuTimingTrack::PostInitTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/CpuTimingTrack.h, строка 31 · prototype

```
void UE::Insights::TimingProfiler::FCpuTimingTrack::PostInitTooltip(FTooltipDrawState & InOutTooltip,const FThreadTrackEvent & TooltipEvent,const TraceServices::IAnalysisSession & Session,const TCHAR * TimerName) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978103)

<a id="sym-978106"></a>

## UE::Insights::TimingProfiler::FCpuTimingTrack::AddTaskInfo

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/CpuTimingTrack.h, строка 34 · prototype

```
void UE::Insights::TimingProfiler::FCpuTimingTrack::AddTaskInfo(FTooltipDrawState & InOutTooltip,const TraceServices::FTaskInfo & Task) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 137](symbols-0979.md#sym-978103)

<a id="sym-978107"></a>

## UE::Insights::TimingProfiler::GetFileActivityTypeName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 29 · function

```
const TCHAR * UE::Insights::TimingProfiler::GetFileActivityTypeName(TraceServices::EFileActivityType Type)
```

AST · строки 29–48

```
31 Операция — static_assert(TraceServices::FileActivityType_Open == 0, "TraceServices::EFileActivityType enum has changed!?");
32 Операция — static_assert(TraceServices::FileActivityType_ReOpen == 1, "TraceServices::EFileActivityType enum has changed!?");
33 Операция — static_assert(TraceServices::FileActivityType_Close == 2, "TraceServices::EFileActivityType enum has changed!?");
34 Операция — static_assert(TraceServices::FileActivityType_Read == 3, "TraceServices::EFileActivityType enum has changed!?");
35 Операция — static_assert(TraceServices::FileActivityType_Write == 4, "TraceServices::EFileActivityType enum has changed!?");
36 Операция — static_assert(TraceServices::FileActivityType_Count == 5, "TraceServices::EFileActivityType enum has changed!?");
37 Объявляет — static const TCHAR* GFileActivityTypeNames[] = { TEXT("Open"), TEXT("ReOpen"), TEXT("Close"), TEXT("Read"), TEXT("Write"), TEXT("Idle"), // virtual events added for cases where Close event is more than 1s away from last Open/Read/Write event. TEXT("NotClosed") // virtual events added when an Open activity never closes };
47 Возвращает GFileActivityTypeNames[Type]
```

<a id="sym-978108"></a>

## UE::Insights::TimingProfiler::GetFileActivityTypeColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 52 · function

```
uint32 UE::Insights::TimingProfiler::GetFileActivityTypeColor(TraceServices::EFileActivityType Type)
```

AST · строки 52–65

```
54 Объявляет — static const uint32 GFileActivityTypeColors[] = { 0xFFCCAA33, // open 0xFFBB9922, // reopen 0xFF33AACC, // close 0xFF33AA33, // read 0xFFDD33CC, // write 0x55333333, // idle 0x55553333, // close };
64 Возвращает GFileActivityTypeColors[Type]
```

<a id="sym-978109"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 71 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FFileActivityTimingTrack)
```

Границы Ctags · строки 71–163

```
77 Вызывает InOutTooltip.ResetContent()
79 Если (InTooltipEvent.CheckTrack(this) && InTooltipEvent.Is<FTimingEvent>())
81   Объявляет — const FTimingEvent& TooltipEvent = InTooltipEvent.As<FTimingEvent>();
83   Объявляет — auto MatchEvent = [this, &TooltipEvent](double InStartTime, double InEndTime, uint32 InDepth) { return InDepth == TooltipEvent.GetDepth() && InStartTime == TooltipEvent.GetStartTime() && InEndTime == TooltipEvent.GetEndTime(); };
90   Объявляет — FTimingEventSearchParameters SearchParameters(TooltipEvent.GetStartTime(), TooltipEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch, MatchEvent);
91   Вызывает FindIoTimingEvent(SearchParameters, [this, &InOutTooltip, &TooltipEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FIoTimingEvent& InEvent) { const TraceServices::EFileActivityType ActivityType = static_cast<TraceServices::EFileActivityType>(InEvent.Type & 0x0F); const bool bHasFailed = ((InEvent.Type & 0xF0) != 0); FString TypeStr; uint32 TypeColor; if (bHasFailed) { TypeStr = TEXT("Failed "); TypeStr += GetFileActivityTypeName(ActivityType); TypeColor = 0xFFFF3333; } else { TypeStr = GetFileActivityTypeName(ActivityType); TypeColor = GetFileActivityTypeColor(ActivityType); } if (InEvent.ActualSize != InEvent.Size) { TypeStr += TEXT(" [!]"); } FLinearColor TypeLinearColor = FLinearColor(FColor(TypeColor)); TypeLinearColor.R *= 2.0f; TypeLinearColor.G *= 2.0f; TypeLinearColor.B *= 2.0f; InOutTooltip.AddTitle(TypeStr, TypeLinearColor); if (ensure(InEvent.FileActivityIndex >= 0 && InEvent.FileActivityIndex < SharedState.FileActivities.Num())) { const TSharedPtr<FIoFileActivity>& ActivityPtr = SharedState.FileActivities[InEvent.FileActivityIndex]; check(ActivityPtr.IsValid()); FIoFileActivity& Activity = *ActivityPtr; InOutTooltip.AddTitle(Activity.Path); } if (InEvent.FileHandle != uint64(-1)) { const FString Value = FString::Printf(TEXT("0x%llX"), InEvent.FileHandle); InOutTooltip.AddNameValueTextLine(TEXT("File Handle:"), Value); } if (InEvent.ReadWriteHandle != uint64(-1)) { const FString Value = FString::Printf(TEXT("0x%llX"), InEvent.ReadWriteHandle); InOutTooltip.AddNameValueTextLine(TEXT("Read/Write Handle:"), Value); } const double Duration = InEvent.EndTime - InEvent.StartTime; InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), FormatTimeAuto(Duration)); if (ActivityType == TraceServices::FileActivityType_Read || ActivityType == TraceServices::FileActivityType_Write) { InOutTooltip.AddNameValueTextLine(TEXT("Offset:"), FText::AsNumber(InEvent.Offset).ToString() + TEXT(" bytes")); InOutTooltip.AddNameValueTextLine(TEXT("Size:"), FText::AsNumber(InEvent.Size).ToString() + TEXT(" bytes")); FString ActualSizeStr = FText::AsNumber(InEvent.ActualSize).ToString() + TEXT(" bytes"); if (InEvent.ActualSize != InEvent.Size) { ActualSizeStr += TEXT(" [!]"); } InOutTooltip.AddNameValueTextLine(TEXT("Actual Size:"), ActualSizeStr); } if (!bIgnoreEventDepth) { InOutTooltip.AddNameValueTextLine(TEXT("Depth:"), FString::Printf(TEXT("%d"), InEvent.Depth)); } InOutTooltip.UpdateLayout(); })
```

<a id="sym-978110"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anond29d6d6f0102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 84 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anond29d6d6f0102(double InStartTime, double InEndTime, uint32 InDepth)
```

Лямбда AST · строки 84–88

```
83 Захват лямбды — [this, &TooltipEvent]
85 Возвращает InDepth == TooltipEvent.GetDepth() && InStartTime == TooltipEvent.GetStartTime() && InEndTime == TooltipEvent.GetEndTime()
```

<a id="sym-978111"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anond29d6d6f0202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 92 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anond29d6d6f0202(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FIoTimingEvent& InEvent)
```

Лямбда AST · строки 92–161

```
91 Захват лямбды — [this, &InOutTooltip, &TooltipEvent]
93 Объявляет — const TraceServices::EFileActivityType ActivityType = static_cast<TraceServices::EFileActivityType>(InEvent.Type & 0x0F);
94 Объявляет — const bool bHasFailed = ((InEvent.Type & 0xF0) != 0);
96 Объявляет — FString TypeStr;
97 Объявляет — uint32 TypeColor;
98 Если (bHasFailed)
100   Записывает в TypeStr значение TEXT("Failed ")
101   Обновляет TypeStr операцией += с GetFileActivityTypeName(ActivityType)
102   Записывает в TypeColor значение 0xFFFF3333
104 Иначе
106   Записывает в TypeStr значение GetFileActivityTypeName(ActivityType)
107   Записывает в TypeColor значение GetFileActivityTypeColor(ActivityType)
109 Если (InEvent.ActualSize != InEvent.Size)
111   Обновляет TypeStr операцией += с TEXT(" [!]")
113 Объявляет — FLinearColor TypeLinearColor = FLinearColor(FColor(TypeColor));
114 Обновляет TypeLinearColor.R операцией *= с 2.0f
115 Обновляет TypeLinearColor.G операцией *= с 2.0f
116 Обновляет TypeLinearColor.B операцией *= с 2.0f
117 Вызывает InOutTooltip.AddTitle(TypeStr, TypeLinearColor)
119 Если (ensure(InEvent.FileActivityIndex >= 0 && InEvent.FileActivityIndex < SharedState.FileActivities.Num()))
121   Объявляет — const TSharedPtr<FIoFileActivity>& ActivityPtr = SharedState.FileActivities[InEvent.FileActivityIndex];
122   Вызывает check(ActivityPtr.IsValid())
123   Объявляет — FIoFileActivity& Activity = *ActivityPtr;
125   Вызывает InOutTooltip.AddTitle(Activity.Path)
128 Если (InEvent.FileHandle != uint64(-1))
130   Объявляет — const FString Value = FString::Printf(TEXT("0x%llX"), InEvent.FileHandle);
131   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("File Handle:"), Value)
134 Если (InEvent.ReadWriteHandle != uint64(-1))
136   Объявляет — const FString Value = FString::Printf(TEXT("0x%llX"), InEvent.ReadWriteHandle);
137   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Read/Write Handle:"), Value)
140 Объявляет — const double Duration = InEvent.EndTime - InEvent.StartTime;
141 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), FormatTimeAuto(Duration))
143 Если (ActivityType == TraceServices::FileActivityType_Read || ActivityType == TraceServices::FileActivityType_Write)
145   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Offset:"), FText::AsNumber(InEvent.Offset).ToString() + TEXT(" bytes"))
146   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Size:"), FText::AsNumber(InEvent.Size).ToString() + TEXT(" bytes"))
147   Объявляет — FString ActualSizeStr = FText::AsNumber(InEvent.ActualSize).ToString() + TEXT(" bytes");
148   Если (InEvent.ActualSize != InEvent.Size)
150     Обновляет ActualSizeStr операцией += с TEXT(" [!]")
152   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Actual Size:"), ActualSizeStr)
155 Если (!bIgnoreEventDepth)
157   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Depth:"), FString::Printf(TEXT("%d"), InEvent.Depth))
160 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-978112"></a>

## UE::Insights::TimingProfiler::FFileActivityTimingTrack::FindIoTimingEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 167 · function

```
bool UE::Insights::TimingProfiler::FFileActivityTimingTrack::FindIoTimingEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FIoTimingEvent &)> InFoundPredicate) const
```

AST · строки 167–251

```
169 Возвращает TTimingEventSearch<FIoTimingEvent>::Search( InParameters, // Search Predicate [this] (TTimingEventSearch<FIoTimingEvent>::FContext& InContext) { const TArray<FIoTimingEvent>& Events = SharedState.GetAllEvents(); if (bIgnoreDuration) { // Events are sorted by start time. // Find the first event with StartTime >= searched StartTime. int32 StartIndex = Algo::LowerBoundBy(Events, InContext.GetParameters().StartTime, [](const FIoTimingEvent& Event) { return Event.StartTime; }); for (int32 Index = StartIndex; Index < Events.Num(); ++Index) { const FIoTimingEvent& Event = Events[Index]; if (bShowOnlyErrors && ((Event.Type & 0xF0) == 0)) { continue; } ensure(Event.StartTime >= InContext.GetParameters().StartTime); if (Event.StartTime > InContext.GetParameters().EndTime) { break; } InContext.Check(Event.StartTime, Event.StartTime, bIgnoreEventDepth ? 0 : Event.Depth, Event); if (!InContext.ShouldContinueSearching()) { break; } } } else { // Events are sorted by start time. // Find the first event with StartTime >= searched EndTime. int32 StartIndex = Algo::LowerBoundBy(Events, InContext.GetParameters().EndTime, [](const FIoTimingEvent& Event) { return Event.StartTime; }); // Start at the last event with StartTime < searched EndTime. for (int32 Index = StartIndex - 1; Index >= 0; --Index) { const FIoTimingEvent& Event = Events[Index]; if (bShowOnlyErrors && ((Event.Type & 0xF0) == 0)) { continue; } if (Event.EndTime <= InContext.GetParameters().StartTime || Event.StartTime >= InContext.GetParameters().EndTime) { continue; } InContext.Check(Event.StartTime, Event.EndTime, bIgnoreEventDepth ? 0 : Event.Depth, Event); if (!InContext.ShouldContinueSearching()) { break; } } } }, // No Filter Predicate // Found Predicate InFoundPredicate // No Payload Matched Predicate )
```

<a id="sym-978113"></a>

## UE::Insights::TimingProfiler::FFileActivityTimingTrack::FindIoTimingEvent::__anond29d6d6f0302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 176 · function

```
UE::Insights::TimingProfiler::FFileActivityTimingTrack::FindIoTimingEvent::__anond29d6d6f0302(TTimingEventSearch<FIoTimingEvent>::FContext& InContext)
```

Лямбда AST · строки 176–241

```
174 Захват лямбды — [this]
177 Объявляет — const TArray<FIoTimingEvent>& Events = SharedState.GetAllEvents();
179 Если (bIgnoreDuration)
183   Объявляет — int32 StartIndex = Algo::LowerBoundBy(Events, InContext.GetParameters().StartTime, [](const FIoTimingEvent& Event) { return Event.StartTime; });
186   Цикл — for (int32 Index = StartIndex; Index < Events.Num(); ++Index)
188     Объявляет — const FIoTimingEvent& Event = Events[Index];
190     Если (bShowOnlyErrors && ((Event.Type & 0xF0) == 0))
192       Переходит к следующей итерации — continue;
195     Вызывает ensure(Event.StartTime >= InContext.GetParameters().StartTime)
197     Если (Event.StartTime > InContext.GetParameters().EndTime)
199       Выходит из ближайшего цикла или switch — break;
202     Вызывает InContext.Check(Event.StartTime, Event.StartTime, bIgnoreEventDepth ? 0 : Event.Depth, Event)
204     Если (!InContext.ShouldContinueSearching())
206       Выходит из ближайшего цикла или switch — break;
210 Иначе
214   Объявляет — int32 StartIndex = Algo::LowerBoundBy(Events, InContext.GetParameters().EndTime, [](const FIoTimingEvent& Event) { return Event.StartTime; });
218   Цикл — for (int32 Index = StartIndex - 1; Index >= 0; --Index)
220     Объявляет — const FIoTimingEvent& Event = Events[Index];
222     Если (bShowOnlyErrors && ((Event.Type & 0xF0) == 0))
224       Переходит к следующей итерации — continue;
227     Если (Event.EndTime <= InContext.GetParameters().StartTime || Event.StartTime >= InContext.GetParameters().EndTime)
230       Переходит к следующей итерации — continue;
233     Вызывает InContext.Check(Event.StartTime, Event.EndTime, bIgnoreEventDepth ? 0 : Event.Depth, Event)
235     Если (!InContext.ShouldContinueSearching())
237       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-978114"></a>

## UE::Insights::TimingProfiler::FFileActivityTimingTrack::FindIoTimingEvent::__anond29d6d6f0302::__anond29d6d6f0402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 184 · function

```
UE::Insights::TimingProfiler::FFileActivityTimingTrack::FindIoTimingEvent::__anond29d6d6f0302::__anond29d6d6f0402(const FIoTimingEvent& Event)
```

Лямбда AST · строки 184–184

```
184 Захват лямбды — []
184 Возвращает Event.StartTime
```

<a id="sym-978115"></a>

## UE::Insights::TimingProfiler::FFileActivityTimingTrack::FindIoTimingEvent::__anond29d6d6f0302::__anond29d6d6f0502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 215 · function

```
UE::Insights::TimingProfiler::FFileActivityTimingTrack::FindIoTimingEvent::__anond29d6d6f0302::__anond29d6d6f0502(const FIoTimingEvent& Event)
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — []
215 Возвращает Event.StartTime
```

<a id="sym-978116"></a>

## UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::BuildDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 257 · function

```
void UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 257–326

```
259 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
261 Перебор — for (const FIoTimingEvent& Event : SharedState.AllIoEvents)
263   Объявляет — const TraceServices::EFileActivityType ActivityType = static_cast<TraceServices::EFileActivityType>(Event.Type & 0x0F);
264   Объявляет — const uint64 EventType = static_cast<uint64>(ActivityType);
266   Если (ActivityType >= TraceServices::FileActivityType_Count)
269     Переходит к следующей итерации — continue;
273   Объявляет — const double EventEndTime = Event.StartTime;
275   Если (EventEndTime <= Viewport.GetStartTime())
277     Переходит к следующей итерации — continue;
279   Если (Event.StartTime >= Viewport.GetEndTime())
281     Выходит из ближайшего цикла или switch — break;
284   Объявляет — const bool bHasFailed = ((Event.Type & 0xF0) != 0);
286   Если (bShowOnlyErrors && !bHasFailed)
288     Переходит к следующей итерации — continue;
291   Объявляет — uint32 Color = bHasFailed ? 0xFFAA0000 : GetFileActivityTypeColor(ActivityType);
292   Если (Event.ActualSize != Event.Size)
294     Записывает в Color значение (Color & 0xFF000000) | ((Color & 0xFEFEFE) >> 1)
297   Вызывает Builder.AddEvent(Event.StartTime, EventEndTime, 0, Color, [&Event](float Width) { FString EventName; const bool bHasFailed = ((Event.Type & 0xF0) != 0); if (bHasFailed) { EventName += TEXT("Failed "); } const TraceServices::EFileActivityType ActivityType = static_cast<TraceServices::EFileActivityType>(Event.Type & 0x0F); EventName += GetFileActivityTypeName(ActivityType); if (Event.ActualSize != Event.Size) { EventName += TEXT(" [!]"); } const float MinWidth = static_cast<float>(EventName.Len()) * 4.0f + 32.0f; if (Width > MinWidth) { const double Duration = Event.EndTime - Event.StartTime; // actual event duration FTimingEventsTrackDrawStateBuilder::AppendDurationToEventName(EventName, Duration); } return EventName; })
```

<a id="sym-978117"></a>

## UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::BuildDrawState::__anond29d6d6f0602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 299 · function

```
UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::BuildDrawState::__anond29d6d6f0602(float Width)
```

Лямбда AST · строки 299–324

```
298 Захват лямбды — [&Event]
300 Объявляет — FString EventName;
302 Объявляет — const bool bHasFailed = ((Event.Type & 0xF0) != 0);
303 Если (bHasFailed)
305   Обновляет EventName операцией += с TEXT("Failed ")
308 Объявляет — const TraceServices::EFileActivityType ActivityType = static_cast<TraceServices::EFileActivityType>(Event.Type & 0x0F);
309 Обновляет EventName операцией += с GetFileActivityTypeName(ActivityType)
311 Если (Event.ActualSize != Event.Size)
313   Обновляет EventName операцией += с TEXT(" [!]")
316 Объявляет — const float MinWidth = static_cast<float>(EventName.Len()) * 4.0f + 32.0f;
317 Если (Width > MinWidth)
319   Объявляет — const double Duration = Event.EndTime - Event.StartTime;
320   Вызывает FTimingEventsTrackDrawStateBuilder::AppendDurationToEventName(EventName, Duration)
323 Возвращает EventName
```

<a id="sym-978118"></a>

## UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::SearchEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 330 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 330–340

```
332 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
334 Вызывает FindIoTimingEvent(InSearchParameters, [this, &FoundEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FIoTimingEvent& InEvent) { FoundEvent = MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth); })
339 Возвращает FoundEvent
```

<a id="sym-978119"></a>

## UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::SearchEvent::__anond29d6d6f0702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 335 · function

```
UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::SearchEvent::__anond29d6d6f0702(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FIoTimingEvent& InEvent)
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — [this, &FoundEvent]
336 Записывает в FoundEvent значение MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth)
```

<a id="sym-978120"></a>

## UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 344 · function

```
void UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::BuildContextMenu(FMenuBuilder & InOutMenuBuilder)
```

AST · строки 344–360

```
346 Вызывает InOutMenuBuilder.BeginSection(TEXT("Misc"))
348 Вызывает InOutMenuBuilder.AddMenuEntry( LOCTEXT("OverviewTrack_ShowOnlyErrors", "Show Only Errors"), LOCTEXT("OverviewTrack_ShowOnlyErrors_Tooltip", "Show only the events with errors"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FOverviewFileActivityTimingTrack::ToggleOnlyErrors), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FOverviewFileActivityTimingTrack::IsOnlyErrorsToggleOn)), NAME_None, EUserInterfaceActionType::ToggleButton )
359 Вызывает InOutMenuBuilder.EndSection()
```

<a id="sym-978121"></a>

## UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::BuildDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 366 · function

```
void UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 366–467

```
368 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
371 Если (bShowBackgroundEvents)
373   Перебор — for (const TSharedPtr<FIoFileActivity>& Activity : SharedState.FileActivities)
375     Если (Activity->EndTime <= Viewport.GetStartTime())
377       Переходит к следующей итерации — continue;
379     Если (Activity->StartTime >= Viewport.GetEndTime())
381       Выходит из ближайшего цикла или switch — break;
384     Вызывает ensure(Activity->StartingDepth < FFileActivitySharedState::MaxLanes)
386     Вызывает Builder.AddEvent(Activity->StartTime, Activity->EndTime, Activity->StartingDepth, 0x55333333, [&Activity](float Width) { FString EventName = Activity->Path; const float MinWidth = static_cast<float>(EventName.Len()) * 4.0f + 32.0f; if (Width > MinWidth) { const double Duration = Activity->EndTime - Activity->StartTime; FTimingEventsTrackDrawStateBuilder::AppendDurationToEventName(EventName, Duration); } return EventName; })
404 Перебор — for (const FIoTimingEvent& Event : SharedState.AllIoEvents)
406   Если (Event.EndTime <= Viewport.GetStartTime())
408     Переходит к следующей итерации — continue;
410   Если (Event.StartTime >= Viewport.GetEndTime())
412     Выходит из ближайшего цикла или switch — break;
415   Вызывает ensure(Event.Depth < FFileActivitySharedState::MaxLanes)
416   Объявляет — const TraceServices::EFileActivityType ActivityType = static_cast<TraceServices::EFileActivityType>(Event.Type & 0x0F);
418   Объявляет — const bool bHasFailed = ((Event.Type & 0xF0) != 0);
420   Если (bShowOnlyErrors && !bHasFailed)
422     Переходит к следующей итерации — continue;
425   Объявляет — uint32 Color = bHasFailed ? 0xFFAA0000 : GetFileActivityTypeColor(ActivityType);
426   Если (Event.ActualSize != Event.Size)
428     Записывает в Color значение (Color & 0xFF000000) | ((Color & 0xFEFEFE) >> 1)
431   Вызывает Builder.AddEvent(Event.StartTime, Event.EndTime, Event.Depth, Color, [&Event, FileActivity= SharedState.FileActivities[Event.FileActivityIndex]](float Width) { FString EventName; const bool bHasFailed = ((Event.Type & 0xF0) != 0); if (bHasFailed) { EventName += TEXT("Failed "); } const TraceServices::EFileActivityType ActivityType = static_cast<TraceServices::EFileActivityType>(Event.Type & 0x0F); EventName += GetFileActivityTypeName(ActivityType); if (Event.ActualSize != Event.Size) { EventName += TEXT(" [!]"); } if (ActivityType >= TraceServices::FileActivityType_Count) { EventName += " ["; EventName += FileActivity->Path; EventName += "]"; } const float MinWidth = static_cast<float>(EventName.Len()) * 4.0f + 32.0f; if (Width > MinWidth) { const double Duration = Event.EndTime - Event.StartTime; FTimingEventsTrackDrawStateBuilder::AppendDurationToEventName(EventName, Duration); } return EventName; })
```

<a id="sym-978122"></a>

## UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::BuildDrawState::__anond29d6d6f0802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 388 · function

```
UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::BuildDrawState::__anond29d6d6f0802(float Width)
```

Лямбда AST · строки 388–399

```
387 Захват лямбды — [&Activity]
389 Объявляет — FString EventName = Activity->Path;
391 Объявляет — const float MinWidth = static_cast<float>(EventName.Len()) * 4.0f + 32.0f;
392 Если (Width > MinWidth)
394   Объявляет — const double Duration = Activity->EndTime - Activity->StartTime;
395   Вызывает FTimingEventsTrackDrawStateBuilder::AppendDurationToEventName(EventName, Duration)
398 Возвращает EventName
```

<a id="sym-978123"></a>

## UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::BuildDrawState::__anond29d6d6f0902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 433 · function

```
UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::BuildDrawState::__anond29d6d6f0902(float Width)
```

Лямбда AST · строки 433–465

```
432 Захват лямбды — [&Event, FileActivity= SharedState.FileActivities[Event.FileActivityIndex]]
434 Объявляет — FString EventName;
436 Объявляет — const bool bHasFailed = ((Event.Type & 0xF0) != 0);
437 Если (bHasFailed)
439   Обновляет EventName операцией += с TEXT("Failed ")
442 Объявляет — const TraceServices::EFileActivityType ActivityType = static_cast<TraceServices::EFileActivityType>(Event.Type & 0x0F);
443 Обновляет EventName операцией += с GetFileActivityTypeName(ActivityType)
445 Если (Event.ActualSize != Event.Size)
447   Обновляет EventName операцией += с TEXT(" [!]")
450 Если (ActivityType >= TraceServices::FileActivityType_Count)
452   Обновляет EventName операцией += с " ["
453   Обновляет EventName операцией += с FileActivity->Path
454   Обновляет EventName операцией += с "]"
457 Объявляет — const float MinWidth = static_cast<float>(EventName.Len()) * 4.0f + 32.0f;
458 Если (Width > MinWidth)
460   Объявляет — const double Duration = Event.EndTime - Event.StartTime;
461   Вызывает FTimingEventsTrackDrawStateBuilder::AppendDurationToEventName(EventName, Duration)
464 Возвращает EventName
```

<a id="sym-978124"></a>

## UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::SearchEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 471 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 471–481

```
473 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
475 Вызывает FindIoTimingEvent(InSearchParameters, [this, &FoundEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FIoTimingEvent& InEvent) { FoundEvent = MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth); })
480 Возвращает FoundEvent
```

<a id="sym-978125"></a>

## UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::SearchEvent::__anond29d6d6f0a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 476 · function

```
UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::SearchEvent::__anond29d6d6f0a02(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FIoTimingEvent& InEvent)
```

Лямбда AST · строки 476–478

```
475 Захват лямбды — [this, &FoundEvent]
477 Записывает в FoundEvent значение MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth)
```

<a id="sym-978126"></a>

## UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.cpp, строка 485 · function

```
void UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::BuildContextMenu(FMenuBuilder & InOutMenuBuilder)
```

AST · строки 485–512

```
487 Вызывает InOutMenuBuilder.BeginSection(TEXT("Misc"))
489 Вызывает InOutMenuBuilder.AddMenuEntry( LOCTEXT("ActivityTrack_ShowOnlyErrors", "Show Only Errors"), LOCTEXT("ActivityTrack_ShowOnlyErrors_Tooltip", "Show only the events with errors"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FDetailedFileActivityTimingTrack::ToggleOnlyErrors), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FDetailedFileActivityTimingTrack::IsOnlyErrorsToggleOn)), NAME_None, EUserInterfaceActionType::ToggleButton )
500 Вызывает InOutMenuBuilder.AddMenuEntry( LOCTEXT("ActivityTrack_ShowBackgroundEvents", "Show Background Events - O"), LOCTEXT("ActivityTrack_ShowBackgroundEvents_Tooltip", "Show background events for file activities."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FDetailedFileActivityTimingTrack::ToggleBackgroundEvents), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FDetailedFileActivityTimingTrack::AreBackgroundEventsVisible)), NAME_None, EUserInterfaceActionType::ToggleButton )
511 Вызывает InOutMenuBuilder.EndSection()
```

<a id="sym-978127"></a>

## UE::Insights::TimingProfiler::FFileActivityTimingTrack::FFileActivityTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.h, строка 25 · function

```
UE::Insights::TimingProfiler::FFileActivityTimingTrack::FFileActivityTimingTrack(FFileActivitySharedState & InSharedState,const FString & InName)
```

AST · строки 25–29

```
26 Инициализирует — : FTimingEventsTrack(InName) , SharedState(InSharedState)
28 Пустое тело функции.
```

<a id="sym-978128"></a>

## UE::Insights::TimingProfiler::FFileActivityTimingTrack::~FFileActivityTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.h, строка 31 · prototype

```
UE::Insights::TimingProfiler::FFileActivityTimingTrack::~FFileActivityTimingTrack()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978129"></a>

## UE::Insights::TimingProfiler::FFileActivityTimingTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.h, строка 33 · prototype

```
void UE::Insights::TimingProfiler::FFileActivityTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-978130"></a>

## UE::Insights::TimingProfiler::FFileActivityTimingTrack::IsOnlyErrorsToggleOn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.h, строка 35 · function

```
bool UE::Insights::TimingProfiler::FFileActivityTimingTrack::IsOnlyErrorsToggleOn() const
```

AST · строки 35–35

```
35 Возвращает bShowOnlyErrors
```

<a id="sym-978131"></a>

## UE::Insights::TimingProfiler::FFileActivityTimingTrack::ToggleOnlyErrors

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.h, строка 36 · function

```
void UE::Insights::TimingProfiler::FFileActivityTimingTrack::ToggleOnlyErrors()
```

AST · строки 36–36

```
36 Записывает в bShowOnlyErrors значение !bShowOnlyErrors
36 Вызывает SetDirtyFlag()
```

<a id="sym-978132"></a>

## UE::Insights::TimingProfiler::FFileActivityTimingTrack::FindIoTimingEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.h, строка 39 · prototype

```
bool UE::Insights::TimingProfiler::FFileActivityTimingTrack::FindIoTimingEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FIoTimingEvent &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978112)

<a id="sym-978133"></a>

## UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::FOverviewFileActivityTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.h, строка 54 · function

```
UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::FOverviewFileActivityTimingTrack(FFileActivitySharedState & InSharedState)
```

AST · строки 54–60

```
55 Инициализирует — : FFileActivityTimingTrack(InSharedState, TEXT("I/O Overview"))
57 Записывает в bIgnoreEventDepth значение true
58 Записывает в bIgnoreDuration значение true
```

<a id="sym-978134"></a>

## UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::BuildDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.h, строка 62 · prototype

```
void UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978116)

<a id="sym-978135"></a>

## UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::SearchEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.h, строка 63 · prototype

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978118)

<a id="sym-978136"></a>

## UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.h, строка 64 · prototype

```
void UE::Insights::TimingProfiler::FOverviewFileActivityTimingTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0979.md#sym-978120)

<a id="sym-978137"></a>

## UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::FDetailedFileActivityTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.h, строка 72 · function

```
UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::FDetailedFileActivityTimingTrack(FFileActivitySharedState & InSharedState)
```

AST · строки 72–76

```
73 Инициализирует — : FFileActivityTimingTrack(InSharedState, TEXT("I/O Activity"))
74 Пустое тело функции.
```

<a id="sym-978138"></a>

## UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::BuildDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.h, строка 78 · prototype

```
void UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978121)

<a id="sym-978139"></a>

## UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::SearchEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.h, строка 79 · prototype

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978124)

<a id="sym-978140"></a>

## UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.h, строка 80 · prototype

```
void UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0979.md#sym-978126)

<a id="sym-978141"></a>

## UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::AreBackgroundEventsVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.h, строка 82 · function

```
bool UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::AreBackgroundEventsVisible() const
```

AST · строки 82–82

```
82 Возвращает bShowBackgroundEvents
```

<a id="sym-978142"></a>

## UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::ToggleBackgroundEvents

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/FileActivityTimingTrack.h, строка 83 · function

```
void UE::Insights::TimingProfiler::FDetailedFileActivityTimingTrack::ToggleBackgroundEvents()
```

AST · строки 83–83

```
83 Записывает в bShowBackgroundEvents значение !bShowBackgroundEvents
83 Вызывает SetDirtyFlag()
```

<a id="sym-978143"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.cpp, строка 26 · function

```
FGpuTimingTrack UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FGpuQueueTimingTrack)
```

Передаёт управление DrawLineEvents с аргументами Context, 1.0f. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 26–40

```
39 Вызывает DrawLineEvents(Context, 1.0f)
```

<a id="sym-978144"></a>

## UE::Insights::TimingProfiler::FGpuQueueWorkTimingTrack::DrawLineEvents

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.cpp, строка 44 · function

```
void UE::Insights::TimingProfiler::FGpuQueueWorkTimingTrack::DrawLineEvents(const ITimingTrackDrawContext & Context,const float OffsetY) const
```

AST · строки 44–65

```
46 Объявляет — const FTimingViewDrawHelper& Helper = *static_cast<const FTimingViewDrawHelper*>(&Context.GetHelper());
48 Если ((Context.GetEventFilter().IsValid() && Context.GetEventFilter()->FilterTrack(*this)) || HasCustomFilter())
50   Вызывает Helper.DrawFadedLineEvents(GetDrawState(), *this, OffsetY, 0.1f)
52   Если (UpdateFilteredDrawStateOpacity())
54     Вызывает Helper.DrawLineEvents(GetFilteredDrawState(), *this, OffsetY)
56   Иначе
58     Вызывает Helper.DrawFadedLineEvents(GetFilteredDrawState(), *this, OffsetY, GetFilteredDrawStateOpacity())
61 Иначе
63   Вызывает Helper.DrawLineEvents(GetDrawState(), *this, OffsetY)
```

<a id="sym-978145"></a>

## UE::Insights::TimingProfiler::FGpuQueueWorkTimingTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.cpp, строка 69 · function

```
void UE::Insights::TimingProfiler::FGpuQueueWorkTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

AST · строки 69–147

```
71 Объявляет — const bool bAreOverlaysVisible = GetSharedState().AreOverlaysVisibleInGpuQueueTracks();
72 Объявляет — const bool bAreExtendedLinesVisible = GetSharedState().AreExtendedLinesVisibleInGpuQueueTracks();
74 Если (bAreOverlaysVisible || bAreExtendedLinesVisible)
76   Объявляет — float LineY1 = 0.0f;
77   Объявляет — float LineY2 = 0.0f;
78   Объявляет — ETimingTrackLocation LocalLocation = ETimingTrackLocation::None;
79   Объявляет — TSharedPtr<FBaseTimingTrack> LocalParentTrack = GetParentTrack().Pin();
80   Если (LocalParentTrack)
82     Записывает в LineY1 значение LocalParentTrack->GetPosY()
83     Записывает в LineY2 значение LineY1 + LocalParentTrack->GetHeight()
84     Записывает в LocalLocation значение LocalParentTrack->GetLocation()
86   Иначе
88     Записывает в LineY1 значение GetPosY()
89     Записывает в LineY2 значение LineY1 + GetHeight()
90     Записывает в LocalLocation значение GetLocation()
93   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
94   Выбор ветви — switch (LocalLocation)
96     Ветка ETimingTrackLocation::Scrollable
98       Объявляет — const float TopY = Viewport.GetPosY() + Viewport.GetTopOffset();
99       Если (LineY1 < TopY)
101         Записывает в LineY1 значение TopY
103       Объявляет — const float BottomY = Viewport.GetPosY() + Viewport.GetHeight() - Viewport.GetBottomOffset();
104       Если (LineY2 > BottomY)
106         Записывает в LineY2 значение BottomY
108       Выходит из ближайшего цикла или switch — break;
110     Ветка ETimingTrackLocation::TopDocked
112       Объявляет — const float TopY = Viewport.GetPosY();
113       Если (LineY1 < TopY)
115         Записывает в LineY1 значение TopY
117       Объявляет — const float BottomY = Viewport.GetPosY() + Viewport.GetTopOffset();
118       Если (LineY2 > BottomY)
120         Записывает в LineY2 значение BottomY
122       Выходит из ближайшего цикла или switch — break;
124     Ветка ETimingTrackLocation::BottomDocked
126       Объявляет — const float TopY = Viewport.GetPosY() + Viewport.GetHeight() - Viewport.GetBottomOffset();
127       Если (LineY1 < TopY)
129         Записывает в LineY1 значение TopY
131       Объявляет — const float BottomY = Viewport.GetPosY() + Viewport.GetHeight();
132       Если (LineY2 > BottomY)
134         Записывает в LineY2 значение BottomY
136       Выходит из ближайшего цикла или switch — break;
140   Объявляет — const float LineH = LineY2 - LineY1;
141   Если (LineH > 0.0f)
143     Объявляет — const FTimingViewDrawHelper& Helper = *static_cast<const FTimingViewDrawHelper*>(&Context.GetHelper());
144     Вызывает Helper.DrawContextSwitchMarkers(GetDrawState(), LineY1, LineH, 0.25f, bAreOverlaysVisible, bAreExtendedLinesVisible)
```

<a id="sym-978146"></a>

## UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::FGpuFencesTrackBuilder

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.cpp, строка 153 · function

```
UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::FGpuFencesTrackBuilder(FGpuFencesTimingTrack & InTrack,const FTimingTrackViewport & InViewport,float InFontScale)
```

AST · строки 153–161

```
154 Инициализирует — : Track(InTrack) , Viewport(InViewport) , FontMeasureService(FSlateApplication::Get().GetRenderer()->GetFontMeasureService()) , Font(FAppStyle::Get().GetFontStyle("SmallFont")) , FontScale(InFontScale)
160 Вызывает Track.ResetCache()
```

<a id="sym-978147"></a>

## UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::AddFence

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.cpp, строка 165 · function

```
void UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::AddFence(double Timestamp,TraceServices::EGpuFenceType Type,const TCHAR * Text)
```

AST · строки 165–170

```
167 Объявляет — float X = Viewport.TimeToSlateUnitsRounded(Timestamp);
169 Вызывает AddTimeMarker(X, Type, Text)
```

<a id="sym-978148"></a>

## UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::Flush

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.cpp, строка 174 · function

```
void UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::Flush()
```

AST · строки 174–182

```
176 Если (LastMessage.IsEmpty())
178   Завершает вызов без значения
181 Вызывает Flush(Viewport.GetWidth() - LastX2)
```

<a id="sym-978149"></a>

## UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::Flush

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.cpp, строка 186 · function

```
void UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::Flush(float AvailableTextW)
```

AST · строки 186–248

```
188 Если (LastMessage.IsEmpty())
190   Завершает вызов без значения
193 Объявляет — auto ToLiniarColorNoAlpha = [](uint32 Value) { const float R = static_cast<float>((Value & 0xFF000000) >> 24) / 255.0f; const float G = static_cast<float>((Value & 0x00FF0000) >> 16) / 255.0f; const float B = static_cast<float>((Value & 0x0000FF00) >> 8) / 255.0f; return FLinearColor(R, G, B); };
201 Объявляет — constexpr FLinearColor SignalFenceColor = ToLiniarColorNoAlpha(0x3A9C7bFF);
202 Объявляет — constexpr FLinearColor WaitFenceColor = ToLiniarColorNoAlpha(0xFFDC1AFF);
204 Объявляет — const FLinearColor Color = LastType == TraceServices::EGpuFenceType::SignalFence ? SignalFenceColor : WaitFenceColor;
206 Объявляет — bool bAddNewBox = true;
207 Если (Track.TimeMarkerBoxes.Num() > 0)
209   Объявляет — FGpuFenceTimeMarkerBoxInfo& PrevBox = Track.TimeMarkerBoxes.Last();
210   Если (PrevBox.X + PrevBox.W == LastX1 && PrevBox.Color.R == Color.R && PrevBox.Color.G == Color.G && PrevBox.Color.B == Color.B)
216     Обновляет PrevBox.W операцией += с LastX2 - LastX1
217     Записывает в bAddNewBox значение false
221 Если (bAddNewBox)
224   Объявляет — FGpuFenceTimeMarkerBoxInfo& Box = Track.TimeMarkerBoxes.AddDefaulted_GetRef();
225   Записывает в Box.X значение LastX1
226   Записывает в Box.W значение LastX2 - LastX1
227   Записывает в Box.Color значение Color
228   Записывает в Box.Color.A значение 0.25f
231 Если (AvailableTextW > 6.0f)
233   Объявляет — const int32 HorizontalOffset = FMath::RoundToInt((AvailableTextW - 2.0f) * FontScale);
234   Объявляет — const int32 LastWholeCharacterIndexCategory = FontMeasureService->FindLastWholeCharacterIndexBeforeOffset(LastMessage, Font, HorizontalOffset, FontScale);
236   Если (LastWholeCharacterIndexCategory >= 0)
239     Объявляет — FGpuFenceTextInfo& TextInfo = Track.TimeMarkerTexts.AddDefaulted_GetRef();
240     Записывает в TextInfo.X значение LastX2 + 2.0f
241     Записывает в TextInfo.Color значение Color
242     Если (LastWholeCharacterIndexCategory >= 0)
244       Вызывает TextInfo.Text.AppendChars(*LastMessage, LastWholeCharacterIndexCategory + 1)
```

<a id="sym-978150"></a>

## UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::Flush::__anonf8571a0e0102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.cpp, строка 194 · function

```
UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::Flush::__anonf8571a0e0102(uint32 Value)
```

Лямбда AST · строки 194–199

```
193 Захват лямбды — []
195 Объявляет — const float R = static_cast<float>((Value & 0xFF000000) >> 24) / 255.0f;
196 Объявляет — const float G = static_cast<float>((Value & 0x00FF0000) >> 16) / 255.0f;
197 Объявляет — const float B = static_cast<float>((Value & 0x0000FF00) >> 8) / 255.0f;
198 Возвращает FLinearColor(R, G, B)
```

<a id="sym-978151"></a>

## UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::AddTimeMarker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.cpp, строка 252 · function

```
void UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::AddTimeMarker(const float X,TraceServices::EGpuFenceType Type,const TCHAR * Message)
```

AST · строки 252–311

```
254 Объявляет — const float W = X - LastX2;
255 Объявляет — constexpr float BoxWidth = 1.0f;
257 Если (W > 0.0f)
260   Вызывает Flush(W)
263   Записывает в LastX1 значение X
264   Записывает в LastX2 значение X + BoxWidth
266 Иначе
266   Если (W == 0.0f)
269     Если (Type == LastType)
272       Операция — LastX2++
274     Иначе
277       Вызывает Flush(0.0f)
280       Записывает в LastX1 значение X
281       Записывает в LastX2 значение X + BoxWidth
284   Иначе
287     Если (Type == LastType)
291     Иначе
294       Операция — LastX2--
296       Если (LastX2 > LastX1)
299         Вызывает Flush(0.0f)
303       Записывает в LastX1 значение X
304       Записывает в LastX2 значение X + BoxWidth
309 Записывает в LastType значение Type
310 Записывает в LastMessage значение Message
```

<a id="sym-978152"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::FGpuFencesTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.cpp, строка 317 · function

```
UE::Insights::TimingProfiler::FGpuFencesTimingTrack::FGpuFencesTimingTrack(FThreadTimingSharedState & InSharedState,const FString & InName,uint32 InQueueId)
```

AST · строки 317–322

```
318 Инициализирует — : FThreadTimingTrackImpl(InSharedState, InName, nullptr, 0, InQueueId) , WhiteBrush(FAppStyle::Get().GetBrush("WhiteBrush")) , Font(FAppStyle::Get().GetFontStyle("SmallFont"))
321 Пустое тело функции.
```

<a id="sym-978153"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.cpp, строка 324 · function

```
void UE::Insights::TimingProfiler::FGpuFencesTimingTrack::Reset()
```

AST · строки 324–329

```
326 Вызывает FThreadTimingTrackImpl::Reset()
328 Вызывает ResetCache()
```

<a id="sym-978154"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::ResetCache

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.cpp, строка 331 · function

```
void UE::Insights::TimingProfiler::FGpuFencesTimingTrack::ResetCache()
```

AST · строки 331–335

```
333 Вызывает TimeMarkerBoxes.Empty()
334 Вызывает TimeMarkerTexts.Empty()
```

<a id="sym-978155"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::PreUpdate

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.cpp, строка 337 · function

```
void UE::Insights::TimingProfiler::FGpuFencesTimingTrack::PreUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 337–385

```
339 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
340 Если (IsDirty() || Viewport.IsHorizontalViewportDirty())
342   Вызывает ClearDirtyFlag()
344   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
345   Если (Session.IsValid())
347     Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
348     Если (TimingProfilerProvider)
350       Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
352       Объявляет — FGpuFencesTrackBuilder Builder(*this, Viewport, Context.GetGeometry().Scale);
354       Вызывает TimingProfilerProvider->EnumerateGpuFences(GetThreadId(), Viewport.GetStartTime(), Viewport.GetEndTime(), [&Builder](const TraceServices::FGpuFenceWrapper& Fence) { using namespace TraceServices; if (Fence.FenceType == EGpuFenceType::SignalFence) { const FGpuSignalFence* SignalFence = Fence.Fence.Get<const FGpuSignalFence*>(); TCHAR Name[32]; FCString::Sprintf(Name, TEXT("%ld"), SignalFence->Value); Builder.AddFence(SignalFence->Timestamp, EGpuFenceType::SignalFence, Name); } else if (Fence.FenceType == EGpuFenceType::WaitFence) { const FGpuWaitFence* WaitFence = Fence.Fence.Get<const FGpuWaitFence*>(); TCHAR Name[32]; FCString::Sprintf(Name, TEXT("%ld"), WaitFence->Value); Builder.AddFence(WaitFence->Timestamp, EGpuFenceType::WaitFence, Name); } return TraceServices::EEnumerateResult::Continue; })
377       Вызывает Builder.Flush()
381   Вызывает SetNumLanes(TimeMarkerBoxes.Num() ? 1 : 0)
384 Вызывает UpdateTrackHeight(Context)
```

<a id="sym-978156"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::PreUpdate::__anonf8571a0e0202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.cpp, строка 356 · function

```
UE::Insights::TimingProfiler::FGpuFencesTimingTrack::PreUpdate::__anonf8571a0e0202(const TraceServices::FGpuFenceWrapper& Fence)
```

Лямбда AST · строки 356–375

```
355 Захват лямбды — [&Builder]
357 Объявляет — using namespace TraceServices;
359 Если (Fence.FenceType == EGpuFenceType::SignalFence)
361   Объявляет — const FGpuSignalFence* SignalFence = Fence.Fence.Get<const FGpuSignalFence*>();
362   Объявляет — TCHAR Name[32];
363   Вызывает FCString::Sprintf(Name, TEXT("%ld"), SignalFence->Value)
364   Вызывает Builder.AddFence(SignalFence->Timestamp, EGpuFenceType::SignalFence, Name)
366 Иначе
366   Если (Fence.FenceType == EGpuFenceType::WaitFence)
368     Объявляет — const FGpuWaitFence* WaitFence = Fence.Fence.Get<const FGpuWaitFence*>();
369     Объявляет — TCHAR Name[32];
370     Вызывает FCString::Sprintf(Name, TEXT("%ld"), WaitFence->Value)
371     Вызывает Builder.AddFence(WaitFence->Timestamp, EGpuFenceType::WaitFence, Name)
374 Возвращает TraceServices::EEnumerateResult::Continue
```

<a id="sym-978157"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::Draw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.cpp, строка 389 · function

```
void UE::Insights::TimingProfiler::FGpuFencesTimingTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 389–421

```
393 Объявляет — FDrawContext& DrawContext = Context.GetDrawContext();
394 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
396 Объявляет — const FTimingViewDrawHelper& Helper = *static_cast<const FTimingViewDrawHelper*>(&Context.GetHelper());
397 Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
398 Объявляет — const int32 EventTextLayerId = Helper.GetTextLayerId();
399 Объявляет — const float TextY = GetPosY() - (FTimingViewLayout::NormalLayoutEventH - Layout.EventH) / 2.0f + 3.0f;
401 Объявляет — const int32 NumTexts = TimeMarkerTexts.Num();
403 Объявляет — constexpr float TextMinEventH = 7.0f;
404 Если (Layout.EventH > TextMinEventH)
406   Объявляет — float TextOpacity = 1.0f;
407   Если (Layout.EventH < FTimingViewLayout::NormalLayoutEventH)
409     Обновляет TextOpacity операцией *= с (Layout.EventH - TextMinEventH + 1.0f) / (FTimingViewLayout::NormalLayoutEventH - TextMinEventH + 1.0f)
411   Цикл — for (int32 TextIndex = 0; TextIndex < NumTexts; TextIndex++)
413     Объявляет — const FGpuFenceTextInfo& TextInfo = TimeMarkerTexts[TextIndex];
415     Если (TextInfo.Text.Len() > 0)
417       Вызывает DrawContext.DrawText(EventTextLayerId, TextInfo.X, TextY, TextInfo.Text, Font, TextInfo.Color.CopyWithNewOpacity(TextInfo.Color.A * TextOpacity))
```

<a id="sym-978158"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.cpp, строка 425 · function

```
void UE::Insights::TimingProfiler::FGpuFencesTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

AST · строки 425–507

```
427 Объявляет — FDrawContext& DrawContext = Context.GetDrawContext();
428 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
434 Операция — DrawContext.LayerId++
436 Объявляет — constexpr double MaxViewportSizeForExtendedLines = 3.0;
437 Объявляет — const bool bExtentFenceLines = GetSharedState().AreGpuFencesExtendedLinesVisible() && Viewport.GetDuration() < MaxViewportSizeForExtendedLines;
438 Объявляет — const bool bFenceTracks = GetSharedState().AreGpuFencesTracksVisible();
440 Объявляет — float BoxY1 = GetPosY();
441 Объявляет — float BoxY2 = GetPosY() + GetHeight();
442 Объявляет — ETimingTrackLocation LocalLocation = GetLocation();
444 Объявляет — auto ParentTrackShared = GetParentTrack().Pin();
445 Если (bFenceTracks && bExtentFenceLines && ParentTrack.IsValid())
448   Объявляет — float TopY = GetPosY() - ParentTrackShared->GetPosY();
449   Записывает в BoxY2 значение GetPosY() + ParentTrackShared->GetHeight() - TopY
450   Записывает в LocalLocation значение ParentTrackShared->GetLocation()
453 Выбор ветви — switch (LocalLocation)
455   Ветка ETimingTrackLocation::Scrollable
457     Объявляет — const float TopY = Viewport.GetPosY() + Viewport.GetTopOffset();
458     Если (BoxY1 < TopY)
460       Записывает в BoxY1 значение TopY
462     Объявляет — const float BottomY = Viewport.GetPosY() + Viewport.GetHeight() - Viewport.GetBottomOffset();
463     Если (BoxY2 > BottomY)
465       Записывает в BoxY2 значение BottomY
467     Выходит из ближайшего цикла или switch — break;
469   Ветка ETimingTrackLocation::TopDocked
471     Объявляет — const float TopY = Viewport.GetPosY();
472     Если (BoxY1 < TopY)
474       Записывает в BoxY1 значение TopY
476     Объявляет — const float BottomY = Viewport.GetPosY() + Viewport.GetTopOffset();
477     Если (BoxY2 > BottomY)
479       Записывает в BoxY2 значение BottomY
481     Выходит из ближайшего цикла или switch — break;
483   Ветка ETimingTrackLocation::BottomDocked
485     Объявляет — const float TopY = Viewport.GetPosY() + Viewport.GetHeight() - Viewport.GetBottomOffset();
486     Если (BoxY1 < TopY)
488       Записывает в BoxY1 значение TopY
490     Объявляет — const float BottomY = Viewport.GetPosY() + Viewport.GetHeight();
491     Если (BoxY2 > BottomY)
493       Записывает в BoxY2 значение BottomY
495     Выходит из ближайшего цикла или switch — break;
499 Объявляет — float BoxH = BoxY2 - BoxY1;
500 Объявляет — const int32 NumBoxes = TimeMarkerBoxes.Num();
501 Цикл — for (int32 BoxIndex = 0; BoxIndex < NumBoxes; BoxIndex++)
503   Объявляет — const FGpuFenceTimeMarkerBoxInfo& Box = TimeMarkerBoxes[BoxIndex];
504   Вызывает DrawContext.DrawBox(Box.X, BoxY1, Box.W, BoxH, WhiteBrush, Box.Color)
506 Операция — DrawContext.LayerId++
```

<a id="sym-978159"></a>

## UE::Insights::TimingProfiler::FGpuTimingTrack::FGpuTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 26 · function

```
UE::Insights::TimingProfiler::FGpuTimingTrack::FGpuTimingTrack(FThreadTimingSharedState & InSharedState,const FString & InName,const TCHAR * InGroupName,uint32 InTimelineIndex,uint32 InThreadId)
```

AST · строки 26–29

```
27 Инициализирует — : FThreadTimingTrackImpl(InSharedState, InName, InGroupName, InTimelineIndex, InThreadId)
28 Пустое тело функции.
```

<a id="sym-978160"></a>

## UE::Insights::TimingProfiler::FGpuQueueTimingTrack::FGpuQueueTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 39 · function

```
UE::Insights::TimingProfiler::FGpuQueueTimingTrack::FGpuQueueTimingTrack(FThreadTimingSharedState & InSharedState,const FString & InName,uint32 InTimelineIndex,uint32 InQueueId)
```

AST · строки 39–42

```
40 Инициализирует — : FThreadTimingTrackImpl(InSharedState, InName, nullptr, InTimelineIndex, InQueueId)
41 Пустое тело функции.
```

<a id="sym-978161"></a>

## UE::Insights::TimingProfiler::FGpuQueueTimingTrack::GetQueueId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 44 · function

```
uint32 UE::Insights::TimingProfiler::FGpuQueueTimingTrack::GetQueueId() const
```

Возвращает результат GetThreadId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает GetThreadId()
```

<a id="sym-978162"></a>

## UE::Insights::TimingProfiler::FGpuQueueWorkTimingTrack::FGpuQueueWorkTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 54 · function

```
UE::Insights::TimingProfiler::FGpuQueueWorkTimingTrack::FGpuQueueWorkTimingTrack(FThreadTimingSharedState & InSharedState,const FString & InName,uint32 InTimelineIndex,uint32 InQueueId)
```

AST · строки 54–57

```
55 Инициализирует — : FThreadTimingTrackImpl(InSharedState, InName, nullptr, InTimelineIndex, InQueueId)
56 Пустое тело функции.
```

<a id="sym-978163"></a>

## UE::Insights::TimingProfiler::FGpuQueueWorkTimingTrack::GetQueueId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 59 · function

```
uint32 UE::Insights::TimingProfiler::FGpuQueueWorkTimingTrack::GetQueueId() const
```

Возвращает результат GetThreadId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает GetThreadId()
```

<a id="sym-978164"></a>

## UE::Insights::TimingProfiler::FGpuQueueWorkTimingTrack::Draw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 61 · prototype

```
void UE::Insights::TimingProfiler::FGpuQueueWorkTimingTrack::Draw(const ITimingTrackDrawContext & Context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-978165"></a>

## UE::Insights::TimingProfiler::FGpuQueueWorkTimingTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 62 · prototype

```
void UE::Insights::TimingProfiler::FGpuQueueWorkTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978145)

<a id="sym-978166"></a>

## UE::Insights::TimingProfiler::FGpuQueueWorkTimingTrack::DrawLineEvents

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 65 · prototype

```
void UE::Insights::TimingProfiler::FGpuQueueWorkTimingTrack::DrawLineEvents(const ITimingTrackDrawContext & Context,const float OffsetY) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978144)

<a id="sym-978167"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::FGpuFencesTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 94 · prototype

```
UE::Insights::TimingProfiler::FGpuFencesTimingTrack::FGpuFencesTimingTrack(FThreadTimingSharedState & InSharedState,const FString & InName,uint32 InQueueId)
```

[Разбор связанной реализации](symbols-0979.md#sym-978152)

<a id="sym-978168"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::GetQueueId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 96 · function

```
uint32 UE::Insights::TimingProfiler::FGpuFencesTimingTrack::GetQueueId() const
```

Возвращает результат GetThreadId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает GetThreadId()
```

<a id="sym-978169"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 98 · prototype

```
void UE::Insights::TimingProfiler::FGpuFencesTimingTrack::Reset()
```

[Разбор связанной реализации](symbols-0979.md#sym-978153)

<a id="sym-978170"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::PreUpdate

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 99 · prototype

```
void UE::Insights::TimingProfiler::FGpuFencesTimingTrack::PreUpdate(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978155)

<a id="sym-978171"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::Draw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 101 · prototype

```
void UE::Insights::TimingProfiler::FGpuFencesTimingTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978157)

<a id="sym-978172"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 102 · prototype

```
void UE::Insights::TimingProfiler::FGpuFencesTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978158)

<a id="sym-978173"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::BuildDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 103 · function

```
void UE::Insights::TimingProfiler::FGpuFencesTimingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

Границы Ctags · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-978174"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::BuildFilteredDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 104 · function

```
void UE::Insights::TimingProfiler::FGpuFencesTimingTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-978175"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::GetEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 105 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FGpuFencesTimingTrack::GetEvent(float InPosX,float InPosY,const FTimingTrackViewport & Viewport) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 105–105

```
105 Возвращает nullptr
```

<a id="sym-978176"></a>

## UE::Insights::TimingProfiler::FGpuFencesTimingTrack::ResetCache

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 108 · prototype

```
void UE::Insights::TimingProfiler::FGpuFencesTimingTrack::ResetCache()
```

[Разбор связанной реализации](symbols-0979.md#sym-978154)

<a id="sym-978177"></a>

## UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::FGpuFencesTrackBuilder

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 123 · prototype

```
UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::FGpuFencesTrackBuilder(FGpuFencesTimingTrack & InTrack,const FTimingTrackViewport & InViewport,float InFontScale)
```

[Разбор связанной реализации](symbols-0979.md#sym-978146)

<a id="sym-978178"></a>

## UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::FGpuFencesTrackBuilder

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 128 · prototype

```
UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::FGpuFencesTrackBuilder(const FGpuFencesTrackBuilder &)
```

Явное объявление · строки 128–128

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-978179"></a>

## UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::operator =

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 129 · prototype

```
FGpuFencesTrackBuilder & UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::operator =(const FGpuFencesTrackBuilder &)
```

Явное объявление · строки 129–129

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-978180"></a>

## UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::GetViewport

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 131 · function

```
const FTimingTrackViewport & UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::GetViewport()
```

Границы Ctags · строки 131–131

```
131 Возвращает Viewport
```

<a id="sym-978181"></a>

## UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::AddFence

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 133 · prototype

```
void UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::AddFence(double Timestamp,TraceServices::EGpuFenceType Type,const TCHAR * Text)
```

[Разбор связанной реализации](symbols-0979.md#sym-978147)

<a id="sym-978182"></a>

## UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::Flush

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 134 · prototype

```
void UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::Flush()
```

[Разбор связанной реализации](symbols-0979.md#sym-978148)

<a id="sym-978183"></a>

## UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::Flush

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 137 · prototype

```
void UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::Flush(float AvailableTextW)
```

[Разбор связанной реализации](symbols-0979.md#sym-978149)

<a id="sym-978184"></a>

## UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::AddTimeMarker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/GpuTimingTrack.h, строка 138 · prototype

```
void UE::Insights::TimingProfiler::FGpuFencesTrackBuilder::AddTimeMarker(const float X,TraceServices::EGpuFenceType Type,const TCHAR * Message)
```

[Разбор связанной реализации](symbols-0979.md#sym-978151)

<a id="sym-978185"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 49 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FMarkersTimingTrack)
```

Границы Ctags · строки 49–62

```
60 Вызывает SetValidLocations(ETimingTrackLocation::TopDocked | ETimingTrackLocation::BottomDocked)
61 Вызывает SetOrder(FTimingTrackOrder::Markers)
```

<a id="sym-978186"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::~FMarkersTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 66 · function

```
UE::Insights::TimingProfiler::FMarkersTimingTrack::~FMarkersTimingTrack()
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-978187"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 72 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::Reset()
```

AST · строки 72–94

```
74 Вызывает FBaseTimingTrack::Reset()
76 Вызывает TimeMarkerBoxes.Reset()
77 Вызывает TimeMarkerTexts.Reset()
79 Записывает в bUseOnlyBookmarks значение true
80 Записывает в BookmarkCategory значение nullptr
81 Записывает в ScreenshotCategory значение nullptr
83 Вызывает Header.Reset()
84 Вызывает Header.SetIsInBackground(true)
85 Вызывает Header.SetCanBeCollapsed(true)
87 Записывает в ChangeNumber значение 0
89 Записывает в NumLogMessages значение 0
90 Записывает в NumDrawBoxes значение 0
91 Записывает в NumDrawTexts значение 0
93 Вызывает UpdateTrackNameAndHeight()
```

<a id="sym-978188"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::UpdateTrackNameAndHeight

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 98 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::UpdateTrackNameAndHeight()
```

AST · строки 98–112

```
100 Если (bUseOnlyBookmarks)
102   Вызывает SetName(TEXT("Bookmarks"))
103   Вызывает SetHeight(14.0f)
105 Иначе
107   Вызывает SetName(TEXT("Logs"))
108   Вызывает SetHeight(28.0f)
111 Вызывает Header.UpdateSize()
```

<a id="sym-978189"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::PreUpdate

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 116 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::PreUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 116–126

```
118 Если (!BookmarkCategory)
120   Вызывает UpdateCategory(BookmarkCategory, TEXT("LogBookmark"))
122 Если (!ScreenshotCategory)
124   Вызывает UpdateCategory(ScreenshotCategory, TEXT("Screenshot"))
```

<a id="sym-978190"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 130 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::Update(const ITimingTrackUpdateContext & Context)
```

AST · строки 130–149

```
132 Вызывает Header.SetFontScale(Context.GetGeometry().Scale)
133 Вызывает Header.Update(Context)
135 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
137 Если (FTimingProfilerManager::Get().IsValid())
139   Объявляет — uint64 NewChangeNumber = FTimingProfilerManager::Get()->GetLogFilter()->GetChangeNumber();
140   Если (IsDirty() || Viewport.IsHorizontalViewportDirty() || ChangeNumber != NewChangeNumber)
142     Вызывает ClearDirtyFlag()
144     Записывает в ChangeNumber значение NewChangeNumber
146     Вызывает UpdateDrawState(Context)
```

<a id="sym-978191"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::PostUpdate

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 153 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 153–159

```
155 Объявляет — const float MouseY = static_cast<float>(Context.GetMousePosition().Y);
156 Вызывает SetHoveredState(MouseY >= GetPosY() && MouseY < GetPosY() + GetHeight())
158 Вызывает Header.PostUpdate(Context)
```

<a id="sym-978192"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::UpdateDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 163 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::UpdateDrawState(const ITimingTrackUpdateContext & Context)
```

AST · строки 163–182

```
165 Объявляет — FTimeMarkerTrackBuilder Builder(*this, Context.GetViewport(), Context.GetGeometry().Scale);
167 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
168 Если (Session.IsValid())
170   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
172   Объявляет — const TraceServices::ILogProvider& LogProvider = TraceServices::ReadLogProvider(*Session.Get());
173   Вызывает Builder.BeginLog(LogProvider)
175   Вызывает LogProvider.EnumerateMessages( Builder.GetViewport().GetStartTime(), Builder.GetViewport().GetEndTime(), [&Builder](const TraceServices::FLogMessageInfo& Message) { Builder.AddLogMessage(Message); })
180   Вызывает Builder.EndLog()
```

<a id="sym-978193"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::UpdateDrawState::__anon835e3dd70102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 178 · function

```
UE::Insights::TimingProfiler::FMarkersTimingTrack::UpdateDrawState::__anon835e3dd70102(const TraceServices::FLogMessageInfo& Message)
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — [&Builder]
178 Вызывает Builder.AddLogMessage(Message)
```

<a id="sym-978194"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::Draw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 186 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 186–197

```
188 Объявляет — FDrawContext& DrawContext = Context.GetDrawContext();
189 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
192 Объявляет — const FLinearColor BackgroundColor(0.04f, 0.04f, 0.04f, 1.0f);
193 Вызывает DrawContext.DrawBox(0.0f, GetPosY(), Viewport.GetWidth(), GetHeight(), WhiteBrush, BackgroundColor)
194 Операция — DrawContext.LayerId++
196 Вызывает Header.Draw(Context)
```

<a id="sym-978195"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 201 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

AST · строки 201–259

```
203 Объявляет — FDrawContext& DrawContext = Context.GetDrawContext();
204 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
210 Объявляет — float BoxY, BoxH;
211 Если (IsCollapsed())
213   Записывает в BoxY значение GetPosY()
214   Записывает в BoxH значение GetHeight()
216 Иначе
218   Записывает в BoxY значение Viewport.GetPosY()
219   Записывает в BoxH значение Viewport.GetHeight()
222 Объявляет — const int32 NumBoxes = TimeMarkerBoxes.Num();
223 Цикл — for (int32 BoxIndex = 0; BoxIndex < NumBoxes; BoxIndex++)
225   Объявляет — const FTimeMarkerBoxInfo& Box = TimeMarkerBoxes[BoxIndex];
226   Вызывает DrawContext.DrawBox(Box.X, BoxY, Box.W, BoxH, WhiteBrush, Box.Color)
228 Операция — DrawContext.LayerId++
229 Записывает в NumDrawBoxes значение NumBoxes
234 Объявляет — const float CategoryY = GetPosY() + 2.0f;
235 Объявляет — const float MessageY = GetPosY() + (IsBookmarksTrack() ? 1.0f : 14.0f);
237 Объявляет — const int32 NumTexts = TimeMarkerTexts.Num();
238 Цикл — for (int32 TextIndex = 0; TextIndex < NumTexts; TextIndex++)
240   Объявляет — const FTimeMarkerTextInfo& TextInfo = TimeMarkerTexts[TextIndex];
242   Если (!IsBookmarksTrack() && TextInfo.Category.Len() > 0)
244     Вызывает DrawContext.DrawText(TextInfo.X, CategoryY, TextInfo.Category, Font, TextInfo.Color)
245     Операция — NumDrawTexts++
248   Если (TextInfo.Message.Len() > 0)
250     Вызывает DrawContext.DrawText(TextInfo.X, MessageY, TextInfo.Message, Font, TextInfo.Color)
251     Операция — NumDrawTexts++
254 Операция — DrawContext.LayerId++
258 Вызывает Header.PostDraw(Context)
```

<a id="sym-978196"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::OnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 263 · function

```
FReply UE::Insights::TimingProfiler::FMarkersTimingTrack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 263–277

```
265 Объявляет — FReply Reply = FReply::Unhandled();
267 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
269   Если (IsVisible() && IsHeaderHovered())
271     Вызывает ToggleCollapsed()
272     Записывает в Reply значение FReply::Handled()
276 Возвращает Reply
```

<a id="sym-978197"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 281 · function

```
FReply UE::Insights::TimingProfiler::FMarkersTimingTrack::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат OnMouseButtonDown с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-978198"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 289 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 289–347

```
291 Вызывает MenuBuilder.BeginSection(TEXT("Content"), LOCTEXT("ContextMenu_Section_Content", "Content"))
293 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ContextMenu_Bookmarks", "Bookmarks"), LOCTEXT("ContextMenu_Bookmarks_Desc", "Changes this track to show only the bookmarks."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FMarkersTimingTrack::SetBookmarksTrack), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMarkersTimingTrack::IsBookmarksTrack)), NAME_None, EUserInterfaceActionType::RadioButton )
304 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ContextMenu_Logs", "Logs"), LOCTEXT("ContextMenu_Logs_Desc", "Changes this track to show all logs."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FMarkersTimingTrack::SetLogsTrack), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMarkersTimingTrack::IsLogsTrack)), NAME_None, EUserInterfaceActionType::RadioButton )
315 Вызывает MenuBuilder.EndSection()
317 Вызывает MenuBuilder.BeginSection(TEXT("MarkerLines"), LOCTEXT("ContextMenu_Section_MarkerLines", "Marker Lines"))
319 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ContextMenu_ToggleCollapsed", "Collapsed"), LOCTEXT("ContextMenu_ToggleCollapsed_Desc", "Whether the vertical marker lines are collapsed or expanded."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FMarkersTimingTrack::ToggleCollapsed), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMarkersTimingTrack::IsCollapsed)), NAME_None, EUserInterfaceActionType::ToggleButton )
330 Вызывает MenuBuilder.EndSection()
332 Вызывает MenuBuilder.BeginSection(TEXT("Screenshot"), LOCTEXT("ContextMenu_Section_Screenshot", "Screenshot"))
334 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ContextMenu_SaveScreenshot", "Save Screenshot..."), LOCTEXT("ContextMenu_SaveScreenshot_Desc", "Save the hovered screenshot to a file."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FMarkersTimingTrack::SaveScreenshot_Execute), FCanExecuteAction::CreateSP(this, &FMarkersTimingTrack::SaveScreenshot_CanExecute)), NAME_None, EUserInterfaceActionType::Button )
344 Записывает в LastScreenshotId значение TryGetHoveredEventScreenshotId()
346 Вызывает MenuBuilder.EndSection()
```

<a id="sym-978199"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::Snap

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 351 · function

```
double UE::Insights::TimingProfiler::FMarkersTimingTrack::Snap(double Time,const double SnapTolerance)
```

AST · строки 351–408

```
353 Если (bUseOnlyBookmarks && !BookmarkCategory)
355   Возвращает Time
358 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
359 Если (Session)
361   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
362   Объявляет — const TraceServices::ILogProvider& LogProvider = TraceServices::ReadLogProvider(*Session.Get());
364   Объявляет — double SnapTime = std::numeric_limits<double>::infinity();
365   Объявляет — double SnapDistance = std::numeric_limits<double>::infinity();
367   Если (bUseOnlyBookmarks)
369     Вызывает LogProvider.EnumerateMessages( Time - SnapTolerance, Time + SnapTolerance, [&SnapTime, &SnapDistance, Time, this](const TraceServices::FLogMessageInfo& Message) { if (Message.Category == BookmarkCategory) { double Distance = FMath::Abs(Message.Time - Time); if (Distance < SnapDistance) { SnapDistance = Distance; SnapTime = Message.Time; } } })
385   Иначе
387     Вызывает LogProvider.EnumerateMessages( Time - SnapTolerance, Time + SnapTolerance, [&SnapTime, &SnapDistance, Time, this](const TraceServices::FLogMessageInfo& Message) { double Distance = FMath::Abs(Message.Time - Time); if (Distance < SnapDistance) { SnapDistance = Distance; SnapTime = Message.Time; } })
401   Если (SnapDistance < SnapTolerance)
403     Записывает в Time значение SnapTime
407 Возвращает Time
```

<a id="sym-978200"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::Snap::__anon835e3dd70202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 373 · function

```
UE::Insights::TimingProfiler::FMarkersTimingTrack::Snap::__anon835e3dd70202(const TraceServices::FLogMessageInfo& Message)
```

Лямбда AST · строки 373–383

```
372 Захват лямбды — [&SnapTime, &SnapDistance, Time, this]
374 Если (Message.Category == BookmarkCategory)
376   Объявляет — double Distance = FMath::Abs(Message.Time - Time);
377   Если (Distance < SnapDistance)
379     Записывает в SnapDistance значение Distance
380     Записывает в SnapTime значение Message.Time
```

<a id="sym-978201"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::Snap::__anon835e3dd70302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 391 · function

```
UE::Insights::TimingProfiler::FMarkersTimingTrack::Snap::__anon835e3dd70302(const TraceServices::FLogMessageInfo& Message)
```

Лямбда AST · строки 391–398

```
390 Захват лямбды — [&SnapTime, &SnapDistance, Time, this]
392 Объявляет — double Distance = FMath::Abs(Message.Time - Time);
393 Если (Distance < SnapDistance)
395   Записывает в SnapDistance значение Distance
396   Записывает в SnapTime значение Message.Time
```

<a id="sym-978202"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::UpdateCategory

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 412 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::UpdateCategory(const TraceServices::FLogCategoryInfo * & InOutCategory,const TCHAR * CategoryName)
```

AST · строки 412–430

```
414 Записывает в InOutCategory значение nullptr
416 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
417 Если (Session)
419   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
420   Объявляет — const TraceServices::ILogProvider& LogProvider = TraceServices::ReadLogProvider(*Session.Get());
422   Вызывает LogProvider.EnumerateCategories([this, CategoryName, &InOutCategory](const TraceServices::FLogCategoryInfo& Category) { if (Category.Name && FCString::Strcmp(Category.Name, CategoryName) == 0) { InOutCategory = &Category; } })
```

<a id="sym-978203"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::UpdateCategory::__anon835e3dd70402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 423 · function

```
UE::Insights::TimingProfiler::FMarkersTimingTrack::UpdateCategory::__anon835e3dd70402(const TraceServices::FLogCategoryInfo& Category)
```

Лямбда AST · строки 423–428

```
422 Захват лямбды — [this, CategoryName, &InOutCategory]
424 Если (Category.Name && FCString::Strcmp(Category.Name, CategoryName) == 0)
426   Записывает в InOutCategory значение &Category
```

<a id="sym-978204"></a>

## UE::Insights::TimingProfiler::FLogMessageTimingEvent::FLogMessageTimingEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 439 · function

```
UE::Insights::TimingProfiler::FLogMessageTimingEvent::FLogMessageTimingEvent(const TSharedRef<const FMarkersTimingTrack> InTrack,double InTime,uint64 InLogIndex)
```

AST · строки 439–442

```
440 Инициализирует — : FTimingEvent(InTrack, InTime, InTime, 0, InLogIndex)
441 Пустое тело функции.
```

<a id="sym-978205"></a>

## UE::Insights::TimingProfiler::FLogMessageTimingEvent::GetLogIndex

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 444 · function

```
uint64 UE::Insights::TimingProfiler::FLogMessageTimingEvent::GetLogIndex() const
```

Возвращает результат GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–444

```
444 Возвращает GetType()
```

<a id="sym-978206"></a>

## UE::Insights::TimingProfiler::FScreenShotTimingEvent::FScreenShotTimingEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 456 · function

```
UE::Insights::TimingProfiler::FScreenShotTimingEvent::FScreenShotTimingEvent(const TSharedRef<const FMarkersTimingTrack> InTrack,double InTime,uint64 InLogIndex,uint32 InScreenshotId)
```

AST · строки 456–460

```
457 Инициализирует — : FLogMessageTimingEvent(InTrack, InTime, InLogIndex) , ScreenshotId(InScreenshotId)
459 Пустое тело функции.
```

<a id="sym-978207"></a>

## UE::Insights::TimingProfiler::FScreenShotTimingEvent::GetScreenshotId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 462 · function

```
uint32 UE::Insights::TimingProfiler::FScreenShotTimingEvent::GetScreenshotId() const
```

AST · строки 462–462

```
462 Возвращает ScreenshotId
```

<a id="sym-978208"></a>

## UE::Insights::TimingProfiler::FBookmarkTimingEvent::FBookmarkTimingEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 477 · function

```
UE::Insights::TimingProfiler::FBookmarkTimingEvent::FBookmarkTimingEvent(const TSharedRef<const FMarkersTimingTrack> InTrack,double InTime,uint64 InLogIndex,uint32 InCallstackId)
```

AST · строки 477–480

```
478 Инициализирует — : FLogMessageTimingEvent(InTrack, InTime, InLogIndex) , CallstackId(InCallstackId)
480 Пустое тело функции.
```

<a id="sym-978209"></a>

## UE::Insights::TimingProfiler::FBookmarkTimingEvent::GetCallstackId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 482 · function

```
uint32 UE::Insights::TimingProfiler::FBookmarkTimingEvent::GetCallstackId() const
```

AST · строки 482–482

```
482 Возвращает CallstackId
```

<a id="sym-978210"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 488 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FBookmarkTimingEvent) const
```

Границы Ctags · строки 488–599

```
494 Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
496 Объявляет — const float DY = InPosY - GetPosY();
498 Если (DY >= 0 && DY < GetHeight())
500   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
501   Если (!Session.IsValid())
503     Возвращает nullptr
506   Объявляет — const double PosTime = Viewport.SlateUnitsToTime(InPosX);
508   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
510   Объявляет — const TraceServices::ILogProvider& LogProvider = TraceServices::ReadLogProvider(*Session.Get());
512   Объявляет — uint64 LogIndex = 0;
513   Объявляет — const TraceServices::FLogCategoryInfo* Category = nullptr;
514   Объявляет — double Time = 0.0;
515   Объявляет — uint32 ScreenshotId = TraceServices::FScreenshot::InvalidScreenshotId;
517   Если (IsBookmarksTrack())
520     Вызывает LogProvider.EnumerateMessages(Viewport.GetStartTime(), PosTime, [&LogIndex, &Category, &Time, &ScreenshotId, this](const TraceServices::FLogMessageInfo& Message) { if (Message.Category == this->BookmarkCategory) { LogIndex = Message.Index; Category = Message.Category; Time = Message.Time; } else if (Message.Category == this->ScreenshotCategory) { LogIndex = Message.Index; Category = Message.Category; Time = Message.Time; check(Message.Line >= 0); ScreenshotId = Message.Line; } })
539   Иначе
541     Объявляет — ELogVerbosity::Type VerbosityThreshold = FTimingProfilerManager::Get()->GetLogFilter()->GetVerbosityThreshold();
542     Объявляет — const TSet<FName>& EnabledLogCategories = FTimingProfilerManager::Get()->GetLogFilter()->GetEnabledLogCategories();
545     Вызывает LogProvider.ReverseEnumerateMessages(PosTime, 0.0f, [&LogIndex, &Time, &Category, &ScreenshotId, &VerbosityThreshold, &EnabledLogCategories, this](const TraceServices::FLogMessageInfo& Message) { FStringView CategoryStr(Message.Category->Name); if (CategoryStr.StartsWith(TEXT("Log"))) { CategoryStr.RightChopInline(3); } FName CleanedCategoryStr(CategoryStr); if (Message.Verbosity <= VerbosityThreshold && EnabledLogCategories.Contains(CleanedCategoryStr)) { LogIndex = Message.Index; Time = Message.Time; Category = Message.Category; if (Message.Category == this->ScreenshotCategory) { check(Message.Line >= 0); ScreenshotId = Message.Line; } return true; } return false; })
571   Если (Category == nullptr)
573     Возвращает nullptr
576   Если (Category == ScreenshotCategory)
578     Возвращает MakeShared<FScreenShotTimingEvent>(SharedThis(this), Time, LogIndex, ScreenshotId)
581   Если (Category == BookmarkCategory)
583     Объявляет — uint32 CallstackId = 0;
584     Объявляет — const TraceServices::IBookmarkProvider& BookmarkProvider = TraceServices::ReadBookmarkProvider(*Session.Get());
585     Вызывает BookmarkProvider.EnumerateBookmarks( Time - UE_SMALL_NUMBER, Time + UE_SMALL_NUMBER, [&CallstackId](const TraceServices::FBookmark& Bookmark) { CallstackId = Bookmark.CallstackId; })
592     Возвращает MakeShared<FBookmarkTimingEvent>(SharedThis(this), Time, LogIndex, CallstackId)
595   Возвращает MakeShared<FLogMessageTimingEvent>(SharedThis(this), Time, LogIndex)
598 Возвращает nullptr
```

<a id="sym-978211"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon835e3dd70502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 522 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon835e3dd70502(const TraceServices::FLogMessageInfo& Message)
```

Лямбда AST · строки 522–537

```
521 Захват лямбды — [&LogIndex, &Category, &Time, &ScreenshotId, this]
523 Если (Message.Category == this->BookmarkCategory)
525   Записывает в LogIndex значение Message.Index
526   Записывает в Category значение Message.Category
527   Записывает в Time значение Message.Time
529 Иначе
529   Если (Message.Category == this->ScreenshotCategory)
531     Записывает в LogIndex значение Message.Index
532     Записывает в Category значение Message.Category
533     Записывает в Time значение Message.Time
534     Вызывает check(Message.Line >= 0)
535     Записывает в ScreenshotId значение Message.Line
```

<a id="sym-978212"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon835e3dd70602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 547 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon835e3dd70602(const TraceServices::FLogMessageInfo& Message)
```

Лямбда AST · строки 547–568

```
546 Захват лямбды — [&LogIndex, &Time, &Category, &ScreenshotId, &VerbosityThreshold, &EnabledLogCategories, this]
548 Объявляет — FStringView CategoryStr(Message.Category->Name);
549 Если (CategoryStr.StartsWith(TEXT("Log")))
551   Вызывает CategoryStr.RightChopInline(3)
553 Объявляет — FName CleanedCategoryStr(CategoryStr);
555 Если (Message.Verbosity <= VerbosityThreshold && EnabledLogCategories.Contains(CleanedCategoryStr))
557   Записывает в LogIndex значение Message.Index
558   Записывает в Time значение Message.Time
559   Записывает в Category значение Message.Category
560   Если (Message.Category == this->ScreenshotCategory)
562     Вызывает check(Message.Line >= 0)
563     Записывает в ScreenshotId значение Message.Line
565   Возвращает true
567 Возвращает false
```

<a id="sym-978213"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon835e3dd70702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 589 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon835e3dd70702(const TraceServices::FBookmark& Bookmark)
```

Лямбда AST · строки 589–591

```
588 Захват лямбды — [&CallstackId]
590 Записывает в CallstackId значение Bookmark.CallstackId
```

<a id="sym-978214"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 603 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 603–723

```
605 Вызывает InOutTooltip.ResetContent()
606 Вызывает InOutTooltip.UpdateLayout()
608 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
609 Если (!Session.IsValid())
611   Завершает вызов без значения
614 Если (!InTooltipEvent.CheckTrack(this))
616   Завершает вызов без значения
619 Если (!InTooltipEvent.Is<FLogMessageTimingEvent>())
621   Завершает вызов без значения
624 Объявляет — const FLogMessageTimingEvent& LogMessageTimingEvent = InTooltipEvent.As<FLogMessageTimingEvent>();
626 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
628 Объявляет — const TraceServices::ILogProvider& LogProvider = TraceServices::ReadLogProvider(*Session.Get());
629 Вызывает LogProvider.ReadMessage(LogMessageTimingEvent.GetLogIndex(), [&InOutTooltip, this](const TraceServices::FLogMessageInfo& Message) { const FLinearColor Color = FTimeMarkerTrackBuilder::GetColorByCategory(Message.Category->Name); if (IsLogsTrack()) { const TCHAR* CategoryName = Message.Category->Name != nullptr ? Message.Category->Name : TEXT(""); FStringView CategoryStr(CategoryName); if (CategoryStr.StartsWith(TEXT("Log"))) { // Strip the "Log" prefix. CategoryStr.RightChopInline(3); } InOutTooltip.AddTextLine(CategoryStr, Color); } InOutTooltip.AddTextLine(Message.Message, Color); InOutTooltip.UpdateLayout(); })
649 Если (InTooltipEvent.Is<FScreenShotTimingEvent>())
651   Объявляет — const FScreenShotTimingEvent& Event = InTooltipEvent.As<FScreenShotTimingEvent>();
653   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
655   Объявляет — const TraceServices::IScreenshotProvider& ScreenshotProvider = TraceServices::ReadScreenshotProvider(*Session.Get());
656   Объявляет — TSharedPtr<const TraceServices::FScreenshot> Screenshot = ScreenshotProvider.GetScreenshot(Event.GetScreenshotId());
658   Если (!Screenshot.IsValid())
660     Завершает вызов без значения
663   Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
664   Объявляет — FImage Image;
665   Если (ImageWrapperModule.DecompressImage(Screenshot->Data.GetData(), Screenshot->Size, Image))
667     Объявляет — constexpr int32 MAX_WIDTH = 640;
668     Объявляет — constexpr int32 MAX_HEIGHT = 480;
670     Объявляет — int32 ResizedX = Screenshot->Width;
671     Объявляет — int32 ResizedY = Screenshot->Height;
673     Если (ResizedX > MAX_WIDTH)
675       Записывает в ResizedY значение (ResizedY * MAX_WIDTH) / ResizedX
676       Записывает в ResizedX значение MAX_WIDTH
679     Если (ResizedY > MAX_HEIGHT)
681       Записывает в ResizedX значение (ResizedX * MAX_HEIGHT) / ResizedY
682       Записывает в ResizedY значение MAX_HEIGHT
685     Объявляет — TSharedPtr<FSlateBrush> ImageBrush;
686     Если (Screenshot->Width != ResizedX || Screenshot->Height != ResizedY)
688       Объявляет — FImage ResizedImage;
689       Вызывает Image.ResizeTo(ResizedImage, ResizedX, ResizedY, ERawImageFormat::BGRA8, EGammaSpace::sRGB)
690       Записывает в ImageBrush значение FSlateDynamicImageBrush::CreateWithImageData(FName(Screenshot->Name), FVector2D(ResizedX, ResizedY), TArray<uint8>(ResizedImage.RawData))
692     Иначе
694       Записывает в ImageBrush значение FSlateDynamicImageBrush::CreateWithImageData(FName(Screenshot->Name), FVector2D(Screenshot->Width, Screenshot->Height), TArray<uint8>(Image.RawData))
696     Вызывает InOutTooltip.SetImage(ImageBrush)
697     Вызывает InOutTooltip.UpdateLayout()
701 Если (InTooltipEvent.Is<FBookmarkTimingEvent>())
703   Объявляет — const FBookmarkTimingEvent& Event = InTooltipEvent.As<FBookmarkTimingEvent>();
705   Если (Event.GetCallstackId() != 0)
707     Если (const TraceServices::ICallstacksProvider* CallstackProvider = TraceServices::ReadCallstacksProvider(*Session.Get()))
709       Если (const TraceServices::FCallstack* Callstack = CallstackProvider->GetCallstack(Event.GetCallstackId()))
711         Объявляет — uint32 CallstackSize = Callstack->Num();
712         Цикл — for (uint8 Idx = 0; Idx < CallstackSize; ++Idx)
714           Объявляет — TStringBuilder<512> CallstackText;
715           Вызывает UE::Insights::FormatStackFrame(*Callstack->Frame(Idx), CallstackText, UE::Insights::EStackFrameFormatFlags::ModuleSymbolFileAndLine)
716           Вызывает InOutTooltip.AddTextLine(CallstackText, FTooltipDrawState::DefaultValueColor)
718         Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-978215"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::InitTooltip::__anon835e3dd70802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 631 · function

```
UE::Insights::TimingProfiler::FMarkersTimingTrack::InitTooltip::__anon835e3dd70802(const TraceServices::FLogMessageInfo& Message)
```

Лямбда AST · строки 631–646

```
630 Захват лямбды — [&InOutTooltip, this]
632 Объявляет — const FLinearColor Color = FTimeMarkerTrackBuilder::GetColorByCategory(Message.Category->Name);
633 Если (IsLogsTrack())
635   Объявляет — const TCHAR* CategoryName = Message.Category->Name != nullptr ? Message.Category->Name : TEXT("");
636   Объявляет — FStringView CategoryStr(CategoryName);
637   Если (CategoryStr.StartsWith(TEXT("Log")))
640     Вызывает CategoryStr.RightChopInline(3)
642   Вызывает InOutTooltip.AddTextLine(CategoryStr, Color)
644 Вызывает InOutTooltip.AddTextLine(Message.Message, Color)
645 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-978216"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::OnClipboardCopyEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 727 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::OnClipboardCopyEvent(const ITimingEvent & InSelectedEvent) const
```

AST · строки 727–783

```
729 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
730 Если (!Session.IsValid())
732   Завершает вызов без значения
735 Если (!InSelectedEvent.CheckTrack(this))
737   Завершает вызов без значения
740 Если (!InSelectedEvent.Is<FLogMessageTimingEvent>())
742   Завершает вызов без значения
745 Объявляет — TStringBuilder<2048> Result;
747 Объявляет — const FLogMessageTimingEvent& LogMessageTimingEvent = InSelectedEvent.As<FLogMessageTimingEvent>();
749 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
751 Объявляет — const TraceServices::ILogProvider& LogProvider = TraceServices::ReadLogProvider(*Session.Get());
752 Вызывает LogProvider.ReadMessage(LogMessageTimingEvent.GetLogIndex(), [&Result, this](const TraceServices::FLogMessageInfo& Message) { Result.Append(Message.Message); })
759 Если (InSelectedEvent.Is<FBookmarkTimingEvent>())
761   Объявляет — const FBookmarkTimingEvent& Event = InSelectedEvent.As<FBookmarkTimingEvent>();
763   Если (Event.GetCallstackId() != 0)
765     Если (const TraceServices::ICallstacksProvider* CallstackProvider = TraceServices::ReadCallstacksProvider(*Session.Get()))
767       Если (const TraceServices::FCallstack* Callstack = CallstackProvider->GetCallstack(Event.GetCallstackId()))
769         Объявляет — uint32 CallstackSize = Callstack->Num();
770         Цикл — for (uint8 Idx = 0; Idx < CallstackSize; ++Idx)
772           Объявляет — TStringBuilder<512> CallstackText;
773           Вызывает UE::Insights::FormatStackFrame(*Callstack->Frame(Idx), CallstackText, UE::Insights::EStackFrameFormatFlags::ModuleSymbolFileAndLine)
774           Вызывает Result.Appendf(TEXT("\n%s"), *CallstackText)
782 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Result)
```

<a id="sym-978217"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::OnClipboardCopyEvent::__anon835e3dd70902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 754 · function

```
UE::Insights::TimingProfiler::FMarkersTimingTrack::OnClipboardCopyEvent::__anon835e3dd70902(const TraceServices::FLogMessageInfo& Message)
```

Лямбда AST · строки 754–756

```
753 Захват лямбды — [&Result, this]
755 Вызывает Result.Append(Message.Message)
```

<a id="sym-978218"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::SaveScreenshot_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 787 · function

```
bool UE::Insights::TimingProfiler::FMarkersTimingTrack::SaveScreenshot_CanExecute()
```

Результат определяет оператор != для левого операнда LastScreenshotId и правого операнда TraceServices::FScreenshot::InvalidScreenshotId.

AST · строки 787–790

```
789 Возвращает LastScreenshotId != TraceServices::FScreenshot::InvalidScreenshotId
```

<a id="sym-978219"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::SaveScreenshot_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 794 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::SaveScreenshot_Execute()
```

AST · строки 794–839

```
796 Если (LastScreenshotId == TraceServices::FScreenshot::InvalidScreenshotId)
798   Завершает вызов без значения
801 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
802 Объявляет — const TraceServices::IScreenshotProvider& ScreenshotProvider = TraceServices::ReadScreenshotProvider(*Session.Get());
803 Объявляет — TSharedPtr<const TraceServices::FScreenshot> Screenshot = ScreenshotProvider.GetScreenshot(LastScreenshotId);
805 Если (!Screenshot.IsValid())
807   Завершает вызов без значения
810 Объявляет — TArray<FString> SaveFilenames;
811 Объявляет — bool bDialogResult = false;
813 Объявляет — FString DefaultFile = Screenshot->Name;
814 Вызывает DefaultFile.Append(TEXT(".png"))
816 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
817 Если (DesktopPlatform)
819   Объявляет — const FString DefaultPath = FPaths::ProjectSavedDir();
820   Записывает в bDialogResult значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("SaveScreenshotTitle", "Save Screenshot").ToString(), DefaultPath, DefaultFile, TEXT("Portable Network Graphics File (*.png)|*.png"), EFileDialogFlags::None, SaveFilenames )
831 Если (!bDialogResult || SaveFilenames.Num() == 0)
833   Завершает вызов без значения
836 Объявляет — FString& Path = SaveFilenames[0];
838 Вызывает FFileHelper::SaveArrayToFile(Screenshot->Data, *Path)
```

<a id="sym-978220"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::TryGetHoveredEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 843 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FMarkersTimingTrack::TryGetHoveredEvent()
```

AST · строки 843–869

```
845 Объявляет — TSharedPtr<STimingProfilerWindow> Window = FTimingProfilerManager::Get()->GetProfilerWindow();
846 Если (!Window.IsValid())
848   Возвращает nullptr
851 Объявляет — TSharedPtr<STimingView> TimingView = Window->GetTimingView();
852 Если (!TimingView.IsValid())
854   Возвращает nullptr
857 Объявляет — const TSharedPtr<const ITimingEvent> HoveredTimingEvent = TimingView->GetHoveredEvent();
858 Если (!HoveredTimingEvent.IsValid())
860   Возвращает nullptr
863 Если (!HoveredTimingEvent->CheckTrack(this))
865   Возвращает nullptr
868 Возвращает HoveredTimingEvent
```

<a id="sym-978221"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::TryGetHoveredEventScreenshotId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 873 · function

```
uint32 UE::Insights::TimingProfiler::FMarkersTimingTrack::TryGetHoveredEventScreenshotId()
```

AST · строки 873–885

```
875 Объявляет — const TSharedPtr<const ITimingEvent> Event = TryGetHoveredEvent();
877 Если (Event.IsValid() && Event->Is<FScreenShotTimingEvent>())
879   Возвращает Event->As<FScreenShotTimingEvent>().GetScreenshotId()
881 Иначе
883   Возвращает TraceServices::FScreenshot::InvalidScreenshotId
```

<a id="sym-978222"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::FTimeMarkerTrackBuilder

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 891 · function

```
UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::FTimeMarkerTrackBuilder(FMarkersTimingTrack & InTrack,const FTimingTrackViewport & InViewport,float InFontScale)
```

AST · строки 891–900

```
892 Инициализирует — : Track(InTrack) , Viewport(InViewport) , FontMeasureService(FSlateApplication::Get().GetRenderer()->GetFontMeasureService()) , Font(FAppStyle::Get().GetFontStyle("SmallFont")) , FontScale(InFontScale)
898 Вызывает Track.ResetCache()
899 Записывает в Track.NumLogMessages значение 0
```

<a id="sym-978223"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::BeginLog

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 904 · function

```
void UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::BeginLog(const TraceServices::ILogProvider & LogProvider)
```

AST · строки 904–914

```
906 Записывает в LogProviderPtr значение &LogProvider
908 Записывает в LastX1 значение -1000.0f
909 Записывает в LastX2 значение -1000.0f
910 Записывает в LastLogIndex значение 0
911 Записывает в LastVerbosity значение ELogVerbosity::NoLogging
912 Записывает в LastCategory значение nullptr
913 Записывает в LastMessage значение nullptr
```

<a id="sym-978224"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::AddLogMessage

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 918 · function

```
void UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::AddLogMessage(const TraceServices::FLogMessageInfo & Message)
```

AST · строки 918–969

```
920 Операция — Track.NumLogMessages++
923 Если (Track.NumLogMessages == 1 && Message.Index > 0)
927   Вызывает LogProviderPtr->ReadMessage( Message.Index - 1, [this](const TraceServices::FLogMessageInfo& Message) { AddLogMessage(Message); })
932 Вызывает check(Message.Category != nullptr)
934 Объявляет — FStringView CategoryStr(Message.Category->Name);
935 Если (CategoryStr.StartsWith(TEXT("Log")))
937   Вызывает CategoryStr.RightChopInline(3)
939 Объявляет — FName CleanedCategoryStr(CategoryStr);
942 Если (Track.IsBookmarksTrack())
944   Если (!(Message.Category == Track.BookmarkCategory || Message.Category == Track.ScreenshotCategory))
946     Завершает вызов без значения
951 Иначе
951   Если (Track.IsLogsTrack() && FTimingProfilerManager::Get().IsValid())
953     Объявляет — ELogVerbosity::Type VerbosityThreshold = FTimingProfilerManager::Get()->GetLogFilter()->GetVerbosityThreshold();
954     Объявляет — const TSet<FName>& EnabledLogCategories = FTimingProfilerManager::Get()->GetLogFilter()->GetEnabledLogCategories();
955     Если (!(Message.Verbosity <= VerbosityThreshold && EnabledLogCategories.Contains(CleanedCategoryStr)))
957       Завершает вызов без значения
961 Объявляет — float X = Viewport.TimeToSlateUnitsRounded(Message.Time);
962 Если (X < 0.0f)
964   Записывает в X значение -1.0f
967 Объявляет — const TCHAR* CategoryName = Message.Category->Name != nullptr ? Message.Category->Name : TEXT("");
968 Вызывает AddTimeMarker(X, Message.Index, Message.Verbosity, CategoryName, Message.Message)
```

<a id="sym-978225"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::AddLogMessage::__anon835e3dd70a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 929 · function

```
UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::AddLogMessage::__anon835e3dd70a02(const TraceServices::FLogMessageInfo& Message)
```

Лямбда AST · строки 929–929

```
929 Захват лямбды — [this]
929 Вызывает AddLogMessage(Message)
```

<a id="sym-978226"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::GetColorByCategory

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 973 · function

```
FLinearColor UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::GetColorByCategory(const TCHAR * const Category)
```

AST · строки 973–990

```
976 Объявляет — FStringView CategoryStr(Category);
977 Если (CategoryStr.StartsWith(TEXT("Log")))
979   Вызывает CategoryStr.RightChopInline(3)
982 Объявляет — uint32 Hash = 0;
983 Цикл — for (const TCHAR* c = CategoryStr.GetData(); *c; ++c)
985   Записывает в Hash значение (Hash + *c) * 0x2c2c57ed
989 Возвращает FLinearColor(((Hash >> 16) & 0xFF) / 128.0f, ((Hash >> 8) & 0xFF) / 128.0f, (Hash & 0xFF) / 128.0f, 1.0f)
```

<a id="sym-978227"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::GetColorByVerbosity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 994 · function

```
FLinearColor UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::GetColorByVerbosity(const ELogVerbosity::Type Verbosity)
```

AST · строки 994–1010

```
996 Объявляет — static FLinearColor Colors[] = { FLinearColor(0.0f, 0.0f, 0.0f, 1.0f), // NoLogging FLinearColor(1.0f, 0.0f, 0.0f, 1.0f), // Fatal FLinearColor(1.0f, 0.1f, 0.1f, 1.0f), // Error FLinearColor(0.7f, 0.5f, 0.0f, 1.0f), // Warning FLinearColor(0.0f, 0.7f, 0.0f, 1.0f), // Display FLinearColor(0.0f, 0.7f, 1.0f, 1.0f), // Log FLinearColor(0.7f, 0.7f, 0.7f, 1.0f), // Verbose FLinearColor(1.0f, 1.0f, 1.0f, 1.0f), // VeryVerbose };
1007 Операция — static_assert(sizeof(Colors) / sizeof(FLinearColor) == (int)ELogVerbosity::Type::All + 1, "ELogVerbosity::Type has changed!?");
1009 Возвращает Colors[Verbosity & 7]
```

<a id="sym-978228"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::Flush

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 1014 · function

```
void UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::Flush(float AvailableTextW)
```

AST · строки 1014–1078

```
1017 Если (LastCategory != nullptr)
1019   Объявляет — const FLinearColor Color = GetColorByCategory(LastCategory);
1021   Объявляет — bool bAddNewBox = true;
1022   Если (Track.TimeMarkerBoxes.Num() > 0)
1024     Объявляет — FTimeMarkerBoxInfo& PrevBox = Track.TimeMarkerBoxes.Last();
1025     Если (PrevBox.X + PrevBox.W == LastX1 && PrevBox.Color.R == Color.R && PrevBox.Color.G == Color.G && PrevBox.Color.B == Color.B)
1031       Обновляет PrevBox.W операцией += с LastX2 - LastX1
1032       Записывает в bAddNewBox значение false
1036   Если (bAddNewBox)
1039     Объявляет — FTimeMarkerBoxInfo& Box = Track.TimeMarkerBoxes.AddDefaulted_GetRef();
1040     Записывает в Box.X значение LastX1
1041     Записывает в Box.W значение LastX2 - LastX1
1042     Записывает в Box.Color значение Color
1043     Записывает в Box.Color.A значение 0.25f
1046   Если (AvailableTextW > 6.0f)
1049     Объявляет — FStringView CategoryStr(LastCategory);
1050     Если (CategoryStr.StartsWith(TEXT("Log")))
1052       Вызывает CategoryStr.RightChopInline(3)
1055     Объявляет — const int32 HorizontalOffset = FMath::RoundToInt((AvailableTextW - 2.0f) * FontScale);
1056     Объявляет — const int32 LastWholeCharacterIndexCategory = FontMeasureService->FindLastWholeCharacterIndexBeforeOffset(CategoryStr, Font, HorizontalOffset, FontScale);
1057     Объявляет — const int32 LastWholeCharacterIndexMessage = FontMeasureService->FindLastWholeCharacterIndexBeforeOffset(LastMessage, Font, HorizontalOffset, FontScale);
1059     Если (LastWholeCharacterIndexCategory >= 0 || LastWholeCharacterIndexMessage >= 0)
1063       Объявляет — FTimeMarkerTextInfo& TextInfo = Track.TimeMarkerTexts.AddDefaulted_GetRef();
1064       Записывает в TextInfo.X значение LastX2 + 2.0f
1065       Записывает в TextInfo.Color значение Color
1066       Записывает в TextInfo.LogIndex значение LastLogIndex
1067       Если (LastWholeCharacterIndexCategory >= 0)
1069         Вызывает TextInfo.Category.AppendChars(CategoryStr.GetData(), LastWholeCharacterIndexCategory + 1)
1071       Если (LastWholeCharacterIndexMessage >= 0)
1073         Вызывает TextInfo.Message.AppendChars(LastMessage, LastWholeCharacterIndexMessage + 1)
```

<a id="sym-978229"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::AddTimeMarker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 1082 · function

```
void UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::AddTimeMarker(const float X,const uint64 LogIndex,const ELogVerbosity::Type Verbosity,const TCHAR * const Category,const TCHAR * Message)
```

AST · строки 1082–1142

```
1084 Объявляет — const float W = X - LastX2;
1086 Если (W > 0.0f)
1089   Вызывает Flush(W)
1092   Записывает в LastX1 значение X
1093   Записывает в LastX2 значение X + 1.0f
1095 Иначе
1095   Если (W == 0.0f)
1098     Если (Category == LastCategory)
1101       Операция — LastX2++
1103     Иначе
1106       Вызывает Flush(0.0f)
1109       Записывает в LastX1 значение X
1110       Записывает в LastX2 значение X + 1.0f
1113   Иначе
1116     Если (Category == LastCategory)
1120     Иначе
1123       Операция — LastX2--
1125       Если (LastX2 > LastX1)
1128         Вызывает Flush(0.0f)
1132       Записывает в LastX1 значение X
1133       Записывает в LastX2 значение X + 1.0f
1138 Записывает в LastCategory значение Category
1139 Записывает в LastVerbosity значение Verbosity
1140 Записывает в LastLogIndex значение LogIndex
1141 Записывает в LastMessage значение Message
```

<a id="sym-978230"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::EndLog

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.cpp, строка 1146 · function

```
void UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::EndLog()
```

AST · строки 1146–1149

```
1148 Вызывает Flush(Viewport.GetWidth() - LastX2)
```

<a id="sym-978231"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::FMarkersTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 60 · prototype

```
UE::Insights::TimingProfiler::FMarkersTimingTrack::FMarkersTimingTrack()
```

Реализация для этой записи пока не установлена.

<a id="sym-978232"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::~FMarkersTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 61 · prototype

```
UE::Insights::TimingProfiler::FMarkersTimingTrack::~FMarkersTimingTrack()
```

[Разбор связанной реализации](symbols-0979.md#sym-978186)

<a id="sym-978233"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 63 · prototype

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::Reset()
```

[Разбор связанной реализации](symbols-0979.md#sym-978187)

<a id="sym-978234"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::IsCollapsed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 65 · function

```
bool UE::Insights::TimingProfiler::FMarkersTimingTrack::IsCollapsed() const
```

Возвращает результат Header.IsCollapsed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает Header.IsCollapsed()
```

<a id="sym-978235"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::Expand

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 66 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::Expand()
```

Передаёт управление Header.SetIsCollapsed с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает Header.SetIsCollapsed(false)
```

<a id="sym-978236"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::Collapse

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 67 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::Collapse()
```

Передаёт управление Header.SetIsCollapsed с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает Header.SetIsCollapsed(true)
```

<a id="sym-978237"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::ToggleCollapsed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 68 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::ToggleCollapsed()
```

Передаёт управление Header.ToggleCollapsed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает Header.ToggleCollapsed()
```

<a id="sym-978238"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::IsBookmarksTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 70 · function

```
bool UE::Insights::TimingProfiler::FMarkersTimingTrack::IsBookmarksTrack() const
```

AST · строки 70–70

```
70 Возвращает bUseOnlyBookmarks
```

<a id="sym-978239"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::IsLogsTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 71 · function

```
bool UE::Insights::TimingProfiler::FMarkersTimingTrack::IsLogsTrack() const
```

Возвращает результат применения оператора ! к bUseOnlyBookmarks.

AST · строки 71–71

```
71 Возвращает !bUseOnlyBookmarks
```

<a id="sym-978240"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::SetBookmarksTrackFlag

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 72 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::SetBookmarksTrackFlag(bool bInUseOnlyBookmarks)
```

AST · строки 72–76

```
74 Записывает в bUseOnlyBookmarks значение bInUseOnlyBookmarks
75 Вызывает UpdateTrackNameAndHeight()
```

<a id="sym-978241"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::SetBookmarksTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 77 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::SetBookmarksTrack()
```

AST · строки 77–77

```
77 Вызывает SetBookmarksTrackFlag(true)
77 Вызывает SetDirtyFlag()
```

<a id="sym-978242"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::SetLogsTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 78 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::SetLogsTrack()
```

AST · строки 78–78

```
78 Вызывает SetBookmarksTrackFlag(false)
78 Вызывает SetDirtyFlag()
```

<a id="sym-978243"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::SaveScreenshot_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 80 · prototype

```
bool UE::Insights::TimingProfiler::FMarkersTimingTrack::SaveScreenshot_CanExecute()
```

[Разбор связанной реализации](symbols-0979.md#sym-978218)

<a id="sym-978244"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::SaveScreenshot_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 81 · prototype

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::SaveScreenshot_Execute()
```

[Разбор связанной реализации](symbols-0979.md#sym-978219)

<a id="sym-978245"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::GetNumLogMessages

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 84 · function

```
int32 UE::Insights::TimingProfiler::FMarkersTimingTrack::GetNumLogMessages() const
```

AST · строки 84–84

```
84 Возвращает NumLogMessages
```

<a id="sym-978246"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::GetNumBoxes

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 85 · function

```
int32 UE::Insights::TimingProfiler::FMarkersTimingTrack::GetNumBoxes() const
```

Возвращает результат TimeMarkerBoxes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает TimeMarkerBoxes.Num()
```

<a id="sym-978247"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::GetNumTexts

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 86 · function

```
int32 UE::Insights::TimingProfiler::FMarkersTimingTrack::GetNumTexts() const
```

Возвращает результат TimeMarkerTexts.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает TimeMarkerTexts.Num()
```

<a id="sym-978248"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::PreUpdate

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 89 · prototype

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::PreUpdate(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978189)

Комментарий исходника

```
FBaseTimingTrack
```

<a id="sym-978249"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 90 · prototype

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::Update(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978190)

<a id="sym-978250"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::PostUpdate

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 91 · prototype

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978191)

<a id="sym-978251"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::Draw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 92 · prototype

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978194)

<a id="sym-978252"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 93 · prototype

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978195)

<a id="sym-978253"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::OnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 94 · prototype

```
FReply UE::Insights::TimingProfiler::FMarkersTimingTrack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0979.md#sym-978196)

<a id="sym-978254"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 95 · prototype

```
FReply UE::Insights::TimingProfiler::FMarkersTimingTrack::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0979.md#sym-978197)

<a id="sym-978255"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 96 · prototype

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0979.md#sym-978198)

<a id="sym-978256"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::GetEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 97 · prototype

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FMarkersTimingTrack::GetEvent(float InPosX,float InPosY,const FTimingTrackViewport & Viewport) const
```

Реализация для этой записи пока не установлена.

<a id="sym-978257"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 98 · prototype

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978214)

<a id="sym-978258"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::OnClipboardCopyEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 99 · prototype

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::OnClipboardCopyEvent(const ITimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978216)

<a id="sym-978259"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::Snap

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 101 · prototype

```
double UE::Insights::TimingProfiler::FMarkersTimingTrack::Snap(double Time,double SnapTolerance)
```

[Разбор связанной реализации](symbols-0979.md#sym-978199)

<a id="sym-978260"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::ResetCache

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 104 · function

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::ResetCache()
```

AST · строки 104–108

```
106 Вызывает TimeMarkerBoxes.Reset()
107 Вызывает TimeMarkerTexts.Reset()
```

<a id="sym-978261"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::UpdateTrackNameAndHeight

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 110 · prototype

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::UpdateTrackNameAndHeight()
```

[Разбор связанной реализации](symbols-0979.md#sym-978188)

<a id="sym-978262"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::UpdateDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 111 · prototype

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::UpdateDrawState(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978192)

<a id="sym-978263"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::UpdateCategory

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 113 · prototype

```
void UE::Insights::TimingProfiler::FMarkersTimingTrack::UpdateCategory(const TraceServices::FLogCategoryInfo * & InOutCategory,const TCHAR * CategoryName)
```

[Разбор связанной реализации](symbols-0979.md#sym-978202)

<a id="sym-978264"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::TryGetHoveredEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 115 · prototype

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FMarkersTimingTrack::TryGetHoveredEvent()
```

[Разбор связанной реализации](symbols-0979.md#sym-978220)

<a id="sym-978265"></a>

## UE::Insights::TimingProfiler::FMarkersTimingTrack::TryGetHoveredEventScreenshotId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 116 · prototype

```
uint32 UE::Insights::TimingProfiler::FMarkersTimingTrack::TryGetHoveredEventScreenshotId()
```

[Разбор связанной реализации](symbols-0979.md#sym-978221)

<a id="sym-978266"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::FTimeMarkerTrackBuilder

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 149 · prototype

```
UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::FTimeMarkerTrackBuilder(FMarkersTimingTrack & InTrack,const FTimingTrackViewport & InViewport,float InFontScale)
```

[Разбор связанной реализации](symbols-0979.md#sym-978222)

<a id="sym-978267"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::FTimeMarkerTrackBuilder

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 154 · prototype

```
UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::FTimeMarkerTrackBuilder(const FTimeMarkerTrackBuilder &)
```

Явное объявление · строки 154–154

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-978268"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::operator =

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 155 · prototype

```
FTimeMarkerTrackBuilder & UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::operator =(const FTimeMarkerTrackBuilder &)
```

Явное объявление · строки 155–155

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-978269"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::GetViewport

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 157 · function

```
const FTimingTrackViewport & UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::GetViewport()
```

Границы Ctags · строки 157–157

```
157 Возвращает Viewport
```

<a id="sym-978270"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::BeginLog

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 159 · prototype

```
void UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::BeginLog(const TraceServices::ILogProvider & LogProvider)
```

[Разбор связанной реализации](symbols-0979.md#sym-978223)

<a id="sym-978271"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::AddLogMessage

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 160 · prototype

```
void UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::AddLogMessage(const TraceServices::FLogMessageInfo & Message)
```

[Разбор связанной реализации](symbols-0979.md#sym-978224)

<a id="sym-978272"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::EndLog

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 161 · prototype

```
void UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::EndLog()
```

[Разбор связанной реализации](symbols-0979.md#sym-978230)

<a id="sym-978273"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::GetColorByCategory

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 163 · prototype

```
FLinearColor UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::GetColorByCategory(const TCHAR * const Category)
```

[Разбор связанной реализации](symbols-0979.md#sym-978226)

<a id="sym-978274"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::GetColorByVerbosity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 164 · prototype

```
FLinearColor UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::GetColorByVerbosity(const ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-0979.md#sym-978227)

<a id="sym-978275"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::Flush

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 167 · prototype

```
void UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::Flush(float AvailableTextW)
```

[Разбор связанной реализации](symbols-0979.md#sym-978228)

<a id="sym-978276"></a>

## UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::AddTimeMarker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/MarkersTimingTrack.h, строка 168 · prototype

```
void UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::AddTimeMarker(const float X,const uint64 LogIndex,const ELogVerbosity::Type Verbosity,const TCHAR * const Category,const TCHAR * Message)
```

[Разбор связанной реализации](symbols-0979.md#sym-978229)

<a id="sym-978277"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrackFilterContext::FTimingRegionsTrackFilterContext

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 41 · function

```
UE::Insights::TimingProfiler::FTimingRegionsTrackFilterContext::FTimingRegionsTrackFilterContext(const FTimingRegionsTrack & InTrack)
```

AST · строки 41–44

```
42 Инициализирует — : Track(InTrack)
43 Пустое тело функции.
```

<a id="sym-978278"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrackFilterContext::~FTimingRegionsTrackFilterContext

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 45 · prototype

```
UE::Insights::TimingProfiler::FTimingRegionsTrackFilterContext::~FTimingRegionsTrackFilterContext()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978279"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrackFilterContext::HasData

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 47 · function

```
bool UE::Insights::TimingProfiler::FTimingRegionsTrackFilterContext::HasData(int32 Key) const
```

AST · строки 47–61

```
49 Выбор ветви — switch (Key)
51   Ветка static_cast<int32>(EFilterField::StartTime)
52   Ветка static_cast<int32>(EFilterField::EndTime)
53   Ветка static_cast<int32>(EFilterField::Duration)
54   Ветка static_cast<int32>(EFilterField::TrackName)
55   Ветка static_cast<int32>(EFilterField::RegionName)
56   Ветка static_cast<int32>(EFilterField::RegionCategory)
57     Возвращает true
58   Ветка default
59     Возвращает false
```

<a id="sym-978280"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrackFilterContext::GetDataType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 63 · function

```
EFilterDataType UE::Insights::TimingProfiler::FTimingRegionsTrackFilterContext::GetDataType(int32 Key) const
```

AST · строки 63–78

```
65 Выбор ветви — switch (Key)
67   Ветка static_cast<int32>(EFilterField::StartTime)
68   Ветка static_cast<int32>(EFilterField::EndTime)
69   Ветка static_cast<int32>(EFilterField::Duration)
70     Возвращает EFilterDataType::Double
71   Ветка static_cast<int32>(EFilterField::TrackName)
72   Ветка static_cast<int32>(EFilterField::RegionName)
73   Ветка static_cast<int32>(EFilterField::RegionCategory)
74     Возвращает EFilterDataType::String
75   Ветка default
76     Возвращает EFilterDataType::Void
```

<a id="sym-978281"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrackFilterContext::GetDataAsDouble

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 80 · function

```
double UE::Insights::TimingProfiler::FTimingRegionsTrackFilterContext::GetDataAsDouble(int32 Key) const
```

AST · строки 80–98

```
82 Если (Region)
84   Если (Key == static_cast<int32>(EFilterField::StartTime))
86     Возвращает Region->BeginTime
88   Если (Key == static_cast<int32>(EFilterField::EndTime))
90     Возвращает Region->EndTime
92   Если (Key == static_cast<int32>(EFilterField::Duration))
94     Возвращает Region->EndTime - Region->BeginTime
97 Возвращает 0.0
```

<a id="sym-978282"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrackFilterContext::GetDataAsString

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 100 · function

```
const FString & UE::Insights::TimingProfiler::FTimingRegionsTrackFilterContext::GetDataAsString(int32 Key) const
```

Границы Ctags · строки 100–125

```
102 Если (Key == static_cast<int32>(EFilterField::TrackName))
104   Возвращает Track.GetName()
106 Если (Region)
108   Если (Key == static_cast<int32>(EFilterField::RegionName))
110     Вызывает check(Region->Timer)
111     Записывает в RegionName значение Region->Timer->Name
112     Возвращает RegionName
114   Если (Key == static_cast<int32>(EFilterField::RegionCategory))
116     Вызывает check(Region->Timer)
117     Если (Region->Timer->Category)
119       Записывает в RegionCategory значение Region->Timer->Category->Name
120       Возвращает RegionCategory
124 Возвращает EmptyString
```

<a id="sym-978283"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrackFilterContext::SetRegion

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 127 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsTrackFilterContext::SetRegion(const TraceServices::FTimeRegion & InRegion)
```

AST · строки 127–130

```
129 Записывает в Region значение &InRegion
```

<a id="sym-978284"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 143 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FTimingRegionsTrack)
```

Границы Ctags · строки 143–149

```
148 Пустое тело функции.
```

<a id="sym-978285"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::SetRegionsCategory

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 153 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsTrack::SetRegionsCategory(const TCHAR * InRegionsCategory)
```

AST · строки 153–157

```
155 Записывает в RegionsCategory значение InRegionsCategory
156 Вызывает SetName(FString(TEXT("Timing Regions - ")) + InRegionsCategory)
```

<a id="sym-978286"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 161 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

Передаёт управление FTimingEventsTrack::BuildContextMenu с аргументами MenuBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает FTimingEventsTrack::BuildContextMenu(MenuBuilder)
```

<a id="sym-978287"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 168 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 168–198

```
170 Если (InTooltipEvent.CheckTrack(this) && InTooltipEvent.Is<FTimingEvent>())
172   Объявляет — const FTimingEvent& TooltipEvent = InTooltipEvent.As<FTimingEvent>();
174   Объявляет — auto MatchEvent = [this, &TooltipEvent](double InStartTime, double InEndTime, uint32 InDepth) { return InDepth == TooltipEvent.GetDepth() && InStartTime == TooltipEvent.GetStartTime() && InEndTime == TooltipEvent.GetEndTime(); };
181   Объявляет — FTimingEventSearchParameters SearchParameters(TooltipEvent.GetStartTime(), TooltipEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch, MatchEvent);
182   Вызывает FindRegionEvent(SearchParameters, [this, &InOutTooltip, &TooltipEvent] (double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FTimeRegion& InRegion) { check(InRegion.Timer); InOutTooltip.Reset(); InOutTooltip.AddTitle(InRegion.Timer->Name, FLinearColor::White); InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), FormatTimeAuto(InRegion.EndTime - InRegion.BeginTime)); InOutTooltip.AddNameValueTextLine(TEXT("Depth:"), FString::FromInt(InRegion.Depth)); if (InRegion.Timer->Category && InRegion.Timer->Category->Name) { InOutTooltip.AddNameValueTextLine(TEXT("Category:"), InRegion.Timer->Category->Name); } InOutTooltip.UpdateLayout(); })
```

<a id="sym-978288"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::InitTooltip::__anondf019f990102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 175 · function

```
UE::Insights::TimingProfiler::FTimingRegionsTrack::InitTooltip::__anondf019f990102(double InStartTime, double InEndTime, uint32 InDepth)
```

Лямбда AST · строки 175–179

```
174 Захват лямбды — [this, &TooltipEvent]
176 Возвращает InDepth == TooltipEvent.GetDepth() && InStartTime == TooltipEvent.GetStartTime() && InEndTime == TooltipEvent.GetEndTime()
```

<a id="sym-978289"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::InitTooltip::__anondf019f990202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 185 · function

```
UE::Insights::TimingProfiler::FTimingRegionsTrack::InitTooltip::__anondf019f990202(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FTimeRegion& InRegion)
```

Лямбда AST · строки 185–196

```
183 Захват лямбды — [this, &InOutTooltip, &TooltipEvent]
186 Вызывает check(InRegion.Timer)
187 Вызывает InOutTooltip.Reset()
188 Вызывает InOutTooltip.AddTitle(InRegion.Timer->Name, FLinearColor::White)
189 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), FormatTimeAuto(InRegion.EndTime - InRegion.BeginTime))
190 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Depth:"), FString::FromInt(InRegion.Depth))
191 Если (InRegion.Timer->Category && InRegion.Timer->Category->Name)
193   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Category:"), InRegion.Timer->Category->Name)
195 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-978290"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 202 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST с фрагментами · строки 202–250

```
204 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
205 Если (!Session.IsValid())
207   Завершает вызов без значения
210 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
212 Объявляет — const TraceServices::IRegionProvider& RegionProvider = TraceServices::ReadRegionProvider(*Session);
213 Объявляет — TraceServices::FProviderReadScopeLock RegionProviderScopedLock(RegionProvider);
215 Объявляет — FStopwatch Stopwatch;
216 Вызывает Stopwatch.Start()
219 Объявляет — int32 CurDepth = 0;
220 Объявляет — const TraceServices::IRegionTimeline* Timeline = RegionProvider.GetTimelineForCategory(RegionsCategory);
221 Вызывает check(Timeline) Timeline->EnumerateLanes( [this, Viewport, &CurDepth, &Builder] (const TraceServices::FRegionLane& Lane, const int32 Depth) { bool RegionHadEvents = false; Lane.EnumerateRegions(Viewport.GetStartTime(), Viewport.GetEndTime(), [this, &Builder, &RegionHadEvents, &CurDepth] (const TraceServices::FTimeRegion& Region) -> bool { check(Region.Timer); RegionHadEvents = true; uint32 EventColor = SharedState.bColorRegionsByCategory ? FTimingEvent::ComputeEventColor(Region.Timer->Category ? Region.Timer->Category->Name : nullptr) : FTimingEvent::ComputeEventColor(Region.Timer->Name); Builder.AddEvent(Region.BeginTime, Region.EndTime,CurDepth, Region.Timer->Name, 0, EventColor); return true; }); if (RegionHadEvents) { CurDepth++; } })
247 Вызывает Stopwatch.Stop()
248 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
249 Вызывает UE_CLOGF(TotalTime > 1.0, LogTimingProfiler, Verbose, "[Regions] Updated draw state in %ls.", *FormatTimeAuto(TotalTime))
```

<a id="sym-978291"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildDrawState::__anondf019f990302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 226 · function

```
UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildDrawState::__anondf019f990302(const TraceServices::FRegionLane& Lane, const int32 Depth)
```

Лямбда AST · строки 226–245

```
224 Захват лямбды — [this, Viewport, &CurDepth, &Builder]
227 Объявляет — bool RegionHadEvents = false;
228 Вызывает Lane.EnumerateRegions(Viewport.GetStartTime(), Viewport.GetEndTime(), [this, &Builder, &RegionHadEvents, &CurDepth] (const TraceServices::FTimeRegion& Region) -> bool { check(Region.Timer); RegionHadEvents = true; uint32 EventColor = SharedState.bColorRegionsByCategory ? FTimingEvent::ComputeEventColor(Region.Timer->Category ? Region.Timer->Category->Name : nullptr) : FTimingEvent::ComputeEventColor(Region.Timer->Name); Builder.AddEvent(Region.BeginTime, Region.EndTime,CurDepth, Region.Timer->Name, 0, EventColor); return true; })
241 Если (RegionHadEvents)
243   Операция — CurDepth++
```

<a id="sym-978292"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildDrawState::__anondf019f990302::__anondf019f990402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 231 · function

```
bool UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildDrawState::__anondf019f990302::__anondf019f990402(const TraceServices::FTimeRegion& Region)
```

Лямбда AST · строки 231–239

```
229 Захват лямбды — [this, &Builder, &RegionHadEvents, &CurDepth]
232 Вызывает check(Region.Timer)
233 Записывает в RegionHadEvents значение true
234 Объявляет — uint32 EventColor = SharedState.bColorRegionsByCategory ? FTimingEvent::ComputeEventColor(Region.Timer->Category ? Region.Timer->Category->Name : nullptr) : FTimingEvent::ComputeEventColor(Region.Timer->Name);
237 Вызывает Builder.AddEvent(Region.BeginTime, Region.EndTime,CurDepth, Region.Timer->Name, 0, EventColor)
238 Возвращает true
```

<a id="sym-978293"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildFilteredDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 254 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST с фрагментами · строки 254–350

```
256 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
257 Если (!Session.IsValid())
259   Завершает вызов без значения
262 Объявляет — const TSharedPtr<ITimingEventFilter> EventFilterPtr = Context.GetEventFilter();
263 Если (EventFilterPtr.IsValid() && EventFilterPtr->FilterTrack(*this))
265   Объявляет — bool bFilterOnlyByEventType = false;
266   Объявляет — TCHAR* FilterEventType = 0;
267   Если (EventFilterPtr->Is<FTimingEventFilterByEventType>())
269     Записывает в bFilterOnlyByEventType значение true
270     Объявляет — const FTimingEventFilterByEventType& EventFilter = EventFilterPtr->As<FTimingEventFilterByEventType>();
271     Записывает в FilterEventType значение reinterpret_cast<TCHAR*>(EventFilter.GetEventType())
274   Если (bFilterOnlyByEventType)
276     Объявляет — const TraceServices::IRegionProvider& RegionProvider = TraceServices::ReadRegionProvider(*Session);
277     Объявляет — TraceServices::FProviderReadScopeLock RegionProviderScopedLock(RegionProvider);
279     Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
281     Объявляет — int32 CurDepth = 0;
282     Объявляет — const TraceServices::IRegionTimeline* Timeline = RegionProvider.GetTimelineForCategory(RegionsCategory);
283     Вызывает check(Timeline) Timeline->EnumerateLanes( [this, Viewport, &CurDepth, &Builder, FilterEventType] (const TraceServices::FRegionLane& Lane, const int32 Depth) { bool RegionHadEvents = false; Lane.EnumerateRegions(Viewport.GetStartTime(), Viewport.GetEndTime(), [&Builder, &RegionHadEvents, &CurDepth, FilterEventType] (const TraceServices::FTimeRegion& Region) -> bool { check(Region.Timer); if (Region.Timer->Name == FilterEventType) { Builder.AddEvent(Region.BeginTime, Region.EndTime, CurDepth, Region.Timer->Name); } RegionHadEvents = true; return true; }); if (RegionHadEvents) { CurDepth++; } })
308   Иначе
314 Если (HasCustomFilter())
316   Объявляет — FTimingRegionsTrackFilterContext FilterContext(*this);
317   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
319   Объявляет — const TraceServices::IRegionProvider& RegionProvider = TraceServices::ReadRegionProvider(*Session);
320   Объявляет — TraceServices::FProviderReadScopeLock RegionProviderScopedLock(RegionProvider);
322   Объявляет — int32 CurDepth = 0;
323   Объявляет — const TraceServices::IRegionTimeline* Timeline = RegionProvider.GetTimelineForCategory(RegionsCategory);
324   Вызывает check(Timeline) Timeline->EnumerateLanes( [this, &Viewport, &CurDepth, &Builder, &FilterContext] (const TraceServices::FRegionLane& Lane, const int32 Depth) { bool RegionHadEvents = false; Lane.EnumerateRegions(Viewport.GetStartTime(), Viewport.GetEndTime(), [&Builder, &RegionHadEvents, &CurDepth, &FilterContext, this] (const TraceServices::FTimeRegion& Region) -> bool { check(Region.Timer); FilterContext.SetRegion(Region); if (FilterConfigurator->ApplyFilters(FilterContext)) { Builder.AddEvent(Region.BeginTime, Region.EndTime, CurDepth, Region.Timer->Name); } RegionHadEvents = true; return true; }); if (RegionHadEvents) { CurDepth++; } })
```

<a id="sym-978294"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildFilteredDrawState::__anondf019f990502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 287 · function

```
UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildFilteredDrawState::__anondf019f990502(const TraceServices::FRegionLane& Lane, const int32 Depth)
```

Лямбда AST · строки 287–306

```
285 Захват лямбды — [this, Viewport, &CurDepth, &Builder, FilterEventType]
288 Объявляет — bool RegionHadEvents = false;
289 Вызывает Lane.EnumerateRegions(Viewport.GetStartTime(), Viewport.GetEndTime(), [&Builder, &RegionHadEvents, &CurDepth, FilterEventType] (const TraceServices::FTimeRegion& Region) -> bool { check(Region.Timer); if (Region.Timer->Name == FilterEventType) { Builder.AddEvent(Region.BeginTime, Region.EndTime, CurDepth, Region.Timer->Name); } RegionHadEvents = true; return true; })
302 Если (RegionHadEvents)
304   Операция — CurDepth++
```

<a id="sym-978295"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildFilteredDrawState::__anondf019f990502::__anondf019f990602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 292 · function

```
bool UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildFilteredDrawState::__anondf019f990502::__anondf019f990602(const TraceServices::FTimeRegion& Region)
```

Лямбда AST · строки 292–300

```
290 Захват лямбды — [&Builder, &RegionHadEvents, &CurDepth, FilterEventType]
293 Вызывает check(Region.Timer)
294 Если (Region.Timer->Name == FilterEventType)
296   Вызывает Builder.AddEvent(Region.BeginTime, Region.EndTime, CurDepth, Region.Timer->Name)
298 Записывает в RegionHadEvents значение true
299 Возвращает true
```

<a id="sym-978296"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildFilteredDrawState::__anondf019f990702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 328 · function

```
UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildFilteredDrawState::__anondf019f990702(const TraceServices::FRegionLane& Lane, const int32 Depth)
```

Лямбда AST · строки 328–348

```
326 Захват лямбды — [this, &Viewport, &CurDepth, &Builder, &FilterContext]
329 Объявляет — bool RegionHadEvents = false;
330 Вызывает Lane.EnumerateRegions(Viewport.GetStartTime(), Viewport.GetEndTime(), [&Builder, &RegionHadEvents, &CurDepth, &FilterContext, this] (const TraceServices::FTimeRegion& Region) -> bool { check(Region.Timer); FilterContext.SetRegion(Region); if (FilterConfigurator->ApplyFilters(FilterContext)) { Builder.AddEvent(Region.BeginTime, Region.EndTime, CurDepth, Region.Timer->Name); } RegionHadEvents = true; return true; })
344 Если (RegionHadEvents)
346   Операция — CurDepth++
```

<a id="sym-978297"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildFilteredDrawState::__anondf019f990702::__anondf019f990802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 333 · function

```
bool UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildFilteredDrawState::__anondf019f990702::__anondf019f990802(const TraceServices::FTimeRegion& Region)
```

Лямбда AST · строки 333–342

```
331 Захват лямбды — [&Builder, &RegionHadEvents, &CurDepth, &FilterContext, this]
334 Вызывает check(Region.Timer)
335 Вызывает FilterContext.SetRegion(Region)
336 Если (FilterConfigurator->ApplyFilters(FilterContext))
338   Вызывает Builder.AddEvent(Region.BeginTime, Region.EndTime, CurDepth, Region.Timer->Name)
340 Записывает в RegionHadEvents значение true
341 Возвращает true
```

<a id="sym-978298"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::SearchEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 354 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FTimingRegionsTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 354–368

```
357 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
359 Вызывает FindRegionEvent(InSearchParameters, [this, &FoundEvent] (double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FTimeRegion& InRegion) { check(InRegion.Timer); FoundEvent = MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth, reinterpret_cast<uint64>(InRegion.Timer->Name)); })
367 Возвращает FoundEvent
```

<a id="sym-978299"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::SearchEvent::__anondf019f990902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 362 · function

```
UE::Insights::TimingProfiler::FTimingRegionsTrack::SearchEvent::__anondf019f990902(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FTimeRegion& InRegion)
```

Лямбда AST · строки 362–365

```
360 Захват лямбды — [this, &FoundEvent]
363 Вызывает check(InRegion.Timer)
364 Записывает в FoundEvent значение MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth, reinterpret_cast<uint64>(InRegion.Timer->Name))
```

<a id="sym-978300"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::FindRegionEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 372 · function

```
bool UE::Insights::TimingProfiler::FTimingRegionsTrack::FindRegionEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const TraceServices::FTimeRegion &)> InFoundPredicate) const
```

AST с фрагментами · строки 372–451

```
376 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
377 Если (!Session.IsValid())
379   Возвращает false
384 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
385 Объявляет — const double SessionDuration = Session->GetDurationSeconds();
385 Операция — ;
386 Если (InParameters.StartTime > SessionDuration)
388   Возвращает false
392 Объявляет — FTimingRegionsTrackFilterContext FilterContext(*this);
394 Возвращает TTimingEventSearch<TraceServices::FTimeRegion>::Search( InParameters, // Search Predicate [this] (TTimingEventSearch<TraceServices::FTimeRegion>::FContext& InContext) { TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession(); if (Session.IsValid()) { const TraceServices::IRegionProvider& RegionProvider = TraceServices::ReadRegionProvider(*Session); TraceServices::FProviderReadScopeLock RegionProviderScopedLock(RegionProvider); const TraceServices::IRegionTimeline* Timeline = RegionProvider.GetTimelineForCategory(RegionsCategory); check(Timeline) auto Callback = [&InContext] (const TraceServices::FTimeRegion& Region) -> bool { InContext.Check(Region.BeginTime, Region.EndTime, Region.Depth, Region); return InContext.ShouldContinueSearching(); }; if (InContext.GetParameters().SearchDirection == FTimingEventSearchParameters::ESearchDirection::Forward) { Timeline->EnumerateRegions(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, Callback); } else { Timeline->EnumerateRegionsBackwards(InContext.GetParameters().EndTime, InContext.GetParameters().StartTime, Callback); } } }, // Filter Predicate [&FilterContext, &InParameters] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimeRegion& Region) { if (!InParameters.FilterExecutor.IsValid()) { return true; } check(Region.Timer); FilterContext.SetRegion(Region); return InParameters.FilterExecutor->ApplyFilters(FilterContext); }, // Found Predicate InFoundPredicate, // Payload Matched Predicate TTimingEventSearch<TraceServices::FTimeRegion>::NoMatch )
```

<a id="sym-978301"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::FindRegionEvent::__anondf019f990a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 401 · function

```
UE::Insights::TimingProfiler::FTimingRegionsTrack::FindRegionEvent::__anondf019f990a02(TTimingEventSearch<TraceServices::FTimeRegion>::FContext& InContext)
```

Лямбда AST с фрагментами · строки 401–428

```
399 Захват лямбды — [this]
402 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
403 Если (Session.IsValid())
405   Объявляет — const TraceServices::IRegionProvider& RegionProvider = TraceServices::ReadRegionProvider(*Session);
406   Объявляет — TraceServices::FProviderReadScopeLock RegionProviderScopedLock(RegionProvider);
408   Объявляет — const TraceServices::IRegionTimeline* Timeline = RegionProvider.GetTimelineForCategory(RegionsCategory);
409   Вызывает check(Timeline)
411   Объявляет — auto Callback = [&InContext] (const TraceServices::FTimeRegion& Region) -> bool { InContext.Check(Region.BeginTime, Region.EndTime, Region.Depth, Region); return InContext.ShouldContinueSearching(); };
419   Если (InContext.GetParameters().SearchDirection == FTimingEventSearchParameters::ESearchDirection::Forward)
421     Вызывает Timeline->EnumerateRegions(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, Callback)
423   Иначе
425     Вызывает Timeline->EnumerateRegionsBackwards(InContext.GetParameters().EndTime, InContext.GetParameters().StartTime, Callback)
```

<a id="sym-978302"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::FindRegionEvent::__anondf019f990a02::__anondf019f990b02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 414 · function

```
bool UE::Insights::TimingProfiler::FTimingRegionsTrack::FindRegionEvent::__anondf019f990a02::__anondf019f990b02(const TraceServices::FTimeRegion& Region)
```

Лямбда AST · строки 414–417

```
412 Захват лямбды — [&InContext]
415 Вызывает InContext.Check(Region.BeginTime, Region.EndTime, Region.Depth, Region)
416 Возвращает InContext.ShouldContinueSearching()
```

<a id="sym-978303"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::FindRegionEvent::__anondf019f990c02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 433 · function

```
UE::Insights::TimingProfiler::FTimingRegionsTrack::FindRegionEvent::__anondf019f990c02(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimeRegion& Region)
```

Лямбда AST · строки 433–442

```
431 Захват лямбды — [&FilterContext, &InParameters]
434 Если (!InParameters.FilterExecutor.IsValid())
436   Возвращает true
439 Вызывает check(Region.Timer)
440 Вызывает FilterContext.SetRegion(Region)
441 Возвращает InParameters.FilterExecutor->ApplyFilters(FilterContext)
```

<a id="sym-978304"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::HasCustomFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 455 · function

```
bool UE::Insights::TimingProfiler::FTimingRegionsTrack::HasCustomFilter() const
```

AST · строки 455–458

```
457 Возвращает FilterConfigurator.IsValid() && !FilterConfigurator->IsEmpty()
```

<a id="sym-978305"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::SetFilterConfigurator

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 462 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsTrack::SetFilterConfigurator(TSharedPtr<FFilterConfigurator> InFilterConfigurator)
```

AST · строки 462–469

```
464 Если (FilterConfigurator != InFilterConfigurator)
466   Записывает в FilterConfigurator значение InFilterConfigurator
467   Вызывает SetDirtyFlag()
```

<a id="sym-978306"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::OnClipboardCopyEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.cpp, строка 473 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsTrack::OnClipboardCopyEvent(const ITimingEvent & InSelectedEvent) const
```

AST · строки 473–485

```
475 Если (InSelectedEvent.CheckTrack(this) && InSelectedEvent.Is<FTimingEvent>())
477   Объявляет — const FTimingEvent& TrackEvent = InSelectedEvent.As<FTimingEvent>();
480   Объявляет — FString EventName(reinterpret_cast<const TCHAR*>(TrackEvent.GetType()));
481   Вызывает FTimingEventsTrackDrawStateBuilder::AppendDurationToEventName(EventName, TrackEvent.GetDuration())
483   Вызывает FPlatformApplicationMisc::ClipboardCopy(*EventName)
```

<a id="sym-978307"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::FTimingRegionsTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.h, строка 29 · function

```
UE::Insights::TimingProfiler::FTimingRegionsTrack::FTimingRegionsTrack(FTimingRegionsSharedState & InSharedState)
```

AST · строки 29–33

```
30 Инициализирует — : FTimingEventsTrack(TEXT("Timing Regions")) , SharedState(InSharedState)
32 Пустое тело функции.
```

<a id="sym-978308"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.h, строка 37 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0979.md#sym-978286)

<a id="sym-978309"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.h, строка 38 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978287)

<a id="sym-978310"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::SearchEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.h, строка 39 · prototype

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FTimingRegionsTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978298)

<a id="sym-978311"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.h, строка 40 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978290)

<a id="sym-978312"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildFilteredDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.h, строка 41 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978293)

<a id="sym-978313"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::SetFilterConfigurator

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.h, строка 42 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsTrack::SetFilterConfigurator(TSharedPtr<FFilterConfigurator> InFilterConfigurator)
```

[Разбор связанной реализации](symbols-0979.md#sym-978305)

<a id="sym-978314"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::HasCustomFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.h, строка 43 · prototype

```
bool UE::Insights::TimingProfiler::FTimingRegionsTrack::HasCustomFilter() const
```

[Разбор связанной реализации](symbols-0979.md#sym-978304)

<a id="sym-978315"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::OnClipboardCopyEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.h, строка 44 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsTrack::OnClipboardCopyEvent(const ITimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978306)

<a id="sym-978316"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::SetRegionsCategory

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.h, строка 46 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsTrack::SetRegionsCategory(const TCHAR * InRegionsCategory)
```

[Разбор связанной реализации](symbols-0979.md#sym-978285)

<a id="sym-978317"></a>

## UE::Insights::TimingProfiler::FTimingRegionsTrack::FindRegionEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/RegionsTimingTrack.h, строка 49 · prototype

```
bool UE::Insights::TimingProfiler::FTimingRegionsTrack::FindRegionEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const TraceServices::FTimeRegion &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978300)

<a id="sym-978318"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::FThreadTimingTrackFilterContext

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 48 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::FThreadTimingTrackFilterContext(const FThreadTimingTrackImpl & InTrack)
```

AST · строки 48–51

```
49 Инициализирует — : Track(InTrack)
50 Пустое тело функции.
```

<a id="sym-978319"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::~FThreadTimingTrackFilterContext

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 52 · prototype

```
UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::~FThreadTimingTrackFilterContext()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978320"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::HasData

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 54 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::HasData(int32 Key) const
```

AST · строки 54–69

```
56 Выбор ветви — switch (Key)
58   Ветка static_cast<int32>(EFilterField::StartTime)
59   Ветка static_cast<int32>(EFilterField::EndTime)
60   Ветка static_cast<int32>(EFilterField::Duration)
61   Ветка static_cast<int32>(EFilterField::TrackName)
62   Ветка static_cast<int32>(EFilterField::TimerId)
63   Ветка static_cast<int32>(EFilterField::TimerName)
64   Ветка static_cast<int32>(EFilterField::Metadata)
65     Возвращает true
66   Ветка default
67     Возвращает false
```

<a id="sym-978321"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::GetDataType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 71 · function

```
EFilterDataType UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::GetDataType(int32 Key) const
```

AST · строки 71–88

```
73 Выбор ветви — switch (Key)
75   Ветка static_cast<int32>(EFilterField::StartTime)
76   Ветка static_cast<int32>(EFilterField::EndTime)
77   Ветка static_cast<int32>(EFilterField::Duration)
78     Возвращает EFilterDataType::Double
79   Ветка static_cast<int32>(EFilterField::TrackName)
80     Возвращает EFilterDataType::String
81   Ветка static_cast<int32>(EFilterField::TimerId)
82   Ветка static_cast<int32>(EFilterField::TimerName)
83   Ветка static_cast<int32>(EFilterField::Metadata)
84     Возвращает EFilterDataType::Int64
85   Ветка default
86     Возвращает EFilterDataType::Void
```

<a id="sym-978322"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::GetDataAsInt64

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 90 · function

```
int64 UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::GetDataAsInt64(int32 Key) const
```

AST · строки 90–104

```
92 Если (Key == static_cast<int32>(EFilterField::TimerId) || Key == static_cast<int32>(EFilterField::TimerName))
95   Вызывает check(TimerReader)
96   Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader->GetTimer(TimerIndex);
97   Возвращает ensure(Timer != nullptr) ? int64(Timer->Id) : int64(~0u)
99 Если (Key == static_cast<int32>(EFilterField::Metadata))
101   Возвращает int64(TimerIndex)
103 Возвращает 0
```

<a id="sym-978323"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::GetDataAsDouble

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 106 · function

```
double UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::GetDataAsDouble(int32 Key) const
```

AST · строки 106–121

```
108 Если (Key == static_cast<int32>(EFilterField::StartTime))
110   Возвращает EventStartTime
112 Если (Key == static_cast<int32>(EFilterField::EndTime))
114   Возвращает EventEndTime
116 Если (Key == static_cast<int32>(EFilterField::Duration))
118   Возвращает EventEndTime - EventStartTime
120 Возвращает 0.0
```

<a id="sym-978324"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::GetDataAsString

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 123 · function

```
const FString & UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::GetDataAsString(int32 Key) const
```

Границы Ctags · строки 123–130

```
125 Если (Key == static_cast<int32>(EFilterField::TrackName))
127   Возвращает Track.GetName()
129 Возвращает EmptyString
```

<a id="sym-978325"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::SetTimerReader

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 132 · function

```
void UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::SetTimerReader(const TraceServices::ITimingProfilerTimerReader & InTimerReader)
```

AST · строки 132–135

```
134 Записывает в TimerReader значение &InTimerReader
```

<a id="sym-978326"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::SetEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 137 · function

```
void UE::Insights::TimingProfiler::FThreadTimingTrackFilterContext::SetEvent(double StartTime,double EndTime,uint32 Depth,const TraceServices::FTimingProfilerEvent & Event)
```

AST · строки 137–143

```
139 Записывает в EventStartTime значение StartTime
140 Записывает в EventEndTime значение EndTime
141 Записывает в EventDepth значение Depth
142 Записывает в TimerIndex значение Event.TimerIndex
```

<a id="sym-978327"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 158 · prototype

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FThreadTimingTrack)
```

[Одноимённые определения макроса](macros.md#macro-691)

<a id="sym-978328"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 159 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FThreadTimingTrackImpl)
```

Границы Ctags · строки 159–318

```
165 Объявляет — FMemoryReaderView MemoryReader(InMetadata);
166 Объявляет — FCborReader CborReader(&MemoryReader, ECborEndianness::StandardCompliant);
167 Объявляет — FCborContext Context;
173 Объявляет — bool bIsMap = false;
174 Объявляет — bool bHasReadFirstValue = false;
175 Если (InMetadataSpec == nullptr)
177   Если (!CborReader.ReadNext(Context))
179     Вызывает InOutTooltip.AddTitle(TEXTVIEW("<empty metadata>"), FLinearColor(1.0f, 0.5f, 0.5f, 1.0f))
180     Завершает вызов без значения
183   Если (Context.MajorType() == ECborCode::Map)
185     Записывает в bIsMap значение true
187   Иначе
189     Записывает в bHasReadFirstValue значение true
193 Вызывает InOutTooltip.AddTitle(TEXTVIEW("Metadata..."), FLinearColor(0.3f, 0.3f, 0.3f, 1.0f))
195 Цикл — for (uint32 Index = 0; true; ++Index)
197   Объявляет — FString Key;
199   Если (InMetadataSpec)
201     Если (Index < static_cast<uint32>(InMetadataSpec->FieldNames.Num()))
203       Записывает в Key значение InMetadataSpec->FieldNames[Index]
204       Обновляет Key операцией += с TEXT(":")
206     Иначе
208       Записывает в Key значение TEXT("")
211   Иначе
211     Если (bIsMap)
214       Если (!CborReader.ReadNext(Context) || !Context.IsString())
216         Выходит из ближайшего цикла или switch — break;
219       Записывает в Key значение FString::ConstructFromPtrSize(Context.AsCString(), static_cast<int32>(Context.AsLength()))
220       Обновляет Key операцией += с TEXT(":")
224   Если (Index > 0 || !bHasReadFirstValue)
226     Если (!CborReader.ReadNext(Context))
228       Выходит из ближайшего цикла или switch — break;
232   Выбор ветви — switch (Context.MajorType())
235     Ветка ECborCode::Int
237       Объявляет — int64 Value = Context.AsInt();
238       Объявляет — FString ValueStr;
239       Если (Value > 999'999'999LL)
241         Обновляет ValueStr операцией += с FString::Printf(TEXT("0x%llX"), Value)
243       Иначе
245         Обновляет ValueStr операцией += с FString::Printf(TEXT("%lld"), Value)
247       Вызывает InOutTooltip.AddNameValueTextLine(Key, ValueStr)
248       Переходит к следующей итерации — continue;
251     Ветка ECborCode::Uint
253       Объявляет — uint64 Value = Context.AsUInt();
254       Объявляет — FString ValueStr;
255       Если (Value > 999'999'999ULL)
257         Записывает в ValueStr значение FString::Printf(TEXT("0x%llX"), Value)
259       Иначе
261         Записывает в ValueStr значение FString::Printf(TEXT("%llu"), Value)
263       Вызывает InOutTooltip.AddNameValueTextLine(Key, ValueStr)
264       Переходит к следующей итерации — continue;
267     Ветка ECborCode::TextString
269       Объявляет — FString Value = Context.AsString();
270       Вызывает InOutTooltip.AddNameValueTextLine(Key, Value)
271       Переходит к следующей итерации — continue;
274     Ветка ECborCode::ByteString
276       Объявляет — FString ValueStr = FString::ConstructFromPtrSize(Context.AsCString(), static_cast<int32>(Context.AsLength()));
277       Вызывает InOutTooltip.AddNameValueTextLine(Key, ValueStr)
278       Переходит к следующей итерации — continue;
283   Если (Context.RawCode() == (ECborCode::Prim|ECborCode::Value_4Bytes))
285     Объявляет — float Value = Context.AsFloat();
286     Объявляет — FString ValueStr = FString::Printf(TEXT("%f"), Value);
287     Вызывает InOutTooltip.AddNameValueTextLine(Key, ValueStr)
288     Переходит к следующей итерации — continue;
291   Если (Context.RawCode() == (ECborCode::Prim|ECborCode::Value_8Bytes))
293     Объявляет — double Value = Context.AsDouble();
294     Объявляет — FString ValueStr = FString::Printf(TEXT("%g"), Value);
295     Вызывает InOutTooltip.AddNameValueTextLine(Key, ValueStr)
296     Переходит к следующей итерации — continue;
299   Если (Context.RawCode() == (ECborCode::Prim | ECborCode::False))
301     Вызывает InOutTooltip.AddNameValueTextLine(Key, TEXTVIEW("false"))
302     Переходит к следующей итерации — continue;
305   Если (Context.RawCode() == (ECborCode::Prim | ECborCode::True))
307     Вызывает InOutTooltip.AddNameValueTextLine(Key, TEXTVIEW("true"))
308     Переходит к следующей итерации — continue;
311   Вызывает InOutTooltip.AddNameValueTextLine(Key, TEXTVIEW("???"))
313   Если (Context.MajorType() == ECborCode::Array)
315     Вызывает CborReader.SkipContainer(ECborCode::Array)
```

<a id="sym-978329"></a>

## UE::Insights::TimingProfiler::AppendMetadataToString

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 322 · function

```
void UE::Insights::TimingProfiler::AppendMetadataToString(FString & InOutStr,TArrayView<const uint8> & InMetadata)
```

AST · строки 322–447

```
324 Объявляет — FMemoryReaderView MemoryReader(InMetadata);
325 Объявляет — FCborReader CborReader(&MemoryReader, ECborEndianness::StandardCompliant);
326 Объявляет — FCborContext Context;
328 Если (!CborReader.ReadNext(Context))
330   Обновляет InOutStr операцией += с TEXTVIEW(" - <empty metadata>")
331   Завершает вызов без значения
334 Объявляет — bool bIsMap = false;
335 Если (Context.MajorType() == ECborCode::Map)
337   Записывает в bIsMap значение true
340 Цикл — for (uint32 Index = 0; true; ++Index)
342   Если (bIsMap)
345     Если (!CborReader.ReadNext(Context) || !Context.IsString())
347       Выходит из ближайшего цикла или switch — break;
351   Если (Index > 0 || bIsMap)
354     Если (!CborReader.ReadNext(Context))
356       Выходит из ближайшего цикла или switch — break;
360   Если (Index == 0)
362     Обновляет InOutStr операцией += с TEXTVIEW(" - ")
364   Иначе
366     Обновляет InOutStr операцией += с TEXTVIEW(", ")
369   Выбор ветви — switch (Context.MajorType())
372     Ветка ECborCode::Int
374       Объявляет — int64 Value = Context.AsInt();
375       Если (Value > 999'999'999LL)
377         Обновляет InOutStr операцией += с FString::Printf(TEXT("0x%llX"), Value)
379       Иначе
381         Обновляет InOutStr операцией += с FString::Printf(TEXT("%lld"), Value)
383       Переходит к следующей итерации — continue;
386     Ветка ECborCode::Uint
388       Объявляет — uint64 Value = Context.AsUInt();
389       Если (Value > 999'999'999ULL)
391         Обновляет InOutStr операцией += с FString::Printf(TEXT("0x%llX"), Value)
393       Иначе
395         Обновляет InOutStr операцией += с FString::Printf(TEXT("%llu"), Value)
397       Переходит к следующей итерации — continue;
400     Ветка ECborCode::TextString
402       Обновляет InOutStr операцией += с Context.AsString()
403       Переходит к следующей итерации — continue;
406     Ветка ECborCode::ByteString
408       Вызывает InOutStr.AppendChars(Context.AsCString(), static_cast<int32>(Context.AsLength()))
409       Переходит к следующей итерации — continue;
414   Если (Context.RawCode() == (ECborCode::Prim | ECborCode::Value_4Bytes))
416     Объявляет — float Value = Context.AsFloat();
417     Обновляет InOutStr операцией += с FString::Printf(TEXT("%f"), Value)
418     Переходит к следующей итерации — continue;
421   Если (Context.RawCode() == (ECborCode::Prim | ECborCode::Value_8Bytes))
423     Объявляет — double Value = Context.AsDouble();
424     Обновляет InOutStr операцией += с FString::Printf(TEXT("%g"), Value)
425     Переходит к следующей итерации — continue;
428   Если (Context.RawCode() == (ECborCode::Prim | ECborCode::False))
430     Обновляет InOutStr операцией += с TEXTVIEW("false")
431     Переходит к следующей итерации — continue;
434   Если (Context.RawCode() == (ECborCode::Prim | ECborCode::True))
436     Обновляет InOutStr операцией += с TEXTVIEW("true")
437     Переходит к следующей итерации — continue;
440   Обновляет InOutStr операцией += с TEXTVIEW("???")
442   Если (Context.MajorType() == ECborCode::Array)
444     Вызывает CborReader.SkipContainer(ECborCode::Array)
```

<a id="sym-978330"></a>

## UE::Insights::TimingProfiler::AppendMetadataToString

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 451 · function

```
void UE::Insights::TimingProfiler::AppendMetadataToString(FString & InOutStr,const FString & InFormat,TArrayView<const uint8> & InMetadata)
```

AST · строки 451–586

```
453 Если (InFormat.IsEmpty())
455   Завершает вызов без значения
458 Объявляет — FMemoryReaderView MemoryReader(InMetadata);
459 Объявляет — FCborReader CborReader(&MemoryReader, ECborEndianness::StandardCompliant);
460 Объявляет — FCborContext Context;
462 Объявляет — FString Format = InFormat;
464 Вызывает Format.TrimStartInline()
465 Если (Format.StartsWith(TEXT("- ")))
467   Вызывает Format.RightChopInline(2)
470 Обновляет InOutStr операцией += с TEXTVIEW(" - ")
472 Объявляет — const FString Specifiers = TEXT("diuoxXfFeEgGaAcspn");
473 Объявляет — auto GetNextFormatSection = [&Format, &Specifiers]() { bool bIsInFormatSpecifier = false; for (int32 Index = 0; Index < Format.Len(); ++Index) { if (bIsInFormatSpecifier) { int32 SpecIndex = -1; if (Specifiers.FindChar(Format[Index], SpecIndex)) { FString NextFormat = Format.Left(Index+1); Format.MidInline(Index+1); return NextFormat; } } if (Format[Index] == TEXT('%')) { bIsInFormatSpecifier = !bIsInFormatSpecifier; } } FString Copy = Format; Format.Empty(); return Copy; };
500 Цикл — for (uint32 Index = 0; !Format.IsEmpty(); ++Index)
503   Если (!CborReader.ReadNext(Context))
505     Выходит из ближайшего цикла или switch — break;
508   Объявляет — constexpr int MaxLength = 1024;
509   Объявляет — TCHAR Data[MaxLength];
511   Объявляет — auto AddValueToName = [&InOutStr](TCHAR* Dest, int MaxLength, const FString& Format, auto Value) { int32 Result = FCString::Snprintf(Dest, MaxLength, reinterpret_cast<TCHAR const(&)[1]>(**Format), Value); if (Result > 0) { InOutStr.Append(Dest); } };
520   Выбор ветви — switch (Context.MajorType())
523     Ветка ECborCode::Int
525       Объявляет — int64 Value = Context.AsInt();
526       Вызывает AddValueToName(Data, MaxLength, GetNextFormatSection(), Value)
527       Переходит к следующей итерации — continue;
530     Ветка ECborCode::Uint
532       Объявляет — uint64 Value = Context.AsUInt();
533       Вызывает AddValueToName(Data, MaxLength, GetNextFormatSection(), Value)
534       Переходит к следующей итерации — continue;
537     Ветка ECborCode::TextString
539       Вызывает AddValueToName(Data, MaxLength, GetNextFormatSection(), *Context.AsString())
540       Переходит к следующей итерации — continue;
543     Ветка ECborCode::ByteString
545       Вызывает AddValueToName(Data, FMath::Min(MaxLength, (int)Context.AsLength()), GetNextFormatSection(), Context.AsCString())
546       Переходит к следующей итерации — continue;
551   Если (Context.RawCode() == (ECborCode::Prim | ECborCode::Value_4Bytes))
553     Вызывает AddValueToName(Data, MaxLength, GetNextFormatSection(), Context.AsFloat())
554     Переходит к следующей итерации — continue;
557   Если (Context.RawCode() == (ECborCode::Prim | ECborCode::Value_8Bytes))
559     Вызывает AddValueToName(Data, MaxLength, GetNextFormatSection(), Context.AsDouble())
560     Переходит к следующей итерации — continue;
563   Если (Context.RawCode() == (ECborCode::Prim | ECborCode::False))
565     Вызывает AddValueToName(Data, MaxLength, GetNextFormatSection(), false)
566     Переходит к следующей итерации — continue;
569   Если (Context.RawCode() == (ECborCode::Prim | ECborCode::True))
571     Вызывает AddValueToName(Data, MaxLength, GetNextFormatSection(), true)
572     Переходит к следующей итерации — continue;
575   Вызывает GetNextFormatSection()
576   Вызывает AddValueToName(Data, MaxLength, FString(TEXT("%s")), TEXT("???"))
578   Если (Context.MajorType() == ECborCode::Array)
580     Вызывает CborReader.SkipContainer(ECborCode::Array)
585 Вызывает InOutStr.Append(Format)
```

<a id="sym-978331"></a>

## UE::Insights::TimingProfiler::AppendMetadataToString::__anon7dab221a0102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 474 · function

```
UE::Insights::TimingProfiler::AppendMetadataToString::__anon7dab221a0102()
```

Лямбда AST · строки 474–498

```
473 Захват лямбды — [&Format, &Specifiers]
475 Объявляет — bool bIsInFormatSpecifier = false;
476 Цикл — for (int32 Index = 0; Index < Format.Len(); ++Index)
478   Если (bIsInFormatSpecifier)
480     Объявляет — int32 SpecIndex = -1;
481     Если (Specifiers.FindChar(Format[Index], SpecIndex))
483       Объявляет — FString NextFormat = Format.Left(Index+1);
484       Вызывает Format.MidInline(Index+1)
485       Возвращает NextFormat
489   Если (Format[Index] == TEXT('%'))
491     Записывает в bIsInFormatSpecifier значение !bIsInFormatSpecifier
495 Объявляет — FString Copy = Format;
496 Вызывает Format.Empty()
497 Возвращает Copy
```

<a id="sym-978332"></a>

## UE::Insights::TimingProfiler::AppendMetadataToString::__anon7dab221a0202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 512 · function

```
UE::Insights::TimingProfiler::AppendMetadataToString::__anon7dab221a0202(TCHAR* Dest, int MaxLength, const FString& Format, auto Value)
```

Лямбда AST · строки 512–518

```
511 Захват лямбды — [&InOutStr]
513 Объявляет — int32 Result = FCString::Snprintf(Dest, MaxLength, reinterpret_cast<TCHAR const(&)[1]>(**Format), Value);
514 Если (Result > 0)
516   Вызывает InOutStr.Append(Dest)
```

<a id="sym-978333"></a>

## UE::Insights::TimingProfiler::AppendInfoToTimingEventDisplayName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 590 · function

```
void UE::Insights::TimingProfiler::AppendInfoToTimingEventDisplayName(FString & InOutDisplayName,double EventStartTime,double EventEndTime,uint32 TimerIndex,const TraceServices::FTimingProfilerTimer * Timer,const TraceServices::ITimingProfilerProvider & TimingProfilerProvider,const TraceServices::ITimingProfilerTimerReader & TimerReader)
```

AST · строки 590–621

```
599 Объявляет — const double Duration = EventEndTime - EventStartTime;
600 Вызывает FTimingEventsTrackDrawStateBuilder::AppendDurationToEventName(InOutDisplayName, Duration)
602 Объявляет — TArrayView<const uint8> Metadata;
603 Если (int32(TimerIndex) < 0)
605   Записывает в Metadata значение TimerReader.GetMetadata(TimerIndex)
607 Объявляет — const TraceServices::FMetadataSpec* MetadataSpec = nullptr;
608 Если (Timer->HasValidMetadataSpecId())
610   Записывает в MetadataSpec значение TimingProfilerProvider.GetMetadataSpec(Timer->MetadataSpecId)
611   Если (MetadataSpec)
613     Вызывает AppendMetadataToString(InOutDisplayName, MetadataSpec->Format, Metadata)
614     Завершает вызов без значения
617 Если (Metadata.Num() > 0)
619   Вызывает AppendMetadataToString(InOutDisplayName, Metadata)
```

<a id="sym-978334"></a>

## UE::Insights::TimingProfiler::AddTimingEventToBuilder

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 625 · function

```
void UE::Insights::TimingProfiler::AddTimingEventToBuilder(ITimingEventsTrackDrawStateBuilder & Builder,double EventStartTime,double EventEndTime,uint32 EventDepth,uint32 TimerIndex,const TraceServices::FTimingProfilerTimer * Timer,const TraceServices::ITimingProfilerProvider & TimingProfilerProvider,const TraceServices::ITimingProfilerTimerReader & TimerReader)
```

AST · строки 625–687

```
635 Если (EventDepth >= FTimingProfilerManager::Get()->GetEventDepthLimit())
637   Завершает вызов без значения
640 Объявляет — uint32 EventColor;
641 Выбор ветви — switch (FTimingProfilerManager::Get()->GetColoringMode())
643   Ветка ETimingEventsColoringMode::ByTimerName
644     Записывает в EventColor значение FTimingEvent::ComputeEventColor(Timer->Name)
645     Выходит из ближайшего цикла или switch — break;
646   Ветка ETimingEventsColoringMode::ByTimerNameAndMetadata
647     Записывает в EventColor значение int32(TimerIndex) < 0 // has metadata? ? FTimingEvent::ComputeEventColor(Timer->Name, TimerReader.GetMetadata(TimerIndex)) : FTimingEvent::ComputeEventColor(Timer->Name)
650     Выходит из ближайшего цикла или switch — break;
651   Ветка ETimingEventsColoringMode::ByTimerId
652     Записывает в EventColor значение FTimingEvent::ComputeEventColor(Timer->Id)
653     Выходит из ближайшего цикла или switch — break;
654   Ветка ETimingEventsColoringMode::BySourceFile
655     Записывает в EventColor значение FTimingEvent::ComputeEventColor(Timer->File)
656     Выходит из ближайшего цикла или switch — break;
657   Ветка ETimingEventsColoringMode::ByDuration
659     Объявляет — const double EventDuration = EventEndTime - EventStartTime;
660     Записывает в EventColor значение (EventDuration >= 0.01) ? 0xFF883333 : // red: >= 10ms (EventDuration >= 0.001) ? 0xFF998833 : // yellow: [1ms .. 10ms) (EventDuration >= 0.0001) ? 0xFF338833 : // green: [100us .. 1ms) (EventDuration >= 0.00001) ? 0xFF338888 : // cyan: [10us .. 100us) (EventDuration >= 0.000001) ? 0xFF333388 : // blue: [1us .. 10us) 0xFF888888
666     Выходит из ближайшего цикла или switch — break;
668   Ветка default
669     Записывает в EventColor значение 0xFF000000
672 Вызывает Builder.AddEvent(EventStartTime, EventEndTime, EventDepth, EventColor, [TimerIndex, Timer, EventStartTime, EventEndTime, &TimingProfilerProvider, &TimerReader] (float Width) { FString EventName = Timer->Name; const float MinWidth = static_cast<float>(EventName.Len()) * 4.0f + 32.0f; if (Width > MinWidth) { AppendInfoToTimingEventDisplayName(EventName, EventStartTime, EventEndTime, TimerIndex, Timer, TimingProfilerProvider, TimerReader); } return EventName; } )
```

<a id="sym-978335"></a>

## UE::Insights::TimingProfiler::AddTimingEventToBuilder::__anon7dab221a0302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 675 · function

```
UE::Insights::TimingProfiler::AddTimingEventToBuilder::__anon7dab221a0302(float Width)
```

Лямбда AST · строки 675–685

```
673 Захват лямбды — [TimerIndex, Timer, EventStartTime, EventEndTime, &TimingProfilerProvider, &TimerReader]
676 Объявляет — FString EventName = Timer->Name;
678 Объявляет — const float MinWidth = static_cast<float>(EventName.Len()) * 4.0f + 32.0f;
679 Если (Width > MinWidth)
681   Вызывает AppendInfoToTimingEventDisplayName(EventName, EventStartTime, EventEndTime, TimerIndex, Timer, TimingProfilerProvider, TimerReader)
684 Возвращает EventName
```

<a id="sym-978336"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 691 · function

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 691–746

```
693 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
695 Вызывает ReadTimers( [this, &Builder, &Viewport] (const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader) { ReadTimeline( [this, &Builder, &Viewport, &TimingProfilerProvider, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { if (FTimingEventsTrack::bUseDownSampling) { const double SecondsPerPixel = 1.0 / Viewport.GetScaleX(); Timeline.EnumerateEventsDownSampled(Viewport.GetStartTime(), Viewport.GetEndTime(), SecondsPerPixel, [this, &Builder, &TimingProfilerProvider, &TimerReader] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { AddTimingEventToBuilder(Builder, StartTime, EndTime, Depth, Event.TimerIndex, Timer, TimingProfilerProvider, TimerReader); } else { Builder.AddEvent(StartTime, EndTime, Depth, 0xFF000000, [&Event](float) { return FString::Printf(TEXT("[%u]"), Event.TimerIndex); }); } return TraceServices::EEventEnumerate::Continue; } ); } else { Timeline.EnumerateEvents(Viewport.GetStartTime(), Viewport.GetEndTime(), [this, &Builder, &TimingProfilerProvider, &TimerReader] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { AddTimingEventToBuilder(Builder, StartTime, EndTime, Depth, Event.TimerIndex, Timer, TimingProfilerProvider, TimerReader); } else { Builder.AddEvent(StartTime, EndTime, Depth, 0xFF000000, [&Event](float) { return FString::Printf(TEXT("[%u]"), Event.TimerIndex); }); } return TraceServices::EEventEnumerate::Continue; } ); } } ); // ReadTimeline } )
```

<a id="sym-978337"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildDrawState::__anon7dab221a0402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 698 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildDrawState::__anon7dab221a0402(const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader)
```

Лямбда AST · строки 698–744

```
696 Захват лямбды — [this, &Builder, &Viewport]
699 Вызывает ReadTimeline( [this, &Builder, &Viewport, &TimingProfilerProvider, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { if (FTimingEventsTrack::bUseDownSampling) { const double SecondsPerPixel = 1.0 / Viewport.GetScaleX(); Timeline.EnumerateEventsDownSampled(Viewport.GetStartTime(), Viewport.GetEndTime(), SecondsPerPixel, [this, &Builder, &TimingProfilerProvider, &TimerReader] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { AddTimingEventToBuilder(Builder, StartTime, EndTime, Depth, Event.TimerIndex, Timer, TimingProfilerProvider, TimerReader); } else { Builder.AddEvent(StartTime, EndTime, Depth, 0xFF000000, [&Event](float) { return FString::Printf(TEXT("[%u]"), Event.TimerIndex); }); } return TraceServices::EEventEnumerate::Continue; } ); } else { Timeline.EnumerateEvents(Viewport.GetStartTime(), Viewport.GetEndTime(), [this, &Builder, &TimingProfilerProvider, &TimerReader] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { AddTimingEventToBuilder(Builder, StartTime, EndTime, Depth, Event.TimerIndex, Timer, TimingProfilerProvider, TimerReader); } else { Builder.AddEvent(StartTime, EndTime, Depth, 0xFF000000, [&Event](float) { return FString::Printf(TEXT("[%u]"), Event.TimerIndex); }); } return TraceServices::EEventEnumerate::Continue; } ); } } )
```

<a id="sym-978338"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildDrawState::__anon7dab221a0402::__anon7dab221a0502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 702 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildDrawState::__anon7dab221a0402::__anon7dab221a0502(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 702–742

```
700 Захват лямбды — [this, &Builder, &Viewport, &TimingProfilerProvider, &TimerReader]
703 Если (FTimingEventsTrack::bUseDownSampling)
705   Объявляет — const double SecondsPerPixel = 1.0 / Viewport.GetScaleX();
706   Вызывает Timeline.EnumerateEventsDownSampled(Viewport.GetStartTime(), Viewport.GetEndTime(), SecondsPerPixel, [this, &Builder, &TimingProfilerProvider, &TimerReader] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { AddTimingEventToBuilder(Builder, StartTime, EndTime, Depth, Event.TimerIndex, Timer, TimingProfilerProvider, TimerReader); } else { Builder.AddEvent(StartTime, EndTime, Depth, 0xFF000000, [&Event](float) { return FString::Printf(TEXT("[%u]"), Event.TimerIndex); }); } return TraceServices::EEventEnumerate::Continue; } )
723 Иначе
725   Вызывает Timeline.EnumerateEvents(Viewport.GetStartTime(), Viewport.GetEndTime(), [this, &Builder, &TimingProfilerProvider, &TimerReader] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { AddTimingEventToBuilder(Builder, StartTime, EndTime, Depth, Event.TimerIndex, Timer, TimingProfilerProvider, TimerReader); } else { Builder.AddEvent(StartTime, EndTime, Depth, 0xFF000000, [&Event](float) { return FString::Printf(TEXT("[%u]"), Event.TimerIndex); }); } return TraceServices::EEventEnumerate::Continue; } )
```

<a id="sym-978339"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildDrawState::__anon7dab221a0402::__anon7dab221a0502::__anon7dab221a0602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 709 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildDrawState::__anon7dab221a0402::__anon7dab221a0502::__anon7dab221a0602(double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event)
```

Лямбда AST · строки 709–720

```
707 Захват лямбды — [this, &Builder, &TimingProfilerProvider, &TimerReader]
710 Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex);
711 Если (ensure(Timer != nullptr))
713   Вызывает AddTimingEventToBuilder(Builder, StartTime, EndTime, Depth, Event.TimerIndex, Timer, TimingProfilerProvider, TimerReader)
715 Иначе
717   Вызывает Builder.AddEvent(StartTime, EndTime, Depth, 0xFF000000, [&Event](float) { return FString::Printf(TEXT("[%u]"), Event.TimerIndex); })
719 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-978340"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildDrawState::__anon7dab221a0402::__anon7dab221a0502::__anon7dab221a0602::__anon7dab221a0702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 717 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildDrawState::__anon7dab221a0402::__anon7dab221a0502::__anon7dab221a0602::__anon7dab221a0702(float)
```

Лямбда AST · строки 717–717

```
717 Захват лямбды — [&Event]
717 Возвращает FString::Printf(TEXT("[%u]"), Event.TimerIndex)
```

<a id="sym-978341"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildDrawState::__anon7dab221a0402::__anon7dab221a0502::__anon7dab221a0802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 728 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildDrawState::__anon7dab221a0402::__anon7dab221a0502::__anon7dab221a0802(double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event)
```

Лямбда AST · строки 728–739

```
726 Захват лямбды — [this, &Builder, &TimingProfilerProvider, &TimerReader]
729 Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex);
730 Если (ensure(Timer != nullptr))
732   Вызывает AddTimingEventToBuilder(Builder, StartTime, EndTime, Depth, Event.TimerIndex, Timer, TimingProfilerProvider, TimerReader)
734 Иначе
736   Вызывает Builder.AddEvent(StartTime, EndTime, Depth, 0xFF000000, [&Event](float) { return FString::Printf(TEXT("[%u]"), Event.TimerIndex); })
738 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-978342"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildDrawState::__anon7dab221a0402::__anon7dab221a0502::__anon7dab221a0802::__anon7dab221a0902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 736 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildDrawState::__anon7dab221a0402::__anon7dab221a0502::__anon7dab221a0802::__anon7dab221a0902(float)
```

Лямбда AST · строки 736–736

```
736 Захват лямбды — [&Event]
736 Возвращает FString::Printf(TEXT("[%u]"), Event.TimerIndex)
```

<a id="sym-978343"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 750 · function

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 750–968

```
752 Операция — struct FPendingEventInfo { double StartTime; double EndTime; uint32 Depth; uint32 TimerIndex; }
760 Объявляет — const TSharedPtr<ITimingEventFilter> EventFilterPtr = Context.GetEventFilter();
761 Если (EventFilterPtr.IsValid() && EventFilterPtr->FilterTrack(*this))
763   Объявляет — bool bFilterOnlyByEventType = false;
764   Объявляет — uint64 FilterEventType = 0;
765   Если (EventFilterPtr->Is<FTimingEventFilterByEventType>())
767     Записывает в bFilterOnlyByEventType значение true
768     Объявляет — const FTimingEventFilterByEventType& EventFilter = EventFilterPtr->As<FTimingEventFilterByEventType>();
769     Записывает в FilterEventType значение EventFilter.GetEventType()
772   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
774   Вызывает ReadTimers( [this, &Builder, &EventFilterPtr, bFilterOnlyByEventType, FilterEventType, &Viewport] (const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader) { if (bFilterOnlyByEventType) { //TODO: Add a setting to switch this on/off #if 1 { ReadTimeline( [this, &Builder, FilterEventType, &Viewport, &TimingProfilerProvider, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { TArray<TArray<FPendingEventInfo>> FilteredEvents; TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params; Params.IntervalStart = Viewport.GetStartTime(); Params.IntervalEnd = Viewport.GetEndTime(); Params.Resolution = 0.0; Params.SetupCallback = [&FilteredEvents](uint32 NumTasks) { FilteredEvents.AddDefaulted(NumTasks); }; Params.EventRangeCallback = [this, &Builder, FilterEventType, &TimerReader, &FilteredEvents] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { if (Timer->Id == FilterEventType) { FPendingEventInfo TimelineEvent; TimelineEvent.StartTime = StartTime; TimelineEvent.EndTime = EndTime; TimelineEvent.Depth = Depth; TimelineEvent.TimerIndex = Event.TimerIndex; FilteredEvents[TaskIndex].Add(TimelineEvent); } } return TraceServices::EEventEnumerate::Continue; }; // Note: Enumerating events for filtering should not use downsampling. Timeline.EnumerateEventsDownSampledAsync(Params); for (TArray<FPendingEventInfo>& Array : FilteredEvents) { for (FPendingEventInfo& TimelineEvent : Array) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimelineEvent.TimerIndex); AddTimingEventToBuilder(Builder, TimelineEvent.StartTime, TimelineEvent.EndTime, TimelineEvent.Depth, TimelineEvent.TimerIndex, Timer, TimingProfilerProvider, TimerReader); } } }); // ReadTimeline } #else { ReadTimeline( [this, &Builder, FilterEventType, &Viewport, &TimingProfilerProvider, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { // Note: Enumerating events for filtering should not use downsampling. Timeline.EnumerateEventsDownSampled(Viewport.GetStartTime(), Viewport.GetEndTime(), 0, [this, &Builder, FilterEventType, &TimingProfilerProvider, &TimerReader] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { if (Timer->Id == FilterEventType) { AddTimingEventToBuilder(Builder, StartTime, EndTime, Depth, Event.TimerIndex, Timer, TimingProfilerProvider, TimerReader); } } return TraceServices::EEventEnumerate::Continue; } ); } ); // ReadTimeline } #endif } else // generic filter { ReadTimeline( [this, &Builder, &EventFilterPtr, &Viewport, &TimingProfilerProvider, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { // Note: Enumerating events for filtering should not use downsampling. //const double SecondsPerPixel = 1.0 / Viewport.GetScaleX(); //Timeline.EnumerateEventsDownSampled(Viewport.GetStartTime(), Viewport.GetEndTime(), SecondsPerPixel, Timeline.EnumerateEvents(Viewport.GetStartTime(), Viewport.GetEndTime(), [this, &Builder, &EventFilterPtr, &TimingProfilerProvider, &TimerReader] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { FThreadTrackEvent TimingEvent(SharedThis(this), StartTime, EndTime, Depth); TimingEvent.SetTimerId(Timer->Id); TimingEvent.SetTimerIndex(Event.TimerIndex); if (EventFilterPtr->FilterEvent(TimingEvent)) { AddTimingEventToBuilder(Builder, StartTime, EndTime, Depth, Event.TimerIndex, Timer, TimingProfilerProvider, TimerReader); } } return TraceServices::EEventEnumerate::Continue; } ); } ); // ReadTimeline } } )
893 Если (HasCustomFilter())
895   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
897   Вызывает ReadTimers( [this, &Builder, &Viewport] (const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader) { ReadTimeline( [this, &Builder, &Viewport, &TimingProfilerProvider, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { TArray<TArray<FPendingEventInfo>> FilteredEvents; TArray<FThreadTimingTrackFilterContext> FilterContexts; TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params; constexpr uint32 LargeTimelineThreshold = 50 * 1000 * 1000; if (Timeline.GetEventCount() > LargeTimelineThreshold) { if (FilterConfigurator->IsKeyUsed(static_cast<int32>(EFilterField::Metadata))) { Params.MaxOccupancy = 0.75f; // This filter can be slow so reduce occupancy to avoid starvation. } } Params.IntervalStart = Viewport.GetStartTime(); Params.IntervalEnd = Viewport.GetEndTime(); // Note: Enumerating events for filtering should not use downsampling. Params.Resolution = 0.0; Params.SetupCallback = [this, &FilteredEvents, &FilterContexts, &TimerReader] (uint32 NumTasks) { FilteredEvents.AddDefaulted(NumTasks); FilterContexts.Reserve(NumTasks); for (uint32 TaskIndex = 0; TaskIndex < NumTasks; ++TaskIndex) { FThreadTimingTrackFilterContext& FilterContext = FilterContexts.Add_GetRef(FThreadTimingTrackFilterContext(*this)); FilterContext.SetTimerReader(TimerReader); } }; Params.EventRangeCallback = [this, &Builder, &FilteredEvents, &FilterContexts] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { FThreadTimingTrackFilterContext& FilterContext = FilterContexts[TaskIndex]; FilterContext.SetEvent(StartTime, EndTime, Depth, Event); if (FilterConfigurator->ApplyFilters(FilterContext)) { FPendingEventInfo TimelineEvent; TimelineEvent.StartTime = StartTime; TimelineEvent.EndTime = EndTime; TimelineEvent.Depth = Depth; TimelineEvent.TimerIndex = Event.TimerIndex; FilteredEvents[TaskIndex].Add(TimelineEvent); } return TraceServices::EEventEnumerate::Continue; }; Timeline.EnumerateEventsDownSampledAsync(Params); for (TArray<FPendingEventInfo>& Array : FilteredEvents) { for (FPendingEventInfo& TimelineEvent : Array) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimelineEvent.TimerIndex); AddTimingEventToBuilder(Builder, TimelineEvent.StartTime, TimelineEvent.EndTime, TimelineEvent.Depth, TimelineEvent.TimerIndex, Timer, TimingProfilerProvider, TimerReader); } } } ); // ReadTimeline } )
```

<a id="sym-978344"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a0a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 777 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a0a02(const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader)
```

Лямбда AST · строки 777–889

```
775 Захват лямбды — [this, &Builder, &EventFilterPtr, bFilterOnlyByEventType, FilterEventType, &Viewport]
778 Если (bFilterOnlyByEventType)
781   Ветка препроцессора — #if 1
783     Вызывает ReadTimeline( [this, &Builder, FilterEventType, &Viewport, &TimingProfilerProvider, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { TArray<TArray<FPendingEventInfo>> FilteredEvents; TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params; Params.IntervalStart = Viewport.GetStartTime(); Params.IntervalEnd = Viewport.GetEndTime(); Params.Resolution = 0.0; Params.SetupCallback = [&FilteredEvents](uint32 NumTasks) { FilteredEvents.AddDefaulted(NumTasks); }; Params.EventRangeCallback = [this, &Builder, FilterEventType, &TimerReader, &FilteredEvents] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { if (Timer->Id == FilterEventType) { FPendingEventInfo TimelineEvent; TimelineEvent.StartTime = StartTime; TimelineEvent.EndTime = EndTime; TimelineEvent.Depth = Depth; TimelineEvent.TimerIndex = Event.TimerIndex; FilteredEvents[TaskIndex].Add(TimelineEvent); } } return TraceServices::EEventEnumerate::Continue; }; // Note: Enumerating events for filtering should not use downsampling. Timeline.EnumerateEventsDownSampledAsync(Params); for (TArray<FPendingEventInfo>& Array : FilteredEvents) { for (FPendingEventInfo& TimelineEvent : Array) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimelineEvent.TimerIndex); AddTimingEventToBuilder(Builder, TimelineEvent.StartTime, TimelineEvent.EndTime, TimelineEvent.Depth, TimelineEvent.TimerIndex, Timer, TimingProfilerProvider, TimerReader); } } })
831     Ветка препроцессора — #else
833       Вызывает ReadTimeline( [this, &Builder, FilterEventType, &Viewport, &TimingProfilerProvider, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { // Note: Enumerating events for filtering should not use downsampling. Timeline.EnumerateEventsDownSampled(Viewport.GetStartTime(), Viewport.GetEndTime(), 0, [this, &Builder, FilterEventType, &TimingProfilerProvider, &TimerReader] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { if (Timer->Id == FilterEventType) { AddTimingEventToBuilder(Builder, StartTime, EndTime, Depth, Event.TimerIndex, Timer, TimingProfilerProvider, TimerReader); } } return TraceServices::EEventEnumerate::Continue; } ); } )
858 Иначе
860   Вызывает ReadTimeline( [this, &Builder, &EventFilterPtr, &Viewport, &TimingProfilerProvider, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { // Note: Enumerating events for filtering should not use downsampling. //const double SecondsPerPixel = 1.0 / Viewport.GetScaleX(); //Timeline.EnumerateEventsDownSampled(Viewport.GetStartTime(), Viewport.GetEndTime(), SecondsPerPixel, Timeline.EnumerateEvents(Viewport.GetStartTime(), Viewport.GetEndTime(), [this, &Builder, &EventFilterPtr, &TimingProfilerProvider, &TimerReader] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { FThreadTrackEvent TimingEvent(SharedThis(this), StartTime, EndTime, Depth); TimingEvent.SetTimerId(Timer->Id); TimingEvent.SetTimerIndex(Event.TimerIndex); if (EventFilterPtr->FilterEvent(TimingEvent)) { AddTimingEventToBuilder(Builder, StartTime, EndTime, Depth, Event.TimerIndex, Timer, TimingProfilerProvider, TimerReader); } } return TraceServices::EEventEnumerate::Continue; } ); } )
```

<a id="sym-978345"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a0a02::__anon7dab221a0b02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 786 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a0a02::__anon7dab221a0b02(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 786–829

```
784 Захват лямбды — [this, &Builder, FilterEventType, &Viewport, &TimingProfilerProvider, &TimerReader]
787 Объявляет — TArray<TArray<FPendingEventInfo>> FilteredEvents;
789 Объявляет — TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params;
790 Записывает в Params.IntervalStart значение Viewport.GetStartTime()
791 Записывает в Params.IntervalEnd значение Viewport.GetEndTime()
792 Записывает в Params.Resolution значение 0.0
793 Записывает в Params.SetupCallback значение [&FilteredEvents](uint32 NumTasks) { FilteredEvents.AddDefaulted(NumTasks); }
798 Записывает в Params.EventRangeCallback значение [this, &Builder, FilterEventType, &TimerReader, &FilteredEvents] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { if (Timer->Id == FilterEventType) { FPendingEventInfo TimelineEvent; TimelineEvent.StartTime = StartTime; TimelineEvent.EndTime = EndTime; TimelineEvent.Depth = Depth; TimelineEvent.TimerIndex = Event.TimerIndex; FilteredEvents[TaskIndex].Add(TimelineEvent); } } return TraceServices::EEventEnumerate::Continue; }
819 Вызывает Timeline.EnumerateEventsDownSampledAsync(Params)
821 Перебор — for (TArray<FPendingEventInfo>& Array : FilteredEvents)
823   Перебор — for (FPendingEventInfo& TimelineEvent : Array)
825     Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimelineEvent.TimerIndex);
826     Вызывает AddTimingEventToBuilder(Builder, TimelineEvent.StartTime, TimelineEvent.EndTime, TimelineEvent.Depth, TimelineEvent.TimerIndex, Timer, TimingProfilerProvider, TimerReader)
```

<a id="sym-978346"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a0a02::__anon7dab221a0b02::__anon7dab221a0c02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 795 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a0a02::__anon7dab221a0b02::__anon7dab221a0c02(uint32 NumTasks)
```

Лямбда AST · строки 795–797

```
794 Захват лямбды — [&FilteredEvents]
796 Вызывает FilteredEvents.AddDefaulted(NumTasks)
```

<a id="sym-978347"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a0a02::__anon7dab221a0b02::__anon7dab221a0d02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 801 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a0a02::__anon7dab221a0b02::__anon7dab221a0d02(double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex)
```

Лямбда AST · строки 801–816

```
799 Захват лямбды — [this, &Builder, FilterEventType, &TimerReader, &FilteredEvents]
802 Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex);
803 Если (ensure(Timer != nullptr))
805   Если (Timer->Id == FilterEventType)
807     Объявляет — FPendingEventInfo TimelineEvent;
808     Записывает в TimelineEvent.StartTime значение StartTime
809     Записывает в TimelineEvent.EndTime значение EndTime
810     Записывает в TimelineEvent.Depth значение Depth
811     Записывает в TimelineEvent.TimerIndex значение Event.TimerIndex
812     Вызывает FilteredEvents[TaskIndex].Add(TimelineEvent)
815 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-978348"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a0a02::__anon7dab221a0e02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 863 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a0a02::__anon7dab221a0e02(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 863–886

```
861 Захват лямбды — [this, &Builder, &EventFilterPtr, &Viewport, &TimingProfilerProvider, &TimerReader]
867 Вызывает Timeline.EnumerateEvents(Viewport.GetStartTime(), Viewport.GetEndTime(), [this, &Builder, &EventFilterPtr, &TimingProfilerProvider, &TimerReader] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { FThreadTrackEvent TimingEvent(SharedThis(this), StartTime, EndTime, Depth); TimingEvent.SetTimerId(Timer->Id); TimingEvent.SetTimerIndex(Event.TimerIndex); if (EventFilterPtr->FilterEvent(TimingEvent)) { AddTimingEventToBuilder(Builder, StartTime, EndTime, Depth, Event.TimerIndex, Timer, TimingProfilerProvider, TimerReader); } } return TraceServices::EEventEnumerate::Continue; } )
```

<a id="sym-978349"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a0a02::__anon7dab221a0e02::__anon7dab221a0f02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 870 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a0a02::__anon7dab221a0e02::__anon7dab221a0f02(double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event)
```

Лямбда AST · строки 870–884

```
868 Захват лямбды — [this, &Builder, &EventFilterPtr, &TimingProfilerProvider, &TimerReader]
871 Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex);
872 Если (ensure(Timer != nullptr))
874   Объявляет — FThreadTrackEvent TimingEvent(SharedThis(this), StartTime, EndTime, Depth);
875   Вызывает TimingEvent.SetTimerId(Timer->Id)
876   Вызывает TimingEvent.SetTimerIndex(Event.TimerIndex)
878   Если (EventFilterPtr->FilterEvent(TimingEvent))
880     Вызывает AddTimingEventToBuilder(Builder, StartTime, EndTime, Depth, Event.TimerIndex, Timer, TimingProfilerProvider, TimerReader)
883 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-978350"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a1002

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 900 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a1002(const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader)
```

Лямбда AST · строки 900–965

```
898 Захват лямбды — [this, &Builder, &Viewport]
901 Вызывает ReadTimeline( [this, &Builder, &Viewport, &TimingProfilerProvider, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { TArray<TArray<FPendingEventInfo>> FilteredEvents; TArray<FThreadTimingTrackFilterContext> FilterContexts; TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params; constexpr uint32 LargeTimelineThreshold = 50 * 1000 * 1000; if (Timeline.GetEventCount() > LargeTimelineThreshold) { if (FilterConfigurator->IsKeyUsed(static_cast<int32>(EFilterField::Metadata))) { Params.MaxOccupancy = 0.75f; // This filter can be slow so reduce occupancy to avoid starvation. } } Params.IntervalStart = Viewport.GetStartTime(); Params.IntervalEnd = Viewport.GetEndTime(); // Note: Enumerating events for filtering should not use downsampling. Params.Resolution = 0.0; Params.SetupCallback = [this, &FilteredEvents, &FilterContexts, &TimerReader] (uint32 NumTasks) { FilteredEvents.AddDefaulted(NumTasks); FilterContexts.Reserve(NumTasks); for (uint32 TaskIndex = 0; TaskIndex < NumTasks; ++TaskIndex) { FThreadTimingTrackFilterContext& FilterContext = FilterContexts.Add_GetRef(FThreadTimingTrackFilterContext(*this)); FilterContext.SetTimerReader(TimerReader); } }; Params.EventRangeCallback = [this, &Builder, &FilteredEvents, &FilterContexts] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { FThreadTimingTrackFilterContext& FilterContext = FilterContexts[TaskIndex]; FilterContext.SetEvent(StartTime, EndTime, Depth, Event); if (FilterConfigurator->ApplyFilters(FilterContext)) { FPendingEventInfo TimelineEvent; TimelineEvent.StartTime = StartTime; TimelineEvent.EndTime = EndTime; TimelineEvent.Depth = Depth; TimelineEvent.TimerIndex = Event.TimerIndex; FilteredEvents[TaskIndex].Add(TimelineEvent); } return TraceServices::EEventEnumerate::Continue; }; Timeline.EnumerateEventsDownSampledAsync(Params); for (TArray<FPendingEventInfo>& Array : FilteredEvents) { for (FPendingEventInfo& TimelineEvent : Array) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimelineEvent.TimerIndex); AddTimingEventToBuilder(Builder, TimelineEvent.StartTime, TimelineEvent.EndTime, TimelineEvent.Depth, TimelineEvent.TimerIndex, Timer, TimingProfilerProvider, TimerReader); } } } )
```

<a id="sym-978351"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a1002::__anon7dab221a1102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 904 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a1002::__anon7dab221a1102(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 904–963

```
902 Захват лямбды — [this, &Builder, &Viewport, &TimingProfilerProvider, &TimerReader]
905 Объявляет — TArray<TArray<FPendingEventInfo>> FilteredEvents;
906 Объявляет — TArray<FThreadTimingTrackFilterContext> FilterContexts;
908 Объявляет — TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params;
909 Объявляет — constexpr uint32 LargeTimelineThreshold = 50 * 1000 * 1000;
910 Если (Timeline.GetEventCount() > LargeTimelineThreshold)
912   Если (FilterConfigurator->IsKeyUsed(static_cast<int32>(EFilterField::Metadata)))
914     Записывает в Params.MaxOccupancy значение 0.75f
918 Записывает в Params.IntervalStart значение Viewport.GetStartTime()
919 Записывает в Params.IntervalEnd значение Viewport.GetEndTime()
922 Записывает в Params.Resolution значение 0.0
923 Записывает в Params.SetupCallback значение [this, &FilteredEvents, &FilterContexts, &TimerReader] (uint32 NumTasks) { FilteredEvents.AddDefaulted(NumTasks); FilterContexts.Reserve(NumTasks); for (uint32 TaskIndex = 0; TaskIndex < NumTasks; ++TaskIndex) { FThreadTimingTrackFilterContext& FilterContext = FilterContexts.Add_GetRef(FThreadTimingTrackFilterContext(*this)); FilterContext.SetTimerReader(TimerReader); } }
935 Записывает в Params.EventRangeCallback значение [this, &Builder, &FilteredEvents, &FilterContexts] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { FThreadTimingTrackFilterContext& FilterContext = FilterContexts[TaskIndex]; FilterContext.SetEvent(StartTime, EndTime, Depth, Event); if (FilterConfigurator->ApplyFilters(FilterContext)) { FPendingEventInfo TimelineEvent; TimelineEvent.StartTime = StartTime; TimelineEvent.EndTime = EndTime; TimelineEvent.Depth = Depth; TimelineEvent.TimerIndex = Event.TimerIndex; FilteredEvents[TaskIndex].Add(TimelineEvent); } return TraceServices::EEventEnumerate::Continue; }
953 Вызывает Timeline.EnumerateEventsDownSampledAsync(Params)
955 Перебор — for (TArray<FPendingEventInfo>& Array : FilteredEvents)
957   Перебор — for (FPendingEventInfo& TimelineEvent : Array)
959     Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimelineEvent.TimerIndex);
960     Вызывает AddTimingEventToBuilder(Builder, TimelineEvent.StartTime, TimelineEvent.EndTime, TimelineEvent.Depth, TimelineEvent.TimerIndex, Timer, TimingProfilerProvider, TimerReader)
```

<a id="sym-978352"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a1002::__anon7dab221a1102::__anon7dab221a1202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 926 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a1002::__anon7dab221a1102::__anon7dab221a1202(uint32 NumTasks)
```

Лямбда AST · строки 926–934

```
924 Захват лямбды — [this, &FilteredEvents, &FilterContexts, &TimerReader]
927 Вызывает FilteredEvents.AddDefaulted(NumTasks)
928 Вызывает FilterContexts.Reserve(NumTasks)
929 Цикл — for (uint32 TaskIndex = 0; TaskIndex < NumTasks; ++TaskIndex)
931   Объявляет — FThreadTimingTrackFilterContext& FilterContext = FilterContexts.Add_GetRef(FThreadTimingTrackFilterContext(*this));
932   Вызывает FilterContext.SetTimerReader(TimerReader)
```

<a id="sym-978353"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a1002::__anon7dab221a1102::__anon7dab221a1302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 938 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState::__anon7dab221a1002::__anon7dab221a1102::__anon7dab221a1302(double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex)
```

Лямбда AST · строки 938–951

```
936 Захват лямбды — [this, &Builder, &FilteredEvents, &FilterContexts]
939 Объявляет — FThreadTimingTrackFilterContext& FilterContext = FilterContexts[TaskIndex];
940 Вызывает FilterContext.SetEvent(StartTime, EndTime, Depth, Event)
941 Если (FilterConfigurator->ApplyFilters(FilterContext))
943   Объявляет — FPendingEventInfo TimelineEvent;
944   Записывает в TimelineEvent.StartTime значение StartTime
945   Записывает в TimelineEvent.EndTime значение EndTime
946   Записывает в TimelineEvent.Depth значение Depth
947   Записывает в TimelineEvent.TimerIndex значение Event.TimerIndex
948   Вызывает FilteredEvents[TaskIndex].Add(TimelineEvent)
950 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-978354"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::PostDraw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 972 · function

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::PostDraw(const ITimingTrackDrawContext & Context) const
```

AST · строки 972–1019

```
974 Перебор — for (const TSharedRef<FBaseTimingTrack>& Track : GetChildTracks())
976   Вызывает Track->PostDraw(Context)
979 Объявляет — const TSharedPtr<const ITimingEvent> SelectedEventPtr = Context.GetSelectedEvent();
980 Если (SelectedEventPtr.IsValid() && SelectedEventPtr->CheckTrack(this) && SelectedEventPtr->Is<FThreadTrackEvent>())
984   Объявляет — const FThreadTrackEvent& SelectedEvent = SelectedEventPtr->As<FThreadTrackEvent>();
985   Объявляет — const ITimingViewDrawHelper& Helper = Context.GetHelper();
987   Вызывает ReadTimers( [this, &Context, &SelectedEvent, &Helper] (const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(SelectedEvent.GetTimerIndex()); if (Timer != nullptr) { FString TimerName(Timer->Name); const double SelectedEventDuration = SelectedEvent.GetDuration(); TStringBuilder<1024> StringBuilder; StringBuilder.Appendf(TEXT("  Incl.: %s"), *FormatTimeAuto(SelectedEventDuration, 2)); if (SelectedEventDuration != std::numeric_limits<double>::infinity()) { StringBuilder.Appendf(TEXT("   Excl.: %s"), *FormatTimeAuto(SelectedEvent.GetExclusiveTime(), 2)); } FString StatsText(StringBuilder.ToView()); if (Timer->File) { FString SourceFile = FPaths::GetCleanFilename(FString(Timer->File)); FString SourceFileAndLine = FString::Printf(TEXT("%s (%d)"), *SourceFile, Timer->Line); DrawSelectedEventInfoEx(StatsText, TimerName, SourceFileAndLine, Context.GetViewport(), Context.GetDrawContext(), Helper.GetWhiteBrush(), Helper.GetEventFont()); } else { DrawSelectedEventInfoEx(StatsText, TimerName, FString(), Context.GetViewport(), Context.GetDrawContext(), Helper.GetWhiteBrush(), Helper.GetEventFont()); } } } )
```

<a id="sym-978355"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::PostDraw::__anon7dab221a1402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 990 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::PostDraw::__anon7dab221a1402(const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader)
```

Лямбда AST · строки 990–1016

```
988 Захват лямбды — [this, &Context, &SelectedEvent, &Helper]
991 Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(SelectedEvent.GetTimerIndex());
992 Если (Timer != nullptr)
994   Объявляет — FString TimerName(Timer->Name);
996   Объявляет — const double SelectedEventDuration = SelectedEvent.GetDuration();
997   Объявляет — TStringBuilder<1024> StringBuilder;
998   Вызывает StringBuilder.Appendf(TEXT("  Incl.: %s"), *FormatTimeAuto(SelectedEventDuration, 2))
999   Если (SelectedEventDuration != std::numeric_limits<double>::infinity())
1001     Вызывает StringBuilder.Appendf(TEXT("   Excl.: %s"), *FormatTimeAuto(SelectedEvent.GetExclusiveTime(), 2))
1003   Объявляет — FString StatsText(StringBuilder.ToView());
1005   Если (Timer->File)
1007     Объявляет — FString SourceFile = FPaths::GetCleanFilename(FString(Timer->File));
1008     Объявляет — FString SourceFileAndLine = FString::Printf(TEXT("%s (%d)"), *SourceFile, Timer->Line);
1009     Вызывает DrawSelectedEventInfoEx(StatsText, TimerName, SourceFileAndLine, Context.GetViewport(), Context.GetDrawContext(), Helper.GetWhiteBrush(), Helper.GetEventFont())
1011   Иначе
1013     Вызывает DrawSelectedEventInfoEx(StatsText, TimerName, FString(), Context.GetViewport(), Context.GetDrawContext(), Helper.GetWhiteBrush(), Helper.GetEventFont())
```

<a id="sym-978356"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::InitTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1023 · function

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 1023–1179

```
1025 Если (!IsChildTrack())
1027   Вызывает InOutTooltip.ResetContent()
1030 Если (InTooltipEvent.CheckTrack(this) && InTooltipEvent.Is<FThreadTrackEvent>())
1032   Объявляет — const FThreadTrackEvent& TooltipEvent = InTooltipEvent.As<FThreadTrackEvent>();
1034   Объявляет — TSharedPtr<FThreadTrackEvent> ParentTimingEvent;
1035   Объявляет — TSharedPtr<FThreadTrackEvent> RootTimingEvent;
1036   Вызывает GetParentAndRoot(TooltipEvent, ParentTimingEvent, RootTimingEvent)
1038   Вызывает ReadTimers( [this, &InOutTooltip, &TooltipEvent, &ParentTimingEvent, &RootTimingEvent] (const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader) { // Add the timer name. const uint32 TimerIndex = TooltipEvent.GetTimerIndex(); const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimerIndex); const TCHAR* TimerName = (Timer != nullptr) ? Timer->Name : TEXT("N/A"); InOutTooltip.AddTitle(TimerName); TArrayView<const uint8> Metadata; const TraceServices::FMetadataSpec* MetadataSpec = nullptr; if (int32(TimerIndex) < 0) // has metadata? //-V547 { Metadata = TimerReader.GetMetadata(TimerIndex); if (Timer && Timer->HasValidMetadataSpecId()) { MetadataSpec = TimingProfilerProvider.GetMetadataSpec(Timer->MetadataSpecId); } #if 0 // for debugging // Add the full timer name (i.e. with formatting/metadata). FString TimerNameEx = TimerName; if (MetadataSpec) { AppendMetadataToString(TimerNameEx, MetadataSpec->Format, Metadata); } else { AppendMetadataToString(TimerNameEx, Metadata); } InOutTooltip.AddTitle(TimerNameEx, FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)); #endif } double SessionDuration = std::numeric_limits<double>::lowest(); TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession(); if (Session.IsValid()) { TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get()); SessionDuration = Session->GetDurationSeconds(); } double TooltipEventDuration = TooltipEvent.GetDuration(); const bool bIsInfinite = (TooltipEventDuration == std::numeric_limits<double>::infinity()); if (bIsInfinite) { TooltipEventDuration = SessionDuration - TooltipEvent.GetStartTime(); } if (TooltipEvent.GetDepth() > 0 && ParentTimingEvent.IsValid() && ParentTimingEvent->GetDuration() > 0.0) { double ParentTimingEventDuration = ParentTimingEvent->GetDuration(); if (ParentTimingEventDuration == std::numeric_limits<double>::infinity()) { ParentTimingEventDuration = SessionDuration - ParentTimingEvent->GetStartTime(); } if (ParentTimingEventDuration > 0.0) { const TraceServices::FTimingProfilerTimer* ParentTimer = TimerReader.GetTimer(ParentTimingEvent->GetTimerIndex()); const TCHAR* ParentTimerName = (ParentTimer != nullptr) ? ParentTimer->Name : TEXT("N/A"); FNumberFormattingOptions FormattingOptions; FormattingOptions.MaximumFractionalDigits = 2; const FString ValueStr = FString::Printf(TEXT("%s %s"), *FText::AsPercent(TooltipEventDuration / ParentTimingEventDuration, &FormattingOptions).ToString(), ParentTimerName); InOutTooltip.AddNameValueTextLine(TEXTVIEW("% of Parent:"), ValueStr); } } if (TooltipEvent.GetDepth() > 1 && RootTimingEvent.IsValid() && RootTimingEvent->GetDuration() > 0.0) { double RootTimingEventDuration = RootTimingEvent->GetDuration(); if (RootTimingEventDuration == std::numeric_limits<double>::infinity()) { RootTimingEventDuration = SessionDuration - RootTimingEvent->GetStartTime(); } if (RootTimingEventDuration > 0.0) { const TraceServices::FTimingProfilerTimer* RootTimer = TimerReader.GetTimer(RootTimingEvent->GetTimerIndex()); const TCHAR* RootTimerName = (RootTimer != nullptr) ? RootTimer->Name : TEXT("N/A"); FNumberFormattingOptions FormattingOptions; FormattingOptions.MaximumFractionalDigits = 2; const FString ValueStr = FString::Printf(TEXT("%s %s"), *FText::AsPercent(TooltipEventDuration / RootTimingEventDuration, &FormattingOptions).ToString(), RootTimerName); InOutTooltip.AddNameValueTextLine(TEXTVIEW("% of Root:"), ValueStr); } } { FString InclusiveTimeValue = FormatTimeAuto(TooltipEventDuration, 2); if (bIsInfinite) { InclusiveTimeValue = FString::Printf(TEXT("\u221E (%s)"), *InclusiveTimeValue); } InOutTooltip.AddNameValueTextLine(TEXTVIEW("Inclusive Time:"), InclusiveTimeValue); } if (TooltipEventDuration > 0.0 && !bIsInfinite) { const double ExclusiveTimePercent = TooltipEvent.GetExclusiveTime() / TooltipEventDuration; FNumberFormattingOptions FormattingOptions; FormattingOptions.MaximumFractionalDigits = 2; const FString ExclStr = FString::Printf(TEXT("%s (%s)"), *FormatTimeAuto(TooltipEvent.GetExclusiveTime(), 2), *FText::AsPercent(ExclusiveTimePercent, &FormattingOptions).ToString()); InOutTooltip.AddNameValueTextLine(TEXTVIEW("Exclusive Time:"), ExclStr); } InOutTooltip.AddNameValueTextLine(TEXTVIEW("Depth:"), FString::Printf(TEXT("%d"), TooltipEvent.GetDepth())); // Add detailed metadata. if (int32(TimerIndex) < 0) // has metadata? //-V547 { AppendMetadataToTooltip(InOutTooltip, MetadataSpec, Metadata); } if (Session.IsValid()) { PostInitTooltip(InOutTooltip, TooltipEvent, *Session.Get(), TimerName); } // Append user-annotation info if the hovered event has a matching event-anchored annotation. if (FUserAnnotationsTimingViewExtender* AnnotationExt = FTimingProfilerManager::Get()->GetUserAnnotationsExtender()) { const FString AnnotationTimerName = (Timer && Timer->Name) ? FString(Timer->Name) : FString(); AnnotationExt->AppendEventAnnotationsToTooltip(InOutTooltip, GetName(), AnnotationTimerName, TooltipEvent.GetStartTime(), TooltipEvent.GetEndTime()); } } )
1170 Иначе
1172   Перебор — for (const TSharedRef<FBaseTimingTrack>& Track : GetChildTracks())
1174     Вызывает Track->InitTooltip(InOutTooltip, InTooltipEvent)
1178 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-978357"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::InitTooltip::__anon7dab221a1502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1041 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::InitTooltip::__anon7dab221a1502(const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader)
```

Лямбда AST · строки 1041–1167

```
1039 Захват лямбды — [this, &InOutTooltip, &TooltipEvent, &ParentTimingEvent, &RootTimingEvent]
1043 Объявляет — const uint32 TimerIndex = TooltipEvent.GetTimerIndex();
1044 Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimerIndex);
1045 Объявляет — const TCHAR* TimerName = (Timer != nullptr) ? Timer->Name : TEXT("N/A");
1046 Вызывает InOutTooltip.AddTitle(TimerName)
1048 Объявляет — TArrayView<const uint8> Metadata;
1049 Объявляет — const TraceServices::FMetadataSpec* MetadataSpec = nullptr;
1050 Если (int32(TimerIndex) < 0)
1052   Записывает в Metadata значение TimerReader.GetMetadata(TimerIndex)
1053   Если (Timer && Timer->HasValidMetadataSpecId())
1055     Записывает в MetadataSpec значение TimingProfilerProvider.GetMetadataSpec(Timer->MetadataSpecId)
1058   Ветка препроцессора — #if 0 // for debugging
1060     Объявляет — FString TimerNameEx = TimerName;
1061     Если (MetadataSpec)
1063       Вызывает AppendMetadataToString(TimerNameEx, MetadataSpec->Format, Metadata)
1065     Иначе
1067       Вызывает AppendMetadataToString(TimerNameEx, Metadata)
1069     Вызывает InOutTooltip.AddTitle(TimerNameEx, FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
1073 Объявляет — double SessionDuration = std::numeric_limits<double>::lowest();
1074 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1075 Если (Session.IsValid())
1077   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1078   Записывает в SessionDuration значение Session->GetDurationSeconds()
1081 Объявляет — double TooltipEventDuration = TooltipEvent.GetDuration();
1082 Объявляет — const bool bIsInfinite = (TooltipEventDuration == std::numeric_limits<double>::infinity());
1083 Если (bIsInfinite)
1085   Записывает в TooltipEventDuration значение SessionDuration - TooltipEvent.GetStartTime()
1088 Если (TooltipEvent.GetDepth() > 0 && ParentTimingEvent.IsValid() && ParentTimingEvent->GetDuration() > 0.0)
1092   Объявляет — double ParentTimingEventDuration = ParentTimingEvent->GetDuration();
1093   Если (ParentTimingEventDuration == std::numeric_limits<double>::infinity())
1095     Записывает в ParentTimingEventDuration значение SessionDuration - ParentTimingEvent->GetStartTime()
1097   Если (ParentTimingEventDuration > 0.0)
1099     Объявляет — const TraceServices::FTimingProfilerTimer* ParentTimer = TimerReader.GetTimer(ParentTimingEvent->GetTimerIndex());
1100     Объявляет — const TCHAR* ParentTimerName = (ParentTimer != nullptr) ? ParentTimer->Name : TEXT("N/A");
1101     Объявляет — FNumberFormattingOptions FormattingOptions;
1102     Записывает в FormattingOptions.MaximumFractionalDigits значение 2
1103     Объявляет — const FString ValueStr = FString::Printf(TEXT("%s %s"), *FText::AsPercent(TooltipEventDuration / ParentTimingEventDuration, &FormattingOptions).ToString(), ParentTimerName);
1104     Вызывает InOutTooltip.AddNameValueTextLine(TEXTVIEW("% of Parent:"), ValueStr)
1108 Если (TooltipEvent.GetDepth() > 1 && RootTimingEvent.IsValid() && RootTimingEvent->GetDuration() > 0.0)
1112   Объявляет — double RootTimingEventDuration = RootTimingEvent->GetDuration();
1113   Если (RootTimingEventDuration == std::numeric_limits<double>::infinity())
1115     Записывает в RootTimingEventDuration значение SessionDuration - RootTimingEvent->GetStartTime()
1117   Если (RootTimingEventDuration > 0.0)
1119     Объявляет — const TraceServices::FTimingProfilerTimer* RootTimer = TimerReader.GetTimer(RootTimingEvent->GetTimerIndex());
1120     Объявляет — const TCHAR* RootTimerName = (RootTimer != nullptr) ? RootTimer->Name : TEXT("N/A");
1121     Объявляет — FNumberFormattingOptions FormattingOptions;
1122     Записывает в FormattingOptions.MaximumFractionalDigits значение 2
1123     Объявляет — const FString ValueStr = FString::Printf(TEXT("%s %s"), *FText::AsPercent(TooltipEventDuration / RootTimingEventDuration, &FormattingOptions).ToString(), RootTimerName);
1124     Вызывает InOutTooltip.AddNameValueTextLine(TEXTVIEW("% of Root:"), ValueStr)
1129 Объявляет — FString InclusiveTimeValue = FormatTimeAuto(TooltipEventDuration, 2);
1130 Если (bIsInfinite)
1132   Записывает в InclusiveTimeValue значение FString::Printf(TEXT("\u221E (%s)"), *InclusiveTimeValue)
1134 Вызывает InOutTooltip.AddNameValueTextLine(TEXTVIEW("Inclusive Time:"), InclusiveTimeValue)
1137 Если (TooltipEventDuration > 0.0 && !bIsInfinite)
1139   Объявляет — const double ExclusiveTimePercent = TooltipEvent.GetExclusiveTime() / TooltipEventDuration;
1140   Объявляет — FNumberFormattingOptions FormattingOptions;
1141   Записывает в FormattingOptions.MaximumFractionalDigits значение 2
1142   Объявляет — const FString ExclStr = FString::Printf(TEXT("%s (%s)"), *FormatTimeAuto(TooltipEvent.GetExclusiveTime(), 2), *FText::AsPercent(ExclusiveTimePercent, &FormattingOptions).ToString());
1143   Вызывает InOutTooltip.AddNameValueTextLine(TEXTVIEW("Exclusive Time:"), ExclStr)
1146 Вызывает InOutTooltip.AddNameValueTextLine(TEXTVIEW("Depth:"), FString::Printf(TEXT("%d"), TooltipEvent.GetDepth()))
1149 Если (int32(TimerIndex) < 0)
1151   Вызывает AppendMetadataToTooltip(InOutTooltip, MetadataSpec, Metadata)
1154 Если (Session.IsValid())
1156   Вызывает PostInitTooltip(InOutTooltip, TooltipEvent, *Session.Get(), TimerName)
1160 Если (FUserAnnotationsTimingViewExtender* AnnotationExt = FTimingProfilerManager::Get()->GetUserAnnotationsExtender())
1163   Объявляет — const FString AnnotationTimerName = (Timer && Timer->Name) ? FString(Timer->Name) : FString();
1164   Вызывает AnnotationExt->AppendEventAnnotationsToTooltip(InOutTooltip, GetName(), AnnotationTimerName, TooltipEvent.GetStartTime(), TooltipEvent.GetEndTime())
```

<a id="sym-978358"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetParentAndRoot

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1183 · function

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetParentAndRoot(const FThreadTrackEvent & TimingEvent,TSharedPtr<FThreadTrackEvent> & OutParentTimingEvent,TSharedPtr<FThreadTrackEvent> & OutRootTimingEvent) const
```

AST · строки 1183–1204

```
1185 Если (TimingEvent.GetDepth() > 0)
1187   Вызывает ReadTimeline( [this, &TimingEvent, &OutParentTimingEvent, &OutRootTimingEvent] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { const double Time = (TimingEvent.GetStartTime() + TimingEvent.GetEndTime()) / 2; TimelineEventInfo EventInfo; if (Timeline.GetEventInfo(Time, 0, TimingEvent.GetDepth() - 1, EventInfo)) { OutParentTimingEvent = CreateEvent(EventInfo, TimingEvent.GetTrack(), TimingEvent.GetDepth() - 1); } if (Timeline.GetEventInfo(Time, 0, 0, EventInfo)) { OutRootTimingEvent = CreateEvent(EventInfo, TimingEvent.GetTrack(), 0); } } )
```

<a id="sym-978359"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetParentAndRoot::__anon7dab221a1602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1190 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetParentAndRoot::__anon7dab221a1602(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 1190–1201

```
1188 Захват лямбды — [this, &TimingEvent, &OutParentTimingEvent, &OutRootTimingEvent]
1191 Объявляет — const double Time = (TimingEvent.GetStartTime() + TimingEvent.GetEndTime()) / 2;
1192 Объявляет — TimelineEventInfo EventInfo;
1193 Если (Timeline.GetEventInfo(Time, 0, TimingEvent.GetDepth() - 1, EventInfo))
1195   Записывает в OutParentTimingEvent значение CreateEvent(EventInfo, TimingEvent.GetTrack(), TimingEvent.GetDepth() - 1)
1197 Если (Timeline.GetEventInfo(Time, 0, 0, EventInfo))
1199   Записывает в OutRootTimingEvent значение CreateEvent(EventInfo, TimingEvent.GetTrack(), 0)
```

<a id="sym-978360"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1208 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetEvent(float InPosX,float InPosY,const FTimingTrackViewport & Viewport) const
```

AST · строки 1208–1266

```
1210 Объявляет — TSharedPtr<FThreadTrackEvent> TimingEvent;
1212 Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
1214 Объявляет — float TopLaneY = GetPosY() + Layout.TimelineDY;
1215 Объявляет — float TrackLanesHeight = GetHeight();
1217 Перебор — for (const TSharedRef<FBaseTimingTrack>& Track : GetChildTracks())
1219   Объявляет — float HeaderDY = InPosY - Track->GetPosY();
1220   Объявляет — float TrackHeightWithPadding = Track->GetHeight() + Layout.ChildTimelineDY;
1221   Если (HeaderDY >= 0.0f && HeaderDY < TrackHeightWithPadding)
1223     Возвращает Track->GetEvent(InPosX, InPosY, Viewport)
1226   Обновляет TopLaneY операцией += с TrackHeightWithPadding
1227   Обновляет TrackLanesHeight операцией -= с TrackHeightWithPadding
1230 Объявляет — const float DY = InPosY - TopLaneY;
1233 Если (DY >= 0 && DY < TrackLanesHeight)
1235   Объявляет — const int32 Depth = static_cast<int32>(DY / (Layout.EventH + Layout.EventDY));
1237   Объявляет — const double SecondsPerPixel = 1.0 / Viewport.GetScaleX();
1239   Объявляет — const double EventTime = Viewport.SlateUnitsToTime(InPosX);
1241   Объявляет — double SessionDuration = std::numeric_limits<double>::lowest();
1242   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1243   Если (Session.IsValid())
1245     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1246     Записывает в SessionDuration значение Session->GetDurationSeconds()
1249   Если (EventTime <= SessionDuration)
1251     Вызывает ReadTimeline( [this, &EventTime, &Depth, &TimingEvent, &SecondsPerPixel] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { TimelineEventInfo EventInfo; if (Timeline.GetEventInfo(EventTime, 2 * SecondsPerPixel, Depth, EventInfo)) { TimingEvent = CreateEvent(EventInfo, SharedThis(this), Depth); } } )
1265 Возвращает TimingEvent
```

<a id="sym-978361"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetEvent::__anon7dab221a1702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1254 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetEvent::__anon7dab221a1702(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 1254–1260

```
1252 Захват лямбды — [this, &EventTime, &Depth, &TimingEvent, &SecondsPerPixel]
1255 Объявляет — TimelineEventInfo EventInfo;
1256 Если (Timeline.GetEventInfo(EventTime, 2 * SecondsPerPixel, Depth, EventInfo))
1258   Записывает в TimingEvent значение CreateEvent(EventInfo, SharedThis(this), Depth)
```

<a id="sym-978362"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::SearchEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1270 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FThreadTimingTrackImpl::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 1270–1290

```
1272 Объявляет — TSharedPtr<FThreadTrackEvent> FoundEvent;
1274 Вызывает FindTimingProfilerEvent(InSearchParameters, [this, &FoundEvent] (double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FTimingProfilerEvent& InFoundEvent) { FoundEvent = MakeShared<FThreadTrackEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth); FoundEvent->SetTimerIndex(InFoundEvent.TimerIndex); uint32 TimerId = 0; bool bIsValidTimerId = TimerIndexToTimerId(InFoundEvent.TimerIndex, TimerId); if (bIsValidTimerId) { FoundEvent->SetTimerId(TimerId); } })
1289 Возвращает FoundEvent
```

<a id="sym-978363"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::SearchEvent::__anon7dab221a1802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1277 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::SearchEvent::__anon7dab221a1802(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FTimingProfilerEvent& InFoundEvent)
```

Лямбда AST · строки 1277–1287

```
1275 Захват лямбды — [this, &FoundEvent]
1278 Записывает в FoundEvent значение MakeShared<FThreadTrackEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth)
1279 Вызывает FoundEvent->SetTimerIndex(InFoundEvent.TimerIndex)
1281 Объявляет — uint32 TimerId = 0;
1282 Объявляет — bool bIsValidTimerId = TimerIndexToTimerId(InFoundEvent.TimerIndex, TimerId);
1283 Если (bIsValidTimerId)
1285   Вызывает FoundEvent->SetTimerId(TimerId)
```

<a id="sym-978364"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::UpdateEventStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1294 · function

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::UpdateEventStats(ITimingEvent & InOutEvent) const
```

AST · строки 1294–1316

```
1296 Если (InOutEvent.CheckTrack(this) && InOutEvent.Is<FThreadTrackEvent>())
1298   Объявляет — FThreadTrackEvent& TrackEvent = InOutEvent.As<FThreadTrackEvent>();
1299   Если (!TrackEvent.IsExclusiveTimeComputed())
1301     Вызывает ReadTimeline( [&TrackEvent] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { TimelineEventInfo EventInfo; bool bIsFound = Timeline.GetEventInfo(TrackEvent.GetStartTime(), 0.0, TrackEvent.GetDepth(), EventInfo); if (bIsFound) { TrackEvent.SetExclusiveTime(EventInfo.ExclTime); TrackEvent.SetIsExclusiveTimeComputed(true); } } )
```

<a id="sym-978365"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::UpdateEventStats::__anon7dab221a1902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1304 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::UpdateEventStats::__anon7dab221a1902(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 1304–1312

```
1302 Захват лямбды — [&TrackEvent]
1305 Объявляет — TimelineEventInfo EventInfo;
1306 Объявляет — bool bIsFound = Timeline.GetEventInfo(TrackEvent.GetStartTime(), 0.0, TrackEvent.GetDepth(), EventInfo);
1307 Если (bIsFound)
1309   Вызывает TrackEvent.SetExclusiveTime(EventInfo.ExclTime)
1310   Вызывает TrackEvent.SetIsExclusiveTimeComputed(true)
```

<a id="sym-978366"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::OnEventSelected

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1320 · function

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::OnEventSelected(const ITimingEvent & InSelectedEvent) const
```

AST · строки 1320–1329

```
1322 Если (InSelectedEvent.CheckTrack(this) && InSelectedEvent.Is<FThreadTrackEvent>())
1324   Объявляет — const FThreadTrackEvent& TrackEvent = InSelectedEvent.As<FThreadTrackEvent>();
1327   Вызывает FTimingProfilerManager::Get()->SetSelectedTimer(TrackEvent.GetTimerId())
```

<a id="sym-978367"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::OnClipboardCopyEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1333 · function

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::OnClipboardCopyEvent(const ITimingEvent & InSelectedEvent) const
```

AST · строки 1333–1357

```
1335 Если (InSelectedEvent.CheckTrack(this) && InSelectedEvent.Is<FThreadTrackEvent>())
1337   Объявляет — const FThreadTrackEvent& TrackEvent = InSelectedEvent.As<FThreadTrackEvent>();
1339   Вызывает ReadTimers( [this, &TrackEvent] (const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader) { const TraceServices::FTimingProfilerTimer* TimerPtr = TimerReader.GetTimer(TrackEvent.GetTimerIndex()); if (TimerPtr) { FString EventName(TimerPtr->Name); AppendInfoToTimingEventDisplayName(EventName, TrackEvent.GetStartTime(), TrackEvent.GetEndTime(), TrackEvent.GetTimerIndex(), TimerPtr, TimingProfilerProvider, TimerReader); // Copy name of selected timing event to clipboard. FPlatformApplicationMisc::ClipboardCopy(*EventName); } } )
```

<a id="sym-978368"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::OnClipboardCopyEvent::__anon7dab221a1a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1342 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::OnClipboardCopyEvent::__anon7dab221a1a02(const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader)
```

Лямбда AST · строки 1342–1354

```
1340 Захват лямбды — [this, &TrackEvent]
1343 Объявляет — const TraceServices::FTimingProfilerTimer* TimerPtr = TimerReader.GetTimer(TrackEvent.GetTimerIndex());
1345 Если (TimerPtr)
1347   Объявляет — FString EventName(TimerPtr->Name);
1349   Вызывает AppendInfoToTimingEventDisplayName(EventName, TrackEvent.GetStartTime(), TrackEvent.GetEndTime(), TrackEvent.GetTimerIndex(), TimerPtr, TimingProfilerProvider, TimerReader)
1352   Вызывает FPlatformApplicationMisc::ClipboardCopy(*EventName)
```

<a id="sym-978369"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1361 · function

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1361–1393

```
1363 Если (GetGroupName() != nullptr)
1365   Вызывает MenuBuilder.BeginSection("CpuThread", LOCTEXT("ContextMenu_Section_CpuThread", "CPU Thread"))
1367   Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("CpuThreadGroupFmt", "Group: {0}"), FText::FromString(GetGroupName())), FText(), FSlateIcon(), FUIAction(FExecuteAction(), FCanExecuteAction::CreateLambda([]() { return false; })), NAME_None, EUserInterfaceActionType::Button )
1376   Объявляет — const FString ThreadIdStr = FString::Printf(TEXT("%s%u (0x%X)"), ThreadId & 0x70000000 ? TEXT("*") : TEXT(""), ThreadId & ~0x70000000, ThreadId);
1377   Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("CpuThreadIdFmt", "Thread Id: {0}"), FText::FromString(ThreadIdStr)), FText(), FSlateIcon(), FUIAction(FExecuteAction(), FCanExecuteAction::CreateLambda([]() { return false; })), NAME_None, EUserInterfaceActionType::Button )
1386   Вызывает MenuBuilder.EndSection()
1389 Перебор — for (const TSharedRef<FBaseTimingTrack>& Track : GetChildTracks())
1391   Вызывает Track->BuildContextMenu(MenuBuilder)
```

<a id="sym-978370"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildContextMenu::__anon7dab221a1b02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1371 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildContextMenu::__anon7dab221a1b02()
```

Лямбда AST · строки 1371–1371

```
1371 Захват лямбды — []
1371 Возвращает false
```

<a id="sym-978371"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildContextMenu::__anon7dab221a1c02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1381 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildContextMenu::__anon7dab221a1c02()
```

Лямбда AST · строки 1381–1381

```
1381 Захват лямбды — []
1381 Возвращает false
```

<a id="sym-978372"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1397 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent(const FThreadTrackEvent & InTimingEvent,TFunctionRef<void (double,double,uint32,const TraceServices::FTimingProfilerEvent &)> InFoundPredicate) const
```

AST · строки 1397–1414

```
1401 Объявляет — auto MatchEvent = [&InTimingEvent] (double InStartTime, double InEndTime, uint32 InDepth) { return InDepth == InTimingEvent.GetDepth() && InStartTime == InTimingEvent.GetStartTime() && InEndTime == InTimingEvent.GetEndTime(); };
1410 Объявляет — const double Time = (InTimingEvent.GetStartTime() + InTimingEvent.GetEndTime()) / 2;
1411 Объявляет — FTimingEventSearchParameters SearchParameters(Time, Time, ETimingEventSearchFlags::StopAtFirstMatch, MatchEvent);
1412 Записывает в SearchParameters.SearchHandle значение &InTimingEvent.GetSearchHandle()
1413 Возвращает FindTimingProfilerEvent(SearchParameters, InFoundPredicate)
```

<a id="sym-978373"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent::__anon7dab221a1d02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1404 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent::__anon7dab221a1d02(double InStartTime, double InEndTime, uint32 InDepth)
```

Лямбда AST · строки 1404–1408

```
1402 Захват лямбды — [&InTimingEvent]
1405 Возвращает InDepth == InTimingEvent.GetDepth() && InStartTime == InTimingEvent.GetStartTime() && InEndTime == InTimingEvent.GetEndTime()
```

<a id="sym-978374"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1418 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const TraceServices::FTimingProfilerEvent &)> InFoundPredicate) const
```

AST · строки 1418–1495

```
1422 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1423 Если (!Session.IsValid())
1425   Возвращает false
1428 Объявляет — FThreadTimingTrackFilterContext FilterContext(*this);
1430 Возвращает TTimingEventSearch<TraceServices::FTimingProfilerEvent>::Search( InParameters, // Search Predicate [this, &FilterContext] (TTimingEventSearch<TraceServices::FTimingProfilerEvent>::FContext& InContext) { ReadTimers( [this, &InContext, &FilterContext] (const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader) { FilterContext.SetTimerReader(TimerReader); ReadTimeline( [&InContext] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { auto Callback = [&InContext] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event) { InContext.Check(EventStartTime, EventEndTime, EventDepth, Event); return InContext.ShouldContinueSearching() ? TraceServices::EEventEnumerate::Continue : TraceServices::EEventEnumerate::Stop; }; if (InContext.GetParameters().SearchDirection == FTimingEventSearchParameters::ESearchDirection::Forward) { Timeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, Callback); } else { Timeline.EnumerateEventsBackwards(InContext.GetParameters().EndTime, InContext.GetParameters().StartTime, Callback); } } ); // ReadTimeline } ); // ReadTimers }, // Filter Predicate [&FilterContext, &InParameters] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event) { if (!InParameters.FilterExecutor.IsValid()) { return true; } FilterContext.SetEvent(EventStartTime, EventEndTime, EventDepth, Event); return InParameters.FilterExecutor->ApplyFilters(FilterContext); }, // Found Predicate InFoundPredicate, // Payload Matched Predicate TTimingEventSearch<TraceServices::FTimingProfilerEvent>::NoMatch, // Cache &SearchCache )
```

<a id="sym-978375"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent::__anon7dab221a1e02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1437 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent::__anon7dab221a1e02(TTimingEventSearch<TraceServices::FTimingProfilerEvent>::FContext& InContext)
```

Лямбда AST · строки 1437–1470

```
1435 Захват лямбды — [this, &FilterContext]
1438 Вызывает ReadTimers( [this, &InContext, &FilterContext] (const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader) { FilterContext.SetTimerReader(TimerReader); ReadTimeline( [&InContext] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { auto Callback = [&InContext] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event) { InContext.Check(EventStartTime, EventEndTime, EventDepth, Event); return InContext.ShouldContinueSearching() ? TraceServices::EEventEnumerate::Continue : TraceServices::EEventEnumerate::Stop; }; if (InContext.GetParameters().SearchDirection == FTimingEventSearchParameters::ESearchDirection::Forward) { Timeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, Callback); } else { Timeline.EnumerateEventsBackwards(InContext.GetParameters().EndTime, InContext.GetParameters().StartTime, Callback); } } ); // ReadTimeline } )
```

<a id="sym-978376"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent::__anon7dab221a1e02::__anon7dab221a1f02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1441 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent::__anon7dab221a1e02::__anon7dab221a1f02(const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader)
```

Лямбда AST · строки 1441–1468

```
1439 Захват лямбды — [this, &InContext, &FilterContext]
1442 Вызывает FilterContext.SetTimerReader(TimerReader)
1444 Вызывает ReadTimeline( [&InContext] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { auto Callback = [&InContext] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event) { InContext.Check(EventStartTime, EventEndTime, EventDepth, Event); return InContext.ShouldContinueSearching() ? TraceServices::EEventEnumerate::Continue : TraceServices::EEventEnumerate::Stop; }; if (InContext.GetParameters().SearchDirection == FTimingEventSearchParameters::ESearchDirection::Forward) { Timeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, Callback); } else { Timeline.EnumerateEventsBackwards(InContext.GetParameters().EndTime, InContext.GetParameters().StartTime, Callback); } } )
```

<a id="sym-978377"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent::__anon7dab221a1e02::__anon7dab221a1f02::__anon7dab221a2002

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1447 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent::__anon7dab221a1e02::__anon7dab221a1f02::__anon7dab221a2002(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 1447–1466

```
1445 Захват лямбды — [&InContext]
1448 Объявляет — auto Callback = [&InContext] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event) { InContext.Check(EventStartTime, EventEndTime, EventDepth, Event); return InContext.ShouldContinueSearching() ? TraceServices::EEventEnumerate::Continue : TraceServices::EEventEnumerate::Stop; };
1458 Если (InContext.GetParameters().SearchDirection == FTimingEventSearchParameters::ESearchDirection::Forward)
1460   Вызывает Timeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, Callback)
1462 Иначе
1464   Вызывает Timeline.EnumerateEventsBackwards(InContext.GetParameters().EndTime, InContext.GetParameters().StartTime, Callback)
```

<a id="sym-978378"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent::__anon7dab221a1e02::__anon7dab221a1f02::__anon7dab221a2002::__anon7dab221a2102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1451 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent::__anon7dab221a1e02::__anon7dab221a1f02::__anon7dab221a2002::__anon7dab221a2102(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event)
```

Лямбда AST · строки 1451–1456

```
1449 Захват лямбды — [&InContext]
1452 Вызывает InContext.Check(EventStartTime, EventEndTime, EventDepth, Event)
1453 Возвращает InContext.ShouldContinueSearching() ? TraceServices::EEventEnumerate::Continue : TraceServices::EEventEnumerate::Stop
```

<a id="sym-978379"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent::__anon7dab221a2202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1475 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent::__anon7dab221a2202(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event)
```

Лямбда AST · строки 1475–1483

```
1473 Захват лямбды — [&FilterContext, &InParameters]
1476 Если (!InParameters.FilterExecutor.IsValid())
1478   Возвращает true
1481 Вызывает FilterContext.SetEvent(EventStartTime, EventEndTime, EventDepth, Event)
1482 Возвращает InParameters.FilterExecutor->ApplyFilters(FilterContext)
```

<a id="sym-978380"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::CreateEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1499 · function

```
TSharedRef<FThreadTrackEvent> UE::Insights::TimingProfiler::FThreadTimingTrackImpl::CreateEvent(const TimelineEventInfo & InEventInfo,const TSharedRef<const FBaseTimingTrack> InTrack,int32 InDepth) const
```

AST · строки 1499–1516

```
1501 Объявляет — TSharedRef<FThreadTrackEvent> ThreadTrackEvent = MakeShared<FThreadTrackEvent>(InTrack, InEventInfo.StartTime, InEventInfo.EndTime, InDepth);
1502 Объявляет — FThreadTrackEvent& Event = *ThreadTrackEvent;
1504 Вызывает Event.SetExclusiveTime(InEventInfo.ExclTime)
1505 Вызывает Event.SetIsExclusiveTimeComputed(true)
1506 Вызывает Event.SetTimerIndex(InEventInfo.Event.TimerIndex)
1508 Объявляет — uint32 TimerId = 0;
1509 Объявляет — bool bIsValidTimerId = TimerIndexToTimerId(InEventInfo.Event.TimerIndex, TimerId);
1510 Если (bIsValidTimerId)
1512   Вызывает Event.SetTimerId(TimerId)
1515 Возвращает ThreadTrackEvent
```

<a id="sym-978381"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::TimerIndexToTimerId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1520 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingTrackImpl::TimerIndexToTimerId(uint32 InTimerIndex,uint32 & OutTimerId) const
```

AST · строки 1520–1538

```
1522 Объявляет — bool bIsValidTimerId = false;
1524 Вызывает ReadTimers( [&bIsValidTimerId, InTimerIndex, &OutTimerId] (const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(InTimerIndex); if (Timer) { OutTimerId = Timer->Id; bIsValidTimerId = true; } } )
1537 Возвращает bIsValidTimerId
```

<a id="sym-978382"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::TimerIndexToTimerId::__anon7dab221a2302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1527 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::TimerIndexToTimerId::__anon7dab221a2302(const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader)
```

Лямбда AST · строки 1527–1534

```
1525 Захват лямбды — [&bIsValidTimerId, InTimerIndex, &OutTimerId]
1528 Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(InTimerIndex);
1529 Если (Timer)
1531   Записывает в OutTimerId значение Timer->Id
1532   Записывает в bIsValidTimerId значение true
```

<a id="sym-978383"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetDepthAt

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1542 · function

```
int32 UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetDepthAt(double Time) const
```

AST · строки 1542–1555

```
1544 Объявляет — int32 Depth = 0;
1546 Вызывает ReadTimeline( [Time, &Depth] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { Depth = Timeline.GetDepthAt(Time); } )
1554 Возвращает Depth
```

<a id="sym-978384"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetDepthAt::__anon7dab221a2402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1549 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetDepthAt::__anon7dab221a2402(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 1549–1551

```
1547 Захват лямбды — [Time, &Depth]
1550 Записывает в Depth значение Timeline.GetDepthAt(Time)
```

<a id="sym-978385"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::HasCustomFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1559 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingTrackImpl::HasCustomFilter() const
```

AST · строки 1559–1562

```
1561 Возвращает FilterConfigurator.IsValid() && !FilterConfigurator->IsEmpty()
```

<a id="sym-978386"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::SetFilterConfigurator

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1566 · function

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::SetFilterConfigurator(TSharedPtr<FFilterConfigurator> InFilterConfigurator)
```

AST · строки 1566–1573

```
1568 Если (FilterConfigurator != InFilterConfigurator)
1570   Записывает в FilterConfigurator значение InFilterConfigurator
1571   Вызывает SetDirtyFlag()
```

<a id="sym-978387"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMaxEventInstance

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1577 · function

```
TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMaxEventInstance(uint32 InTimerId,double InStartTime,double InEndTime,double InMaxValidTime) const
```

AST · строки 1577–1655

```
1579 Объявляет — TSharedPtr<FThreadTrackEvent> TimingEvent;
1581 Вызывает ReadTimers( [this, InTimerId, InStartTime, InEndTime, InMaxValidTime, &TimingEvent] (const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader) { ReadTimeline( [this, InTimerId, InStartTime, InEndTime, InMaxValidTime, &TimingEvent, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { struct FCandidateEvent { double StartTime = 0.0f; double EndTime = -std::numeric_limits<double>::infinity(); uint32 Depth = ~0u; uint32 TimerIndex = 0; double GetDuration() const { return EndTime - StartTime; } bool IsValid() const { return Depth != ~0u; } }; TArray<FCandidateEvent> CandidateEvents; TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params; Params.IntervalStart = InStartTime; Params.IntervalEnd = InEndTime; Params.Resolution = 0.0; Params.SetupCallback = [&CandidateEvents](uint32 NumTasks) { CandidateEvents.AddDefaulted(NumTasks); }; Params.EventRangeCallback = [InTimerId, &TimerReader, &CandidateEvents, InMaxValidTime] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr) && Timer->Id == InTimerId) { if (EndTime == std::numeric_limits<double>::infinity()) { EndTime = InMaxValidTime; } const double EventDuration = EndTime - StartTime; if (EventDuration > CandidateEvents[TaskIndex].GetDuration()) { CandidateEvents[TaskIndex].StartTime = StartTime; CandidateEvents[TaskIndex].EndTime = EndTime; CandidateEvents[TaskIndex].Depth = Depth; CandidateEvents[TaskIndex].TimerIndex = Event.TimerIndex; } } return TraceServices::EEventEnumerate::Continue; }; // Note: Enumerating events for filtering should not use downsampling. Timeline.EnumerateEventsDownSampledAsync(Params); FCandidateEvent BestMatch; for (const FCandidateEvent& Event : CandidateEvents) { if (Event.GetDuration() > BestMatch.GetDuration()) { BestMatch = Event; } } if (BestMatch.IsValid()) { TimingEvent = MakeShared<FThreadTrackEvent>(SharedThis(this), BestMatch.StartTime, BestMatch.EndTime, BestMatch.Depth); TimingEvent->SetTimerId(InTimerId); TimingEvent->SetTimerIndex(BestMatch.TimerIndex); } } ); // ReadTimeline } )
1654 Возвращает TimingEvent
```

<a id="sym-978388"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMaxEventInstance::__anon7dab221a2502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1584 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMaxEventInstance::__anon7dab221a2502(const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader)
```

Лямбда AST · строки 1584–1651

```
1582 Захват лямбды — [this, InTimerId, InStartTime, InEndTime, InMaxValidTime, &TimingEvent]
1585 Вызывает ReadTimeline( [this, InTimerId, InStartTime, InEndTime, InMaxValidTime, &TimingEvent, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { struct FCandidateEvent { double StartTime = 0.0f; double EndTime = -std::numeric_limits<double>::infinity(); uint32 Depth = ~0u; uint32 TimerIndex = 0; double GetDuration() const { return EndTime - StartTime; } bool IsValid() const { return Depth != ~0u; } }; TArray<FCandidateEvent> CandidateEvents; TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params; Params.IntervalStart = InStartTime; Params.IntervalEnd = InEndTime; Params.Resolution = 0.0; Params.SetupCallback = [&CandidateEvents](uint32 NumTasks) { CandidateEvents.AddDefaulted(NumTasks); }; Params.EventRangeCallback = [InTimerId, &TimerReader, &CandidateEvents, InMaxValidTime] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr) && Timer->Id == InTimerId) { if (EndTime == std::numeric_limits<double>::infinity()) { EndTime = InMaxValidTime; } const double EventDuration = EndTime - StartTime; if (EventDuration > CandidateEvents[TaskIndex].GetDuration()) { CandidateEvents[TaskIndex].StartTime = StartTime; CandidateEvents[TaskIndex].EndTime = EndTime; CandidateEvents[TaskIndex].Depth = Depth; CandidateEvents[TaskIndex].TimerIndex = Event.TimerIndex; } } return TraceServices::EEventEnumerate::Continue; }; // Note: Enumerating events for filtering should not use downsampling. Timeline.EnumerateEventsDownSampledAsync(Params); FCandidateEvent BestMatch; for (const FCandidateEvent& Event : CandidateEvents) { if (Event.GetDuration() > BestMatch.GetDuration()) { BestMatch = Event; } } if (BestMatch.IsValid()) { TimingEvent = MakeShared<FThreadTrackEvent>(SharedThis(this), BestMatch.StartTime, BestMatch.EndTime, BestMatch.Depth); TimingEvent->SetTimerId(InTimerId); TimingEvent->SetTimerIndex(BestMatch.TimerIndex); } } )
```

<a id="sym-978389"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMaxEventInstance::__anon7dab221a2502::__anon7dab221a2602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1588 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMaxEventInstance::__anon7dab221a2502::__anon7dab221a2602(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 1588–1649

```
1586 Захват лямбды — [this, InTimerId, InStartTime, InEndTime, InMaxValidTime, &TimingEvent, &TimerReader]
1589 Операция — struct FCandidateEvent { double StartTime = 0.0f; double EndTime = -std::numeric_limits<double>::infinity(); uint32 Depth = ~0u; uint32 TimerIndex = 0; double GetDuration() const { return EndTime - StartTime; } bool IsValid() const { return Depth != ~0u; } }
1598 Объявляет — TArray<FCandidateEvent> CandidateEvents;
1600 Объявляет — TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params;
1601 Записывает в Params.IntervalStart значение InStartTime
1602 Записывает в Params.IntervalEnd значение InEndTime
1603 Записывает в Params.Resolution значение 0.0
1604 Записывает в Params.SetupCallback значение [&CandidateEvents](uint32 NumTasks) { CandidateEvents.AddDefaulted(NumTasks); }
1609 Записывает в Params.EventRangeCallback значение [InTimerId, &TimerReader, &CandidateEvents, InMaxValidTime] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr) && Timer->Id == InTimerId) { if (EndTime == std::numeric_limits<double>::infinity()) { EndTime = InMaxValidTime; } const double EventDuration = EndTime - StartTime; if (EventDuration > CandidateEvents[TaskIndex].GetDuration()) { CandidateEvents[TaskIndex].StartTime = StartTime; CandidateEvents[TaskIndex].EndTime = EndTime; CandidateEvents[TaskIndex].Depth = Depth; CandidateEvents[TaskIndex].TimerIndex = Event.TimerIndex; } } return TraceServices::EEventEnumerate::Continue; }
1633 Вызывает Timeline.EnumerateEventsDownSampledAsync(Params)
1635 Объявляет — FCandidateEvent BestMatch;
1636 Перебор — for (const FCandidateEvent& Event : CandidateEvents)
1638   Если (Event.GetDuration() > BestMatch.GetDuration())
1640     Записывает в BestMatch значение Event
1643 Если (BestMatch.IsValid())
1645   Записывает в TimingEvent значение MakeShared<FThreadTrackEvent>(SharedThis(this), BestMatch.StartTime, BestMatch.EndTime, BestMatch.Depth)
1646   Вызывает TimingEvent->SetTimerId(InTimerId)
1647   Вызывает TimingEvent->SetTimerIndex(BestMatch.TimerIndex)
```

<a id="sym-978390"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMaxEventInstance::__anon7dab221a2502::__anon7dab221a2602::FCandidateEvent::GetDuration

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1595 · function

```
double UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMaxEventInstance::__anon7dab221a2502::__anon7dab221a2602::FCandidateEvent::GetDuration() const
```

AST · строки 1595–1595

```
1595 Возвращает EndTime - StartTime
```

<a id="sym-978391"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMaxEventInstance::__anon7dab221a2502::__anon7dab221a2602::FCandidateEvent::IsValid

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1596 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMaxEventInstance::__anon7dab221a2502::__anon7dab221a2602::FCandidateEvent::IsValid() const
```

AST · строки 1596–1596

```
1596 Возвращает Depth != ~0u
```

<a id="sym-978392"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMaxEventInstance::__anon7dab221a2502::__anon7dab221a2602::__anon7dab221a2702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1606 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMaxEventInstance::__anon7dab221a2502::__anon7dab221a2602::__anon7dab221a2702(uint32 NumTasks)
```

Лямбда AST · строки 1606–1608

```
1605 Захват лямбды — [&CandidateEvents]
1607 Вызывает CandidateEvents.AddDefaulted(NumTasks)
```

<a id="sym-978393"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMaxEventInstance::__anon7dab221a2502::__anon7dab221a2602::__anon7dab221a2802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1612 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMaxEventInstance::__anon7dab221a2502::__anon7dab221a2602::__anon7dab221a2802(double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex)
```

Лямбда AST · строки 1612–1630

```
1610 Захват лямбды — [InTimerId, &TimerReader, &CandidateEvents, InMaxValidTime]
1613 Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex);
1614 Если (ensure(Timer != nullptr) && Timer->Id == InTimerId)
1616   Если (EndTime == std::numeric_limits<double>::infinity())
1618     Записывает в EndTime значение InMaxValidTime
1620   Объявляет — const double EventDuration = EndTime - StartTime;
1621   Если (EventDuration > CandidateEvents[TaskIndex].GetDuration())
1623     Записывает в CandidateEvents[TaskIndex].StartTime значение StartTime
1624     Записывает в CandidateEvents[TaskIndex].EndTime значение EndTime
1625     Записывает в CandidateEvents[TaskIndex].Depth значение Depth
1626     Записывает в CandidateEvents[TaskIndex].TimerIndex значение Event.TimerIndex
1629 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-978394"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMinEventInstance

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1659 · function

```
TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMinEventInstance(uint32 InTimerId,double InStartTime,double InEndTime,double InMaxValidTime) const
```

AST · строки 1659–1737

```
1661 Объявляет — TSharedPtr<FThreadTrackEvent> TimingEvent;
1663 Вызывает ReadTimers( [this, InTimerId, InStartTime, InEndTime, InMaxValidTime, &TimingEvent] (const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader) { ReadTimeline( [this, InTimerId, InStartTime, InEndTime, InMaxValidTime, &TimingEvent, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { struct FCandidateEvent { double StartTime = 0.0; double EndTime = std::numeric_limits<double>::infinity(); uint32 Depth = ~0u; uint32 TimerIndex = 0; double GetDuration() const { return EndTime - StartTime; } bool IsValid() const { return Depth != ~0u; } }; TArray<FCandidateEvent> CandidateEvents; TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params; Params.IntervalStart = InStartTime; Params.IntervalEnd = InEndTime; Params.Resolution = 0.0; Params.SetupCallback = [&CandidateEvents](uint32 NumTasks) { CandidateEvents.AddDefaulted(NumTasks); }; Params.EventRangeCallback = [InTimerId, &TimerReader, &CandidateEvents, InMaxValidTime] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr) && Timer->Id == InTimerId) { if (EndTime == std::numeric_limits<double>::infinity()) { EndTime = InMaxValidTime; } const double EventDuration = EndTime - StartTime; if (EventDuration < CandidateEvents[TaskIndex].GetDuration()) { CandidateEvents[TaskIndex].StartTime = StartTime; CandidateEvents[TaskIndex].EndTime = EndTime; CandidateEvents[TaskIndex].Depth = Depth; CandidateEvents[TaskIndex].TimerIndex = Event.TimerIndex; } } return TraceServices::EEventEnumerate::Continue; }; // Note: Enumerating events for filtering should not use downsampling. Timeline.EnumerateEventsDownSampledAsync(Params); FCandidateEvent BestMatch; for (const FCandidateEvent& Event : CandidateEvents) { if (Event.GetDuration() < BestMatch.GetDuration()) { BestMatch = Event; } } if (BestMatch.IsValid()) { TimingEvent = MakeShared<FThreadTrackEvent>(SharedThis(this), BestMatch.StartTime, BestMatch.EndTime, BestMatch.Depth); TimingEvent->SetTimerId(InTimerId); TimingEvent->SetTimerIndex(BestMatch.TimerIndex); } } ); // ReadTimeline } )
1736 Возвращает TimingEvent
```

<a id="sym-978395"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMinEventInstance::__anon7dab221a2902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1666 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMinEventInstance::__anon7dab221a2902(const TraceServices::ITimingProfilerProvider& TimingProfilerProvider, const TraceServices::ITimingProfilerTimerReader& TimerReader)
```

Лямбда AST · строки 1666–1733

```
1664 Захват лямбды — [this, InTimerId, InStartTime, InEndTime, InMaxValidTime, &TimingEvent]
1667 Вызывает ReadTimeline( [this, InTimerId, InStartTime, InEndTime, InMaxValidTime, &TimingEvent, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { struct FCandidateEvent { double StartTime = 0.0; double EndTime = std::numeric_limits<double>::infinity(); uint32 Depth = ~0u; uint32 TimerIndex = 0; double GetDuration() const { return EndTime - StartTime; } bool IsValid() const { return Depth != ~0u; } }; TArray<FCandidateEvent> CandidateEvents; TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params; Params.IntervalStart = InStartTime; Params.IntervalEnd = InEndTime; Params.Resolution = 0.0; Params.SetupCallback = [&CandidateEvents](uint32 NumTasks) { CandidateEvents.AddDefaulted(NumTasks); }; Params.EventRangeCallback = [InTimerId, &TimerReader, &CandidateEvents, InMaxValidTime] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr) && Timer->Id == InTimerId) { if (EndTime == std::numeric_limits<double>::infinity()) { EndTime = InMaxValidTime; } const double EventDuration = EndTime - StartTime; if (EventDuration < CandidateEvents[TaskIndex].GetDuration()) { CandidateEvents[TaskIndex].StartTime = StartTime; CandidateEvents[TaskIndex].EndTime = EndTime; CandidateEvents[TaskIndex].Depth = Depth; CandidateEvents[TaskIndex].TimerIndex = Event.TimerIndex; } } return TraceServices::EEventEnumerate::Continue; }; // Note: Enumerating events for filtering should not use downsampling. Timeline.EnumerateEventsDownSampledAsync(Params); FCandidateEvent BestMatch; for (const FCandidateEvent& Event : CandidateEvents) { if (Event.GetDuration() < BestMatch.GetDuration()) { BestMatch = Event; } } if (BestMatch.IsValid()) { TimingEvent = MakeShared<FThreadTrackEvent>(SharedThis(this), BestMatch.StartTime, BestMatch.EndTime, BestMatch.Depth); TimingEvent->SetTimerId(InTimerId); TimingEvent->SetTimerIndex(BestMatch.TimerIndex); } } )
```

<a id="sym-978396"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMinEventInstance::__anon7dab221a2902::__anon7dab221a2a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1670 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMinEventInstance::__anon7dab221a2902::__anon7dab221a2a02(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 1670–1731

```
1668 Захват лямбды — [this, InTimerId, InStartTime, InEndTime, InMaxValidTime, &TimingEvent, &TimerReader]
1671 Операция — struct FCandidateEvent { double StartTime = 0.0; double EndTime = std::numeric_limits<double>::infinity(); uint32 Depth = ~0u; uint32 TimerIndex = 0; double GetDuration() const { return EndTime - StartTime; } bool IsValid() const { return Depth != ~0u; } }
1680 Объявляет — TArray<FCandidateEvent> CandidateEvents;
1682 Объявляет — TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params;
1683 Записывает в Params.IntervalStart значение InStartTime
1684 Записывает в Params.IntervalEnd значение InEndTime
1685 Записывает в Params.Resolution значение 0.0
1686 Записывает в Params.SetupCallback значение [&CandidateEvents](uint32 NumTasks) { CandidateEvents.AddDefaulted(NumTasks); }
1691 Записывает в Params.EventRangeCallback значение [InTimerId, &TimerReader, &CandidateEvents, InMaxValidTime] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr) && Timer->Id == InTimerId) { if (EndTime == std::numeric_limits<double>::infinity()) { EndTime = InMaxValidTime; } const double EventDuration = EndTime - StartTime; if (EventDuration < CandidateEvents[TaskIndex].GetDuration()) { CandidateEvents[TaskIndex].StartTime = StartTime; CandidateEvents[TaskIndex].EndTime = EndTime; CandidateEvents[TaskIndex].Depth = Depth; CandidateEvents[TaskIndex].TimerIndex = Event.TimerIndex; } } return TraceServices::EEventEnumerate::Continue; }
1715 Вызывает Timeline.EnumerateEventsDownSampledAsync(Params)
1717 Объявляет — FCandidateEvent BestMatch;
1718 Перебор — for (const FCandidateEvent& Event : CandidateEvents)
1720   Если (Event.GetDuration() < BestMatch.GetDuration())
1722     Записывает в BestMatch значение Event
1725 Если (BestMatch.IsValid())
1727   Записывает в TimingEvent значение MakeShared<FThreadTrackEvent>(SharedThis(this), BestMatch.StartTime, BestMatch.EndTime, BestMatch.Depth)
1728   Вызывает TimingEvent->SetTimerId(InTimerId)
1729   Вызывает TimingEvent->SetTimerIndex(BestMatch.TimerIndex)
```

<a id="sym-978397"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMinEventInstance::__anon7dab221a2902::__anon7dab221a2a02::FCandidateEvent::GetDuration

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1677 · function

```
double UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMinEventInstance::__anon7dab221a2902::__anon7dab221a2a02::FCandidateEvent::GetDuration() const
```

AST · строки 1677–1677

```
1677 Возвращает EndTime - StartTime
```

<a id="sym-978398"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMinEventInstance::__anon7dab221a2902::__anon7dab221a2a02::FCandidateEvent::IsValid

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1678 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMinEventInstance::__anon7dab221a2902::__anon7dab221a2a02::FCandidateEvent::IsValid() const
```

AST · строки 1678–1678

```
1678 Возвращает Depth != ~0u
```

<a id="sym-978399"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMinEventInstance::__anon7dab221a2902::__anon7dab221a2a02::__anon7dab221a2b02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1688 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMinEventInstance::__anon7dab221a2902::__anon7dab221a2a02::__anon7dab221a2b02(uint32 NumTasks)
```

Лямбда AST · строки 1688–1690

```
1687 Захват лямбды — [&CandidateEvents]
1689 Вызывает CandidateEvents.AddDefaulted(NumTasks)
```

<a id="sym-978400"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMinEventInstance::__anon7dab221a2902::__anon7dab221a2a02::__anon7dab221a2c02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1694 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMinEventInstance::__anon7dab221a2902::__anon7dab221a2a02::__anon7dab221a2c02(double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex)
```

Лямбда AST · строки 1694–1712

```
1692 Захват лямбды — [InTimerId, &TimerReader, &CandidateEvents, InMaxValidTime]
1695 Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex);
1696 Если (ensure(Timer != nullptr) && Timer->Id == InTimerId)
1698   Если (EndTime == std::numeric_limits<double>::infinity())
1700     Записывает в EndTime значение InMaxValidTime
1702   Объявляет — const double EventDuration = EndTime - StartTime;
1703   Если (EventDuration < CandidateEvents[TaskIndex].GetDuration())
1705     Записывает в CandidateEvents[TaskIndex].StartTime значение StartTime
1706     Записывает в CandidateEvents[TaskIndex].EndTime значение EndTime
1707     Записывает в CandidateEvents[TaskIndex].Depth значение Depth
1708     Записывает в CandidateEvents[TaskIndex].TimerIndex значение Event.TimerIndex
1711 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-978401"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::ReadTimers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1741 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingTrackImpl::ReadTimers(TFunctionRef<void (const TraceServices::ITimingProfilerProvider &,const TraceServices::ITimingProfilerTimerReader &)> Callback) const
```

AST · строки 1741–1756

```
1743 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1744 Если (Session.IsValid())
1746   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
1747   Если (TimingProfilerProvider)
1749     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1750     Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
1751     Вызывает Callback(*TimingProfilerProvider, TimerReader)
1752     Возвращает true
1755 Возвращает false
```

<a id="sym-978402"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::ReadTimeline

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1760 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingTrackImpl::ReadTimeline(TFunctionRef<void (const TraceServices::ITimingProfilerProvider::Timeline &)> Callback) const
```

AST · строки 1760–1779

```
1762 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1763 Если (Session.IsValid())
1765   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
1766   Если (TimingProfilerProvider)
1768     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1769     Вызывает TimingProfilerProvider->ReadTimeline(GetTimelineIndex(), [&Callback] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { Callback(Timeline); })
1775     Возвращает true
1778 Возвращает false
```

<a id="sym-978403"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::ReadTimeline::__anon7dab221a2d02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrack.cpp, строка 1772 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::ReadTimeline::__anon7dab221a2d02(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 1772–1774

```
1770 Захват лямбды — [&Callback]
1773 Вызывает Callback(Timeline)
```

<a id="sym-978404"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FThreadTimingTrackImpl

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 34 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FThreadTimingTrackImpl(FThreadTimingSharedState & InSharedState,const FString & InName,const TCHAR * InGroupName,uint32 InTimelineIndex,uint32 InThreadId)
```

AST · строки 34–41

```
35 Инициализирует — : FThreadTimingTrack(InName) , SharedState(InSharedState) , GroupName(InGroupName) , TimelineIndex(InTimelineIndex) , ThreadId(InThreadId)
40 Пустое тело функции.
```

<a id="sym-978405"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::~FThreadTimingTrackImpl

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 43 · prototype

```
UE::Insights::TimingProfiler::FThreadTimingTrackImpl::~FThreadTimingTrackImpl()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978406"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetGroupName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 45 · function

```
const TCHAR * UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetGroupName() const
```

AST · строки 45–45

```
45 Возвращает GroupName
```

<a id="sym-978407"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetTimelineIndex

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 47 · function

```
uint32 UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetTimelineIndex() const
```

AST · строки 47–47

```
47 Возвращает TimelineIndex
```

<a id="sym-978408"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetThreadId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 52 · function

```
uint32 UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetThreadId() const
```

AST · строки 52–52

```
52 Возвращает ThreadId
```

<a id="sym-978409"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetDepthAt

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 54 · prototype

```
int32 UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetDepthAt(double Time) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978383)

<a id="sym-978410"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::PostDraw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 59 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::PostDraw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978354)

<a id="sym-978411"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::InitTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 61 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978356)

<a id="sym-978412"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 63 · prototype

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetEvent(float InPosX,float InPosY,const FTimingTrackViewport & Viewport) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978360)

<a id="sym-978413"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::SearchEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 64 · prototype

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FThreadTimingTrackImpl::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978362)

<a id="sym-978414"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::UpdateEventStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 66 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::UpdateEventStats(ITimingEvent & InOutEvent) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978364)

<a id="sym-978415"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::OnEventSelected

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 67 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::OnEventSelected(const ITimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978366)

<a id="sym-978416"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::OnClipboardCopyEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 68 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::OnClipboardCopyEvent(const ITimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978367)

<a id="sym-978417"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 69 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0979.md#sym-978369)

<a id="sym-978418"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::SetFilterConfigurator

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 71 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::SetFilterConfigurator(TSharedPtr<FFilterConfigurator> InFilterConfigurator)
```

[Разбор связанной реализации](symbols-0979.md#sym-978386)

<a id="sym-978419"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 76 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978336)

<a id="sym-978420"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 77 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978343)

<a id="sym-978421"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMaxEventInstance

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 81 · prototype

```
TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMaxEventInstance(uint32 TimerId,double StartTime,double EndTime,double MaxValidTime) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978387)

<a id="sym-978422"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMinEventInstance

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 82 · prototype

```
TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindMinEventInstance(uint32 TimerId,double StartTime,double EndTime,double MaxValidTime) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978394)

<a id="sym-978423"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetSharedState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 85 · function

```
FThreadTimingSharedState & UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetSharedState() const
```

Границы Ctags · строки 85–85

```
85 Возвращает SharedState
```

<a id="sym-978424"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::HasCustomFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 90 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingTrackImpl::HasCustomFilter() const
```

[Разбор связанной реализации](symbols-0979.md#sym-978385)

<a id="sym-978425"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::PostInitTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 94 · function

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::PostInitTooltip(FTooltipDrawState & InOutTooltip,const FThreadTrackEvent & TooltipEvent,const TraceServices::IAnalysisSession & Session,const TCHAR * TimerName) const
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-978426"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::ReadTimers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 96 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingTrackImpl::ReadTimers(TFunctionRef<void (const TraceServices::ITimingProfilerProvider &,const TraceServices::ITimingProfilerTimerReader &)> Callback) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978401)

<a id="sym-978427"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::ReadTimeline

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 97 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingTrackImpl::ReadTimeline(TFunctionRef<void (const TraceServices::ITimingProfilerProvider::Timeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978402)

<a id="sym-978428"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 100 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent(const FThreadTrackEvent & InTimingEvent,TFunctionRef<void (double,double,uint32,const TraceServices::FTimingProfilerEvent &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978372)

<a id="sym-978429"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 101 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingTrackImpl::FindTimingProfilerEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const TraceServices::FTimingProfilerEvent &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978374)

<a id="sym-978430"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetParentAndRoot

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 103 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingTrackImpl::GetParentAndRoot(const FThreadTrackEvent & TimingEvent,TSharedPtr<FThreadTrackEvent> & OutParentTimingEvent,TSharedPtr<FThreadTrackEvent> & OutRootTimingEvent) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978358)

<a id="sym-978431"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::CreateEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 107 · prototype

```
TSharedRef<FThreadTrackEvent> UE::Insights::TimingProfiler::FThreadTimingTrackImpl::CreateEvent(const TimelineEventInfo & InEventInfo,const TSharedRef<const FBaseTimingTrack> InTrack,int32 InDepth) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978380)

<a id="sym-978432"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrackImpl::TimerIndexToTimerId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/ThreadTimingTrackPrivate.h, строка 108 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingTrackImpl::TimerIndexToTimerId(uint32 InTimerIndex,uint32 & OutTimerId) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978381)

<a id="sym-978433"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 34 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FTimeRulerTrack)
```

Границы Ctags · строки 34–47

```
45 Вызывает SetValidLocations(ETimingTrackLocation::TopDocked)
46 Вызывает SetOrder(FTimingTrackOrder::TimeRuler)
```

<a id="sym-978434"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::~FTimeRulerTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 51 · function

```
UE::Insights::TimingProfiler::FTimeRulerTrack::~FTimeRulerTrack()
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-978435"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 57 · function

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::Reset()
```

AST · строки 57–70

```
59 Вызывает FBaseTimingTrack::Reset()
61 Записывает в bIsSelecting значение false
62 Записывает в SelectionStartTime значение 0.0
63 Записывает в SelectionEndTime значение 0.0
65 Вызывает TimeMarkers.Reset()
66 Записывает в bIsScrubbing значение false
68 Объявляет — constexpr float TimeRulerHeight = 24.0f;
69 Вызывает SetHeight(TimeRulerHeight)
```

<a id="sym-978436"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::SetSelection

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 74 · function

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::SetSelection(const bool bInIsSelecting,const double InSelectionStartTime,const double InSelectionEndTime)
```

AST · строки 74–79

```
76 Записывает в bIsSelecting значение bInIsSelecting
77 Записывает в SelectionStartTime значение InSelectionStartTime
78 Записывает в SelectionEndTime значение InSelectionEndTime
```

<a id="sym-978437"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::AddTimeMarker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 83 · function

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::AddTimeMarker(TSharedRef<FTimeMarker> InTimeMarker)
```

Передаёт управление TimeMarkers.Add с аргументами InTimeMarker. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает TimeMarkers.Add(InTimeMarker)
```

<a id="sym-978438"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::RemoveTimeMarker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 90 · function

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::RemoveTimeMarker(TSharedRef<FTimeMarker> InTimeMarker)
```

Передаёт управление TimeMarkers.Remove с аргументами InTimeMarker. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает TimeMarkers.Remove(InTimeMarker)
```

<a id="sym-978439"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::RemoveAllTimeMarkers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 97 · function

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::RemoveAllTimeMarkers()
```

Передаёт управление TimeMarkers.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает TimeMarkers.Reset()
```

<a id="sym-978440"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::GetTimeMarkerByName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 104 · function

```
TSharedPtr<FTimeMarker> UE::Insights::TimingProfiler::FTimeRulerTrack::GetTimeMarkerByName(const FString & InTimeMarkerName)
```

AST · строки 104–114

```
106 Перебор — for (TSharedRef<FTimeMarker>& TimeMarker : TimeMarkers)
108   Если (TimeMarker->GetName().Equals(InTimeMarkerName))
110     Возвращает TimeMarker
113 Возвращает nullptr
```

<a id="sym-978441"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::GetTimeMarkerAtPos

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 118 · function

```
TSharedPtr<FTimeMarker> UE::Insights::TimingProfiler::FTimeRulerTrack::GetTimeMarkerAtPos(const FVector2D & InPosition,const FTimingTrackViewport & InViewport)
```

AST · строки 118–144

```
120 Объявляет — TSharedPtr<FTimeMarker> ClosestTimeMarker = nullptr;
122 Объявляет — constexpr float TimeMarkerBoxHeight = 12.0f;
123 Объявляет — const float InPositionY = static_cast<float>(InPosition.Y);
124 Если (InPositionY >= GetPosY() && InPositionY < GetPosY() + TimeMarkerBoxHeight)
126   Объявляет — const float InPositionX = static_cast<float>(InPosition.X);
127   Объявляет — float MinDX = 42.0f;
128   Перебор — for (TSharedRef<FTimeMarker>& TimeMarker : TimeMarkers)
130     Если (TimeMarker->IsVisible())
132       Объявляет — const float MarkerX = InViewport.TimeToSlateUnitsRounded(TimeMarker->GetTime());
133       Объявляет — const float DX = FMath::Abs(InPositionX - MarkerX);
134       Если (DX <= MinDX)
136         Записывает в MinDX значение DX
137         Записывает в ClosestTimeMarker значение TimeMarker
143 Возвращает ClosestTimeMarker
```

<a id="sym-978442"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::StartScrubbing

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 148 · function

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::StartScrubbing(TSharedRef<FTimeMarker> InTimeMarker)
```

AST · строки 148–158

```
151 Вызывает TimeMarkers.Remove(InTimeMarker)
152 Вызывает TimeMarkers.Add(InTimeMarker)
154 Записывает в ScrubbingTimeMarker значение InTimeMarker
155 Вызывает ScrubbingTimeMarker->StartDragging()
157 Записывает в bIsScrubbing значение true
```

<a id="sym-978443"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::StopScrubbing

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 162 · function

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::StopScrubbing()
```

AST · строки 162–169

```
164 Если (bIsScrubbing)
166   Вызывает ScrubbingTimeMarker->StopDragging()
167   Записывает в bIsScrubbing значение false
```

<a id="sym-978444"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::PostUpdate

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 173 · function

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 173–189

```
178 Объявляет — const float MouseY = static_cast<float>(Context.GetMousePosition().Y);
179 Если (MouseY >= GetPosY() && MouseY < GetPosY() + GetHeight())
181   Вызывает SetHoveredState(true)
185 Иначе
187   Вызывает SetHoveredState(false)
```

<a id="sym-978445"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::Draw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 193 · function

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 193–249

```
195 Объявляет — FDrawContext& DrawContext = Context.GetDrawContext();
196 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
198 Объявляет — const float MinorTickMark = 5.0f;
199 Объявляет — const float MajorTickMark = 20 * MinorTickMark;
201 Объявляет — const float MinorTickMarkHeight = 5.0f;
202 Объявляет — const float MajorTickMarkHeight = 11.0f;
204 Объявляет — const float TextY = GetPosY() + MajorTickMarkHeight;
206 Объявляет — double MinorTickMarkTime = Viewport.GetDurationForViewportDX(MinorTickMark);
207 Объявляет — double MajorTickMarkTime = Viewport.GetDurationForViewportDX(MajorTickMark);
209 Объявляет — double VX = Viewport.GetStartTime() * Viewport.GetScaleX();
210 Объявляет — double MinorN = FMath::FloorToDouble(VX / static_cast<double>(MinorTickMark));
211 Объявляет — double MajorN = FMath::FloorToDouble(VX / static_cast<double>(MajorTickMark));
212 Объявляет — float MinorOX = static_cast<float>(FMath::RoundToDouble(MinorN * static_cast<double>(MinorTickMark) - VX));
213 Объявляет — float MajorOX = static_cast<float>(FMath::RoundToDouble(MajorN * static_cast<double>(MajorTickMark) - VX));
216 Вызывает FDrawHelpers::DrawBackground(DrawContext, WhiteBrush, Viewport, GetPosY(), GetHeight())
219 Цикл — for (float X = MinorOX; X < Viewport.GetWidth(); X += MinorTickMark)
221   Объявляет — const bool bIsTenth = ((int32)(((X - MajorOX) / MinorTickMark) + 0.4f) % 2 == 0);
222   Объявляет — const float MinorTickH = bIsTenth ? MinorTickMarkHeight : MinorTickMarkHeight - 1.0f;
223   Вызывает DrawContext.DrawBox(X, GetPosY(), 1.0f, MinorTickH, WhiteBrush, bIsTenth ? FLinearColor(0.3f, 0.3f, 0.3f, 1.0f) : FLinearColor(0.25f, 0.25f, 0.25f, 1.0f))
227 Цикл — for (float X = MajorOX; X < Viewport.GetWidth(); X += MajorTickMark)
229   Вызывает DrawContext.DrawBox(X, GetPosY(), 1.0f, MajorTickMarkHeight, WhiteBrush, FLinearColor(0.4f, 0.4f, 0.4f, 1.0f))
231 Операция — DrawContext.LayerId++
233 Объявляет — const double DT = static_cast<double>(MajorTickMark) / Viewport.GetScaleX();
234 Объявляет — const double Precision = FMath::Max(DT / 10.0, FTimeValue::Nanosecond);
236 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
237 Объявляет — const float FontScale = DrawContext.Geometry.Scale;
240 Цикл — for (float X = MajorOX; X < Viewport.GetWidth() + MajorTickMark; X += MajorTickMark)
242   Объявляет — const double T = Viewport.SlateUnitsToTime(X);
243   Объявляет — FString Text = FormatTime(T, Precision);
244   Объявляет — const float TextWidth = static_cast<float>(FontMeasureService->Measure(Text, Font, FontScale).X / FontScale);
245   Вызывает DrawContext.DrawText(X - TextWidth / 2, TextY, Text, Font, (T < Viewport.GetMinValidTime() || T >= Viewport.GetMaxValidTime()) ? FLinearColor(0.7f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.8f, 0.8f, 0.8f, 1.0f))
248 Операция — DrawContext.LayerId++
```

<a id="sym-978446"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 253 · function

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

AST · строки 253–342

```
255 Объявляет — FDrawContext& DrawContext = Context.GetDrawContext();
256 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
257 Объявляет — const FVector2D& MousePosition = Context.GetMousePosition();
259 Объявляет — const bool bShowMousePos = !MousePosition.IsZero() && !bIsScrubbing;
260 Объявляет — const bool bIsMouseOver = bShowMousePos && MousePosition.Y >= GetPosY() && MousePosition.Y < GetPosY() + GetHeight();
262 Если (bShowMousePos)
264   Объявляет — const FLinearColor MousePosLineColor(0.9f, 0.9f, 0.9f, 0.1f);
265   Объявляет — const FLinearColor MousePosTextBackgroundColor(0.9f, 0.9f, 0.9f, 1.0f);
266   Объявляет — FLinearColor MousePosTextForegroundColor(0.1f, 0.1f, 0.1f, 1.0f);
269   Объявляет — FString MousePosText;
270   Объявляет — const double MousePosTime = Viewport.SlateUnitsToTime(static_cast<float>(MousePosition.X));
271   Записывает в CrtMousePosTime значение MousePosTime
273   Объявляет — const double DT = 100.0 / Viewport.GetScaleX();
274   Объявляет — const double MousePosPrecision = FMath::Max(DT / 100.0, FTimeValue::Nanosecond);
275   Если (bIsMouseOver)
278     Записывает в MousePosText значение FormatTimeSplit(MousePosTime, MousePosPrecision)
280   Иначе
283     Записывает в MousePosText значение FormatTime(MousePosTime, MousePosPrecision)
286   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
287   Объявляет — const float FontScale = DrawContext.Geometry.Scale;
289   Объявляет — const float MousePosTextWidth = FMath::RoundToFloat(static_cast<float>(FontMeasureService->Measure(MousePosText, Font, FontScale).X / FontScale));
291   Если (!FMath::IsNearlyEqual(CrtMousePosTextWidth, MousePosTextWidth))
294     Записывает в CrtMousePosTextWidth значение CrtMousePosTextWidth * 0.6f + MousePosTextWidth * 0.4f
297   Объявляет — const float TextY = GetPosY() + 11.0f;
299   Объявляет — float X = static_cast<float>(MousePosition.X);
300   Объявляет — float W = CrtMousePosTextWidth + 4.0f;
301   Если (bIsSelecting && SelectionStartTime < SelectionEndTime)
304     Объявляет — float SelectionX1 = Viewport.TimeToSlateUnitsRounded(SelectionStartTime);
305     Объявляет — float SelectionX2 = Viewport.TimeToSlateUnitsRounded(SelectionEndTime);
306     Если (FMath::Abs(X - SelectionX1) > FMath::Abs(SelectionX2 - X))
308       Записывает в X значение SelectionX2 + W / 2.0f
310     Иначе
312       Записывает в X значение SelectionX1 - W / 2.0f
314     Записывает в MousePosTextForegroundColor значение FLinearColor(0.01f, 0.05f, 0.2f, 1.0f)
316   Иначе
322     Вызывает DrawContext.DrawBox(static_cast<float>(MousePosition.X), Viewport.GetPosY(), 1.0f, Viewport.GetHeight(), WhiteBrush, MousePosLineColor)
325     Вызывает DrawContext.DrawBox(static_cast<float>(MousePosition.X), GetPosY(), 1.0f, TextY - GetPosY(), WhiteBrush, MousePosTextBackgroundColor)
329   Вызывает DrawContext.DrawBox(X - W / 2.0f, TextY, W, 12.0f, WhiteBrush, MousePosTextBackgroundColor)
330   Операция — DrawContext.LayerId++
333   Вызывает DrawContext.DrawText(X - MousePosTextWidth / 2.0f, TextY, MousePosText, Font, MousePosTextForegroundColor)
334   Операция — DrawContext.LayerId++
338 Перебор — for (const TSharedRef<FTimeMarker>& TimeMarker : TimeMarkers)
340   Вызывает DrawTimeMarker(Context, *TimeMarker)
```

<a id="sym-978447"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::DrawTimeMarker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 346 · function

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::DrawTimeMarker(const ITimingTrackDrawContext & Context,const FTimeMarker & TimeMarker) const
```

AST · строки 346–442

```
348 Если (!TimeMarker.IsVisible())
350   Завершает вызов без значения
353 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
355 Объявляет — const float TimeMarkerX = Viewport.TimeToSlateUnitsRounded(TimeMarker.GetTime());
356 Объявляет — const float HalfWidth = TimeMarker.GetCrtTextWidth() / 2;
358 Если (TimeMarkerX < -HalfWidth || TimeMarkerX > Viewport.GetWidth() + HalfWidth)
360   Завершает вызов без значения
363 Объявляет — const float TimeMarkerY = GetPosY();
364 Объявляет — constexpr float BoxHeight = 12.0f;
366 Объявляет — FDrawContext& DrawContext = Context.GetDrawContext();
369 Вызывает DrawContext.DrawBox(TimeMarkerX, TimeMarkerY, 1.0f, Viewport.GetPosY() + Viewport.GetHeight() - TimeMarkerY, WhiteBrush, TimeMarker.GetColor())
370 Операция — DrawContext.LayerId++
372 Объявляет — const FVector2D& MousePosition = Context.GetMousePosition();
374 Объявляет — const bool bIsMouseOverTrack = !MousePosition.IsZero() && MousePosition.Y >= GetPosY() && MousePosition.Y < GetPosY() + GetHeight();
378 Объявляет — constexpr float FixedHalfWidth = 42.0f;
379 Объявляет — const bool bIsMouseOverMarker = bIsMouseOverTrack && MousePosition.Y >= GetPosY() + TimeMarkerY && MousePosition.Y < GetPosY() + TimeMarkerY + BoxHeight && MousePosition.X >= TimeMarkerX - FixedHalfWidth && MousePosition.X < TimeMarkerX + FixedHalfWidth;
386 Объявляет — FString TimeMarkerText;
387 Если (bIsMouseOverTrack)
389   Если (TimeMarker.GetName().Len() > 0)
391     Записывает в TimeMarkerText значение TimeMarker.GetName() + TEXT(": ")
395   Объявляет — const double DT = 100.0 / Viewport.GetScaleX();
396   Объявляет — const double Precision = FMath::Max(DT / 100.0, FTimeValue::Nanosecond);
398   Если (bIsMouseOverMarker)
401     Обновляет TimeMarkerText операцией += с FormatTimeSplit(TimeMarker.GetTime(), Precision)
403   Иначе
405     Обновляет TimeMarkerText операцией += с FormatTime(TimeMarker.GetTime(), Precision)
408 Иначе
410   Если (TimeMarker.GetName().Len() > 0)
412     Записывает в TimeMarkerText значение TimeMarker.GetName()
414   Иначе
416     Записывает в TimeMarkerText значение TEXT("T")
420 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
421 Объявляет — const float FontScale = DrawContext.Geometry.Scale;
423 Объявляет — const float TextWidth = FMath::RoundToFloat(static_cast<float>(FontMeasureService->Measure(TimeMarkerText, Font, FontScale).X / FontScale));
425 Если (!FMath::IsNearlyEqual(TimeMarker.GetCrtTextWidth(), TextWidth))
428   Вызывает TimeMarker.SetCrtTextWidthAnimated(TextWidth)
431 Объявляет — const FLinearColor TextBackgroundColor(TimeMarker.GetColor().CopyWithNewOpacity(1.0f));
432 Объявляет — const FLinearColor TextForegroundColor(0.07f, 0.07f, 0.07f, 1.0f);
435 Объявляет — const float BoxWidth = TimeMarker.GetCrtTextWidth() + 4.0f;
436 Вызывает DrawContext.DrawBox(TimeMarkerX - BoxWidth / 2, TimeMarkerY, BoxWidth, BoxHeight, WhiteBrush, TextBackgroundColor)
437 Операция — DrawContext.LayerId++
440 Вызывает DrawContext.DrawText(TimeMarkerX - TextWidth / 2, TimeMarkerY, TimeMarkerText, Font, TextForegroundColor)
441 Операция — DrawContext.LayerId++
```

<a id="sym-978448"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 446 · function

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 446–488

```
448 Объявляет — TArray<TSharedRef<FTimeMarker>> VisibleTimeMarkers;
449 Перебор — for (TSharedRef<FTimeMarker>& TimeMarker : TimeMarkers)
451   Если (TimeMarker->IsVisible())
453     Вызывает VisibleTimeMarkers.Add(TimeMarker)
457 Объявляет — FText CrtMousePosTimeText = FText::FromString(FormatTimeAuto(CrtMousePosTime, 2));
459 Если (VisibleTimeMarkers.Num() > 0)
462   Вызывает VisibleTimeMarkers.Sort([](const TSharedRef<FTimeMarker>& A, const TSharedRef<FTimeMarker>& B) -> bool { return A->GetName().Compare(B->GetName()) <= 0; })
464   Вызывает MenuBuilder.BeginSection("TimeMarkers", LOCTEXT("ContextMenu_Section_TimeMarkers", "Time Markers"))
466   Перебор — for (TSharedRef<FTimeMarker>& TimeMarker : VisibleTimeMarkers)
468     Объявляет — FUIAction Action_MoveTimeMarker ( FExecuteAction::CreateSP(this, &FTimeRulerTrack::ContextMenu_MoveTimeMarker_Execute, TimeMarker), FCanExecuteAction() );
473     Объявляет — const FString& MarkerNameString = TimeMarker->GetName();
474     Объявляет — const FText MarkerNameText = FText::FromString((MarkerNameString.Len() > 0) ? MarkerNameString : TEXT("T"));
475     Вызывает MenuBuilder.AddMenuEntry ( FText::Format(LOCTEXT("ContextMenu_MoveTimeMarker_Fmt", "Move Time Marker '{0}' (\u2192 {1})"), MarkerNameText, CrtMousePosTimeText), FText::Format(LOCTEXT("ContextMenu_MoveTimeMarker_Desc_Fmt", "Move the time marker '{0}' at the current mouse position ({1})."), MarkerNameText, CrtMousePosTimeText), FSlateIcon(), Action_MoveTimeMarker, NAME_None, EUserInterfaceActionType::Button )
486   Вызывает MenuBuilder.EndSection()
```

<a id="sym-978449"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::BuildContextMenu::__anonb8d5d6530102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 462 · function

```
bool UE::Insights::TimingProfiler::FTimeRulerTrack::BuildContextMenu::__anonb8d5d6530102(const TSharedRef<FTimeMarker>& A, const TSharedRef<FTimeMarker>& B)
```

Лямбда AST · строки 462–462

```
462 Захват лямбды — []
462 Возвращает A->GetName().Compare(B->GetName()) <= 0
```

<a id="sym-978450"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::ContextMenu_MoveTimeMarker_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.cpp, строка 492 · function

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::ContextMenu_MoveTimeMarker_Execute(TSharedRef<FTimeMarker> InTimeMarker)
```

Передаёт управление InTimeMarker->SetTime с аргументами CrtMousePosTime. Сам вызов записан как отдельная инструкция.

AST · строки 492–495

```
494 Вызывает InTimeMarker->SetTime(CrtMousePosTime)
```

<a id="sym-978451"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::FTimeRulerTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 31 · prototype

```
UE::Insights::TimingProfiler::FTimeRulerTrack::FTimeRulerTrack()
```

Реализация для этой записи пока не установлена.

<a id="sym-978452"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::~FTimeRulerTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 32 · prototype

```
UE::Insights::TimingProfiler::FTimeRulerTrack::~FTimeRulerTrack()
```

[Разбор связанной реализации](symbols-0979.md#sym-978434)

<a id="sym-978453"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 34 · prototype

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::Reset()
```

[Разбор связанной реализации](symbols-0979.md#sym-978435)

<a id="sym-978454"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::SetSelection

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 36 · prototype

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::SetSelection(const bool bInIsSelecting,const double InSelectionStartTime,const double InSelectionEndTime)
```

[Разбор связанной реализации](symbols-0979.md#sym-978436)

<a id="sym-978455"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::GetTimeMarkers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 38 · function

```
TArray<TSharedRef<FTimeMarker>> & UE::Insights::TimingProfiler::FTimeRulerTrack::GetTimeMarkers()
```

Границы Ctags · строки 38–38

```
38 Возвращает TimeMarkers
```

<a id="sym-978456"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::GetTimeMarkers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 39 · function

```
const TArray<TSharedRef<FTimeMarker>> & UE::Insights::TimingProfiler::FTimeRulerTrack::GetTimeMarkers() const
```

Границы Ctags · строки 39–39

```
39 Возвращает TimeMarkers
```

<a id="sym-978457"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::AddTimeMarker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 40 · prototype

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::AddTimeMarker(TSharedRef<FTimeMarker> InTimeMarker)
```

[Разбор связанной реализации](symbols-0979.md#sym-978437)

<a id="sym-978458"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::RemoveTimeMarker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 41 · prototype

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::RemoveTimeMarker(TSharedRef<FTimeMarker> InTimeMarker)
```

[Разбор связанной реализации](symbols-0979.md#sym-978438)

<a id="sym-978459"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::RemoveAllTimeMarkers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 42 · prototype

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::RemoveAllTimeMarkers()
```

[Разбор связанной реализации](symbols-0979.md#sym-978439)

<a id="sym-978460"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::GetTimeMarkerByName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 44 · prototype

```
TSharedPtr<FTimeMarker> UE::Insights::TimingProfiler::FTimeRulerTrack::GetTimeMarkerByName(const FString & InTimeMarkerName)
```

[Разбор связанной реализации](symbols-0979.md#sym-978440)

<a id="sym-978461"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::GetTimeMarkerAtPos

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 45 · prototype

```
TSharedPtr<FTimeMarker> UE::Insights::TimingProfiler::FTimeRulerTrack::GetTimeMarkerAtPos(const FVector2D & InPosition,const FTimingTrackViewport & InViewport)
```

[Разбор связанной реализации](symbols-0979.md#sym-978441)

<a id="sym-978462"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::IsScrubbing

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 47 · function

```
bool UE::Insights::TimingProfiler::FTimeRulerTrack::IsScrubbing() const
```

AST · строки 47–47

```
47 Возвращает bIsScrubbing
```

<a id="sym-978463"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::GetScrubbingTimeMarker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 48 · function

```
TSharedRef<FTimeMarker> UE::Insights::TimingProfiler::FTimeRulerTrack::GetScrubbingTimeMarker()
```

Возвращает результат TimeMarkers.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает TimeMarkers.Last()
```

<a id="sym-978464"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::StartScrubbing

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 49 · prototype

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::StartScrubbing(TSharedRef<FTimeMarker> InTimeMarker)
```

[Разбор связанной реализации](symbols-0979.md#sym-978442)

<a id="sym-978465"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::StopScrubbing

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 50 · prototype

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::StopScrubbing()
```

[Разбор связанной реализации](symbols-0979.md#sym-978443)

<a id="sym-978466"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::PostUpdate

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 52 · prototype

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978444)

<a id="sym-978467"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::Draw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 53 · prototype

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978445)

<a id="sym-978468"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 54 · prototype

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978446)

<a id="sym-978469"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 56 · prototype

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0979.md#sym-978448)

<a id="sym-978470"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::DrawTimeMarker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 59 · prototype

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::DrawTimeMarker(const ITimingTrackDrawContext & Context,const FTimeMarker & TimeMarker) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978447)

<a id="sym-978471"></a>

## UE::Insights::TimingProfiler::FTimeRulerTrack::ContextMenu_MoveTimeMarker_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/TimeRulerTrack.h, строка 60 · prototype

```
void UE::Insights::TimingProfiler::FTimeRulerTrack::ContextMenu_MoveTimeMarker_Execute(TSharedRef<FTimeMarker> InTimeMarker)
```

[Разбор связанной реализации](symbols-0979.md#sym-978450)

<a id="sym-978472"></a>

## UE::Insights::TimingProfiler::__anon007831af0111::GetContrastTextColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 45 · function

```
FLinearColor UE::Insights::TimingProfiler::__anon007831af0111::GetContrastTextColor(const FLinearColor & BackgroundColor)
```

AST · строки 45–49

```
47 Объявляет — const bool bIsDarkColor = BackgroundColor.GetLuminance() < 0.4f;
48 Возвращает bIsDarkColor ? FLinearColor::White : FLinearColor::Black
```

<a id="sym-978473"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::FUserAnnotationsTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 54 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::FUserAnnotationsTimingTrack(TSharedPtr<FUserAnnotationStore> InAnnotationStore)
```

AST · строки 54–70

```
55 Инициализирует — : FBaseTimingTrack(TEXT("UserAnnotationsTrack")) , AnnotationStore(InAnnotationStore) , Header(*this) , WhiteBrush(FAppStyle::Get().GetBrush("WhiteBrush")) , Font(FAppStyle::Get().GetFontStyle("SmallFont"))
61 Вызывает SetName(TEXT("Annotations"))
62 Вызывает SetValidLocations(ETimingTrackLocation::TopDocked | ETimingTrackLocation::BottomDocked)
63 Вызывает SetOrder(FTimingTrackOrder::Markers + 1)
66 Вызывает Header.SetCanBeCollapsed(false)
67 Вызывает Header.SetIsCollapsed(false)
69 Вызывает SetHeight(20.0f)
```

<a id="sym-978474"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::Snap

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 74 · function

```
double UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::Snap(double Time,double SnapTolerance) const
```

AST · строки 74–112

```
76 Если (!AnnotationStore.IsValid())
78   Возвращает Time
81 Объявляет — double SnapTime = Time;
82 Объявляет — double SnapDistance = SnapTolerance;
84 Перебор — for (const FUserAnnotation& Annotation : AnnotationStore->GetAllAnnotations())
86   Если (!Annotation.bVisible)
88     Переходит к следующей итерации — continue;
92   Объявляет — const double Distance = FMath::Abs(Annotation.Time - Time);
93   Если (Distance < SnapDistance)
95     Записывает в SnapDistance значение Distance
96     Записывает в SnapTime значение Annotation.Time
100   Если (Annotation.IsRange())
102     Объявляет — const double EndDistance = FMath::Abs(Annotation.EndTime - Time);
103     Если (EndDistance < SnapDistance)
105       Записывает в SnapDistance значение EndDistance
106       Записывает в SnapTime значение Annotation.EndTime
111 Возвращает SnapTime
```

<a id="sym-978475"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 116 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::Reset()
```

AST · строки 116–122

```
118 Вызывает FBaseTimingTrack::Reset()
119 Вызывает Header.Reset()
120 Вызывает ResetCache()
121 Записывает в ChangeNumber значение 0
```

<a id="sym-978476"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PreUpdate

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 126 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PreUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 126–201

```
128 Вызывает Header.UpdateSize()
131 Объявляет — const int32 TotalCount = AnnotationStore.IsValid() ? AnnotationStore->GetAllAnnotations().Num() : 0;
132 Объявляет — const bool bHasAnnotations = (TotalCount > 0);
134 Объявляет — int32 VisibleInView = 0;
135 Если (AnnotationStore.IsValid() && bHasAnnotations)
137   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
138   Объявляет — const double NewViewStart = Viewport.GetStartTime();
139   Объявляет — const double NewViewEnd = Viewport.GetEndTime();
140   Объявляет — const uint64 NewChangeNum = AnnotationStore->GetChangeNumber();
142   Если (CachedVisibleInView >= 0 && CachedViewStartTime == NewViewStart && CachedViewEndTime == NewViewEnd && CachedVisibleChangeNumber == NewChangeNum)
147     Записывает в VisibleInView значение CachedVisibleInView
149   Иначе
151     Вызывает AnnotationStore->EnumerateAnnotations(NewViewStart, NewViewEnd, [&VisibleInView](const FUserAnnotation& Annotation) { if (Annotation.bVisible) { ++VisibleInView; } })
159     Записывает в CachedVisibleInView значение VisibleInView
160     Записывает в CachedViewStartTime значение NewViewStart
161     Записывает в CachedViewEndTime значение NewViewEnd
162     Записывает в CachedVisibleChangeNumber значение NewChangeNum
166 Объявляет — float DesiredHeight = 0.0f;
167 Если (!bCanPersist)
169   Записывает в DesiredHeight значение 22.0f
171 Иначе
171   Если (VisibleInView > 0)
173     Записывает в DesiredHeight значение 22.0f
175 Объявляет — const bool bExpanded = (DesiredHeight > 0.0f);
178 Объявляет — const float CurrentHeight = GetHeight();
179 Если (FMath::Abs(CurrentHeight - DesiredHeight) < 0.5f)
181   Если (CurrentHeight != DesiredHeight)
183     Вызывает SetHeight(DesiredHeight)
186 Иначе
186   Если (CurrentHeight < DesiredHeight)
188     Объявляет — const float NewHeight = FMath::CeilToFloat(CurrentHeight * 0.9f + DesiredHeight * 0.1f);
189     Вызывает SetHeight(NewHeight)
191   Иначе
191     Если (CurrentHeight > DesiredHeight)
193       Объявляет — const float NewHeight = FMath::FloorToFloat(CurrentHeight * 0.9f + DesiredHeight * 0.1f);
194       Вызывает SetHeight(NewHeight)
197 Если (Header.IsCollapsed() == bExpanded)
199   Вызывает Header.SetIsCollapsed(!bExpanded)
```

<a id="sym-978477"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PreUpdate::__anon007831af0202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 153 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PreUpdate::__anon007831af0202(const FUserAnnotation& Annotation)
```

Лямбда AST · строки 153–158

```
152 Захват лямбды — [&VisibleInView]
154 Если (Annotation.bVisible)
156   Операция — ++VisibleInView
```

<a id="sym-978478"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 205 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::Update(const ITimingTrackUpdateContext & Context)
```

AST · строки 205–220

```
207 Вызывает Header.Update(Context)
209 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
211 Объявляет — const uint64 NewChangeNumber = AnnotationStore.IsValid() ? AnnotationStore->GetChangeNumber() : 0;
213 Если (IsDirty() || Viewport.IsHorizontalViewportDirty() || ChangeNumber != NewChangeNumber)
215   Вызывает ClearDirtyFlag()
216   Записывает в ChangeNumber значение NewChangeNumber
217   Вызывает ResetCache()
218   Вызывает UpdateDrawState(Context)
```

<a id="sym-978479"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PostUpdate

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 224 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

Передаёт управление Header.PostUpdate с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает Header.PostUpdate(Context)
```

<a id="sym-978480"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::UpdateDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 231 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::UpdateDrawState(const ITimingTrackUpdateContext & Context)
```

AST · строки 231–446

```
233 Если (!AnnotationStore.IsValid())
235   Завершает вызов без значения
238 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
239 Объявляет — const double ViewStartTime = Viewport.GetStartTime();
240 Объявляет — const double ViewEndTime = Viewport.GetEndTime();
241 Объявляет — const float ViewWidth = Viewport.GetWidth();
243 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
247 Объявляет — TArray<const FUserAnnotation*> SortedAnnotations;
248 Вызывает AnnotationStore->EnumerateAnnotations(ViewStartTime, ViewEndTime, [&SortedAnnotations](const FUserAnnotation& Annotation) { SortedAnnotations.Add(&Annotation); })
253 Вызывает Algo::SortBy(SortedAnnotations, [](const FUserAnnotation* Annotation) { return Annotation->Time; })
257 Объявляет — TArray<const FUserAnnotation*> VisibleAnnotations;
258 Вызывает VisibleAnnotations.Reserve(SortedAnnotations.Num())
259 Перебор — for (const FUserAnnotation* Annotation : SortedAnnotations)
261   Если (Annotation->bVisible)
263     Вызывает VisibleAnnotations.Add(Annotation)
273 Цикл — for (int32 i = 0; i < VisibleAnnotations.Num(); ++i)
275   Объявляет — const FUserAnnotation* Annotation = VisibleAnnotations[i];
277   Объявляет — const float X1 = Viewport.TimeToSlateUnitsRounded(Annotation->Time);
278   Объявляет — const float X2 = Annotation->IsRange() ? Viewport.TimeToSlateUnitsRounded(Annotation->EndTime) : X1;
280   Если (X2 < -100.0f || X1 > ViewWidth + 100.0f)
282     Переходит к следующей итерации — continue;
287   Если (Annotation->IsRange())
289     Объявляет — FUserAnnotationRangeInfo RangeInfo;
290     Записывает в RangeInfo.X1 значение FMath::Max(X1, -100.0f)
291     Записывает в RangeInfo.X2 значение FMath::Min(X2, ViewWidth + 100.0f)
292     Записывает в RangeInfo.Color значение Annotation->Color
293     Записывает в RangeInfo.Id значение Annotation->Id
294     Записывает в RangeInfo.ThreadName значение Annotation->ThreadName
295     Записывает в RangeInfo.bHasEventAnchor значение Annotation->HasEventAnchor()
296     Вызывает AnnotationRanges.Add(MoveTemp(RangeInfo))
301   Объявляет — FUserAnnotationBoxInfo BoxInfo;
302   Записывает в BoxInfo.X значение X1 - 0.5f
303   Записывает в BoxInfo.W значение 1.0f
304   Записывает в BoxInfo.Color значение Annotation->Color
305   Записывает в BoxInfo.ThreadName значение Annotation->ThreadName
306   Вызывает AnnotationBoxes.Add(BoxInfo)
317   Объявляет — const float X1Precise = Viewport.TimeToSlateUnits(Annotation->Time);
318   Объявляет — const float NextAnnotationXPrecise = (i + 1 < VisibleAnnotations.Num()) ? Viewport.TimeToSlateUnits(VisibleAnnotations[i + 1]->Time) : static_cast<float>(ViewWidth);
321   Объявляет — const float LabelGap = 4.0f;
322   Объявляет — const float WidthUntilNext = FMath::Max(0.0f, NextAnnotationXPrecise - (X1Precise + LabelPadH) - LabelGap);
326   Объявляет — const bool bCenterInRange = Annotation->IsRange() && !Annotation->HasEventAnchor();
327   Объявляет — const float X2Precise = Annotation->IsRange() ? Viewport.TimeToSlateUnits(Annotation->EndTime) : X1Precise;
330   Объявляет — const float AvailableWidth = bCenterInRange ? FMath::Min(WidthUntilNext, FMath::Max(0.0f, X2Precise - X1Precise)) : WidthUntilNext;
335   Если (AvailableWidth < LabelIconOnlyBoxW)
339   Иначе
341     Объявляет — FUserAnnotationTextInfo TextInfo;
342     Записывает в TextInfo.Color значение Annotation->Color
343     Записывает в TextInfo.Id значение Annotation->Id
344     Записывает в TextInfo.Time значение Annotation->Time
346     Объявляет — const float AvailableText = FMath::Max(0.0f, AvailableWidth - LabelFullBoxExtra);
347     Объявляет — FString DisplayText = Annotation->Text;
348     Объявляет — float MeasuredText = 0.0f;
350     Если (AvailableText > 0.0f && !DisplayText.IsEmpty())
354       Объявляет — const int32 LastWholeIdx = FontMeasureService->FindLastWholeCharacterIndexBeforeOffset( FStringView(DisplayText), Font, FMath::RoundToInt(AvailableText));
356       Если (LastWholeIdx < 0)
359         Вызывает DisplayText.Empty()
361       Иначе
361         Если (LastWholeIdx + 1 < DisplayText.Len())
363           Вызывает DisplayText.LeftInline(LastWholeIdx + 1)
365       Записывает в MeasuredText значение FMath::Min( static_cast<float>(FontMeasureService->Measure(DisplayText, Font).X), AvailableText)
369     Иначе
372       Вызывает DisplayText.Empty()
375     Объявляет — const float BoxW = DisplayText.IsEmpty() ? LabelIconOnlyBoxW : (MeasuredText + LabelFullBoxExtra);
379     Если (bCenterInRange && BoxW <= (X2 - X1))
381       Объявляет — const float RangeCenter = (X1 + X2) * 0.5f;
383       Объявляет — const float MaxRight = FMath::Min(X2, NextAnnotationXPrecise - LabelGap);
384       Записывает в TextInfo.X значение FMath::Clamp(RangeCenter - BoxW * 0.5f, X1, MaxRight - BoxW)
386     Иначе
388       Записывает в TextInfo.X значение X1 + LabelPadH
391     Записывает в TextInfo.Width значение BoxW
392     Записывает в TextInfo.Text значение MoveTemp(DisplayText)
393     Вызывает AnnotationTexts.Add(MoveTemp(TextInfo))
401   Если (Annotation->HasEventAnchor())
403     Объявляет — const float EvX1Precise = Viewport.TimeToSlateUnits(Annotation->EventStartTime);
404     Объявляет — const float EvX2Precise = Viewport.TimeToSlateUnits(Annotation->EventEndTime);
405     Объявляет — const float EvX1 = Viewport.TimeToSlateUnitsRounded(Annotation->EventStartTime);
406     Объявляет — const float EvX2 = Viewport.TimeToSlateUnitsRounded(Annotation->EventEndTime);
408     Если (EvX2Precise >= -1000.0f && EvX1Precise <= ViewWidth + 1000.0f)
410       Объявляет — FUserAnnotationEventAnchorInfo AnchorInfo;
411       Записывает в AnchorInfo.X1 значение FMath::Max(EvX1, -1000.0f)
412       Записывает в AnchorInfo.X2 значение FMath::Min(EvX2, ViewWidth + 1000.0f)
415       Записывает в AnchorInfo.PreciseWidth значение FMath::Max(0.0f, EvX2Precise - EvX1Precise)
416       Записывает в AnchorInfo.Depth значение Annotation->EventDepth
417       Записывает в AnchorInfo.Color значение Annotation->Color
418       Записывает в AnchorInfo.Text значение Annotation->Text
419       Записывает в AnchorInfo.ThreadName значение Annotation->ThreadName
420       Записывает в AnchorInfo.Id значение Annotation->Id
421       Вызывает EventAnchors.Add(MoveTemp(AnchorInfo))
427 Если (AnnotationTexts.Num() > 1)
429   Вызывает Algo::SortBy(AnnotationTexts, [](const FUserAnnotationTextInfo& T) { return T.X; })
430   Объявляет — constexpr float CollisionGap = 2.0f;
431   Объявляет — float KeptRightEdge = -FLT_MAX;
432   Вызывает AnnotationTexts.RemoveAll([&KeptRightEdge](const FUserAnnotationTextInfo& T) { if (T.X < KeptRightEdge + CollisionGap) { return true; } KeptRightEdge = T.X + T.Width; return false; })
444 Объявляет — const float HeaderEffectiveW = static_cast<float>(FontMeasureService->Measure(GetName(), Font).X) + 6.0f;
445 Вызывает AnnotationTexts.RemoveAll([HeaderEffectiveW](const FUserAnnotationTextInfo& T) { return T.X < HeaderEffectiveW; })
```

<a id="sym-978481"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::UpdateDrawState::__anon007831af0302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 250 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::UpdateDrawState::__anon007831af0302(const FUserAnnotation& Annotation)
```

Лямбда AST · строки 250–252

```
249 Захват лямбды — [&SortedAnnotations]
251 Вызывает SortedAnnotations.Add(&Annotation)
```

<a id="sym-978482"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::UpdateDrawState::__anon007831af0402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 253 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::UpdateDrawState::__anon007831af0402(const FUserAnnotation* Annotation)
```

Лямбда AST · строки 253–253

```
253 Захват лямбды — []
253 Возвращает Annotation->Time
```

<a id="sym-978483"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::UpdateDrawState::__anon007831af0502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 429 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::UpdateDrawState::__anon007831af0502(const FUserAnnotationTextInfo& T)
```

Лямбда AST · строки 429–429

```
429 Захват лямбды — []
429 Возвращает T.X
```

<a id="sym-978484"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::UpdateDrawState::__anon007831af0602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 433 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::UpdateDrawState::__anon007831af0602(const FUserAnnotationTextInfo& T)
```

Лямбда AST · строки 433–440

```
432 Захват лямбды — [&KeptRightEdge]
434 Если (T.X < KeptRightEdge + CollisionGap)
436   Возвращает true
438 Записывает в KeptRightEdge значение T.X + T.Width
439 Возвращает false
```

<a id="sym-978485"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::UpdateDrawState::__anon007831af0702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 445 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::UpdateDrawState::__anon007831af0702(const FUserAnnotationTextInfo& T)
```

Лямбда AST · строки 445–445

```
445 Захват лямбды — [HeaderEffectiveW]
445 Возвращает T.X < HeaderEffectiveW
```

<a id="sym-978486"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::Draw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 450 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 450–576

```
454 Объявляет — const bool bEmpty = !AnnotationStore.IsValid() || AnnotationStore->GetAllAnnotations().Num() == 0;
455 Если (bEmpty && bCanPersist)
457   Завершает вызов без значения
461 Если (bCanPersist && GetHeight() < 4.0f)
463   Завершает вызов без значения
466 Вызывает Header.Draw(Context)
470 Если (!bCanPersist)
472   Объявляет — FDrawContext& BannerCtx = Context.GetDrawContext();
473   Объявляет — const TSharedRef<FSlateFontMeasure> BannerMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
475   Объявляет — const FString BannerText = TEXT("Annotations disabled — trace folder or sidecar .ini is read-only.");
476   Объявляет — const FVector2D BannerSize = BannerMeasure->Measure(BannerText, Font);
477   Объявляет — const float BannerH = static_cast<float>(BannerSize.Y) + 4.0f;
478   Объявляет — const float BannerY = GetPosY() + 1.0f;
479   Объявляет — const float BannerX = 8.0f;
480   Вызывает BannerCtx.DrawBox(0.0f, BannerY, Context.GetViewport().GetWidth(), BannerH, WhiteBrush, FLinearColor(0.35f, 0.15f, 0.15f, 0.75f))
482   Вызывает BannerCtx.DrawText(BannerX, BannerY + 2.0f, BannerText, Font, FLinearColor(1.0f, 0.9f, 0.9f, 1.0f))
486   Если (bEmpty)
488     Завершает вызов без значения
492 Если (Header.IsCollapsed())
494   Завершает вызов без значения
497 Объявляет — FDrawContext& DrawContext = Context.GetDrawContext();
498 Объявляет — const float TrackY = GetPosY();
499 Объявляет — const float TrackH = GetHeight();
501 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
504 Объявляет — const FLinearColor TextBoxBorder(0.5f, 0.5f, 0.5f, 0.6f);
505 Объявляет — const FSlateBrush* AnnotationBrush = FInsightsStyle::GetBrush("Icons.Annotation");
509 Перебор — for (const FUserAnnotationRangeInfo& Range : AnnotationRanges)
511   Объявляет — const float RangeW = Range.X2 - Range.X1;
512   Если (Range.bHasEventAnchor)
515     Объявляет — const FLinearColor BracketColor(Range.Color.R, Range.Color.G, Range.Color.B, 0.9f);
516     Объявляет — const float BracketCapH = FMath::Min(TrackH * 0.6f, 10.0f);
517     Объявляет — const float BracketCapY = TrackY + (TrackH - BracketCapH) * 0.5f;
518     Объявляет — const float LineY = TrackY + (TrackH - 1.0f) * 0.5f;
520     Вызывает DrawContext.DrawBox(Range.X1, BracketCapY, 1.0f, BracketCapH, WhiteBrush, BracketColor)
521     Вызывает DrawContext.DrawBox(Range.X2 - 1.0f, BracketCapY, 1.0f, BracketCapH, WhiteBrush, BracketColor)
523     Объявляет — const float DashStartX = Range.X1 + 3.0f;
524     Объявляет — const float DashEndX = Range.X2 - 2.0f;
525     Объявляет — const float DashLen = 4.0f;
526     Объявляет — const float DashGap = 3.0f;
527     Цикл — for (float X = DashStartX; X + 1.0f < DashEndX; X += DashLen + DashGap)
529       Объявляет — const float SegLen = FMath::Min(DashLen, DashEndX - X);
530       Если (SegLen >= 1.0f)
532         Вызывает DrawContext.DrawBox(X, LineY, SegLen, 1.0f, WhiteBrush, BracketColor)
536   Иначе
538     Вызывает DrawContext.DrawBox(Range.X1, TrackY, RangeW, TrackH, WhiteBrush, FLinearColor(Range.Color.R, Range.Color.G, Range.Color.B, 0.3f))
544 Перебор — for (const FUserAnnotationBoxInfo& Box : AnnotationBoxes)
546   Вызывает DrawContext.DrawBox(Box.X, TrackY, Box.W, TrackH, WhiteBrush, FLinearColor(Box.Color.R, Box.Color.G, Box.Color.B, 0.25f))
553 Объявляет — const float LabelTextH = static_cast<float>(FontMeasureService->Measure(TEXT("Mg"), Font).Y);
554 Объявляет — const float LabelBoxH = LabelTextH + LabelPadV * 2.0f;
555 Перебор — for (const FUserAnnotationTextInfo& TextInfo : AnnotationTexts)
557   Объявляет — const bool bIconOnly = TextInfo.Text.IsEmpty();
558   Объявляет — const float BoxW = TextInfo.Width;
559   Объявляет — const float BoxX = TextInfo.X;
560   Объявляет — const float BoxY = TrackY + (TrackH - LabelBoxH) * 0.5f;
562   Объявляет — const FLinearColor LabelTintBg(TextInfo.Color.R, TextInfo.Color.G, TextInfo.Color.B, 0.85f);
563   Вызывает DrawContext.DrawBox(BoxX, BoxY, BoxW, LabelBoxH, WhiteBrush, LabelTintBg)
564   Вызывает DrawContext.DrawBox(BoxX, BoxY, BoxW, 1.0f, WhiteBrush, TextBoxBorder)
565   Вызывает DrawContext.DrawBox(BoxX, BoxY + LabelBoxH - 1.0f, BoxW, 1.0f, WhiteBrush, TextBoxBorder)
566   Вызывает DrawContext.DrawBox(BoxX, BoxY, 1.0f, LabelBoxH, WhiteBrush, TextBoxBorder)
567   Вызывает DrawContext.DrawBox(BoxX + BoxW - 1.0f, BoxY, 1.0f, LabelBoxH, WhiteBrush, TextBoxBorder)
568   Вызывает DrawContext.DrawBox(BoxX + LabelPadH, BoxY + (LabelBoxH - LabelIconSize) * 0.5f, LabelIconSize, LabelIconSize, AnnotationBrush, GetContrastTextColor(LabelTintBg))
570   Если (!bIconOnly)
572     Вызывает DrawContext.DrawText(BoxX + LabelPadH + LabelIconSize + LabelIconGap, BoxY + LabelPadV, TextInfo.Text, Font, GetContrastTextColor(LabelTintBg))
```

<a id="sym-978487"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 580 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

AST · строки 580–977

```
585 Если (!IsVisible())
587   Завершает вызов без значения
590 Объявляет — FDrawContext& DrawContext = Context.GetDrawContext();
592 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
595 Объявляет — const FLinearColor CalloutBorder(0.15f, 0.15f, 0.15f, 0.85f);
600 Объявляет — TMap<FBaseTimingTrack*, TPair<float, float>> TrackBoundsCache;
601 Если (Session)
603   Объявляет — TSet<FString> NeededTrackNames;
604   Перебор — for (const FUserAnnotationRangeInfo& Range : AnnotationRanges)
606     Если (!Range.bHasEventAnchor && !Range.ThreadName.IsEmpty())
606       Вызывает NeededTrackNames.Add(Range.ThreadName)
608   Перебор — for (const FUserAnnotationBoxInfo& Box : AnnotationBoxes)
610     Если (!Box.ThreadName.IsEmpty())
610       Вызывает NeededTrackNames.Add(Box.ThreadName)
612   Перебор — for (const FUserAnnotationEventAnchorInfo& Anchor : EventAnchors)
614     Если (!Anchor.ThreadName.IsEmpty())
614       Вызывает NeededTrackNames.Add(Anchor.ThreadName)
616   Если (NeededTrackNames.Num() > 0)
618     Вызывает TrackBoundsCache.Reserve(NeededTrackNames.Num())
620     Объявляет — TMap<FString, TSharedPtr<FBaseTimingTrack>> NameToTrack;
621     Вызывает NameToTrack.Reserve(NeededTrackNames.Num())
622     Вызывает Session->EnumerateTracks([&TrackBoundsCache, &NeededTrackNames, &NameToTrack](TSharedPtr<FBaseTimingTrack> Track) { if (Track.IsValid() && Track->IsVisible() && NeededTrackNames.Contains(Track->GetName())) { TrackBoundsCache.Add(Track.Get(), TPair<float, float>(Track->GetPosY(), Track->GetHeight())); NameToTrack.Add(Track->GetName(), Track); } })
633     Объявляет — auto ResolveFromName = [&NameToTrack](const FString& InTrackName) -> TWeakPtr<FBaseTimingTrack> { if (InTrackName.IsEmpty()) { return TWeakPtr<FBaseTimingTrack>(); } if (const TSharedPtr<FBaseTimingTrack>* Found = NameToTrack.Find(InTrackName)) { return *Found; } return TWeakPtr<FBaseTimingTrack>(); };
639     Перебор — for (const FUserAnnotationRangeInfo& Range : AnnotationRanges)
641       Записывает в Range.ResolvedTrack значение ResolveFromName(Range.ThreadName)
643     Перебор — for (const FUserAnnotationBoxInfo& Box : AnnotationBoxes)
645       Записывает в Box.ResolvedTrack значение ResolveFromName(Box.ThreadName)
647     Перебор — for (const FUserAnnotationEventAnchorInfo& Anchor : EventAnchors)
649       Записывает в Anchor.ResolvedTrack значение ResolveFromName(Anchor.ThreadName)
655 Если (bShowAnnotationMarkers)
657   Перебор — for (const FUserAnnotationRangeInfo& Range : AnnotationRanges)
659     Если (Range.bHasEventAnchor)
661       Переходит к следующей итерации — continue;
663     Объявляет — const float RangeW = Range.X2 - Range.X1;
665     Если (TSharedPtr<FBaseTimingTrack> Track = Range.ResolvedTrack.Pin())
667       Если (const TPair<float, float>* Bounds = TrackBoundsCache.Find(Track.Get()))
669         Вызывает DrawContext.DrawBox(Range.X1, Bounds->Key, RangeW, Bounds->Value, WhiteBrush, FLinearColor(Range.Color.R, Range.Color.G, Range.Color.B, 0.15f))
675   Перебор — for (const FUserAnnotationBoxInfo& Box : AnnotationBoxes)
678     Если (TSharedPtr<FBaseTimingTrack> Track = Box.ResolvedTrack.Pin())
680       Если (const TPair<float, float>* Bounds = TrackBoundsCache.Find(Track.Get()))
682         Вызывает DrawContext.DrawBox(Box.X, Bounds->Key, Box.W, Bounds->Value, WhiteBrush, FLinearColor(Box.Color.R, Box.Color.G, Box.Color.B, 0.25f))
690 Если (bShowAnnotationMarkers)
692   Объявляет — const float ViewY = Context.GetViewport().GetPosY();
693   Объявляет — const float ViewH = Context.GetViewport().GetHeight();
695   Перебор — for (const FUserAnnotationRangeInfo& Range : AnnotationRanges)
697     Если (Range.bHasEventAnchor)
699       Переходит к следующей итерации — continue;
701     Объявляет — const float RangeW = Range.X2 - Range.X1;
702     Объявляет — const FLinearColor ExtColor(Range.Color.R, Range.Color.G, Range.Color.B, 0.08f);
703     Вызывает DrawContext.DrawBox(Range.X1, ViewY, RangeW, ViewH, WhiteBrush, ExtColor)
705   Перебор — for (const FUserAnnotationBoxInfo& Box : AnnotationBoxes)
707     Объявляет — const FLinearColor ExtColor(Box.Color.R, Box.Color.G, Box.Color.B, 0.15f);
708     Вызывает DrawContext.DrawBox(Box.X, ViewY, Box.W, ViewH, WhiteBrush, ExtColor)
710   Операция — DrawContext.LayerId++
714 Если (EventAnchors.Num() > 0)
716   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
717   Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
720   Объявляет — const float ScrollableTopY = Viewport.GetPosY() + Viewport.GetTopOffset();
721   Объявляет — const float ScrollableBottomY = ScrollableTopY + Viewport.GetScrollableAreaHeight();
724   Операция — struct FCalloutPlacement { int32 AnchorIdx = INDEX_NONE; float BoxX = 0.0f; float BoxY = 0.0f; float BoxW = 0.0f; float BoxH = 0.0f; float EventY = 0.0f; float EventH = 0.0f; bool bCalloutAbove = true; int32 MergedCount = 0; FString DisplayText; }
737   Объявляет — TArray<FCalloutPlacement> Placements;
738   Вызывает Placements.Reserve(EventAnchors.Num())
740   Объявляет — const FSlateFontInfo& CalloutFont = Font;
742   Объявляет — const float EventCalloutPadH = 6.0f;
743   Объявляет — const float EventCalloutPadV = 4.0f;
744   Объявляет — const float EventIconSize = 12.0f;
745   Объявляет — const float EventIconGap = 4.0f;
746   Объявляет — const float CalloutGap = 14.0f;
747   Объявляет — const float ViewWidth = Viewport.GetWidth();
749   Объявляет — const float MaxCalloutTextW = 240.0f;
751   Объявляет — auto FitTextToWidth = [&](const FString& InText, float MaxWidth) -> FString { const FVector2D Size = FontMeasureService->Measure(InText, CalloutFont); if (static_cast<float>(Size.X) <= MaxWidth) { return InText; } const FVector2D EllipsisSize = FontMeasureService->Measure(TEXT("..."), CalloutFont); const float AvailableW = FMath::Max(MaxWidth - static_cast<float>(EllipsisSize.X), 0.0f); const int32 LastWholeIdx = FontMeasureService->FindLastWholeCharacterIndexBeforeOffset( FStringView(InText), CalloutFont, FMath::RoundToInt(AvailableW)); if (LastWholeIdx < 0) { return FString(TEXT("...")); } return InText.Left(LastWholeIdx + 1) + TEXT("..."); };
770   Объявляет — const FVector2D SuffixSize = FontMeasureService->Measure(TEXT(" (+99)"), CalloutFont);
771   Объявляет — const float CoalesceSuffixSlack = FMath::CeilToFloat(static_cast<float>(SuffixSize.X));
773   Цикл — for (int32 AnchorIdx = 0; AnchorIdx < EventAnchors.Num(); ++AnchorIdx)
775     Объявляет — const FUserAnnotationEventAnchorInfo& Anchor = EventAnchors[AnchorIdx];
777     Объявляет — TSharedPtr<FBaseTimingTrack> AnchorTrack = Anchor.ResolvedTrack.Pin();
778     Если (!AnchorTrack.IsValid())
780       Переходит к следующей итерации — continue;
783     Объявляет — const TPair<float, float>* Bounds = TrackBoundsCache.Find(AnchorTrack.Get());
784     Если (!Bounds)
786       Переходит к следующей итерации — continue;
789     Объявляет — const float TrackY = Bounds->Key;
790     Объявляет — const float TrackH = Bounds->Value;
793     Объявляет — const float EventY = FMath::RoundToFloat(TrackY + Layout.GetLaneY(static_cast<int32>(Anchor.Depth)));
794     Объявляет — const float EventH = FMath::RoundToFloat(Layout.EventH);
795     Объявляет — const float EventW = Anchor.X2 - Anchor.X1;
801     Если (Anchor.Depth >= FTimingProfilerManager::Get()->GetEventDepthLimit())
803       Переходит к следующей итерации — continue;
808     Если (EventY + EventH <= ScrollableTopY || EventY >= ScrollableBottomY)
810       Переходит к следующей итерации — continue;
813     Объявляет — const float HighlightTopY = FMath::Max(EventY, ScrollableTopY);
814     Объявляет — const float HighlightBottomY = FMath::Min(TrackY + TrackH, ScrollableBottomY);
815     Объявляет — const float StackH = HighlightBottomY - HighlightTopY;
816     Объявляет — const FLinearColor FillColor(Anchor.Color.R, Anchor.Color.G, Anchor.Color.B, 0.15f);
817     Если (bShowAnnotationMarkers && StackH > 0.0f)
819       Вызывает DrawContext.DrawBox(Anchor.X1, HighlightTopY, EventW, StackH, WhiteBrush, FillColor)
823     Если (!bShowFloatingAnnotations || Anchor.Text.IsEmpty() || Layout.bIsCompactMode)
825       Переходит к следующей итерации — continue;
829     Объявляет — const float ClampedEventY = HighlightTopY;
830     Объявляет — const float ClampedEventBottomY = HighlightBottomY;
831     Объявляет — const float ClampedEventH = FMath::Max(ClampedEventBottomY - ClampedEventY, 0.0f);
834     Объявляет — const FString FittedText = FitTextToWidth(Anchor.Text, MaxCalloutTextW);
835     Объявляет — const FVector2D TextSize = FontMeasureService->Measure(FittedText, CalloutFont);
836     Объявляет — const float TextW = FMath::CeilToFloat(static_cast<float>(TextSize.X));
837     Объявляет — const float TextH = FMath::CeilToFloat(static_cast<float>(TextSize.Y));
838     Объявляет — const float BoxW = TextW + EventIconSize + EventIconGap + EventCalloutPadH * 2.0f;
839     Объявляет — const float BoxH = TextH + EventCalloutPadV * 2.0f;
841     Объявляет — float BoxX = FMath::Clamp(Anchor.X1, 0.0f, FMath::Max(ViewWidth - BoxW, 0.0f));
842     Записывает в BoxX значение FMath::RoundToFloat(BoxX)
844     Объявляет — const float AboveBoxY = ClampedEventY - BoxH - CalloutGap;
845     Объявляет — const float BelowBoxY = ClampedEventBottomY + CalloutGap;
846     Объявляет — float BoxY = (AboveBoxY >= ScrollableTopY) ? AboveBoxY : BelowBoxY;
847     Записывает в BoxY значение FMath::Min(BoxY, ScrollableBottomY - BoxH)
848     Записывает в BoxY значение FMath::Max(BoxY, ScrollableTopY)
849     Записывает в BoxY значение FMath::RoundToFloat(BoxY)
851     Объявляет — FCalloutPlacement P;
852     Записывает в P.AnchorIdx значение AnchorIdx
853     Записывает в P.BoxX значение BoxX
854     Записывает в P.BoxY значение BoxY
855     Записывает в P.BoxW значение BoxW
856     Записывает в P.BoxH значение BoxH
857     Записывает в P.EventY значение ClampedEventY
858     Записывает в P.EventH значение ClampedEventH
859     Записывает в P.bCalloutAbove значение (BoxY + BoxH <= ClampedEventY)
860     Записывает в P.DisplayText значение FittedText
861     Вызывает Placements.Add(P)
865   Объявляет — TArray<int32> KeptIdx;
866   Вызывает KeptIdx.Reserve(Placements.Num())
867   Цикл — for (int32 i = 0; i < Placements.Num(); ++i)
869     Объявляет — const FCalloutPlacement& Cur = Placements[i];
870     Объявляет — bool bMerged = false;
871     Перебор — for (int32 k : KeptIdx)
873       Объявляет — const FCalloutPlacement& Kept = Placements[k];
874       Если (EventAnchors[Kept.AnchorIdx].ThreadName != EventAnchors[Cur.AnchorIdx].ThreadName)
876         Переходит к следующей итерации — continue;
879       Объявляет — const float KeptLeft = Kept.BoxX - CoalesceSuffixSlack;
880       Объявляет — const float KeptRight = Kept.BoxX + Kept.BoxW + CoalesceSuffixSlack;
881       Объявляет — const bool bOverlapsX = (Cur.BoxX < KeptRight) && (Cur.BoxX + Cur.BoxW > KeptLeft);
882       Объявляет — const bool bOverlapsY = (Cur.BoxY < Kept.BoxY + Kept.BoxH) && (Cur.BoxY + Cur.BoxH > Kept.BoxY);
883       Если (bOverlapsX && bOverlapsY)
885         Операция — Placements[k].MergedCount++
886         Записывает в bMerged значение true
887         Выходит из ближайшего цикла или switch — break;
890     Если (!bMerged)
892       Вызывает KeptIdx.Add(i)
897   Объявляет — const FSlateBrush* PostDrawAnnotationBrush = FInsightsStyle::GetBrush("Icons.Annotation");
898   Перебор — for (int32 k : KeptIdx)
900     Объявляет — FCalloutPlacement& P = Placements[k];
901     Объявляет — const FUserAnnotationEventAnchorInfo& Anchor = EventAnchors[P.AnchorIdx];
903     Объявляет — FString DisplayText = P.DisplayText;
904     Если (P.MergedCount > 0)
907       Объявляет — const int32 DisplayCount = FMath::Min(P.MergedCount, 99);
908       Записывает в DisplayText значение FString::Printf(TEXT("%s (+%d)"), *P.DisplayText, DisplayCount)
909       Объявляет — const FVector2D TextSize2 = FontMeasureService->Measure(DisplayText, CalloutFont);
910       Объявляет — const float TextW2 = FMath::CeilToFloat(static_cast<float>(TextSize2.X));
911       Объявляет — const float TextH2 = FMath::CeilToFloat(static_cast<float>(TextSize2.Y));
912       Записывает в P.BoxW значение TextW2 + EventIconSize + EventIconGap + EventCalloutPadH * 2.0f
913       Записывает в P.BoxH значение TextH2 + EventCalloutPadV * 2.0f
914       Записывает в P.BoxX значение FMath::RoundToFloat(FMath::Clamp(P.BoxX, 0.0f, FMath::Max(ViewWidth - P.BoxW, 0.0f)))
917     Объявляет — const FLinearColor TintedCalloutBg(Anchor.Color.R, Anchor.Color.G, Anchor.Color.B, 0.85f);
918     Вызывает DrawContext.DrawBox(P.BoxX, P.BoxY, P.BoxW, P.BoxH, WhiteBrush, TintedCalloutBg)
919     Вызывает DrawContext.DrawBox(P.BoxX, P.BoxY, P.BoxW, 1.0f, WhiteBrush, CalloutBorder)
920     Вызывает DrawContext.DrawBox(P.BoxX, P.BoxY + P.BoxH - 1.0f, P.BoxW, 1.0f, WhiteBrush, CalloutBorder)
921     Вызывает DrawContext.DrawBox(P.BoxX, P.BoxY, 1.0f, P.BoxH, WhiteBrush, CalloutBorder)
922     Вызывает DrawContext.DrawBox(P.BoxX + P.BoxW - 1.0f, P.BoxY, 1.0f, P.BoxH, WhiteBrush, CalloutBorder)
923     Объявляет — const float IconX = FMath::RoundToFloat(P.BoxX + EventCalloutPadH);
924     Объявляет — const float IconY = FMath::RoundToFloat(P.BoxY + (P.BoxH - EventIconSize) * 0.5f);
925     Вызывает DrawContext.DrawBox(IconX, IconY, EventIconSize, EventIconSize, PostDrawAnnotationBrush, GetContrastTextColor(TintedCalloutBg))
927     Объявляет — const float TextX = FMath::RoundToFloat(IconX + EventIconSize + EventIconGap);
928     Вызывает DrawContext.DrawText(TextX, FMath::RoundToFloat(P.BoxY + EventCalloutPadV), DisplayText, CalloutFont, GetContrastTextColor(TintedCalloutBg))
932     Объявляет — const float VisibleEventX1 = FMath::Max(Anchor.X1, 0.0f);
933     Объявляет — const float VisibleEventX2 = FMath::Min(Anchor.X2, ViewWidth);
934     Объявляет — const float ConnX = FMath::RoundToFloat(FMath::Clamp(P.BoxX + 8.0f, VisibleEventX1, VisibleEventX2));
935     Объявляет — const float ConnW = 3.0f;
936     Объявляет — const FLinearColor ConnColor(Anchor.Color.R, Anchor.Color.G, Anchor.Color.B, 0.9f);
938     Объявляет — const float ArrowHeadH = 5.0f;
939     Если (P.bCalloutAbove)
941       Объявляет — const float ConnTopY = FMath::RoundToFloat(P.BoxY + P.BoxH);
942       Объявляет — const float ConnBotY = FMath::RoundToFloat(P.EventY);
943       Если (ConnBotY > ConnTopY)
945         Вызывает DrawContext.DrawBox(ConnX - ConnW * 0.5f, ConnTopY, ConnW, ConnBotY - ConnTopY - ArrowHeadH, WhiteBrush, ConnColor)
947         Объявляет — const float ArrowTopY = ConnBotY - ArrowHeadH;
948         Цикл — for (int32 Row = 0; Row < 5; ++Row)
950           Объявляет — const float RowF = static_cast<float>(Row);
951           Объявляет — const float RowW = 5.0f - RowF;
952           Вызывает DrawContext.DrawBox(ConnX - RowW * 0.5f, ArrowTopY + RowF, RowW, 1.0f, WhiteBrush, ConnColor)
957     Иначе
959       Объявляет — const float ConnTopY = FMath::RoundToFloat(P.EventY + P.EventH);
960       Объявляет — const float ConnBotY = FMath::RoundToFloat(P.BoxY);
961       Если (ConnBotY > ConnTopY)
963         Вызывает DrawContext.DrawBox(ConnX - ConnW * 0.5f, ConnTopY + ArrowHeadH, ConnW, ConnBotY - ConnTopY - ArrowHeadH, WhiteBrush, ConnColor)
965         Объявляет — const float ArrowBotY = ConnTopY;
966         Цикл — for (int32 Row = 0; Row < 5; ++Row)
968           Объявляет — const float RowF = static_cast<float>(Row);
969           Объявляет — const float RowW = 1.0f + RowF;
970           Вызывает DrawContext.DrawBox(ConnX - RowW * 0.5f, ArrowBotY + RowF, RowW, 1.0f, WhiteBrush, ConnColor)
```

<a id="sym-978488"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PostDraw::__anon007831af0802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 623 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PostDraw::__anon007831af0802(TSharedPtr<FBaseTimingTrack> Track)
```

Лямбда AST · строки 623–629

```
622 Захват лямбды — [&TrackBoundsCache, &NeededTrackNames, &NameToTrack]
624 Если (Track.IsValid() && Track->IsVisible() && NeededTrackNames.Contains(Track->GetName()))
626   Вызывает TrackBoundsCache.Add(Track.Get(), TPair<float, float>(Track->GetPosY(), Track->GetHeight()))
627   Вызывает NameToTrack.Add(Track->GetName(), Track)
```

<a id="sym-978489"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PostDraw::__anon007831af0902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 634 · function

```
TWeakPtr<FBaseTimingTrack> UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PostDraw::__anon007831af0902(const FString& InTrackName)
```

Лямбда AST · строки 634–638

```
633 Захват лямбды — [&NameToTrack]
635 Если (InTrackName.IsEmpty())
635   Возвращает TWeakPtr<FBaseTimingTrack>()
636 Если (const TSharedPtr<FBaseTimingTrack>* Found = NameToTrack.Find(InTrackName))
636   Возвращает *Found
637 Возвращает TWeakPtr<FBaseTimingTrack>()
```

<a id="sym-978490"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PostDraw::__anon007831af0a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 752 · function

```
FString UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PostDraw::__anon007831af0a02(const FString& InText, float MaxWidth)
```

Лямбда AST · строки 752–767

```
751 Захват лямбды — [&]
753 Объявляет — const FVector2D Size = FontMeasureService->Measure(InText, CalloutFont);
754 Если (static_cast<float>(Size.X) <= MaxWidth)
756   Возвращает InText
758 Объявляет — const FVector2D EllipsisSize = FontMeasureService->Measure(TEXT("..."), CalloutFont);
759 Объявляет — const float AvailableW = FMath::Max(MaxWidth - static_cast<float>(EllipsisSize.X), 0.0f);
760 Объявляет — const int32 LastWholeIdx = FontMeasureService->FindLastWholeCharacterIndexBeforeOffset( FStringView(InText), CalloutFont, FMath::RoundToInt(AvailableW));
762 Если (LastWholeIdx < 0)
764   Возвращает FString(TEXT("..."))
766 Возвращает InText.Left(LastWholeIdx + 1) + TEXT("...")
```

<a id="sym-978491"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 981 · function

```
FReply UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 981–1056

```
985 Если (!Session || !AnnotationStore.IsValid())
987   Возвращает FReply::Unhandled()
991 Объявляет — STimingView* TimingView = static_cast<STimingView*>(Session);
992 Объявляет — const FTimingTrackViewport& Viewport = TimingView->GetViewport();
994 Объявляет — const FVector2D LocalPos = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
995 Объявляет — const double TimeAtCursor = Viewport.SlateUnitsToTime(static_cast<float>(LocalPos.X));
996 Объявляет — const double TimeTolerance = 4.0 / FMath::Max(Viewport.GetScaleX(), KINDA_SMALL_NUMBER);
999 Объявляет — const FUserAnnotation* Selected = nullptr;
1000 Перебор — for (const FUserAnnotation& Annotation : AnnotationStore->GetAllAnnotations())
1002   Если (!Annotation.bVisible)
1004     Переходит к следующей итерации — continue;
1006   Если (Annotation.IsRange() && TimeAtCursor >= Annotation.Time && TimeAtCursor <= Annotation.EndTime)
1008     Записывает в Selected значение &Annotation
1009     Выходит из ближайшего цикла или switch — break;
1012 Если (!Selected)
1014   Объявляет — double NearestDistance = TimeTolerance;
1015   Перебор — for (const FUserAnnotation& Annotation : AnnotationStore->GetAllAnnotations())
1017     Если (!Annotation.bVisible || Annotation.IsRange())
1019       Переходит к следующей итерации — continue;
1021     Объявляет — const double Distance = FMath::Abs(Annotation.Time - TimeAtCursor);
1022     Если (Distance < NearestDistance)
1024       Записывает в NearestDistance значение Distance
1025       Записывает в Selected значение &Annotation
1029 Если (!Selected)
1031   Возвращает FReply::Unhandled()
1036 Если (Selected->HasEventAnchor())
1038   Объявляет — const double Duration = Selected->EventEndTime - Selected->EventStartTime;
1039   Если (Duration > 0.0)
1041     Вызывает TimingView->SelectTimeInterval(Selected->EventStartTime, Duration)
1042     Возвращает FReply::Handled()
1045 Иначе
1045   Если (Selected->IsRange())
1047     Объявляет — const double Duration = Selected->EndTime - Selected->Time;
1048     Если (Duration > 0.0)
1050       Вызывает TimingView->SelectTimeInterval(Selected->Time, Duration)
1051       Возвращает FReply::Handled()
1055 Возвращает FReply::Unhandled()
```

<a id="sym-978492"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::GetEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 1060 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::GetEvent(float InPosX,float InPosY,const FTimingTrackViewport & Viewport) const
```

AST · строки 1060–1128

```
1063 Если (!AnnotationStore.IsValid())
1065   Возвращает nullptr
1068 Объявляет — const float Tolerance = 4.0f;
1069 Объявляет — const double ScaleX = Viewport.GetScaleX();
1070 Если (ScaleX <= 0.0)
1072   Возвращает nullptr
1074 Объявляет — const double Time = Viewport.SlateUnitsToTime(InPosX);
1075 Объявляет — const double TimeTolerance = Tolerance / ScaleX;
1078 Перебор — for (const FUserAnnotation& Annotation : AnnotationStore->GetAllAnnotations())
1080   Если (Annotation.IsRange() && Time >= Annotation.Time && Time <= Annotation.EndTime)
1082     Возвращает MakeShared<FUserAnnotationTimingEvent>( SharedThis(this), Annotation.Time, Annotation.EndTime, Annotation.Id)
1091 Объявляет — const FUserAnnotation* NearestAnnotation = nullptr;
1092 Объявляет — double NearestDistance = TimeTolerance;
1094 Перебор — for (const FUserAnnotation& Annotation : AnnotationStore->GetAllAnnotations())
1096   Если (!Annotation.IsRange())
1098     Объявляет — const double Distance = FMath::Abs(Annotation.Time - Time);
1099     Если (Distance < NearestDistance)
1101       Записывает в NearestDistance значение Distance
1102       Записывает в NearestAnnotation значение &Annotation
1107 Если (NearestAnnotation)
1109   Возвращает MakeShared<FUserAnnotationTimingEvent>( SharedThis(this), NearestAnnotation->Time, NearestAnnotation->Id)
1116 Перебор — for (const FUserAnnotationTextInfo& TextInfo : AnnotationTexts)
1118   Если (TextInfo.Width > 0.0f && InPosX >= TextInfo.X && InPosX <= TextInfo.X + TextInfo.Width)
1120     Возвращает MakeShared<FUserAnnotationTimingEvent>( SharedThis(this), TextInfo.Time, TextInfo.Id)
1127 Возвращает nullptr
```

<a id="sym-978493"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 1132 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 1132–1206

```
1134 Если (!InTooltipEvent.CheckTrack(this) || !InTooltipEvent.Is<FUserAnnotationTimingEvent>())
1136   Завершает вызов без значения
1139 Объявляет — const FUserAnnotationTimingEvent& AnnotationEvent = InTooltipEvent.As<FUserAnnotationTimingEvent>();
1142 Вызывает InOutTooltip.ResetContent()
1144 Объявляет — const FUserAnnotation* Annotation = AnnotationStore.IsValid() ? AnnotationStore->FindAnnotation(AnnotationEvent.GetAnnotationId()) : nullptr;
1148 Если (Annotation)
1150   Если (Annotation->HasEventAnchor())
1152     Вызывает InOutTooltip.AddTitle(TEXT("Event Annotation"))
1153     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Event:"), *Annotation->TimerName)
1154     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Text:"), *Annotation->Text)
1155     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Event Time:"), *FString::Printf(TEXT("%.6f s \u2014 %.6f s (%.6f s)"), Annotation->EventStartTime, Annotation->EventEndTime, Annotation->EventEndTime - Annotation->EventStartTime))
1159     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Depth:"), *FString::Printf(TEXT("%u"), Annotation->EventDepth))
1162   Иначе
1162     Если (Annotation->IsRange())
1164       Вызывает InOutTooltip.AddTitle(TEXT("Range Annotation"))
1165       Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Text:"), *Annotation->Text)
1166       Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Start:"), *FString::Printf(TEXT("%.6f s"), Annotation->Time))
1168       Вызывает InOutTooltip.AddNameValueTextLine(TEXT("End:"), *FString::Printf(TEXT("%.6f s"), Annotation->EndTime))
1170       Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), *FString::Printf(TEXT("%.6f s"), Annotation->EndTime - Annotation->Time))
1173     Иначе
1175       Вызывает InOutTooltip.AddTitle(TEXT("Time Annotation"))
1176       Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Text:"), *Annotation->Text)
1177       Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Time:"), *FString::Printf(TEXT("%.6f s"), Annotation->Time))
1180   Если (!Annotation->Description.IsEmpty())
1183     Объявляет — FString FlatDesc = Annotation->Description;
1184     Вызывает FlatDesc.ReplaceInline(TEXT("\r\n"), TEXT(" "))
1185     Вызывает FlatDesc.ReplaceInline(TEXT("\n"), TEXT(" "))
1186     Вызывает FlatDesc.ReplaceInline(TEXT("\r"), TEXT(" "))
1187     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Description:"), *FlatDesc)
1189   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Game Frame:"), *FString::Printf(TEXT("%u"), Annotation->GameFrameNumber))
1191   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Render Frame:"), *FString::Printf(TEXT("%u"), Annotation->RenderFrameNumber))
1193   Если (!Annotation->ThreadName.IsEmpty())
1195     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Track:"), *Annotation->ThreadName)
1197   Если (!Annotation->Author.IsEmpty())
1199     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Author:"), *Annotation->Author)
1201   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Created:"), *Annotation->CreatedAt.ToString(TEXT("%Y-%m-%d %H:%M:%S")))
1205 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-978494"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::OnClipboardCopyEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.cpp, строка 1210 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::OnClipboardCopyEvent(const ITimingEvent & InSelectedEvent) const
```

AST · строки 1210–1228

```
1212 Если (!InSelectedEvent.CheckTrack(this) || !InSelectedEvent.Is<FUserAnnotationTimingEvent>())
1214   Завершает вызов без значения
1217 Объявляет — const FUserAnnotationTimingEvent& AnnotationEvent = InSelectedEvent.As<FUserAnnotationTimingEvent>();
1220 Объявляет — const FUserAnnotation* Annotation = AnnotationStore.IsValid() ? AnnotationStore->FindAnnotation(AnnotationEvent.GetAnnotationId()) : nullptr;
1224 Если (Annotation)
1226   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Annotation->Text)
```

<a id="sym-978495"></a>

## UE::Insights::TimingProfiler::FUserAnnotationTimingEvent::FUserAnnotationTimingEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 33 · function

```
UE::Insights::TimingProfiler::FUserAnnotationTimingEvent::FUserAnnotationTimingEvent(const TSharedRef<const FBaseTimingTrack> InTrack,double InTime,const FGuid & InAnnotationId)
```

AST · строки 33–38

```
35 Инициализирует — : FTimingEvent(InTrack, InTime, InTime, 0 /*Depth*/, uint32(-1) /*Type*/) , AnnotationId(InAnnotationId)
37 Пустое тело функции.
```

<a id="sym-978496"></a>

## UE::Insights::TimingProfiler::FUserAnnotationTimingEvent::FUserAnnotationTimingEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 40 · function

```
UE::Insights::TimingProfiler::FUserAnnotationTimingEvent::FUserAnnotationTimingEvent(const TSharedRef<const FBaseTimingTrack> InTrack,double InTime,double InEndTime,const FGuid & InAnnotationId)
```

AST · строки 40–45

```
42 Инициализирует — : FTimingEvent(InTrack, InTime, InEndTime, 0 /*Depth*/, uint32(-1) /*Type*/) , AnnotationId(InAnnotationId)
44 Пустое тело функции.
```

<a id="sym-978497"></a>

## UE::Insights::TimingProfiler::FUserAnnotationTimingEvent::GetAnnotationId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 47 · function

```
const FGuid & UE::Insights::TimingProfiler::FUserAnnotationTimingEvent::GetAnnotationId() const
```

Границы Ctags · строки 47–47

```
47 Возвращает AnnotationId
```

<a id="sym-978498"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::FUserAnnotationsTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 122 · prototype

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::FUserAnnotationsTimingTrack(TSharedPtr<FUserAnnotationStore> InAnnotationStore)
```

[Разбор связанной реализации](symbols-0979.md#sym-978473)

<a id="sym-978499"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::~FUserAnnotationsTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 123 · prototype

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::~FUserAnnotationsTimingTrack()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978500"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::SetSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 126 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::SetSession(UE::Insights::Timing::ITimingViewSession * InSession)
```

Выполняет присваивание Session из InSession. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–126

```
126 Записывает в Session значение InSession
```

<a id="sym-978501"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::SetStore

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 133 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::SetStore(TSharedPtr<FUserAnnotationStore> InStore)
```

AST · строки 133–133

```
133 Записывает в AnnotationStore значение InStore
133 Записывает в ChangeNumber значение 0
133 Вызывает ResetCache()
133 Вызывает SetDirtyFlag()
```

<a id="sym-978502"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::GetShowFloatingAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 136 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::GetShowFloatingAnnotations() const
```

AST · строки 136–136

```
136 Возвращает bShowFloatingAnnotations
```

<a id="sym-978503"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::SetShowFloatingAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 137 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::SetShowFloatingAnnotations(bool bShow)
```

Выполняет присваивание bShowFloatingAnnotations из bShow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–137

```
137 Записывает в bShowFloatingAnnotations значение bShow
```

<a id="sym-978504"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::ToggleShowFloatingAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 138 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::ToggleShowFloatingAnnotations()
```

AST · строки 138–138

```
138 Записывает в bShowFloatingAnnotations значение !bShowFloatingAnnotations
```

<a id="sym-978505"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::GetShowAnnotationMarkers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 141 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::GetShowAnnotationMarkers() const
```

AST · строки 141–141

```
141 Возвращает bShowAnnotationMarkers
```

<a id="sym-978506"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::SetShowAnnotationMarkers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 142 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::SetShowAnnotationMarkers(bool bShow)
```

Выполняет присваивание bShowAnnotationMarkers из bShow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–142

```
142 Записывает в bShowAnnotationMarkers значение bShow
```

<a id="sym-978507"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::SetCanPersist

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 145 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::SetCanPersist(bool bInCanPersist)
```

Выполняет присваивание bCanPersist из bInCanPersist. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–145

```
145 Записывает в bCanPersist значение bInCanPersist
```

<a id="sym-978508"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::Snap

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 148 · prototype

```
double UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::Snap(double Time,double SnapTolerance) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978474)

Комментарий исходника

```
Snap a time value to the nearest visible user annotation within tolerance.
```

<a id="sym-978509"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 150 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::Reset()
```

[Разбор связанной реализации](symbols-0979.md#sym-978475)

<a id="sym-978510"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PreUpdate

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 153 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PreUpdate(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978476)

Комментарий исходника

```
FBaseTimingTrack
```

<a id="sym-978511"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 154 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::Update(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978478)

<a id="sym-978512"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PostUpdate

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 155 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978479)

<a id="sym-978513"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::Draw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 156 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978486)

<a id="sym-978514"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 157 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978487)

<a id="sym-978515"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 158 · prototype

```
FReply UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0979.md#sym-978491)

<a id="sym-978516"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::GetEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 159 · prototype

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::GetEvent(float InPosX,float InPosY,const FTimingTrackViewport & Viewport) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978492)

<a id="sym-978517"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 160 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::InitTooltip(::FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-978518"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::OnClipboardCopyEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 161 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::OnClipboardCopyEvent(const ITimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978494)

<a id="sym-978519"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::ResetCache

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 164 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::ResetCache()
```

AST · строки 164–171

```
166 Вызывает AnnotationBoxes.Reset()
167 Вызывает AnnotationTexts.Reset()
168 Вызывает AnnotationRanges.Reset()
169 Вызывает EventAnchors.Reset()
170 Записывает в CachedVisibleInView значение -1
```

<a id="sym-978520"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::UpdateDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/UserAnnotationsTimingTrack.h, строка 173 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingTrack::UpdateDrawState(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978480)

<a id="sym-978521"></a>

## UE::Insights::TimingProfiler::FVerseTimingTrack::FVerseTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Tracks/VerseTimingTrack.h, строка 22 · function

```
UE::Insights::TimingProfiler::FVerseTimingTrack::FVerseTimingTrack(FThreadTimingSharedState & InSharedState,const FString & InName,uint32 InTimelineIndex)
```

AST · строки 22–25

```
23 Инициализирует — : FThreadTimingTrackImpl(InSharedState, InName, nullptr, InTimelineIndex, VerseThreadId)
24 Пустое тело функции.
```

<a id="sym-978522"></a>

## UE::Insights::TimingProfiler::__anona098909d0111::GetSourceLabelFromViewName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 66 · function

```
FString UE::Insights::TimingProfiler::__anona098909d0111::GetSourceLabelFromViewName(FName ViewName)
```

AST · строки 66–81

```
68 Если (ViewName == FInsightsManagerTabs::TimingProfilerTabId)
70   Возвращает TEXT("Timing")
72 Если (ViewName == FInsightsManagerTabs::MemoryProfilerTabId)
74   Возвращает TEXT("Memory")
76 Если (ViewName == FInsightsManagerTabs::LoadingProfilerTabId)
78   Возвращает TEXT("Asset Loading")
80 Возвращает FString()
```

<a id="sym-978523"></a>

## UE::Insights::TimingProfiler::__anona098909d0111::FormatAnnotationTime

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 84 · function

```
FString UE::Insights::TimingProfiler::__anona098909d0111::FormatAnnotationTime(double Seconds)
```

Возвращает результат FormatTime с аргументами Seconds, FTimeValue::Microsecond. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FormatTime(Seconds, FTimeValue::Microsecond)
```

<a id="sym-978524"></a>

## UE::Insights::TimingProfiler::__anona098909d0111::TryParseAnnotationTime

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 98 · function

```
bool UE::Insights::TimingProfiler::__anona098909d0111::TryParseAnnotationTime(const FString & Input,double & OutSeconds)
```

AST · строки 98–182

```
100 Объявляет — FString Trimmed = Input;
101 Вызывает Trimmed.TrimStartAndEndInline()
102 Если (Trimmed.IsEmpty())
104   Возвращает false
107 Объявляет — const TCHAR* Cur = *Trimmed;
108 Объявляет — double Total = 0.0;
109 Объявляет — bool bAnyTokenParsed = false;
111 Цикл с условием — while (*Cur)
113   Цикл с условием — while (*Cur == TEXT(' '))
113     Операция — ++Cur
114   Если (!*Cur)
114     Выходит из ближайшего цикла или switch — break;
117   Объявляет — const TCHAR* NumStart = Cur;
118   Если (*Cur == TEXT('-') || *Cur == TEXT('+'))
118     Операция — ++Cur
119   Цикл с условием — while (FChar::IsDigit(*Cur))
119     Операция — ++Cur
120   Если (*Cur == TEXT('.'))
122     Операция — ++Cur
123     Цикл с условием — while (FChar::IsDigit(*Cur))
123       Операция — ++Cur
125   Если (Cur == NumStart || (Cur - NumStart == 1 && (*NumStart == TEXT('-') || *NumStart == TEXT('+'))))
127     Возвращает false
129   Объявляет — const FString NumberStr(static_cast<int32>(Cur - NumStart), NumStart);
130   Объявляет — const double Number = FCString::Atod(*NumberStr);
131   Цикл с условием — while (*Cur == TEXT(' '))
131     Операция — ++Cur
135   Объявляет — double Multiplier = FTimeValue::Second;
136   Если ((Cur[0] == TEXT('m') || Cur[0] == TEXT('M')) && (Cur[1] == TEXT('s') || Cur[1] == TEXT('S')))
138     Записывает в Multiplier значение FTimeValue::Millisecond
139     Обновляет Cur операцией += с 2
141   Иначе
141     Если ((Cur[0] == TEXT('u') || Cur[0] == TEXT('U')) && (Cur[1] == TEXT('s') || Cur[1] == TEXT('S')))
143       Записывает в Multiplier значение FTimeValue::Microsecond
144       Обновляет Cur операцией += с 2
146     Иначе
146       Если ((Cur[0] == TEXT('n') || Cur[0] == TEXT('N')) && (Cur[1] == TEXT('s') || Cur[1] == TEXT('S')))
148         Записывает в Multiplier значение FTimeValue::Nanosecond
149         Обновляет Cur операцией += с 2
151       Иначе
151         Если (Cur[0] == TEXT('h') || Cur[0] == TEXT('H'))
153           Записывает в Multiplier значение FTimeValue::Hour
154           Обновляет Cur операцией += с 1
156         Иначе
156           Если (Cur[0] == TEXT('m') || Cur[0] == TEXT('M'))
158             Записывает в Multiplier значение FTimeValue::Minute
159             Обновляет Cur операцией += с 1
161           Иначе
161             Если (Cur[0] == TEXT('s') || Cur[0] == TEXT('S'))
163               Записывает в Multiplier значение FTimeValue::Second
164               Обновляет Cur операцией += с 1
168   Обновляет Total операцией += с Number * Multiplier
169   Записывает в bAnyTokenParsed значение true
172 Если (!bAnyTokenParsed)
174   Возвращает false
176 Если (Total < 0.0)
178   Возвращает false
180 Записывает в OutSeconds значение Total
181 Возвращает true
```

<a id="sym-978525"></a>

## UE::Insights::TimingProfiler::__anona098909d0111::GetAnnotationsSettingsIniPath

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 185 · function

```
const FString & UE::Insights::TimingProfiler::__anona098909d0111::GetAnnotationsSettingsIniPath()
```

Границы Ctags · строки 185–195

```
187 Объявляет — static FString CachedPath;
188 Объявляет — static bool bLoadAttempted = false;
189 Если (!bLoadAttempted)
191   Записывает в bLoadAttempted значение true
192   Вызывает FConfigContext::ReadIntoGConfig().Load(AnnotationsSettingsBaseName, CachedPath)
194 Возвращает CachedPath
```

<a id="sym-978526"></a>

## UE::Insights::TimingProfiler::__anona098909d0111::LoadAnnotationsBool

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 197 · function

```
bool UE::Insights::TimingProfiler::__anona098909d0111::LoadAnnotationsBool(const TCHAR * Key,bool bDefault)
```

AST · строки 197–206

```
199 Объявляет — bool bValue = bDefault;
200 Объявляет — const FString& IniPath = GetAnnotationsSettingsIniPath();
201 Если (!IniPath.IsEmpty())
203   Вызывает GConfig->GetBool(AnnotationsSettingsSection, Key, bValue, IniPath)
205 Возвращает bValue
```

<a id="sym-978527"></a>

## UE::Insights::TimingProfiler::__anona098909d0111::SaveAnnotationsBool

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 208 · function

```
void UE::Insights::TimingProfiler::__anona098909d0111::SaveAnnotationsBool(const TCHAR * Key,bool bValue)
```

AST · строки 208–216

```
210 Объявляет — const FString& IniPath = GetAnnotationsSettingsIniPath();
211 Если (!IniPath.IsEmpty())
213   Вызывает GConfig->SetBool(AnnotationsSettingsSection, Key, bValue, IniPath)
214   Вызывает GConfig->Flush(false, IniPath)
```

<a id="sym-978528"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 219 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 219–241

```
221 Объявляет — FPerSessionData& Data = PerSessionDataMap.Add(&InSession);
223 Записывает в Data.MetadataFile значение MakeShared<FTraceMetadataFile>()
224 Записывает в Data.Store значение MakeShared<FUserAnnotationStore>(Data.MetadataFile)
225 Записывает в Data.Track значение MakeShared<FUserAnnotationsTimingTrack>(Data.Store)
226 Вызывает Data.Track->SetSession(&InSession)
228 Объявляет — const bool bTrackVisible = LoadAnnotationsBool(TEXT("bTrackVisible"), true);
229 Объявляет — const bool bShowCallouts = LoadAnnotationsBool(TEXT("bShowFloatingCallouts"), true);
230 Объявляет — const bool bShowMarkers = LoadAnnotationsBool(TEXT("bShowAnnotationMarkers"), true);
231 Вызывает Data.Track->SetVisibilityFlag(bTrackVisible)
232 Вызывает Data.Track->SetShowFloatingAnnotations(bShowCallouts)
233 Вызывает Data.Track->SetShowAnnotationMarkers(bShowMarkers)
235 Вызывает Data.Store->SetAnnotationsVisible(bTrackVisible)
237 Вызывает InSession.AddTopDockedTrack(Data.Track)
240 Вызывает OnAnnotationStoreChanged.Broadcast()
```

<a id="sym-978529"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::OnEndSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 245 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 245–264

```
247 Объявляет — FPerSessionData* Data = PerSessionDataMap.Find(&InSession);
248 Если (Data)
250   Если (Data->Track.IsValid())
252     Вызывает Data->Track->SetSession(nullptr)
253     Вызывает InSession.RemoveTopDockedTrack(Data->Track)
255   Вызывает PerSessionDataMap.Remove(&InSession)
260 Записывает в LastNavigatedTime значение -1.0
263 Вызывает OnAnnotationStoreChanged.Broadcast()
```

<a id="sym-978530"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 268 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::Tick(const UE::Insights::Timing::FTimingViewExtenderTickParams & Params)
```

AST · строки 268–276

```
270 Объявляет — FPerSessionData* Data = PerSessionDataMap.Find(&Params.Session);
271 Если (!Data || Data->bLoaded)
273   Завершает вызов без значения
275 Вызывает EnsureSessionLoaded(*Data)
```

<a id="sym-978531"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::EnsureAllSessionsLoaded

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 280 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::EnsureAllSessionsLoaded()
```

AST · строки 280–292

```
285 Перебор — for (auto& Pair : PerSessionDataMap)
287   Если (!Pair.Value.bLoaded)
289     Вызывает EnsureSessionLoaded(Pair.Value)
```

<a id="sym-978532"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::EnsureSessionLoaded

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 296 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::EnsureSessionLoaded(FPerSessionData & InData)
```

AST · строки 296–409

```
298 Если (InData.bLoaded)
300   Завершает вызов без значения
304 Объявляет — TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get();
305 Если (!InsightsManager.IsValid())
307   Завершает вызов без значения
309 Объявляет — FPerSessionData* Data = &InData;
311 Объявляет — const FString& TraceName = InsightsManager->GetTraceName();
312 Если (TraceName.IsEmpty())
314   Завершает вызов без значения
320 Объявляет — FString SidecarPath;
322 Объявляет — const ETraceStreamType StreamType = InsightsManager->GetTraceStreamType();
323 Если (StreamType == ETraceStreamType::TraceFile || StreamType == ETraceStreamType::TraceStore)
325   Записывает в SidecarPath значение FTraceMetadataFile::GetSidecarPath(TraceName)
328 Если (SidecarPath.IsEmpty())
333   Записывает в Data->bLoaded значение true
334   Завершает вызов без значения
340 Перебор — for (auto& Pair : PerSessionDataMap)
342   Объявляет — FPerSessionData& Other = Pair.Value;
343   Если (&Other == Data)
345     Переходит к следующей итерации — continue;
347   Если (Other.bLoaded && Other.SidecarFilePath == SidecarPath && Other.Store.IsValid())
349     Записывает в Data->MetadataFile значение Other.MetadataFile
350     Записывает в Data->Store значение Other.Store
351     Записывает в Data->SidecarFilePath значение SidecarPath
352     Записывает в Data->bCanPersist значение Other.bCanPersist
353     Записывает в Data->bLoaded значение true
354     Если (Data->Track.IsValid())
356       Вызывает Data->Track->SetStore(Data->Store)
357       Вызывает Data->Track->SetCanPersist(Data->bCanPersist)
360     Вызывает OnAnnotationStoreChanged.Broadcast()
361     Завершает вызов без значения
365 Записывает в Data->SidecarFilePath значение SidecarPath
366 Вызывает Data->MetadataFile->SetFilePath(SidecarPath)
367 Если (Data->MetadataFile->Load())
369   Вызывает Data->Store->LoadFromMetadata()
373 Записывает в Data->bLoaded значение true
377 Объявляет — const bool bFileExists = IFileManager::Get().FileExists(*SidecarPath);
378 Объявляет — bool bCanWrite = !(bFileExists && IFileManager::Get().IsReadOnly(*SidecarPath));
379 Если (bCanWrite)
381   Объявляет — const FString ProbePath = FPaths::GetPath(SidecarPath) / FGuid::NewGuid().ToString() + TEXT(".probe");
382   Объявляет — TUniquePtr<FArchive> ProbeWriter(IFileManager::Get().CreateFileWriter(*ProbePath));
383   Если (ProbeWriter.IsValid())
385     Вызывает ProbeWriter.Reset()
386     Вызывает IFileManager::Get().Delete(*ProbePath, /*RequireExists*/ false, /*EvenReadOnly*/ false, /*Quiet*/ true)
388   Иначе
390     Записывает в bCanWrite значение false
393 Записывает в Data->bCanPersist значение bCanWrite
395 Если (Data->Track.IsValid())
397   Вызывает Data->Track->SetCanPersist(bCanWrite)
402   Объявляет — const bool bStoreEmpty = Data->Store.IsValid() && Data->Store->GetAllAnnotations().Num() == 0;
403   Если (!bCanWrite && bStoreEmpty && !Data->bAutoHiddenForReadOnly)
405     Вызывает Data->Track->SetVisibilityFlag(false)
406     Записывает в Data->bAutoHiddenForReadOnly значение true
```

<a id="sym-978533"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 413 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles(FMenuBuilder & InMenuBuilder,UE::Insights::Timing::ITimingViewSession & InSession,FPerSessionData & InData)
```

AST · строки 413–501

```
418 Объявляет — TWeakPtr<FUserAnnotationsTimingTrack> WeakTrack = InData.Track;
419 Объявляет — TSharedPtr<FUserAnnotationStore> SharedStore = InData.Store;
420 Объявляет — FUserAnnotationsTimingViewExtender* Self = this;
421 Объявляет — UE::Insights::Timing::ITimingViewSession* SessionPtr = &InSession;
423 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ShowAnnotationsTrack", "Show Annotations Track"), LOCTEXT("ShowAnnotationsTrack_Desc", "Show or hide the annotations track (persistent)"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Self, SessionPtr]() { Self->ToggleAnnotationsTrackVisible(*SessionPtr); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakTrack]() { TSharedPtr<FUserAnnotationsTimingTrack> Track = WeakTrack.Pin(); return Track.IsValid() && Track->IsVisible(); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
443 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ShowFloatingCallouts", "Show Floating Callouts"), LOCTEXT("ShowFloatingCallouts_Desc", "Show or hide floating annotation callouts on events (persistent). " "Disabled when the annotations track is hidden or there are no annotations."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Self]() { Self->ToggleFloatingAnnotations(); }), FCanExecuteAction::CreateLambda([WeakTrack, SharedStore]() { TSharedPtr<FUserAnnotationsTimingTrack> Track = WeakTrack.Pin(); if (!Track.IsValid() || !Track->IsVisible()) { return false; } return SharedStore.IsValid() && SharedStore->GetAllAnnotations().Num() > 0; }), FIsActionChecked::CreateLambda([Self]() { return Self->GetShowFloatingAnnotations(); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
472 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ShowAnnotationMarkers", "Show Annotation Markers"), LOCTEXT("ShowAnnotationMarkers_Desc", "Show or hide annotation markers on the timing tracks: range bands, point " "indicator lines, and event highlights (persistent). " "Disabled when the annotations track is hidden or there are no annotations."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Self]() { Self->ToggleAnnotationMarkers(); }), FCanExecuteAction::CreateLambda([WeakTrack, SharedStore]() { TSharedPtr<FUserAnnotationsTimingTrack> Track = WeakTrack.Pin(); if (!Track.IsValid() || !Track->IsVisible()) { return false; } return SharedStore.IsValid() && SharedStore->GetAllAnnotations().Num() > 0; }), FIsActionChecked::CreateLambda([Self]() { return Self->GetShowAnnotationMarkers(); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-978534"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles::__anona098909d0202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 429 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles::__anona098909d0202()
```

Лямбда AST · строки 429–431

```
428 Захват лямбды — [Self, SessionPtr]
430 Вызывает Self->ToggleAnnotationsTrackVisible(*SessionPtr)
```

<a id="sym-978535"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles::__anona098909d0302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 434 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles::__anona098909d0302()
```

Лямбда AST · строки 434–437

```
433 Захват лямбды — [WeakTrack]
435 Объявляет — TSharedPtr<FUserAnnotationsTimingTrack> Track = WeakTrack.Pin();
436 Возвращает Track.IsValid() && Track->IsVisible()
```

<a id="sym-978536"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles::__anona098909d0402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 451 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles::__anona098909d0402()
```

Лямбда AST · строки 451–453

```
450 Захват лямбды — [Self]
452 Вызывает Self->ToggleFloatingAnnotations()
```

<a id="sym-978537"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles::__anona098909d0502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 455 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles::__anona098909d0502()
```

Лямбда AST · строки 455–462

```
454 Захват лямбды — [WeakTrack, SharedStore]
456 Объявляет — TSharedPtr<FUserAnnotationsTimingTrack> Track = WeakTrack.Pin();
457 Если (!Track.IsValid() || !Track->IsVisible())
459   Возвращает false
461 Возвращает SharedStore.IsValid() && SharedStore->GetAllAnnotations().Num() > 0
```

<a id="sym-978538"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles::__anona098909d0602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 464 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles::__anona098909d0602()
```

Лямбда AST · строки 464–466

```
463 Захват лямбды — [Self]
465 Возвращает Self->GetShowFloatingAnnotations()
```

<a id="sym-978539"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles::__anona098909d0702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 481 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles::__anona098909d0702()
```

Лямбда AST · строки 481–483

```
480 Захват лямбды — [Self]
482 Вызывает Self->ToggleAnnotationMarkers()
```

<a id="sym-978540"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles::__anona098909d0802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 485 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles::__anona098909d0802()
```

Лямбда AST · строки 485–492

```
484 Захват лямбды — [WeakTrack, SharedStore]
486 Объявляет — TSharedPtr<FUserAnnotationsTimingTrack> Track = WeakTrack.Pin();
487 Если (!Track.IsValid() || !Track->IsVisible())
489   Возвращает false
491 Возвращает SharedStore.IsValid() && SharedStore->GetAllAnnotations().Num() > 0
```

<a id="sym-978541"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles::__anona098909d0902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 494 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles::__anona098909d0902()
```

Лямбда AST · строки 494–496

```
493 Захват лямбды — [Self]
495 Возвращает Self->GetShowAnnotationMarkers()
```

<a id="sym-978542"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 505 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 505–796

```
509 Объявляет — FPerSessionData* Data = PerSessionDataMap.Find(&InSession);
510 Если (!Data || !Data->bLoaded || Data->SidecarFilePath.IsEmpty() || !Data->bCanPersist)
514   Возвращает false
518 Объявляет — STimingView& TimingView = static_cast<STimingView&>(InSession);
519 Объявляет — const double MousePosTime = TimingView.GetViewport().SlateUnitsToTime( static_cast<float>(TimingView.GetMousePosition().X));
522 Объявляет — bool bAddedEntries = false;
523 Объявляет — TSharedPtr<FUserAnnotationStore> SharedStore = Data->Store;
525 Объявляет — const double SelStart = TimingView.GetSelectionStartTime();
526 Объявляет — const double SelEnd = TimingView.GetSelectionEndTime();
527 Объявляет — const bool bHasSelection = (SelEnd > SelStart);
529 Объявляет — const TSharedPtr<const ITimingEvent> HoveredEvent = TimingView.GetHoveredEvent();
532 Объявляет — const bool bHoveredTimingEvent = HoveredEvent.IsValid();
536 Объявляет — const bool bTrackVisible = Data->Track.IsValid() && Data->Track->IsVisible();
537 Объявляет — const FText TrackHiddenReason = LOCTEXT("AddAnnotation_TrackHidden", "Enable the Annotations track via the Other menu to add annotations.");
540 Вызывает InMenuBuilder.BeginSection(TEXT("Annotations"), LOCTEXT("Annotations", "Annotations"))
543 Если (!bHasSelection)
545   Объявляет — FAnnotationContext PointCtx = BuildPointContext(TimingView, MousePosTime);
546   Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("AddTimeAnnotation", "Add Time Annotation Here..."), bTrackVisible ? LOCTEXT("AddTimeAnnotation_Desc", "Add a text annotation at this time position") : TrackHiddenReason, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SharedStore, PointCtx]() { ShowAnnotationDialog(SharedStore, PointCtx); }), FCanExecuteAction::CreateLambda([bTrackVisible]() { return bTrackVisible; }) ) )
564 Записывает в bAddedEntries значение true
568 Объявляет — FAnnotationContext RangeCtx;
569 Если (bHasSelection)
571   Записывает в RangeCtx значение BuildRangeContext(TimingView, SelStart, SelEnd)
574 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("AddRangeAnnotation", "Add Range Annotation..."), !bTrackVisible ? TrackHiddenReason : (bHasSelection ? LOCTEXT("AddRangeAnnotation_Desc", "Add a highlighted range annotation over the current selection") : LOCTEXT("AddRangeAnnotation_NoSel", "Select a time range first to add a range annotation")), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SharedStore, RangeCtx]() { ShowAnnotationDialog(SharedStore, RangeCtx); }), FCanExecuteAction::CreateLambda([bHasSelection, bTrackVisible]() { return bHasSelection && bTrackVisible; }) ) )
597 Объявляет — FAnnotationContext EventCtx;
598 Если (bHoveredTimingEvent)
600   Записывает в EventCtx значение BuildEventContext(TimingView, *HoveredEvent)
603 Объявляет — const FText EventMenuLabel = bHoveredTimingEvent && !EventCtx.TimerName.IsEmpty() ? FText::Format(LOCTEXT("AddEventAnnotationFmt", "Add Event Annotation \"{0}\"..."), FText::FromString(EventCtx.TimerName)) : LOCTEXT("AddEventAnnotation", "Add Event Annotation...");
607 Вызывает InMenuBuilder.AddMenuEntry( EventMenuLabel, !bTrackVisible ? TrackHiddenReason : (bHoveredTimingEvent ? LOCTEXT("AddEventAnnotation_Desc", "Add an annotation anchored to this function call") : LOCTEXT("AddEventAnnotation_NoEvent", "Hover over a timing event to annotate it")), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SharedStore, EventCtx]() { ShowAnnotationDialog(SharedStore, EventCtx); }), FCanExecuteAction::CreateLambda([bHoveredTimingEvent, bTrackVisible]() { return bHoveredTimingEvent && bTrackVisible; }) ) )
629 Если (HoveredEvent.IsValid() && HoveredEvent->Is<FUserAnnotationTimingEvent>())
631   Объявляет — const FUserAnnotationTimingEvent& AnnotationEvent = HoveredEvent->As<FUserAnnotationTimingEvent>();
632   Объявляет — const FGuid AnnotationId = AnnotationEvent.GetAnnotationId();
634   Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("EditAnnotation", "Edit Annotation..."), LOCTEXT("EditAnnotation_Desc", "Edit the text of this annotation"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, SharedStore, AnnotationId]() { const FUserAnnotation* Annotation = SharedStore->FindAnnotation(AnnotationId); if (Annotation) { FAnnotationContext EditCtx = FAnnotationContext::FromAnnotation(*Annotation); ShowAnnotationDialog(SharedStore, EditCtx, &AnnotationId); } })) )
653   Объявляет — UE::Insights::Timing::ITimingViewSession* SessionPtr = &InSession;
655   Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("DeleteAnnotation", "Delete Annotation"), LOCTEXT("DeleteAnnotation_Desc", "Remove this annotation"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, SharedStore, AnnotationId, SessionPtr]() { // Snapshot at execute time so a span edit between menu-open and click can't stale-coord the highlight.
					double RemovedSelStart = 0.0;
					double RemovedSelEnd = 0.0;
					if (const FUserAnnotation* ToRemove = SharedStore->FindAnnotation(AnnotationId))
					{
						if (ToRemove->HasEventAnchor())
						{
							RemovedSelStart = ToRemove->EventStartTime;
							RemovedSelEnd = ToRemove->EventEndTime;
						}
						else if (ToRemove->IsRange())
						{
							RemovedSelStart = ToRemove->Time;
							RemovedSelEnd = ToRemove->EndTime;
						}
					}
					if (!SharedStore->RemoveAnnotation(AnnotationId))
					{
						FNotificationInfo Info(LOCTEXT("AnnotationDeleteFailed",
							"Failed to delete annotation. The sidecar .ini file may be read-only."));
						Info.ExpireDuration = 5.0f;
						TSharedPtr<SNotificationItem> Item = FSlateNotificationManager::Get().AddNotification(Info);
						if (Item.IsValid())
						{
							Item->SetCompletionState(SNotificationItem::CS_Fail);
						}
						return;
					}
					// Clear the ruler highlight only if it matches the deleted annotation's span. if (PerSessionDataMap.Contains(SessionPtr) && RemovedSelEnd > RemovedSelStart) { STimingView* TV = static_cast<STimingView*>(SessionPtr); const double Epsilon = 1e-6; if (FMath::IsNearlyEqual(TV->GetSelectionStartTime(), RemovedSelStart, Epsilon) && FMath::IsNearlyEqual(TV->GetSelectionEndTime(), RemovedSelEnd, Epsilon)) { TV->SelectTimeInterval(0.0, 0.0); } } })) )
703   Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("CopyAnnotationText", "Copy Text"), LOCTEXT("CopyAnnotationText_Desc", "Copy the annotation text to the clipboard"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([SharedStore, AnnotationId]() { const FUserAnnotation* Annotation = SharedStore->FindAnnotation(AnnotationId); if (Annotation) { FPlatformApplicationMisc::ClipboardCopy(*Annotation->Text); } })) )
717   Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("CopyAnnotationDescription", "Copy Description"), LOCTEXT("CopyAnnotationDescription_Desc", "Copy the annotation description to the clipboard"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SharedStore, AnnotationId]() { const FUserAnnotation* Annotation = SharedStore->FindAnnotation(AnnotationId); if (Annotation) { FPlatformApplicationMisc::ClipboardCopy(*Annotation->Description); } }), FCanExecuteAction::CreateLambda([SharedStore, AnnotationId]() { const FUserAnnotation* Annotation = SharedStore->FindAnnotation(AnnotationId); return Annotation && !Annotation->Description.IsEmpty(); }) ) )
738   Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("CopyAnnotationAll", "Copy Text + Description"), LOCTEXT("CopyAnnotationAll_Desc", "Copy both the annotation text and description to the clipboard"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([SharedStore, AnnotationId]() { const FUserAnnotation* Annotation = SharedStore->FindAnnotation(AnnotationId); if (Annotation) { FString Combined = Annotation->Text; if (!Annotation->Description.IsEmpty()) { Combined += TEXT("\n") + Annotation->Description; } FPlatformApplicationMisc::ClipboardCopy(*Combined); } })) )
759 Вызывает AddAnnotationVisibilityToggles(InMenuBuilder, InSession, *Data)
762 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("CtxShowAllAnnotations", "Show All Annotations"), LOCTEXT("CtxShowAllAnnotations_Desc", "Show or hide every annotation in this trace"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SharedStore]() { ToggleAllAnnotationVisibility(SharedStore); }), FCanExecuteAction::CreateLambda([SharedStore]() { return SharedStore.IsValid() && SharedStore->GetAllAnnotations().Num() > 0; }), FIsActionChecked::CreateLambda([SharedStore]() { if (!SharedStore.IsValid()) { return false; } for (const FUserAnnotation& A : SharedStore->GetAllAnnotations()) { if (A.bVisible) return true; } return false; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
793 Вызывает InMenuBuilder.EndSection()
795 Возвращает bAddedEntries
```

<a id="sym-978543"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d0a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 554 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d0a02()
```

Лямбда AST · строки 554–556

```
553 Захват лямбды — [this, SharedStore, PointCtx]
555 Вызывает ShowAnnotationDialog(SharedStore, PointCtx)
```

<a id="sym-978544"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d0b02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 558 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d0b02()
```

Лямбда AST · строки 558–560

```
557 Захват лямбды — [bTrackVisible]
559 Возвращает bTrackVisible
```

<a id="sym-978545"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d0c02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 584 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d0c02()
```

Лямбда AST · строки 584–586

```
583 Захват лямбды — [this, SharedStore, RangeCtx]
585 Вызывает ShowAnnotationDialog(SharedStore, RangeCtx)
```

<a id="sym-978546"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d0d02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 588 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d0d02()
```

Лямбда AST · строки 588–590

```
587 Захват лямбды — [bHasSelection, bTrackVisible]
589 Возвращает bHasSelection && bTrackVisible
```

<a id="sym-978547"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d0e02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 617 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d0e02()
```

Лямбда AST · строки 617–619

```
616 Захват лямбды — [this, SharedStore, EventCtx]
618 Вызывает ShowAnnotationDialog(SharedStore, EventCtx)
```

<a id="sym-978548"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d0f02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 621 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d0f02()
```

Лямбда AST · строки 621–623

```
620 Захват лямбды — [bHoveredTimingEvent, bTrackVisible]
622 Возвращает bHoveredTimingEvent && bTrackVisible
```

<a id="sym-978549"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1002

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 639 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1002()
```

Лямбда AST · строки 639–646

```
638 Захват лямбды — [this, SharedStore, AnnotationId]
640 Объявляет — const FUserAnnotation* Annotation = SharedStore->FindAnnotation(AnnotationId);
641 Если (Annotation)
643   Объявляет — FAnnotationContext EditCtx = FAnnotationContext::FromAnnotation(*Annotation);
644   Вызывает ShowAnnotationDialog(SharedStore, EditCtx, &AnnotationId)
```

<a id="sym-978550"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 660 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1102()
```

Лямбда AST · строки 660–700

```
659 Захват лямбды — [this, SharedStore, AnnotationId, SessionPtr]
662 Объявляет — double RemovedSelStart = 0.0;
663 Объявляет — double RemovedSelEnd = 0.0;
664 Если (const FUserAnnotation* ToRemove = SharedStore->FindAnnotation(AnnotationId))
666   Если (ToRemove->HasEventAnchor())
668     Записывает в RemovedSelStart значение ToRemove->EventStartTime
669     Записывает в RemovedSelEnd значение ToRemove->EventEndTime
671   Иначе
671     Если (ToRemove->IsRange())
673       Записывает в RemovedSelStart значение ToRemove->Time
674       Записывает в RemovedSelEnd значение ToRemove->EndTime
677 Если (!SharedStore->RemoveAnnotation(AnnotationId))
679   Объявляет — FNotificationInfo Info(LOCTEXT("AnnotationDeleteFailed", "Failed to delete annotation. The sidecar .ini file may be read-only."));
681   Записывает в Info.ExpireDuration значение 5.0f
682   Объявляет — TSharedPtr<SNotificationItem> Item = FSlateNotificationManager::Get().AddNotification(Info);
683   Если (Item.IsValid())
685     Вызывает Item->SetCompletionState(SNotificationItem::CS_Fail)
687   Завершает вызов без значения
690 Если (PerSessionDataMap.Contains(SessionPtr) && RemovedSelEnd > RemovedSelStart)
692   Объявляет — STimingView* TV = static_cast<STimingView*>(SessionPtr);
693   Объявляет — const double Epsilon = 1e-6;
694   Если (FMath::IsNearlyEqual(TV->GetSelectionStartTime(), RemovedSelStart, Epsilon) && FMath::IsNearlyEqual(TV->GetSelectionEndTime(), RemovedSelEnd, Epsilon))
697     Вызывает TV->SelectTimeInterval(0.0, 0.0)
```

<a id="sym-978551"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 708 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1202()
```

Лямбда AST · строки 708–714

```
707 Захват лямбды — [SharedStore, AnnotationId]
709 Объявляет — const FUserAnnotation* Annotation = SharedStore->FindAnnotation(AnnotationId);
710 Если (Annotation)
712   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Annotation->Text)
```

<a id="sym-978552"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 723 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1302()
```

Лямбда AST · строки 723–729

```
722 Захват лямбды — [SharedStore, AnnotationId]
724 Объявляет — const FUserAnnotation* Annotation = SharedStore->FindAnnotation(AnnotationId);
725 Если (Annotation)
727   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Annotation->Description)
```

<a id="sym-978553"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 731 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1402()
```

Лямбда AST · строки 731–734

```
730 Захват лямбды — [SharedStore, AnnotationId]
732 Объявляет — const FUserAnnotation* Annotation = SharedStore->FindAnnotation(AnnotationId);
733 Возвращает Annotation && !Annotation->Description.IsEmpty()
```

<a id="sym-978554"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 743 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1502()
```

Лямбда AST · строки 743–754

```
742 Захват лямбды — [SharedStore, AnnotationId]
744 Объявляет — const FUserAnnotation* Annotation = SharedStore->FindAnnotation(AnnotationId);
745 Если (Annotation)
747   Объявляет — FString Combined = Annotation->Text;
748   Если (!Annotation->Description.IsEmpty())
750     Обновляет Combined операцией += с TEXT("\n") + Annotation->Description
752   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Combined)
```

<a id="sym-978555"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 769 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1602()
```

Лямбда AST · строки 769–771

```
768 Захват лямбды — [this, SharedStore]
770 Вызывает ToggleAllAnnotationVisibility(SharedStore)
```

<a id="sym-978556"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 773 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1702()
```

Лямбда AST · строки 773–775

```
772 Захват лямбды — [SharedStore]
774 Возвращает SharedStore.IsValid() && SharedStore->GetAllAnnotations().Num() > 0
```

<a id="sym-978557"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 777 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu::__anona098909d1802()
```

Лямбда AST · строки 777–787

```
776 Захват лямбды — [SharedStore]
778 Если (!SharedStore.IsValid())
780   Возвращает false
782 Перебор — for (const FUserAnnotation& A : SharedStore->GetAllAnnotations())
784   Если (A.bVisible)
784     Возвращает true
786 Возвращает false
```

<a id="sym-978558"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::GetAnnotationStoreForCurrentSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 800 · function

```
TSharedPtr<FUserAnnotationStore> UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::GetAnnotationStoreForCurrentSession() const
```

AST · строки 800–811

```
803 Перебор — for (const auto& Pair : PerSessionDataMap)
805   Если (Pair.Value.Store.IsValid())
807     Возвращает Pair.Value.Store
810 Возвращает nullptr
```

<a id="sym-978559"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::IsAnyCurrentSessionReadOnly

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 815 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::IsAnyCurrentSessionReadOnly() const
```

AST · строки 815–825

```
817 Перебор — for (const auto& Pair : PerSessionDataMap)
819   Если (Pair.Value.bLoaded && !Pair.Value.SidecarFilePath.IsEmpty() && !Pair.Value.bCanPersist)
821     Возвращает true
824 Возвращает false
```

<a id="sym-978560"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 829 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendOtherTracksFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 829–844

```
833 Объявляет — FPerSessionData* Data = PerSessionDataMap.Find(&InSession);
834 Если (!Data || !Data->Track.IsValid())
836   Завершает вызов без значения
839 Вызывает InMenuBuilder.BeginSection("Annotations", LOCTEXT("ContextMenu_Section_Annotations", "Annotations"))
841 Вызывает AddAnnotationVisibilityToggles(InMenuBuilder, InSession, *Data)
843 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-978561"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::Snap

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 848 · function

```
double UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::Snap(UE::Insights::Timing::ITimingViewSession & InSession,double Time,double SnapTolerance) const
```

AST · строки 848–858

```
852 Объявляет — const FPerSessionData* Data = PerSessionDataMap.Find(&InSession);
853 Если (Data && Data->Track.IsValid() && Data->Track->IsVisible())
855   Возвращает Data->Track->Snap(Time, SnapTolerance)
857 Возвращает Time
```

<a id="sym-978562"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 862 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog(TSharedPtr<FUserAnnotationStore> InStore,const FAnnotationContext & Context,const FGuid * ExistingAnnotationId)
```

AST · строки 862–1404

```
867 Если (!InStore.IsValid())
869   Завершает вызов без значения
872 Объявляет — const bool bIsEditing = (ExistingAnnotationId != nullptr);
873 Объявляет — const FUserAnnotation* ExistingAnnotation = nullptr;
875 Если (bIsEditing)
877   Записывает в ExistingAnnotation значение InStore->FindAnnotation(*ExistingAnnotationId)
878   Если (!ExistingAnnotation)
880     Завершает вызов без значения
884 Объявляет — const bool bIsRange = (Context.EndTime > Context.Time);
885 Объявляет — const bool bHasEventAnchor = !Context.TimerName.IsEmpty() && Context.EventEndTime > Context.EventStartTime;
887 Объявляет — const FText DialogTitle = bIsEditing ? (bHasEventAnchor ? LOCTEXT("EditEventAnnotationTitle", "Edit Event Annotation") : bIsRange ? LOCTEXT("EditRangeAnnotationTitle", "Edit Range Annotation") : LOCTEXT("EditAnnotationTitle", "Edit Time Annotation")) : (bHasEventAnchor ? LOCTEXT("AddEventAnnotationTitle", "Add Event Annotation") : bIsRange ? LOCTEXT("AddRangeAnnotationTitle", "Add Range Annotation") : LOCTEXT("AddAnnotationTitle", "Add Time Annotation"));
894 Объявляет — FString DefaultText;
895 Если (!bIsEditing)
897   Если (bHasEventAnchor)
899     Записывает в DefaultText значение Context.TimerName
901   Иначе
901     Если (bIsRange)
903       Записывает в DefaultText значение FString::Printf(TEXT("Range G:%u\u2014G:%u"), Context.GameFrameNumber, Context.GameFrameNumberEnd)
905     Иначе
907       Записывает в DefaultText значение FString::Printf(TEXT("Annotation @ G:%u"), Context.GameFrameNumber)
912 Объявляет — const bool bGameFrameIsRange = Context.GameFrameNumber != Context.GameFrameNumberEnd;
913 Объявляет — const bool bRenderFrameIsRange = Context.RenderFrameNumber != Context.RenderFrameNumberEnd;
914 Объявляет — const bool bHasTrackLine = !Context.ThreadName.IsEmpty();
919 Объявляет — int32 DialogHeight = 225;
920 Если (bHasEventAnchor)
922   Обновляет DialogHeight операцией += с 20
924 Иначе
926   Обновляет DialogHeight операцией += с bIsRange ? 40 : 10
928 Объявляет — const int32 FrameInfoLineHeight = 16;
929 Обновляет DialogHeight операцией += с FrameInfoLineHeight
930 Если (bHasTrackLine)
932   Обновляет DialogHeight операцией += с FrameInfoLineHeight
934 Объявляет — const int32 ErrorBannerExtraHeight = 28;
935 Объявляет — TSharedRef<SWindow> DialogWindow = SNew(SWindow) .Title(DialogTitle) .ClientSize(FVector2D(600, DialogHeight)) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule(ESizingRule::FixedSize);
942 Объявляет — TSharedPtr<SEditableTextBox> TextInput;
943 Объявляет — TSharedPtr<SMultiLineEditableTextBox> DescriptionInput;
944 Объявляет — TSharedPtr<SButton> OkButton;
945 Объявляет — TSharedPtr<STextBlock> ErrorLabel;
951 Объявляет — TSharedRef<FLinearColor> SelectedColor = MakeShared<FLinearColor>(bIsEditing && ExistingAnnotation ? ExistingAnnotation->Color : Context.SuggestedColor);
957 Объявляет — TSharedRef<double> EditedTime = MakeShared<double>( bIsEditing && ExistingAnnotation ? ExistingAnnotation->Time : Context.Time);
959 Объявляет — TSharedRef<double> EditedEndTime = MakeShared<double>( bIsEditing && ExistingAnnotation ? ExistingAnnotation->EndTime : Context.EndTime);
961 Объявляет — FGuid EditAnnotationId = bIsEditing ? *ExistingAnnotationId : FGuid();
962 Объявляет — TWeakPtr<FUserAnnotationStore> WeakStore = InStore;
963 Объявляет — TWeakPtr<SWindow> WeakWindow = DialogWindow;
969 Объявляет — TSharedRef<TFunction<FReply()>> AcceptCallback = MakeShared<TFunction<FReply()>>();
974 Объявляет — TStringBuilder<1024> FrameInfoBuilder;
975 Если (bGameFrameIsRange)
977   Вызывает FrameInfoBuilder.Appendf(TEXT("Game Frames: %u \u2014 %u"), Context.GameFrameNumber, Context.GameFrameNumberEnd)
979 Иначе
981   Вызывает FrameInfoBuilder.Appendf(TEXT("Game Frame: %u"), Context.GameFrameNumber)
983 Вызывает FrameInfoBuilder.Append(TEXT("\n"))
984 Если (bRenderFrameIsRange)
986   Вызывает FrameInfoBuilder.Appendf(TEXT("Render Frames: %u \u2014 %u"), Context.RenderFrameNumber, Context.RenderFrameNumberEnd)
988 Иначе
990   Вызывает FrameInfoBuilder.Appendf(TEXT("Render Frame: %u"), Context.RenderFrameNumber)
992 Если (bHasTrackLine)
994   Вызывает FrameInfoBuilder.Append(TEXT("\nTrack: "))
995   Вызывает FrameInfoBuilder.Append(Context.ThreadName)
997 Объявляет — const FString FrameInfoLine(FrameInfoBuilder);
999 Объявляет — TSharedRef<SVerticalBox> TimeRow = SNew(SVerticalBox);
1000 Если (bHasEventAnchor)
1003   Объявляет — const double EventDuration = Context.EventEndTime - Context.EventStartTime;
1004   Объявляет — const FString EventHeaderSuffix = FString::Printf(TEXT("  (depth: %u)"), Context.EventDepth);
1005   Объявляет — const FString EventTimeLine = FString::Printf(TEXT("%.6f s — %.6f s  (duration: %.6f s)"), Context.EventStartTime, Context.EventEndTime, EventDuration);
1007   Операция — TimeRow->AddSlot().AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock).Text(LOCTEXT("EventNamePrefix", "Event: ")) ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(Context.TimerName)) .ColorAndOpacity_Lambda([SelectedColor]() { return FSlateColor(*SelectedColor); }) ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromString(EventHeaderSuffix)) ] ]
1025   Операция — TimeRow->AddSlot().AutoHeight().Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(STextBlock).Text(FText::FromString(EventTimeLine)) ]
1030 Иначе
1030   Если (bIsRange)
1035     Операция — TimeRow->AddSlot().AutoHeight().Padding(0.0f, 0.0f, 0.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(0.0f, 0.0f, 6.0f, 0.0f) [ SNew(STextBlock).Text(LOCTEXT("RangeStartLabel", "Start:")) ] + SHorizontalBox::Slot().FillWidth(1.0f) [ SNew(SEditableTextBox) .Text_Lambda([EditedTime]() { return FText::FromString(FormatAnnotationTime(*EditedTime)); }) .OnTextCommitted_Lambda([EditedTime](const FText& InText, ETextCommit::Type) { double Parsed = 0.0; if (TryParseAnnotationTime(InText.ToString(), Parsed)) { *EditedTime = Parsed; } }) ] ]
1056     Операция — TimeRow->AddSlot().AutoHeight().Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(0.0f, 0.0f, 6.0f, 0.0f) [ SNew(STextBlock).Text(LOCTEXT("RangeEndLabel", "End:")) ] + SHorizontalBox::Slot().FillWidth(1.0f) [ SNew(SEditableTextBox) .Text_Lambda([EditedEndTime]() { return FText::FromString(FormatAnnotationTime(*EditedEndTime)); }) .OnTextCommitted_Lambda([EditedEndTime](const FText& InText, ETextCommit::Type) { double Parsed = 0.0; if (TryParseAnnotationTime(InText.ToString(), Parsed)) { *EditedEndTime = Parsed; } }) ] ]
1078   Иначе
1081     Операция — TimeRow->AddSlot().AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(0.0f, 0.0f, 6.0f, 0.0f) [ SNew(STextBlock).Text(LOCTEXT("TimeLabel", "Time:")) ] + SHorizontalBox::Slot().FillWidth(1.0f) [ SNew(SEditableTextBox) .Text_Lambda([EditedTime]() { return FText::FromString(FormatAnnotationTime(*EditedTime)); }) .OnTextCommitted_Lambda([EditedTime](const FText& InText, ETextCommit::Type) { double Parsed = 0.0; if (TryParseAnnotationTime(InText.ToString(), Parsed)) { *EditedTime = Parsed; } }) ] ]
1103 Операция — TimeRow->AddSlot().AutoHeight().Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(STextBlock).Text(FText::FromString(FrameInfoLine)) ]
1108 Вызывает DialogWindow->SetContent( SNew(SVerticalBox) // Time / range editor + frame numbers + thread + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 8.0f, 8.0f, 4.0f) [ TimeRow ] // Text input + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(bHasEventAnchor ? LOCTEXT("EventAnnotationTextLabel", "Event Annotation Text:") : bIsRange ? LOCTEXT("RangeAnnotationTextLabel", "Range Annotation Text:") : LOCTEXT("AnnotationTextLabel", "Time Annotation Text:")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SAssignNew(TextInput, SEditableTextBox) .Text(FText::FromString(bIsEditing && ExistingAnnotation ? ExistingAnnotation->Text : DefaultText)) .SelectAllTextWhenFocused(true) .OnTextCommitted_Lambda([AcceptCallback](const FText& /*Text*/, ETextCommit::Type CommitType) { if (CommitType == ETextCommit::OnEnter && (*AcceptCallback)) { (*AcceptCallback)(); } }) ] ] // Description input (optional multi-line) + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 2.0f, 8.0f, 2.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("DescriptionLabel", "Description (optional):")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SBox) .MinDesiredHeight(36.0f) .MaxDesiredHeight(80.0f) [ SAssignNew(DescriptionInput, SMultiLineEditableTextBox) .Text(FText::FromString(bIsEditing && ExistingAnnotation ? ExistingAnnotation->Description : FString())) .AutoWrapText(true) .AllowMultiLine(true) ] ] ] // Color picker + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 4.0f, 8.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ColorLabel", "Color")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(24.0f) .HeightOverride(24.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor_Lambda([SelectedColor]() { return FSlateColor(*SelectedColor); }) .OnMouseButtonDown_Lambda([SelectedColor, WeakWindow](const FGeometry&, const FPointerEvent&) -> FReply { FColorPickerArgs Args; Args.InitialColor = *SelectedColor; Args.bUseAlpha = false; Args.bIsModal = true; Args.ParentWidget = WeakWindow.Pin(); Args.OnColorCommitted = FOnLinearColorValueChanged::CreateLambda( [SelectedColor](FLinearColor NewColor) { *SelectedColor = NewColor; }); OpenColorPicker(Args); return FReply::Handled(); }) ] ] ] // Error label (hidden by default) + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 8.0f, 8.0f, 0.0f) [ SAssignNew(ErrorLabel, STextBlock) .Text(LOCTEXT("AnnotationSaveError", "Failed to save annotation. The file may be read-only.")) .ColorAndOpacity(FLinearColor::Red) .Visibility(EVisibility::Collapsed) ] // OK / Cancel buttons + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(8.0f, 12.0f, 8.0f, 16.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SAssignNew(OkButton, SButton) .Text(LOCTEXT("OK", "OK")) .OnClicked_Lambda([AcceptCallback]() -> FReply { return (*AcceptCallback) ? (*AcceptCallback)() : FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked_Lambda([WeakWindow]() -> FReply { TSharedPtr<SWindow> Window = WeakWindow.Pin(); if (Window.IsValid()) { FSlateApplication::Get().RequestDestroyWindow(Window.ToSharedRef()); } return FReply::Handled(); }) ] ] )
1266 Записывает в *AcceptCallback значение [WeakWindow, TextInput, DescriptionInput, ErrorLabel, WeakStore, Context, bIsEditing, EditAnnotationId, SelectedColor, EditedTime, EditedEndTime, bIsRange, bHasEventAnchor, DialogHeight, ErrorBannerExtraHeight]() -> FReply { TSharedPtr<FUserAnnotationStore> Store = WeakStore.Pin(); if (Store.IsValid() && TextInput.IsValid()) { const FString Text = TextInput->GetText().ToString(); const FString Description = DescriptionInput.IsValid() ? DescriptionInput->GetText().ToString() : FString(); if (!Text.IsEmpty()) { // Event annotations stay locked to their source-event span; others use edited values. double EffectiveTime = bHasEventAnchor ? Context.Time : *EditedTime; double EffectiveEndTime = bHasEventAnchor ? Context.EndTime : *EditedEndTime; if (bIsRange && !bHasEventAnchor && EffectiveEndTime <= EffectiveTime) { if (ErrorLabel.IsValid()) { ErrorLabel->SetText(LOCTEXT("RangeInvalidEndBeforeStart", "Range end time must be greater than start time.")); if (ErrorLabel->GetVisibility() == EVisibility::Collapsed) { ErrorLabel->SetVisibility(EVisibility::Visible); TSharedPtr<SWindow> ErrorWindow = WeakWindow.Pin(); if (ErrorWindow.IsValid()) { ErrorWindow->Resize(FVector2D(600, DialogHeight + ErrorBannerExtraHeight)); } } } return FReply::Handled(); } // Recompute frame numbers from edited time values (skip for event // annotations — their frame numbers still match the source event). uint32 GameFrameStart = Context.GameFrameNumber; uint32 RenderFrameStart = Context.RenderFrameNumber; uint32 GameFrameEnd = Context.GameFrameNumberEnd; uint32 RenderFrameEnd = Context.RenderFrameNumberEnd; if (!bHasEventAnchor) { PopulateFrameNumbers(EffectiveTime, GameFrameStart, RenderFrameStart); if (bIsRange) { PopulateFrameNumbers(EffectiveEndTime, GameFrameEnd, RenderFrameEnd); } } bool bSuccess = false; if (bIsEditing) { const FUserAnnotation* Existing = Store->FindAnnotation(EditAnnotationId); if (Existing) { FUserAnnotation Updated = *Existing; Updated.Text = Text; Updated.Description = Description; Updated.Color = *SelectedColor; if (!bHasEventAnchor) { Updated.Time = EffectiveTime; Updated.EndTime = EffectiveEndTime; Updated.GameFrameNumber = GameFrameStart; Updated.RenderFrameNumber = RenderFrameStart; Updated.GameFrameNumberEnd = GameFrameEnd; Updated.RenderFrameNumberEnd = RenderFrameEnd; } Updated.ModifiedAt = FDateTime::UtcNow(); bSuccess = Store->UpdateAnnotation(Updated); } } else { FUserAnnotation NewAnnotation; NewAnnotation.Id = FGuid::NewGuid(); NewAnnotation.Time = EffectiveTime; NewAnnotation.EndTime = EffectiveEndTime; NewAnnotation.GameFrameNumber = GameFrameStart; NewAnnotation.RenderFrameNumber = RenderFrameStart; NewAnnotation.GameFrameNumberEnd = GameFrameEnd; NewAnnotation.RenderFrameNumberEnd = RenderFrameEnd; NewAnnotation.ThreadName = Context.ThreadName; NewAnnotation.TimerName = Context.TimerName; NewAnnotation.EventStartTime = Context.EventStartTime; NewAnnotation.EventEndTime = Context.EventEndTime; NewAnnotation.EventDepth = Context.EventDepth; NewAnnotation.Text = Text; NewAnnotation.Description = Description; NewAnnotation.Color = *SelectedColor; NewAnnotation.Author = FPlatformProcess::UserName(); NewAnnotation.Source = Context.SourceLabel; NewAnnotation.CreatedAt = FDateTime::UtcNow(); NewAnnotation.ModifiedAt = FDateTime::UtcNow(); bSuccess = Store->AddAnnotation(NewAnnotation); } if (!bSuccess) { if (ErrorLabel.IsValid()) { // Reset text in case the previous failure was a validation error. ErrorLabel->SetText(LOCTEXT("AnnotationSaveErrorReset", "Failed to save annotation. The file may be read-only.")); if (ErrorLabel->GetVisibility() == EVisibility::Collapsed) { ErrorLabel->SetVisibility(EVisibility::Visible); TSharedPtr<SWindow> ErrorWindow = WeakWindow.Pin(); if (ErrorWindow.IsValid()) { ErrorWindow->Resize(FVector2D(600, DialogHeight + ErrorBannerExtraHeight)); } } } return FReply::Handled(); } } } TSharedPtr<SWindow> Window = WeakWindow.Pin(); if (Window.IsValid()) { FSlateApplication::Get().RequestDestroyWindow(Window.ToSharedRef()); } return FReply::Handled(); }
1392 Объявляет — TSharedPtr<bool> bFirstActivation = MakeShared<bool>(true);
1393 Вызывает DialogWindow->GetOnWindowActivatedEvent().AddLambda( [TextInput, bFirstActivation]() { if (*bFirstActivation && TextInput.IsValid()) { *bFirstActivation = false; FSlateApplication::Get().SetKeyboardFocus(TextInput); TextInput->SelectAllText(); } })
1403 Вызывает FSlateApplication::Get().AddModalWindow(DialogWindow, FSlateApplication::Get().GetActiveTopLevelWindow())
```

<a id="sym-978563"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d1902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1018 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d1902()
```

Лямбда AST · строки 1018–1018

```
1018 Захват лямбды — [SelectedColor]
1018 Возвращает FSlateColor(*SelectedColor)
```

<a id="sym-978564"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d1a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1045 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d1a02()
```

Лямбда AST · строки 1045–1045

```
1045 Захват лямбды — [EditedTime]
1045 Возвращает FText::FromString(FormatAnnotationTime(*EditedTime))
```

<a id="sym-978565"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d1b02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1047 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d1b02(const FText& InText, ETextCommit::Type)
```

Лямбда AST · строки 1047–1053

```
1046 Захват лямбды — [EditedTime]
1048 Объявляет — double Parsed = 0.0;
1049 Если (TryParseAnnotationTime(InText.ToString(), Parsed))
1051   Записывает в *EditedTime значение Parsed
```

<a id="sym-978566"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d1c02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1066 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d1c02()
```

Лямбда AST · строки 1066–1066

```
1066 Захват лямбды — [EditedEndTime]
1066 Возвращает FText::FromString(FormatAnnotationTime(*EditedEndTime))
```

<a id="sym-978567"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d1d02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1068 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d1d02(const FText& InText, ETextCommit::Type)
```

Лямбда AST · строки 1068–1074

```
1067 Захват лямбды — [EditedEndTime]
1069 Объявляет — double Parsed = 0.0;
1070 Если (TryParseAnnotationTime(InText.ToString(), Parsed))
1072   Записывает в *EditedEndTime значение Parsed
```

<a id="sym-978568"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d1e02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1091 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d1e02()
```

Лямбда AST · строки 1091–1091

```
1091 Захват лямбды — [EditedTime]
1091 Возвращает FText::FromString(FormatAnnotationTime(*EditedTime))
```

<a id="sym-978569"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d1f02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1093 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d1f02(const FText& InText, ETextCommit::Type)
```

Лямбда AST · строки 1093–1099

```
1092 Захват лямбды — [EditedTime]
1094 Объявляет — double Parsed = 0.0;
1095 Если (TryParseAnnotationTime(InText.ToString(), Parsed))
1097   Записывает в *EditedTime значение Parsed
```

<a id="sym-978570"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d2002

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1141 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d2002(const FText& , ETextCommit::Type CommitType)
```

Лямбда AST · строки 1141–1146

```
1140 Захват лямбды — [AcceptCallback]
1142 Если (CommitType == ETextCommit::OnEnter && (*AcceptCallback))
1144   Вызывает (*AcceptCallback)()
```

<a id="sym-978571"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d2102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1202 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d2102()
```

Лямбда AST · строки 1202–1202

```
1202 Захват лямбды — [SelectedColor]
1202 Возвращает FSlateColor(*SelectedColor)
```

<a id="sym-978572"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d2202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1204 · function

```
FReply UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d2202(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 1204–1214

```
1203 Захват лямбды — [SelectedColor, WeakWindow]
1205 Объявляет — FColorPickerArgs Args;
1206 Записывает в Args.InitialColor значение *SelectedColor
1207 Записывает в Args.bUseAlpha значение false
1208 Записывает в Args.bIsModal значение true
1209 Записывает в Args.ParentWidget значение WeakWindow.Pin()
1210 Записывает в Args.OnColorCommitted значение FOnLinearColorValueChanged::CreateLambda( [SelectedColor](FLinearColor NewColor) { *SelectedColor = NewColor; })
1212 Вызывает OpenColorPicker(Args)
1213 Возвращает FReply::Handled()
```

<a id="sym-978573"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d2202::__anona098909d2302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1211 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d2202::__anona098909d2302(FLinearColor NewColor)
```

Лямбда AST · строки 1211–1211

```
1211 Захват лямбды — [SelectedColor]
1211 Записывает в *SelectedColor значение NewColor
```

<a id="sym-978574"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d2402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1244 · function

```
FReply UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d2402()
```

Лямбда AST · строки 1244–1244

```
1244 Захват лямбды — [AcceptCallback]
1244 Возвращает (*AcceptCallback) ? (*AcceptCallback)() : FReply::Handled()
```

<a id="sym-978575"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d2502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1253 · function

```
FReply UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d2502()
```

Лямбда AST · строки 1253–1260

```
1252 Захват лямбды — [WeakWindow]
1254 Объявляет — TSharedPtr<SWindow> Window = WeakWindow.Pin();
1255 Если (Window.IsValid())
1257   Вызывает FSlateApplication::Get().RequestDestroyWindow(Window.ToSharedRef())
1259 Возвращает FReply::Handled()
```

<a id="sym-978576"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d2602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1267 · function

```
FReply UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d2602()
```

Лямбда AST · строки 1267–1388

```
1266 Захват лямбды — [WeakWindow, TextInput, DescriptionInput, ErrorLabel, WeakStore, Context, bIsEditing, EditAnnotationId, SelectedColor, EditedTime, EditedEndTime, bIsRange, bHasEventAnchor, DialogHeight, ErrorBannerExtraHeight]
1268 Объявляет — TSharedPtr<FUserAnnotationStore> Store = WeakStore.Pin();
1269 Если (Store.IsValid() && TextInput.IsValid())
1271   Объявляет — const FString Text = TextInput->GetText().ToString();
1272   Объявляет — const FString Description = DescriptionInput.IsValid() ? DescriptionInput->GetText().ToString() : FString();
1273   Если (!Text.IsEmpty())
1276     Объявляет — double EffectiveTime = bHasEventAnchor ? Context.Time : *EditedTime;
1277     Объявляет — double EffectiveEndTime = bHasEventAnchor ? Context.EndTime : *EditedEndTime;
1278     Если (bIsRange && !bHasEventAnchor && EffectiveEndTime <= EffectiveTime)
1280       Если (ErrorLabel.IsValid())
1282         Вызывает ErrorLabel->SetText(LOCTEXT("RangeInvalidEndBeforeStart", "Range end time must be greater than start time."))
1284         Если (ErrorLabel->GetVisibility() == EVisibility::Collapsed)
1286           Вызывает ErrorLabel->SetVisibility(EVisibility::Visible)
1287           Объявляет — TSharedPtr<SWindow> ErrorWindow = WeakWindow.Pin();
1288           Если (ErrorWindow.IsValid())
1290             Вызывает ErrorWindow->Resize(FVector2D(600, DialogHeight + ErrorBannerExtraHeight))
1294       Возвращает FReply::Handled()
1299     Объявляет — uint32 GameFrameStart = Context.GameFrameNumber;
1300     Объявляет — uint32 RenderFrameStart = Context.RenderFrameNumber;
1301     Объявляет — uint32 GameFrameEnd = Context.GameFrameNumberEnd;
1302     Объявляет — uint32 RenderFrameEnd = Context.RenderFrameNumberEnd;
1303     Если (!bHasEventAnchor)
1305       Вызывает PopulateFrameNumbers(EffectiveTime, GameFrameStart, RenderFrameStart)
1306       Если (bIsRange)
1308         Вызывает PopulateFrameNumbers(EffectiveEndTime, GameFrameEnd, RenderFrameEnd)
1312     Объявляет — bool bSuccess = false;
1313     Если (bIsEditing)
1315       Объявляет — const FUserAnnotation* Existing = Store->FindAnnotation(EditAnnotationId);
1316       Если (Existing)
1318         Объявляет — FUserAnnotation Updated = *Existing;
1319         Записывает в Updated.Text значение Text
1320         Записывает в Updated.Description значение Description
1321         Записывает в Updated.Color значение *SelectedColor
1322         Если (!bHasEventAnchor)
1324           Записывает в Updated.Time значение EffectiveTime
1325           Записывает в Updated.EndTime значение EffectiveEndTime
1326           Записывает в Updated.GameFrameNumber значение GameFrameStart
1327           Записывает в Updated.RenderFrameNumber значение RenderFrameStart
1328           Записывает в Updated.GameFrameNumberEnd значение GameFrameEnd
1329           Записывает в Updated.RenderFrameNumberEnd значение RenderFrameEnd
1331         Записывает в Updated.ModifiedAt значение FDateTime::UtcNow()
1332         Записывает в bSuccess значение Store->UpdateAnnotation(Updated)
1335     Иначе
1337       Объявляет — FUserAnnotation NewAnnotation;
1338       Записывает в NewAnnotation.Id значение FGuid::NewGuid()
1339       Записывает в NewAnnotation.Time значение EffectiveTime
1340       Записывает в NewAnnotation.EndTime значение EffectiveEndTime
1341       Записывает в NewAnnotation.GameFrameNumber значение GameFrameStart
1342       Записывает в NewAnnotation.RenderFrameNumber значение RenderFrameStart
1343       Записывает в NewAnnotation.GameFrameNumberEnd значение GameFrameEnd
1344       Записывает в NewAnnotation.RenderFrameNumberEnd значение RenderFrameEnd
1345       Записывает в NewAnnotation.ThreadName значение Context.ThreadName
1346       Записывает в NewAnnotation.TimerName значение Context.TimerName
1347       Записывает в NewAnnotation.EventStartTime значение Context.EventStartTime
1348       Записывает в NewAnnotation.EventEndTime значение Context.EventEndTime
1349       Записывает в NewAnnotation.EventDepth значение Context.EventDepth
1350       Записывает в NewAnnotation.Text значение Text
1351       Записывает в NewAnnotation.Description значение Description
1352       Записывает в NewAnnotation.Color значение *SelectedColor
1353       Записывает в NewAnnotation.Author значение FPlatformProcess::UserName()
1354       Записывает в NewAnnotation.Source значение Context.SourceLabel
1355       Записывает в NewAnnotation.CreatedAt значение FDateTime::UtcNow()
1356       Записывает в NewAnnotation.ModifiedAt значение FDateTime::UtcNow()
1357       Записывает в bSuccess значение Store->AddAnnotation(NewAnnotation)
1360     Если (!bSuccess)
1362       Если (ErrorLabel.IsValid())
1365         Вызывает ErrorLabel->SetText(LOCTEXT("AnnotationSaveErrorReset", "Failed to save annotation. The file may be read-only."))
1367         Если (ErrorLabel->GetVisibility() == EVisibility::Collapsed)
1369           Вызывает ErrorLabel->SetVisibility(EVisibility::Visible)
1370           Объявляет — TSharedPtr<SWindow> ErrorWindow = WeakWindow.Pin();
1371           Если (ErrorWindow.IsValid())
1373             Вызывает ErrorWindow->Resize(FVector2D(600, DialogHeight + ErrorBannerExtraHeight))
1377       Возвращает FReply::Handled()
1382 Объявляет — TSharedPtr<SWindow> Window = WeakWindow.Pin();
1383 Если (Window.IsValid())
1385   Вызывает FSlateApplication::Get().RequestDestroyWindow(Window.ToSharedRef())
1387 Возвращает FReply::Handled()
```

<a id="sym-978577"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d2702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1395 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog::__anona098909d2702()
```

Лямбда AST · строки 1395–1402

```
1394 Захват лямбды — [TextInput, bFirstActivation]
1396 Если (*bFirstActivation && TextInput.IsValid())
1398   Записывает в *bFirstActivation значение false
1399   Вызывает FSlateApplication::Get().SetKeyboardFocus(TextInput)
1400   Вызывает TextInput->SelectAllText()
```

<a id="sym-978578"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::PopulateFrameNumbers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1408 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::PopulateFrameNumbers(double InTime,uint32 & OutGameFrame,uint32 & OutRenderFrame)
```

AST · строки 1408–1423

```
1411 Объявляет — TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get();
1412 Если (InsightsManager.IsValid())
1414   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = InsightsManager->GetSession();
1415   Если (Session.IsValid())
1417     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1418     Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*Session.Get());
1419     Записывает в OutGameFrame значение FrameProvider.GetFrameNumberForTimestamp(ETraceFrameType::TraceFrameType_Game, InTime)
1420     Записывает в OutRenderFrame значение FrameProvider.GetFrameNumberForTimestamp(ETraceFrameType::TraceFrameType_Rendering, InTime)
```

<a id="sym-978579"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::FAnnotationContext::FromAnnotation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1427 · function

```
FUserAnnotationsTimingViewExtender::FAnnotationContext UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::FAnnotationContext::FromAnnotation(const FUserAnnotation & InAnnotation)
```

Границы Ctags · строки 1427–1453

```
1430 Объявляет — FAnnotationContext Ctx;
1431 Записывает в Ctx.Time значение InAnnotation.Time
1432 Записывает в Ctx.EndTime значение InAnnotation.EndTime
1433 Записывает в Ctx.GameFrameNumber значение InAnnotation.GameFrameNumber
1434 Записывает в Ctx.RenderFrameNumber значение InAnnotation.RenderFrameNumber
1435 Записывает в Ctx.GameFrameNumberEnd значение InAnnotation.GameFrameNumberEnd
1436 Записывает в Ctx.RenderFrameNumberEnd значение InAnnotation.RenderFrameNumberEnd
1437 Записывает в Ctx.ThreadName значение InAnnotation.ThreadName
1438 Записывает в Ctx.TimerName значение InAnnotation.TimerName
1439 Записывает в Ctx.EventStartTime значение InAnnotation.EventStartTime
1440 Записывает в Ctx.EventEndTime значение InAnnotation.EventEndTime
1441 Записывает в Ctx.EventDepth значение InAnnotation.EventDepth
1443 Если (!Ctx.TimerName.IsEmpty())
1445   Объявляет — const uint32 Packed = FTimingEvent::ComputeEventColor(*Ctx.TimerName);
1446   Записывает в Ctx.SuggestedColor значение FLinearColor( static_cast<float>((Packed >> 16) & 0xFF) / 255.0f, static_cast<float>((Packed >> 8) & 0xFF) / 255.0f, static_cast<float>(Packed & 0xFF) / 255.0f, 1.0f)
1452 Возвращает Ctx
```

<a id="sym-978580"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::BuildPointContext

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1457 · function

```
FUserAnnotationsTimingViewExtender::FAnnotationContext UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::BuildPointContext(STimingView & TimingView,double Time)
```

AST · строки 1457–1473

```
1460 Объявляет — FAnnotationContext Ctx;
1461 Записывает в Ctx.Time значение Time
1462 Записывает в Ctx.SourceLabel значение GetSourceLabelFromViewName(TimingView.GetName())
1464 Вызывает PopulateFrameNumbers(Time, Ctx.GameFrameNumber, Ctx.RenderFrameNumber)
1466 Объявляет — const TSharedPtr<FBaseTimingTrack> HoveredTrack = TimingView.GetHoveredTrack();
1467 Если (HoveredTrack.IsValid() && HoveredTrack->Is<FThreadTimingTrack>())
1469   Записывает в Ctx.ThreadName значение HoveredTrack->GetName()
1472 Возвращает Ctx
```

<a id="sym-978581"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::BuildRangeContext

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1477 · function

```
FUserAnnotationsTimingViewExtender::FAnnotationContext UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::BuildRangeContext(STimingView & TimingView,double StartTime,double EndTime)
```

AST · строки 1477–1495

```
1480 Объявляет — FAnnotationContext Ctx;
1481 Записывает в Ctx.Time значение StartTime
1482 Записывает в Ctx.EndTime значение EndTime
1483 Записывает в Ctx.SourceLabel значение GetSourceLabelFromViewName(TimingView.GetName())
1485 Вызывает PopulateFrameNumbers(StartTime, Ctx.GameFrameNumber, Ctx.RenderFrameNumber)
1486 Вызывает PopulateFrameNumbers(EndTime, Ctx.GameFrameNumberEnd, Ctx.RenderFrameNumberEnd)
1488 Объявляет — const TSharedPtr<FBaseTimingTrack> HoveredTrack = TimingView.GetHoveredTrack();
1489 Если (HoveredTrack.IsValid() && HoveredTrack->Is<FThreadTimingTrack>())
1491   Записывает в Ctx.ThreadName значение HoveredTrack->GetName()
1494 Возвращает Ctx
```

<a id="sym-978582"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::BuildEventContext

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1499 · function

```
FUserAnnotationsTimingViewExtender::FAnnotationContext UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::BuildEventContext(STimingView & TimingView,const ITimingEvent & Event)
```

AST · строки 1499–1577

```
1502 Объявляет — FAnnotationContext Ctx;
1503 Записывает в Ctx.SourceLabel значение GetSourceLabelFromViewName(TimingView.GetName())
1508 Записывает в Ctx.Time значение Event.GetStartTime()
1509 Записывает в Ctx.EndTime значение Event.GetEndTime()
1510 Записывает в Ctx.EventStartTime значение Event.GetStartTime()
1511 Записывает в Ctx.EventEndTime значение Event.GetEndTime()
1512 Записывает в Ctx.EventDepth значение Event.GetDepth()
1516 Записывает в Ctx.ThreadName значение Event.GetTrack()->GetName()
1521 Объявляет — TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get();
1522 Если (InsightsManager.IsValid())
1524   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = InsightsManager->GetSession();
1525   Если (Session.IsValid())
1527     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1529     Если (Event.Is<FThreadTrackEvent>())
1531       Объявляет — const FThreadTrackEvent& ThreadEvent = Event.As<FThreadTrackEvent>();
1532       Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
1534       Если (TimingProfilerProvider)
1536         Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
1538         Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(ThreadEvent.GetTimerIndex());
1540         Если (Timer && Timer->Name)
1542           Записывает в Ctx.TimerName значение Timer->Name
1546     Если (Ctx.TimerName.IsEmpty())
1548       Записывает в Ctx.TimerName значение Ctx.ThreadName
1551     Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*Session.Get());
1552     Записывает в Ctx.GameFrameNumber значение FrameProvider.GetFrameNumberForTimestamp( ETraceFrameType::TraceFrameType_Game, Ctx.Time)
1554     Записывает в Ctx.RenderFrameNumber значение FrameProvider.GetFrameNumberForTimestamp( ETraceFrameType::TraceFrameType_Rendering, Ctx.Time)
1556     Записывает в Ctx.GameFrameNumberEnd значение FrameProvider.GetFrameNumberForTimestamp( ETraceFrameType::TraceFrameType_Game, Ctx.EndTime)
1558     Записывает в Ctx.RenderFrameNumberEnd значение FrameProvider.GetFrameNumberForTimestamp( ETraceFrameType::TraceFrameType_Rendering, Ctx.EndTime)
1566 Если (!Ctx.TimerName.IsEmpty())
1568   Объявляет — const uint32 Packed = FTimingEvent::ComputeEventColor(*Ctx.TimerName);
1569   Записывает в Ctx.SuggestedColor значение FLinearColor( static_cast<float>((Packed >> 16) & 0xFF) / 255.0f, static_cast<float>((Packed >> 8) & 0xFF) / 255.0f, static_cast<float>(Packed & 0xFF) / 255.0f, 1.0f)
1576 Возвращает Ctx
```

<a id="sym-978583"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleAllAnnotationVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1581 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleAllAnnotationVisibility()
```

AST · строки 1581–1584

```
1583 Вызывает ToggleAllAnnotationVisibility(GetAnnotationStoreForCurrentSession())
```

<a id="sym-978584"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleAllAnnotationVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1586 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleAllAnnotationVisibility(TSharedPtr<FUserAnnotationStore> InStore)
```

AST · строки 1586–1629

```
1588 Если (!InStore.IsValid())
1590   Завершает вызов без значения
1594 Объявляет — bool bAnyVisible = false;
1595 Объявляет — TArray<FGuid> AnnotationIds;
1596 Перебор — for (const FUserAnnotation& Annotation : InStore->GetAllAnnotations())
1598   Вызывает AnnotationIds.Add(Annotation.Id)
1599   Обновляет bAnyVisible операцией |= с Annotation.bVisible
1602 Объявляет — const bool bNewVisible = !bAnyVisible;
1603 Объявляет — bool bAnyFailed = false;
1604 Перебор — for (const FGuid& Id : AnnotationIds)
1606   Объявляет — const FUserAnnotation* Annotation = InStore->FindAnnotation(Id);
1607   Если (Annotation && Annotation->bVisible != bNewVisible)
1609     Объявляет — FUserAnnotation Updated = *Annotation;
1610     Записывает в Updated.bVisible значение bNewVisible
1611     Записывает в Updated.ModifiedAt значение FDateTime::UtcNow()
1612     Если (!InStore->UpdateAnnotation(Updated))
1614       Записывает в bAnyFailed значение true
1618 Если (bAnyFailed)
1620   Объявляет — FNotificationInfo Info(LOCTEXT("AnnotationBatchSaveFailed", "Failed to update some annotations. The sidecar .ini file may be read-only."));
1622   Записывает в Info.ExpireDuration значение 5.0f
1623   Объявляет — TSharedPtr<SNotificationItem> Item = FSlateNotificationManager::Get().AddNotification(Info);
1624   Если (Item.IsValid())
1626     Вызывает Item->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-978585"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::NavigateToNextAnnotation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1633 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::NavigateToNextAnnotation(STimingView & TimingView,bool bForward)
```

AST · строки 1633–1770

```
1635 Объявляет — TSharedPtr<FUserAnnotationStore> Store = GetAnnotationStoreForCurrentSession();
1636 Если (!Store.IsValid())
1638   Завершает вызов без значения
1642 Объявляет — TArray<double> Times;
1643 Перебор — for (const FUserAnnotation& Annotation : Store->GetAllAnnotations())
1645   Если (Annotation.bVisible)
1647     Вызывает Times.Add(Annotation.Time)
1651 Если (Times.Num() == 0)
1653   Завершает вызов без значения
1656 Вызывает Times.Sort()
1662 Объявляет — constexpr double NavigationEpsilon = 0.0001;
1663 Объявляет — const FTimingTrackViewport& Viewport = TimingView.GetViewport();
1664 Объявляет — const double ViewCenter = Viewport.GetStartTime() + Viewport.GetDuration() * 0.5;
1668 Объявляет — double ReferenceTime;
1669 Если (LastNavigatedTime >= 0.0 && FMath::Abs(LastNavigatedTime - ViewCenter) < Viewport.GetDuration() * 0.5)
1671   Записывает в ReferenceTime значение LastNavigatedTime
1673 Иначе
1675   Записывает в ReferenceTime значение ViewCenter
1678 Объявляет — double TargetTime;
1679 Если (bForward)
1682   Записывает в TargetTime значение Times[0]
1683   Цикл — for (int32 i = 0; i < Times.Num(); ++i)
1685     Если (Times[i] > ReferenceTime + NavigationEpsilon)
1687       Записывает в TargetTime значение Times[i]
1688       Выходит из ближайшего цикла или switch — break;
1692 Иначе
1695   Записывает в TargetTime значение Times.Last()
1696   Цикл — for (int32 i = Times.Num() - 1; i >= 0; --i)
1698     Если (Times[i] < ReferenceTime - NavigationEpsilon)
1700       Записывает в TargetTime значение Times[i]
1701       Выходит из ближайшего цикла или switch — break;
1706 Записывает в LastNavigatedTime значение TargetTime
1708 Объявляет — const FUserAnnotation* NavAnnotation = nullptr;
1709 Перебор — for (const FUserAnnotation& Annotation : Store->GetAllAnnotations())
1711   Если (Annotation.bVisible && FMath::IsNearlyEqual(Annotation.Time, TargetTime, NavigationEpsilon))
1713     Записывает в NavAnnotation значение &Annotation
1714     Выходит из ближайшего цикла или switch — break;
1719 Если (NavAnnotation && NavAnnotation->HasEventAnchor())
1721   Объявляет — const double Duration = NavAnnotation->EventEndTime - NavAnnotation->EventStartTime;
1722   Вызывает TimingView.ZoomOnTimeInterval(NavAnnotation->EventStartTime - Duration * 0.1, Duration * 1.2)
1724 Иначе
1724   Если (NavAnnotation && NavAnnotation->IsRange())
1726     Объявляет — const double Duration = NavAnnotation->EndTime - NavAnnotation->Time;
1727     Вызывает TimingView.ZoomOnTimeInterval(NavAnnotation->Time - Duration * 0.1, Duration * 1.2)
1729   Иначе
1733     Объявляет — const double CurrentDuration = TimingView.GetViewport().GetDuration();
1734     Если (CurrentDuration < 0.5)
1736       Вызывает TimingView.ZoomOnTimeInterval(TargetTime - 0.5, 1.0)
1738     Иначе
1740       Вызывает TimingView.CenterOnTimeInterval(TargetTime, 0.0)
1745 Если (NavAnnotation && !NavAnnotation->ThreadName.IsEmpty())
1747   Объявляет — TSharedPtr<FBaseTimingTrack> TargetTrack;
1748   Вызывает TimingView.EnumerateTracks([&TargetTrack, &NavAnnotation](TSharedPtr<FBaseTimingTrack> Track) { if (!TargetTrack.IsValid() && Track.IsValid() && Track->GetName() == NavAnnotation->ThreadName) { TargetTrack = Track; } })
1756   Если (TargetTrack.IsValid())
1761     Если (!TargetTrack->IsVisible())
1763       Вызывает TargetTrack->SetVisibilityFlag(true)
1765     Объявляет — const int32 LaneDepth = NavAnnotation->HasEventAnchor() ? static_cast<int32>(NavAnnotation->EventDepth) : -1;
1767     Вызывает TimingView.BringScrollableTrackIntoViewDelayed(TargetTrack, LaneDepth)
```

<a id="sym-978586"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::NavigateToNextAnnotation::__anona098909d2802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1749 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::NavigateToNextAnnotation::__anona098909d2802(TSharedPtr<FBaseTimingTrack> Track)
```

Лямбда AST · строки 1749–1754

```
1748 Захват лямбды — [&TargetTrack, &NavAnnotation]
1750 Если (!TargetTrack.IsValid() && Track.IsValid() && Track->GetName() == NavAnnotation->ThreadName)
1752   Записывает в TargetTrack значение Track
```

<a id="sym-978587"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleFloatingAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1774 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleFloatingAnnotations()
```

AST · строки 1774–1785

```
1776 Объявляет — bool bNewState = !GetShowFloatingAnnotations();
1777 Перебор — for (auto& Pair : PerSessionDataMap)
1779   Если (Pair.Value.Track.IsValid())
1781     Вызывает Pair.Value.Track->SetShowFloatingAnnotations(bNewState)
1784 Вызывает SaveAnnotationsBool(TEXT("bShowFloatingCallouts"), bNewState)
```

<a id="sym-978588"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleAnnotationMarkers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1789 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleAnnotationMarkers()
```

AST · строки 1789–1800

```
1791 Объявляет — const bool bNewState = !GetShowAnnotationMarkers();
1792 Перебор — for (auto& Pair : PerSessionDataMap)
1794   Если (Pair.Value.Track.IsValid())
1796     Вызывает Pair.Value.Track->SetShowAnnotationMarkers(bNewState)
1799 Вызывает SaveAnnotationsBool(TEXT("bShowAnnotationMarkers"), bNewState)
```

<a id="sym-978589"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::GetShowAnnotationMarkers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1804 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::GetShowAnnotationMarkers() const
```

AST · строки 1804–1814

```
1806 Перебор — for (const auto& Pair : PerSessionDataMap)
1808   Если (Pair.Value.Track.IsValid())
1810     Возвращает Pair.Value.Track->GetShowAnnotationMarkers()
1813 Возвращает true
```

<a id="sym-978590"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::IsAnnotationsTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1818 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::IsAnnotationsTrackVisible(const UE::Insights::Timing::ITimingViewSession & InSession) const
```

AST · строки 1818–1824

```
1822 Объявляет — const FPerSessionData* Data = PerSessionDataMap.Find(const_cast<UE::Insights::Timing::ITimingViewSession*>(&InSession));
1823 Возвращает Data && Data->Track.IsValid() && Data->Track->IsVisible()
```

<a id="sym-978591"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::CanPersistAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1828 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::CanPersistAnnotations(const UE::Insights::Timing::ITimingViewSession & InSession) const
```

AST · строки 1828–1832

```
1830 Объявляет — const FPerSessionData* Data = PerSessionDataMap.Find(const_cast<UE::Insights::Timing::ITimingViewSession*>(&InSession));
1831 Возвращает Data && Data->bLoaded && !Data->SidecarFilePath.IsEmpty() && Data->bCanPersist
```

<a id="sym-978592"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AppendEventAnnotationsToTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1836 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AppendEventAnnotationsToTooltip(FTooltipDrawState & InOutTooltip,const FString & ThreadName,const FString & TimerName,double EventStartTime,double EventEndTime) const
```

AST · строки 1836–1882

```
1840 Если (ThreadName.IsEmpty() || TimerName.IsEmpty())
1842   Завершает вызов без значения
1844 Перебор — for (const auto& Pair : PerSessionDataMap)
1846   Объявляет — const FPerSessionData& Data = Pair.Value;
1847   Если (!Data.Store.IsValid())
1849     Переходит к следующей итерации — continue;
1851   Перебор — for (const FUserAnnotation& Annotation : Data.Store->GetAllAnnotations())
1853     Если (!Annotation.HasEventAnchor())
1855       Переходит к следующей итерации — continue;
1857     Если (Annotation.ThreadName != ThreadName || Annotation.TimerName != TimerName)
1859       Переходит к следующей итерации — continue;
1863     Если (FMath::Abs(Annotation.EventStartTime - EventStartTime) > 1e-9 || FMath::Abs(Annotation.EventEndTime - EventEndTime) > 1e-9)
1866       Переходит к следующей итерации — continue;
1868     Вызывает InOutTooltip.AddTitle(TEXT("Annotation"), FLinearColor(1.0f, 0.85f, 0.3f, 1.0f))
1869     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Text"), Annotation.Text)
1870     Если (!Annotation.Description.IsEmpty())
1873       Объявляет — FString FlatDesc = Annotation.Description;
1874       Вызывает FlatDesc.ReplaceInline(TEXT("\r\n"), TEXT(" "))
1875       Вызывает FlatDesc.ReplaceInline(TEXT("\n"), TEXT(" "))
1876       Вызывает FlatDesc.ReplaceInline(TEXT("\r"), TEXT(" "))
1877       Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Description"), FlatDesc)
1879     Завершает вызов без значения
```

<a id="sym-978593"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleAnnotationsTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1886 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleAnnotationsTrackVisible(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 1886–1915

```
1888 Объявляет — FPerSessionData* Data = PerSessionDataMap.Find(&InSession);
1889 Если (!Data || !Data->Track.IsValid())
1891   Завершает вызов без значения
1896 Вызывает Data->Track->ToggleVisibility()
1897 Объявляет — const bool bNewState = Data->Track->IsVisible();
1898 Перебор — for (auto& Pair : PerSessionDataMap)
1900   Если (&Pair.Value == Data)
1902     Переходит к следующей итерации — continue;
1904   Если (Pair.Value.Track.IsValid())
1906     Вызывает Pair.Value.Track->SetVisibilityFlag(bNewState)
1910 Если (Data->Store.IsValid())
1912   Вызывает Data->Store->SetAnnotationsVisible(bNewState)
1914 Вызывает SaveAnnotationsBool(TEXT("bTrackVisible"), bNewState)
```

<a id="sym-978594"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::IsTargetThreadTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1919 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::IsTargetThreadTrackVisible(const UE::Insights::Timing::ITimingViewSession * InSession,const FString & ThreadName) const
```

AST · строки 1919–1978

```
1921 Если (ThreadName.IsEmpty())
1923   Возвращает true
1929 Объявляет — bool bFoundMatch = false;
1930 Объявляет — bool bFoundVisible = false;
1931 Перебор — for (const auto& Pair : PerSessionDataMap)
1933   Объявляет — UE::Insights::Timing::ITimingViewSession* Session = Pair.Key;
1934   Если (!Session)
1936     Переходит к следующей итерации — continue;
1939   Если (InSession && Session != InSession)
1941     Переходит к следующей итерации — continue;
1943   Вызывает Session->EnumerateTracks([&](TSharedPtr<FBaseTimingTrack> Track) { if (bFoundVisible || !Track.IsValid()) { return; } const FString TrackName = Track->GetName(); // Track names can drift between sessions — a thread that was "Foreground Worker" // at annotation time may appear as "Foreground Worker #2" later. Try exact match, // then case-insensitive, then a substring match in either direction (min 3 chars). // NOTE: substring matching is intentionally loose — short prefixes like "RHI" may // match multiple tracks ("GRHIThread", "PrefetchRHI"). Only used to gate the // "(hidden)" warning in the panel, so false positives are preferred over false // negatives (warning shown when it might not apply vs warning hidden when it should). const bool bExact = TrackName.Equals(ThreadName, ESearchCase::CaseSensitive); const bool bIgnoreCase = !bExact && TrackName.Equals(ThreadName, ESearchCase::IgnoreCase); const bool bSubstring = !bExact && !bIgnoreCase && ThreadName.Len() >= 3 && TrackName.Len() >= 3 && (TrackName.Contains(ThreadName, ESearchCase::IgnoreCase) || ThreadName.Contains(TrackName, ESearchCase::IgnoreCase)); if (bExact || bIgnoreCase || bSubstring) { bFoundMatch = true; if (Track->IsVisible()) { bFoundVisible = true; } } })
1972   Если (bFoundVisible)
1974     Возвращает true
1977 Возвращает !bFoundMatch
```

<a id="sym-978595"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::IsTargetThreadTrackVisible::__anona098909d2902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1944 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::IsTargetThreadTrackVisible::__anona098909d2902(TSharedPtr<FBaseTimingTrack> Track)
```

Лямбда AST · строки 1944–1971

```
1943 Захват лямбды — [&]
1945 Если (bFoundVisible || !Track.IsValid())
1947   Завершает вызов без значения
1949 Объявляет — const FString TrackName = Track->GetName();
1957 Объявляет — const bool bExact = TrackName.Equals(ThreadName, ESearchCase::CaseSensitive);
1958 Объявляет — const bool bIgnoreCase = !bExact && TrackName.Equals(ThreadName, ESearchCase::IgnoreCase);
1959 Объявляет — const bool bSubstring = !bExact && !bIgnoreCase && ThreadName.Len() >= 3 && TrackName.Len() >= 3 && (TrackName.Contains(ThreadName, ESearchCase::IgnoreCase) || ThreadName.Contains(TrackName, ESearchCase::IgnoreCase));
1963 Если (bExact || bIgnoreCase || bSubstring)
1965   Записывает в bFoundMatch значение true
1966   Если (Track->IsVisible())
1968     Записывает в bFoundVisible значение true
```

<a id="sym-978596"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::GetShowFloatingAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.cpp, строка 1982 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::GetShowFloatingAnnotations() const
```

AST · строки 1982–1992

```
1984 Перебор — for (const auto& Pair : PerSessionDataMap)
1986   Если (Pair.Value.Track.IsValid())
1988     Возвращает Pair.Value.Track->GetShowFloatingAnnotations()
1991 Возвращает true
```

<a id="sym-978597"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::FUserAnnotationsTimingViewExtender

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 44 · prototype

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::FUserAnnotationsTimingViewExtender()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978598"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::~FUserAnnotationsTimingViewExtender

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 45 · prototype

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::~FUserAnnotationsTimingViewExtender()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978599"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::GetAnnotationStoreForCurrentSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 48 · prototype

```
TSharedPtr<FUserAnnotationStore> UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::GetAnnotationStoreForCurrentSession() const
```

[Разбор связанной реализации](symbols-0979.md#sym-978558)

Комментарий исходника

```
Returns the annotation store for the current (most recently begun) session, or nullptr.
```

<a id="sym-978600"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::GetOnAnnotationStoreChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 51 · function

```
FSimpleMulticastDelegate & UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::GetOnAnnotationStoreChanged()
```

Границы Ctags · строки 51–51

```
51 Возвращает OnAnnotationStoreChanged
```

<a id="sym-978601"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::EnsureAllSessionsLoaded

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 59 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::EnsureAllSessionsLoaded()
```

[Разбор связанной реализации](symbols-0979.md#sym-978531)

Комментарий исходника

```
Drive the sidecar load for every registered session that hasn't loaded yet. Called
by the annotations panel each frame so panels in Memory/Asset Loading Insights
populate even when their STimingView's extender Tick gate (`if (Session)`) hasn't
fired yet.
```

<a id="sym-978602"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 62 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0979.md#sym-978528)

Комментарий исходника

```
ITimingViewExtender
```

<a id="sym-978603"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::OnEndSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 63 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0979.md#sym-978529)

<a id="sym-978604"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 64 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::Tick(const UE::Insights::Timing::FTimingViewExtenderTickParams & Params)
```

[Разбор связанной реализации](symbols-0979.md#sym-978530)

<a id="sym-978605"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 65 · prototype

```
bool UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendGlobalContextMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0979.md#sym-978542)

<a id="sym-978606"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 66 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ExtendOtherTracksFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0979.md#sym-978560)

<a id="sym-978607"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::FAnnotationContext::FromAnnotation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 94 · prototype

```
FAnnotationContext UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::FAnnotationContext::FromAnnotation(const FUserAnnotation & Annotation)
```

[Разбор связанной реализации](symbols-0979.md#sym-978579)

Комментарий исходника

```
Creates a context from an existing annotation (for editing).
```

<a id="sym-978608"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 98 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ShowAnnotationDialog(TSharedPtr<FUserAnnotationStore> InStore,const FAnnotationContext & Context,const FGuid * ExistingAnnotationId=nullptr)
```

[Разбор связанной реализации](symbols-0979.md#sym-978562)

Комментарий исходника

```
Shows the annotation add/edit dialog.
```

<a id="sym-978609"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::BuildPointContext

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 102 · prototype

```
FAnnotationContext UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::BuildPointContext(STimingView & TimingView,double Time)
```

[Разбор связанной реализации](symbols-0979.md#sym-978580)

Комментарий исходника

```
Build a FAnnotationContext for a point annotation at the given time.
```

<a id="sym-978610"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::BuildRangeContext

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 105 · prototype

```
FAnnotationContext UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::BuildRangeContext(STimingView & TimingView,double StartTime,double EndTime)
```

[Разбор связанной реализации](symbols-0979.md#sym-978581)

Комментарий исходника

```
Build a FAnnotationContext for a range annotation over the given selection.
```

<a id="sym-978611"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::BuildEventContext

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 108 · prototype

```
FAnnotationContext UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::BuildEventContext(STimingView & TimingView,const ITimingEvent & Event)
```

[Разбор связанной реализации](symbols-0979.md#sym-978582)

Комментарий исходника

```
Build a FAnnotationContext for an event annotation on the hovered event.
```

<a id="sym-978612"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::Snap

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 111 · prototype

```
double UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::Snap(UE::Insights::Timing::ITimingViewSession & InSession,double Time,double SnapTolerance) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978561)

Комментарий исходника

```
Snap a time value to the nearest visible user annotation for the given session.
```

<a id="sym-978613"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleAllAnnotationVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 114 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleAllAnnotationVisibility()
```

[Разбор связанной реализации](symbols-0979.md#sym-978583)

Комментарий исходника

```
Toggle visibility of all annotations in the current session store.
```

<a id="sym-978614"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleAllAnnotationVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 117 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleAllAnnotationVisibility(TSharedPtr<FUserAnnotationStore> InStore)
```

[Разбор связанной реализации](symbols-0979.md#sym-978584)

Комментарий исходника

```
Toggle visibility of all annotations in the given store (multi-window safe).
```

<a id="sym-978615"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::NavigateToNextAnnotation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 120 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::NavigateToNextAnnotation(STimingView & TimingView,bool bForward)
```

[Разбор связанной реализации](symbols-0979.md#sym-978585)

Комментарий исходника

```
Navigate to the next or previous annotation relative to the viewport center time.
```

<a id="sym-978616"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleFloatingAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 123 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleFloatingAnnotations()
```

[Разбор связанной реализации](symbols-0979.md#sym-978587)

Комментарий исходника

```
Toggle floating annotation callout visibility. Event highlights remain visible.
```

<a id="sym-978617"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::GetShowFloatingAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 126 · prototype

```
bool UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::GetShowFloatingAnnotations() const
```

[Разбор связанной реализации](symbols-0979.md#sym-978596)

Комментарий исходника

```
Returns true if floating annotation callouts are currently shown.
```

<a id="sym-978618"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleAnnotationMarkers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 129 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleAnnotationMarkers()
```

[Разбор связанной реализации](symbols-0979.md#sym-978588)

Комментарий исходника

```
Toggle full-viewport vertical indicator lines and selected-area event highlights (persists).
```

<a id="sym-978619"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::GetShowAnnotationMarkers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 132 · prototype

```
bool UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::GetShowAnnotationMarkers() const
```

[Разбор связанной реализации](symbols-0979.md#sym-978589)

Комментарий исходника

```
Returns true if annotation markers (vertical lines and event highlights) are currently shown.
```

<a id="sym-978620"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::IsAnnotationsTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 135 · prototype

```
bool UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::IsAnnotationsTrackVisible(const UE::Insights::Timing::ITimingViewSession & InSession) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978590)

Комментарий исходника

```
Returns true if the Annotations track is currently visible for the given session.
```

<a id="sym-978621"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::CanPersistAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 142 · prototype

```
bool UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::CanPersistAnnotations(const UE::Insights::Timing::ITimingViewSession & InSession) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978591)

Комментарий исходника

```
Returns true if annotations can be created/edited for the given session. False when the
trace is a live/direct stream (no file backing), no sidecar path can be derived, or the
sidecar .ini file exists but is read-only.
```

<a id="sym-978622"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::IsAnyCurrentSessionReadOnly

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 148 · prototype

```
bool UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::IsAnyCurrentSessionReadOnly() const
```

[Разбор связанной реализации](symbols-0979.md#sym-978559)

Комментарий исходника

```
Returns true if any currently-tracked session has a readable store but cannot be written
to (read-only sidecar file or unwritable folder). Used by the panel to show a banner.
```

<a id="sym-978623"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AppendEventAnnotationsToTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 155 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AppendEventAnnotationsToTooltip(FTooltipDrawState & InOutTooltip,const FString & ThreadName,const FString & TimerName,double EventStartTime,double EventEndTime) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978592)

Комментарий исходника

```
Appends annotation info (name + description) to an event's tooltip when the event has
at least one matching annotation in the active session's store. Called from the thread
timing track's InitTooltip.
```

<a id="sym-978624"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::IsTargetThreadTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 166 · prototype

```
bool UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::IsTargetThreadTrackVisible(const UE::Insights::Timing::ITimingViewSession * InSession,const FString & ThreadName) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978594)

Комментарий исходника

```
Returns true if a thread/CPU track matching ThreadName is currently visible in the given
session. Used by the annotations panel to warn when an event annotation's target track
has been hidden. When InSession is nullptr (unknown host), falls back to iterating every
active session — useful for non-panel callers but inaccurate across multi-window layouts
where each window has independent track visibility.
```

<a id="sym-978625"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleAnnotationsTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 169 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::ToggleAnnotationsTrackVisible(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0979.md#sym-978593)

Комментарий исходника

```
Toggle the Annotations track visibility for the given session (persists).
```

<a id="sym-978626"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::EnsureSessionLoaded

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 175 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::EnsureSessionLoaded(FPerSessionData & InData)
```

[Разбор связанной реализации](symbols-0979.md#sym-978532)

Комментарий исходника

```
Run the sidecar-derivation + load path for a single session. Idempotent.
```

<a id="sym-978627"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 180 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::AddAnnotationVisibilityToggles(FMenuBuilder & InMenuBuilder,UE::Insights::Timing::ITimingViewSession & InSession,FPerSessionData & InData)
```

[Разбор связанной реализации](symbols-0979.md#sym-978533)

Комментарий исходника

```
Adds the three annotation visibility toggles (Track / Floating Callouts / Markers) to the
 given menu builder. Single source of truth for both the global context menu and the Other
 Tracks filter menu so the two entry points stay in sync.
```

<a id="sym-978628"></a>

## UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::PopulateFrameNumbers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/UserAnnotationsTimingViewExtender.h, строка 211 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender::PopulateFrameNumbers(double InTime,uint32 & OutGameFrame,uint32 & OutRenderFrame)
```

[Разбор связанной реализации](symbols-0979.md#sym-978578)

Комментарий исходника

```
Populates frame numbers for a given time.
```

<a id="sym-978629"></a>

## UE::Insights::TimingProfiler::TAggregatedStatsEx::TAggregatedStatsEx

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 28 · function

```
UE::Insights::TimingProfiler::TAggregatedStatsEx::TAggregatedStatsEx()
```

AST · строки 28–32

```
30 Вызывает FMemory::Memzero(Histogram, sizeof(int32) * HistogramLen)
31 Записывает в DT значение Type(1)
```

<a id="sym-978630"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::TCounterAggregationHelper

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 43 · prototype

```
UE::Insights::TimingProfiler::TCounterAggregationHelper::TCounterAggregationHelper()
```

Реализация для этой записи пока не установлена.

<a id="sym-978631"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 45 · prototype

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::Reset()
```

[Разбор связанной реализации](symbols-0979.md#sym-978642)

<a id="sym-978632"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::SetTimeInterval

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 47 · function

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::SetTimeInterval(double InIntervalStartTime,double InIntervalEndTime)
```

AST · строки 47–51

```
49 Записывает в IntervalStartTime значение InIntervalStartTime
50 Записывает в IntervalEndTime значение InIntervalEndTime
```

<a id="sym-978633"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 53 · function

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::Update(uint32 CounterId,const TraceServices::ICounter & Counter)
```

Передаёт управление EnumerateValues с аргументами CounterId, Counter, UpdateMinMax. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает EnumerateValues(CounterId, Counter, UpdateMinMax)
```

<a id="sym-978634"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::PrecomputeHistograms

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 58 · prototype

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::PrecomputeHistograms()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0979.md#sym-978648) · [вариант 2](symbols-0979.md#sym-978649)

<a id="sym-978635"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::UpdateHistograms

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 60 · function

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::UpdateHistograms(uint32 CounterId,const TraceServices::ICounter & Counter)
```

Передаёт управление EnumerateValues с аргументами CounterId, Counter, UpdateHistogram. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает EnumerateValues(CounterId, Counter, UpdateHistogram)
```

<a id="sym-978636"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::PostProcess

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 65 · prototype

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::PostProcess(bool bComputeMedian)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0979.md#sym-978652) · [вариант 2](symbols-0979.md#sym-978653)

<a id="sym-978637"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::ApplyResultsTo

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 67 · prototype

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::ApplyResultsTo(const TMap<uint32,FStatsNodePtr> & StatsNodesIdMap) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0979.md#sym-978654) · [вариант 2](symbols-0979.md#sym-978655)

<a id="sym-978638"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::EnumerateValues

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 71 · prototype

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::EnumerateValues(uint32 CounterId,const TraceServices::ICounter & Counter,CallbackType Callback)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0979.md#sym-978643) · [вариант 2](symbols-0979.md#sym-978645)

Употребления имени в той же области · [строка 55](symbols-0979.md#sym-978633) · [строка 62](symbols-0979.md#sym-978635)

<a id="sym-978639"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::UpdateMinMax

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 73 · prototype

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::UpdateMinMax(TAggregatedStatsEx<Type> & Stats,Type Value)
```

[Разбор связанной реализации](symbols-0979.md#sym-978647)

<a id="sym-978640"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::UpdateHistogram

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 74 · prototype

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::UpdateHistogram(TAggregatedStatsEx<Type> & StatsEx,Type Value)
```

[Разбор связанной реализации](symbols-0979.md#sym-978650)

<a id="sym-978641"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::PostProcess

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 75 · prototype

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::PostProcess(TAggregatedStatsEx<Type> & StatsEx,bool bComputeMedian)
```

[Разбор связанной реализации](symbols-0979.md#sym-978651)

<a id="sym-978642"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 85 · function

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::Reset()
```

AST · строки 85–90

```
87 Записывает в IntervalStartTime значение 0.0
88 Записывает в IntervalEndTime значение 0.0
89 Вызывает StatsMap.Reset()
```

<a id="sym-978643"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::EnumerateValues

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 97 · function

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::EnumerateValues(uint32 CounterId,const TraceServices::ICounter & Counter,CallbackType Callback)
```

AST · строки 97–113

```
99 Объявляет — TAggregatedStatsEx<double>* StatsExPtr = StatsMap.Find(CounterId);
100 Если (!StatsExPtr)
102   Записывает в StatsExPtr значение &StatsMap.Add(CounterId)
103   Записывает в StatsExPtr->Count значение 0
104   Записывает в StatsExPtr->BaseStats.Min значение +MAX_dbl
105   Записывает в StatsExPtr->BaseStats.Max значение -MAX_dbl
107 Объявляет — TAggregatedStatsEx<double>& StatsEx = *StatsExPtr;
109 Вызывает Counter.EnumerateFloatValues(IntervalStartTime, IntervalEndTime, false, [this, &StatsEx, Callback](double Time, double Value) { Callback(StatsEx, Value); })
```

<a id="sym-978644"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::EnumerateValues::__anon37cb7c9f0102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 110 · function

```
UE::Insights::TimingProfiler::TCounterAggregationHelper::EnumerateValues::__anon37cb7c9f0102(double Time, double Value)
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [this, &StatsEx, Callback]
111 Вызывает Callback(StatsEx, Value)
```

<a id="sym-978645"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::EnumerateValues

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 120 · function

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::EnumerateValues(uint32 CounterId,const TraceServices::ICounter & Counter,CallbackType Callback)
```

AST · строки 120–136

```
122 Объявляет — TAggregatedStatsEx<int64>* StatsExPtr = StatsMap.Find(CounterId);
123 Если (!StatsExPtr)
125   Записывает в StatsExPtr значение &StatsMap.Add(CounterId)
126   Записывает в StatsExPtr->Count значение 0
127   Записывает в StatsExPtr->BaseStats.Min значение MAX_int64
128   Записывает в StatsExPtr->BaseStats.Max значение MIN_int64
130 Объявляет — TAggregatedStatsEx<int64>& StatsEx = *StatsExPtr;
132 Вызывает Counter.EnumerateValues(IntervalStartTime, IntervalEndTime, false, [this, &StatsEx, Callback](double Time, int64 Value) { Callback(StatsEx, Value); })
```

<a id="sym-978646"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::EnumerateValues::__anon37cb7c9f0202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 133 · function

```
UE::Insights::TimingProfiler::TCounterAggregationHelper::EnumerateValues::__anon37cb7c9f0202(double Time, int64 Value)
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [this, &StatsEx, Callback]
134 Вызывает Callback(StatsEx, Value)
```

<a id="sym-978647"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::UpdateMinMax

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 141 · function

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::UpdateMinMax(TAggregatedStatsEx<Type> & StatsEx,Type Value)
```

AST · строки 141–158

```
143 Объявляет — TAggregatedStats<Type>& Stats = StatsEx.BaseStats;
145 Обновляет Stats.Sum операцией += с Value
147 Если (Value < Stats.Min)
149   Записывает в Stats.Min значение Value
152 Если (Value > Stats.Max)
154   Записывает в Stats.Max значение Value
157 Операция — StatsEx.Count++
```

<a id="sym-978648"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::PrecomputeHistograms

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 164 · function

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::PrecomputeHistograms()
```

AST · строки 164–188

```
166 Перебор — for (auto& KV : StatsMap)
168   Объявляет — TAggregatedStatsEx<double>& StatsEx = KV.Value;
169   Объявляет — const TAggregatedStats<double>& Stats = StatsEx.BaseStats;
175   Если (Stats.Max == Stats.Min)
177     Записывает в StatsEx.DT значение 1.0
179   Иначе
181     Записывает в StatsEx.DT значение (Stats.Max - Stats.Min) / (TAggregatedStatsEx<double>::HistogramLen - 1)
182     Если (StatsEx.DT == 0.0)
184       Записывает в StatsEx.DT значение 1.0
```

<a id="sym-978649"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::PrecomputeHistograms

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 194 · function

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::PrecomputeHistograms()
```

AST · строки 194–219

```
196 Перебор — for (auto& KV : StatsMap)
198   Объявляет — TAggregatedStatsEx<int64>& StatsEx = KV.Value;
199   Объявляет — const TAggregatedStats<int64>& Stats = StatsEx.BaseStats;
205   Если (Stats.Max == Stats.Min)
207     Записывает в StatsEx.DT значение 1
209   Иначе
212     Записывает в StatsEx.DT значение (Stats.Max - Stats.Min + TAggregatedStatsEx<int64>::HistogramLen - 2) / (TAggregatedStatsEx<int64>::HistogramLen - 1)
213     Если (StatsEx.DT == 0)
215       Записывает в StatsEx.DT значение 1
```

<a id="sym-978650"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::UpdateHistogram

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 224 · function

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::UpdateHistogram(TAggregatedStatsEx<Type> & StatsEx,Type Value)
```

AST · строки 224–241

```
226 Объявляет — const TAggregatedStats<Type>& Stats = StatsEx.BaseStats;
229 Объявляет — int32 Index = static_cast<int32>((Value - Stats.Min + StatsEx.DT / 2) / StatsEx.DT);
230 Вызывает ensure(Index >= 0)
231 Если (Index < 0)
233   Записывает в Index значение 0
235 Вызывает ensure(Index < TAggregatedStatsEx<Type>::HistogramLen)
236 Если (Index >= TAggregatedStatsEx<Type>::HistogramLen)
238   Записывает в Index значение TAggregatedStatsEx<Type>::HistogramLen - 1
240 Операция — StatsEx.Histogram[Index]++
```

<a id="sym-978651"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::PostProcess

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 246 · function

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::PostProcess(TAggregatedStatsEx<Type> & StatsEx,bool bComputeMedian)
```

AST · строки 246–281

```
248 Объявляет — TAggregatedStats<Type>& Stats = StatsEx.BaseStats;
251 Если (StatsEx.Count > 0)
253   Записывает в Stats.Average значение Stats.Sum / static_cast<Type>(StatsEx.Count)
255   Если (bComputeMedian)
257     Объявляет — const int32 HalfCount = IntCastChecked<int32>(StatsEx.Count / 2);
260     Объявляет — int32 Count = 0;
261     Цикл — for (int32 HistogramIndex = 0; HistogramIndex < TAggregatedStatsEx<Type>::HistogramLen; HistogramIndex++)
263       Обновляет Count операцией += с StatsEx.Histogram[HistogramIndex]
264       Если (Count > HalfCount)
266         Записывает в Stats.Median значение Stats.Min + HistogramIndex * StatsEx.DT
268         Если (HistogramIndex > 0 && StatsEx.Count % 2 == 0 && Count - StatsEx.Histogram[HistogramIndex] == HalfCount)
272           Объявляет — const Type PrevMedian = Stats.Min + (HistogramIndex - 1) * StatsEx.DT;
273           Записывает в Stats.Median значение (Stats.Median + PrevMedian) / 2
276         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-978652"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::PostProcess

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 287 · function

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::PostProcess(bool bComputeMedian)
```

AST · строки 287–293

```
289 Перебор — for (auto& KV : StatsMap)
291   Вызывает PostProcess(KV.Value, bComputeMedian)
```

<a id="sym-978653"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::PostProcess

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 299 · function

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::PostProcess(bool bComputeMedian)
```

AST · строки 299–305

```
301 Перебор — for (auto& KV : StatsMap)
303   Вызывает PostProcess(KV.Value, bComputeMedian)
```

<a id="sym-978654"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::ApplyResultsTo

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 311 · function

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::ApplyResultsTo(const TMap<uint32,FStatsNodePtr> & StatsNodesIdMap) const
```

AST · строки 311–322

```
313 Перебор — for (const auto& KV : StatsMap)
316   Объявляет — FStatsNodePtr NodePtr = StatsNodesIdMap.FindRef(KV.Key);
317   Если (NodePtr != nullptr)
319     Вызывает NodePtr->SetAggregatedStatsDouble(KV.Value.Count, KV.Value.BaseStats)
```

<a id="sym-978655"></a>

## UE::Insights::TimingProfiler::TCounterAggregationHelper::ApplyResultsTo

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 328 · function

```
void UE::Insights::TimingProfiler::TCounterAggregationHelper::ApplyResultsTo(const TMap<uint32,FStatsNodePtr> & StatsNodesIdMap) const
```

AST · строки 328–339

```
330 Перебор — for (const auto& KV : StatsMap)
333   Объявляет — FStatsNodePtr NodePtr = StatsNodesIdMap.FindRef(KV.Key);
334   Если (NodePtr != nullptr)
336     Вызывает NodePtr->SetAggregatedStatsInt64(KV.Value.Count, KV.Value.BaseStats)
```

<a id="sym-978656"></a>

## UE::Insights::TimingProfiler::FCounterAggregationWorker::FCounterAggregationWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 348 · function

```
UE::Insights::TimingProfiler::FCounterAggregationWorker::FCounterAggregationWorker(TSharedPtr<const TraceServices::IAnalysisSession> InSession,double InStartTime,double InEndTime)
```

AST · строки 348–353

```
349 Инициализирует — : Session(InSession) , StartTime(InStartTime) , EndTime(InEndTime)
352 Пустое тело функции.
```

<a id="sym-978657"></a>

## UE::Insights::TimingProfiler::FCounterAggregationWorker::~FCounterAggregationWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 355 · function

```
UE::Insights::TimingProfiler::FCounterAggregationWorker::~FCounterAggregationWorker()
```

AST · строки 355–355

```
355 Пустое тело функции.
```

<a id="sym-978658"></a>

## UE::Insights::TimingProfiler::FCounterAggregationWorker::DoWork

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 357 · prototype

```
void UE::Insights::TimingProfiler::FCounterAggregationWorker::DoWork(TSharedPtr<TraceServices::FCancellationToken> CancellationToken)
```

[Разбор связанной реализации](symbols-0979.md#sym-978661)

<a id="sym-978659"></a>

## UE::Insights::TimingProfiler::FCounterAggregationWorker::ApplyResultsTo

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 359 · prototype

```
void UE::Insights::TimingProfiler::FCounterAggregationWorker::ApplyResultsTo(const TMap<uint32,FStatsNodePtr> & StatsNodesIdMap) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978664)

<a id="sym-978660"></a>

## UE::Insights::TimingProfiler::FCounterAggregationWorker::ResetResults

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 360 · prototype

```
void UE::Insights::TimingProfiler::FCounterAggregationWorker::ResetResults()
```

[Разбор связанной реализации](symbols-0979.md#sym-978665)

<a id="sym-978661"></a>

## UE::Insights::TimingProfiler::FCounterAggregationWorker::DoWork

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 373 · function

```
void UE::Insights::TimingProfiler::FCounterAggregationWorker::DoWork(TSharedPtr<TraceServices::FCancellationToken> CancellationToken)
```

AST · строки 373–427

```
375 Вызывает CalculationHelperDbl.SetTimeInterval(StartTime, EndTime)
376 Вызывает CalculationHelperInt.SetTimeInterval(StartTime, EndTime)
378 Если (Session.IsValid())
383   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
385   Объявляет — const TraceServices::ICounterProvider& CountersProvider = TraceServices::ReadCounterProvider(*Session.Get());
389   Вызывает CountersProvider.EnumerateCounters([this](uint32 CounterId, const TraceServices::ICounter& Counter) { if (Counter.IsFloatingPoint()) { CalculationHelperDbl.Update(CounterId, Counter); } else { CalculationHelperInt.Update(CounterId, Counter); } })
402   Если (bComputeMedian)
405     Вызывает CalculationHelperDbl.PrecomputeHistograms()
406     Вызывает CalculationHelperInt.PrecomputeHistograms()
410     Вызывает CountersProvider.EnumerateCounters([this](uint32 CounterId, const TraceServices::ICounter& Counter) { if (Counter.IsFloatingPoint()) { CalculationHelperDbl.UpdateHistograms(CounterId, Counter); } else { CalculationHelperInt.UpdateHistograms(CounterId, Counter); } })
425 Вызывает CalculationHelperDbl.PostProcess(bComputeMedian)
426 Вызывает CalculationHelperInt.PostProcess(bComputeMedian)
```

<a id="sym-978662"></a>

## UE::Insights::TimingProfiler::FCounterAggregationWorker::DoWork::__anon37cb7c9f0302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 390 · function

```
UE::Insights::TimingProfiler::FCounterAggregationWorker::DoWork::__anon37cb7c9f0302(uint32 CounterId, const TraceServices::ICounter& Counter)
```

Лямбда AST · строки 390–399

```
389 Захват лямбды — [this]
391 Если (Counter.IsFloatingPoint())
393   Вызывает CalculationHelperDbl.Update(CounterId, Counter)
395 Иначе
397   Вызывает CalculationHelperInt.Update(CounterId, Counter)
```

<a id="sym-978663"></a>

## UE::Insights::TimingProfiler::FCounterAggregationWorker::DoWork::__anon37cb7c9f0402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 411 · function

```
UE::Insights::TimingProfiler::FCounterAggregationWorker::DoWork::__anon37cb7c9f0402(uint32 CounterId, const TraceServices::ICounter& Counter)
```

Лямбда AST · строки 411–420

```
410 Захват лямбды — [this]
412 Если (Counter.IsFloatingPoint())
414   Вызывает CalculationHelperDbl.UpdateHistograms(CounterId, Counter)
416 Иначе
418   Вызывает CalculationHelperInt.UpdateHistograms(CounterId, Counter)
```

<a id="sym-978664"></a>

## UE::Insights::TimingProfiler::FCounterAggregationWorker::ApplyResultsTo

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 431 · function

```
void UE::Insights::TimingProfiler::FCounterAggregationWorker::ApplyResultsTo(const TMap<uint32,FStatsNodePtr> & StatsNodesIdMap) const
```

AST · строки 431–435

```
433 Вызывает CalculationHelperDbl.ApplyResultsTo(StatsNodesIdMap)
434 Вызывает CalculationHelperInt.ApplyResultsTo(StatsNodesIdMap)
```

<a id="sym-978665"></a>

## UE::Insights::TimingProfiler::FCounterAggregationWorker::ResetResults

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 439 · function

```
void UE::Insights::TimingProfiler::FCounterAggregationWorker::ResetResults()
```

AST · строки 439–443

```
441 Вызывает CalculationHelperDbl.Reset()
442 Вызывает CalculationHelperInt.Reset()
```

<a id="sym-978666"></a>

## UE::Insights::TimingProfiler::FCounterAggregator::CreateWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 449 · function

```
IStatsAggregationWorker * UE::Insights::TimingProfiler::FCounterAggregator::CreateWorker(TSharedPtr<const TraceServices::IAnalysisSession> InSession)
```

AST · строки 449–452

```
451 Возвращает new FCounterAggregationWorker(InSession, GetIntervalStartTime(), GetIntervalEndTime())
```

<a id="sym-978667"></a>

## UE::Insights::TimingProfiler::FCounterAggregator::ApplyResultsTo

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 456 · function

```
void UE::Insights::TimingProfiler::FCounterAggregator::ApplyResultsTo(const TMap<uint32,FStatsNodePtr> & StatsNodesIdMap) const
```

AST · строки 456–466

```
459 Вызывает check(IsFinished())
461 Объявляет — FCounterAggregationWorker* Worker = (FCounterAggregationWorker*)GetWorker();
462 Вызывает check(Worker != nullptr)
465 Вызывает Worker->ApplyResultsTo(StatsNodesIdMap)
```

<a id="sym-978668"></a>

## UE::Insights::TimingProfiler::FCounterAggregator::ResetResults

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.cpp, строка 470 · function

```
void UE::Insights::TimingProfiler::FCounterAggregator::ResetResults()
```

AST · строки 470–479

```
473 Вызывает check(IsFinished())
475 Объявляет — FCounterAggregationWorker* Worker = (FCounterAggregationWorker*)GetWorker();
476 Вызывает check(Worker != nullptr)
478 Вызывает Worker->ResetResults()
```

<a id="sym-978669"></a>

## UE::Insights::TimingProfiler::FCounterAggregator::FCounterAggregator

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.h, строка 20 · function

```
UE::Insights::TimingProfiler::FCounterAggregator::FCounterAggregator()
```

AST · строки 20–20

```
20 Инициализирует — : FStatsAggregator(TEXT("Counters"))
20 Пустое тело функции.
```

<a id="sym-978670"></a>

## UE::Insights::TimingProfiler::FCounterAggregator::~FCounterAggregator

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.h, строка 21 · prototype

```
UE::Insights::TimingProfiler::FCounterAggregator::~FCounterAggregator()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978671"></a>

## UE::Insights::TimingProfiler::FCounterAggregator::ApplyResultsTo

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.h, строка 23 · prototype

```
void UE::Insights::TimingProfiler::FCounterAggregator::ApplyResultsTo(const TMap<uint32,FStatsNodePtr> & StatsNodesIdMap) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978667)

<a id="sym-978672"></a>

## UE::Insights::TimingProfiler::FCounterAggregator::ResetResults

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.h, строка 24 · prototype

```
void UE::Insights::TimingProfiler::FCounterAggregator::ResetResults()
```

[Разбор связанной реализации](symbols-0979.md#sym-978668)

<a id="sym-978673"></a>

## UE::Insights::TimingProfiler::FCounterAggregator::CreateWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/CounterAggregator.h, строка 27 · prototype

```
IStatsAggregationWorker * UE::Insights::TimingProfiler::FCounterAggregator::CreateWorker(TSharedPtr<const TraceServices::IAnalysisSession> InSession)
```

[Разбор связанной реализации](symbols-0979.md#sym-978666)

<a id="sym-978674"></a>

## UE::Insights::TimingProfiler::FFileActivityTimingViewCommands::FFileActivityTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 39 · prototype

```
UE::Insights::TimingProfiler::FFileActivityTimingViewCommands::FFileActivityTimingViewCommands()
```

[Разбор связанной реализации](symbols-0979.md#sym-978677)

<a id="sym-978675"></a>

## UE::Insights::TimingProfiler::FFileActivityTimingViewCommands::~FFileActivityTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 40 · function

```
UE::Insights::TimingProfiler::FFileActivityTimingViewCommands::~FFileActivityTimingViewCommands()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-978676"></a>

## UE::Insights::TimingProfiler::FFileActivityTimingViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 41 · prototype

```
void UE::Insights::TimingProfiler::FFileActivityTimingViewCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-978677"></a>

## UE::Insights::TimingProfiler::FFileActivityTimingViewCommands::FFileActivityTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 53 · function

```
UE::Insights::TimingProfiler::FFileActivityTimingViewCommands::FFileActivityTimingViewCommands()
```

AST · строки 53–60

```
54 Инициализирует — : TCommands<FFileActivityTimingViewCommands>( TEXT("FileActivityTimingViewCommands"), NSLOCTEXT("Contexts", "FileActivityTimingViewCommands", "Insights - Timing View - File Activity"), NAME_None, FInsightsStyle::GetStyleSetName())
59 Пустое тело функции.
```

<a id="sym-978678"></a>

## UE::Insights::TimingProfiler::FFileActivityTimingViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 66 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::TimingProfiler::FFileActivityTimingViewCommands::RegisterCommands()
```

AST · строки 66–98

```
69 Вызывает UI_COMMAND(ShowHideAllIoTracks, "File Activity Tracks", "Shows/hides the File Activity tracks.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::I))
75 Вызывает UI_COMMAND(ShowHideIoOverviewTrack, "I/O Overview Track", "Shows/hides the I/O Overview track.", EUserInterfaceActionType::ToggleButton, FInputChord())
81 Вызывает UI_COMMAND(ToggleOnlyErrors, "Only Errors (I/O Overview Track)", "Shows only the events with errors, in the I/O Overview track.", EUserInterfaceActionType::ToggleButton, FInputChord())
87 Вызывает UI_COMMAND(ShowHideIoActivityTrack, "I/O Activity Track", "Shows/hides the I/O Activity track.", EUserInterfaceActionType::ToggleButton, FInputChord())
93 Вызывает UI_COMMAND(ToggleBackgroundEvents, "Background Events (I/O Activity Track)", "Shows/hides background events for file activities, in the I/O Activity track.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::O))
```

<a id="sym-978679"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 109 · function

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::OnBeginSession(Timing::ITimingViewSession & InSession)
```

AST · строки 109–125

```
111 Если (&InSession != TimingView)
113   Завершает вызов без значения
116 Вызывает IoOverviewTrack.Reset()
117 Вызывает IoActivityTrack.Reset()
119 Записывает в bShowHideAllIoTracks значение false
120 Записывает в bForceIoEventsUpdate значение false
122 Вызывает FileActivities.Reset()
123 Вызывает FileActivityMap.Reset()
124 Вызывает AllIoEvents.Reset()
```

<a id="sym-978680"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::OnEndSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 129 · function

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::OnEndSession(Timing::ITimingViewSession & InSession)
```

AST · строки 129–145

```
131 Если (&InSession != TimingView)
133   Завершает вызов без значения
136 Вызывает IoOverviewTrack.Reset()
137 Вызывает IoActivityTrack.Reset()
139 Записывает в bShowHideAllIoTracks значение false
140 Записывает в bForceIoEventsUpdate значение false
142 Вызывает FileActivities.Reset()
143 Вызывает FileActivityMap.Reset()
144 Вызывает AllIoEvents.Reset()
```

<a id="sym-978681"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 149 · function

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::Tick(Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 149–373

```
151 Если (&InSession != TimingView)
153   Завершает вызов без значения
156 Если (!TraceServices::ReadFileActivityProvider(InAnalysisSession))
158   Завершает вызов без значения
161 Если (!IoOverviewTrack.IsValid())
163   Записывает в IoOverviewTrack значение MakeShared<FOverviewFileActivityTimingTrack>(*this)
164   Вызывает IoOverviewTrack->SetOrder(FTimingTrackOrder::First + 200)
165   Вызывает IoOverviewTrack->SetVisibilityFlag(bShowHideAllIoTracks)
166   Вызывает InSession.AddScrollableTrack(IoOverviewTrack)
169 Если (!IoActivityTrack.IsValid())
171   Записывает в IoActivityTrack значение MakeShared<FDetailedFileActivityTimingTrack>(*this)
172   Вызывает IoActivityTrack->SetOrder(FTimingTrackOrder::Last)
173   Вызывает IoActivityTrack->SetVisibilityFlag(bShowHideAllIoTracks)
174   Вызывает InSession.AddScrollableTrack(IoActivityTrack)
177 Если (bForceIoEventsUpdate)
179   Записывает в bForceIoEventsUpdate значение false
181   Вызывает FileActivities.Reset()
182   Вызывает FileActivityMap.Reset()
183   Вызывает AllIoEvents.Reset()
185   Объявляет — FStopwatch Stopwatch;
186   Вызывает Stopwatch.Start()
190   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(InAnalysisSession);
191   Объявляет — const TraceServices::IFileActivityProvider& FileActivityProvider = *TraceServices::ReadFileActivityProvider(InAnalysisSession);
192   Вызывает FileActivityProvider.EnumerateFileActivity([this](const TraceServices::FFileInfo& FileInfo, const TraceServices::IFileActivityProvider::Timeline& Timeline) { TSharedPtr<FIoFileActivity> Activity = MakeShared<FIoFileActivity>(); Activity->Id = FileInfo.Id; Activity->Path = FileInfo.Path; Activity->StartTime = +std::numeric_limits<double>::infinity(); Activity->EndTime = -std::numeric_limits<double>::infinity(); Activity->CloseStartTime = +std::numeric_limits<double>::infinity(); Activity->CloseEndTime = +std::numeric_limits<double>::infinity(); Activity->EventCount = 0; Activity->Index = -1; Activity->MaxConcurrentEvents = 0; Activity->StartingDepth = 0; const int32 ActivityIndex = FileActivities.Num(); FileActivities.Add(Activity); FileActivityMap.Add(FileInfo.Id, Activity); TArray<double> ConcurrentEvents; Timeline.EnumerateEvents(-std::numeric_limits<double>::infinity(), +std::numeric_limits<double>::infinity(), [this, &Activity, ActivityIndex, &FileInfo, &Timeline, &ConcurrentEvents](double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FFileActivity* FileActivity) { if (FileActivity->ActivityType != TraceServices::FileActivityType_Close) { // events should be ordered by start time, but Activity->StartTime may not be initialized ensure(Activity->StartTime == +std::numeric_limits<double>::infinity() || EventStartTime >= Activity->StartTime); if (EventStartTime < Activity->StartTime) { Activity->StartTime = EventStartTime; } if (EventEndTime > Activity->EndTime) { Activity->EndTime = EventEndTime; } } else { // The time range for the Close event is stored separated; // this allows us to insert lanes into the idle time between the last read from a file and when the file is actually closed Activity->CloseStartTime = EventStartTime; Activity->CloseEndTime = EventEndTime; } Activity->EventCount++; uint32 LocalDepth = MAX_uint32; for (int32 i = 0; i < ConcurrentEvents.Num(); ++i) { if (EventStartTime >= ConcurrentEvents[i]) { LocalDepth = i; ConcurrentEvents[i] = EventEndTime; break; } } if (LocalDepth == MAX_uint32) { LocalDepth = ConcurrentEvents.Num(); ConcurrentEvents.Add(EventEndTime); Activity->MaxConcurrentEvents = ConcurrentEvents.Num(); } uint32 Type = ((uint32)FileActivity->ActivityType & 0x0F) | (FileActivity->Failed ? 0x80 : 0); AllIoEvents.Add(FIoTimingEvent{ EventStartTime, EventEndTime, LocalDepth, Type, FileActivity->Offset, FileActivity->Size, FileActivity->ActualSize, ActivityIndex, FileActivity->FileHandle, FileActivity->ReadWriteHandle }); return TraceServices::EEventEnumerate::Continue; }); return true; })
266   Вызывает Stopwatch.Stop()
267   Вызывает UE_LOGF(LogTimingProfiler, Log, "[IO] Enumerated %ls events (%ls file activities) in %ls.", *FText::AsNumber(AllIoEvents.Num()).ToString(), *FText::AsNumber(FileActivities.Num()).ToString(), *FormatTimeAuto(Stopwatch.GetAccumulatedTime()))
271   Вызывает Stopwatch.Restart()
274   Вызывает FileActivities.Sort([](const TSharedPtr<FIoFileActivity>& A, const TSharedPtr<FIoFileActivity>& B) { return A->StartTime < B->StartTime; })
277   Вызывает AllIoEvents.Sort([](const FIoTimingEvent& A, const FIoTimingEvent& B) { return A.StartTime < B.StartTime; })
279   Вызывает Stopwatch.Stop()
280   Вызывает UE_LOGF(LogTimingProfiler, Log, "[IO] Sorted file activities and events in %ls.", *FormatTimeAuto(Stopwatch.GetAccumulatedTime()))
282   Если (FileActivities.Num() > 0)
287     Вызывает Stopwatch.Restart()
289     Операция — struct FLane { double EndTime = 0.0f; double CloseStartTime; double CloseEndTime; }
296     Объявляет — TArray<FLane> Lanes;
298     Перебор — for (const TSharedPtr<FIoFileActivity>& FileActivityPtr : FileActivities)
300       Объявляет — FIoFileActivity& Activity = *FileActivityPtr;
303       Объявляет — int32 Depth = 0;
304       Цикл с условием — while (Depth < Lanes.Num())
306         Объявляет — bool bOverlap = false;
307         Цикл — for (int32 LocalDepth = 0; LocalDepth < Activity.MaxConcurrentEvents; ++LocalDepth)
309           Если (Depth + LocalDepth >= Lanes.Num())
311             Выходит из ближайшего цикла или switch — break;
313           Объявляет — const FLane& Lane = Lanes[Depth + LocalDepth];
314           Если (Activity.StartTime < Lane.EndTime || (Activity.StartTime < Lane.CloseEndTime && Activity.EndTime > Lane.CloseStartTime))
317             Записывает в bOverlap значение true
318             Обновляет Depth операцией += с LocalDepth
319             Выходит из ближайшего цикла или switch — break;
322         Если (!bOverlap)
324           Выходит из ближайшего цикла или switch — break;
326         Операция — ++Depth
329       Объявляет — int32 NewLaneNum = Depth + Activity.MaxConcurrentEvents;
331       Если (NewLaneNum > MaxLanes)
334         Записывает в Activity.StartingDepth значение MaxLanes - Activity.MaxConcurrentEvents
336       Иначе
338         Если (NewLaneNum > Lanes.Num())
340           Вызывает Lanes.AddDefaulted(NewLaneNum - Lanes.Num())
343         Записывает в Activity.StartingDepth значение Depth
346         Записывает в Lanes[Depth].CloseStartTime значение Activity.CloseStartTime
347         Записывает в Lanes[Depth].CloseEndTime значение Activity.CloseEndTime
349         Цикл — for (int32 LocalDepth = 0; LocalDepth < Activity.MaxConcurrentEvents; ++LocalDepth)
351           Записывает в Lanes[Depth + LocalDepth].EndTime значение Activity.EndTime
356     Вызывает Stopwatch.Stop()
357     Вызывает UE_LOGF(LogTimingProfiler, Log, "[IO] Computed layout for file activities in %ls.", *FormatTimeAuto(Stopwatch.GetAccumulatedTime()))
361     Вызывает Stopwatch.Restart()
363     Перебор — for (FIoTimingEvent& Event : AllIoEvents)
365       Обновляет Event.Depth операцией += с FileActivities[Event.FileActivityIndex]->StartingDepth
366       Вызывает ensure(Event.Depth < MaxLanes)
369     Вызывает Stopwatch.Stop()
370     Вызывает UE_LOGF(LogTimingProfiler, Log, "[IO] Updated depth for events in %ls.", *FormatTimeAuto(Stopwatch.GetAccumulatedTime()))
```

<a id="sym-978682"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::Tick::__anon255eae010102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 193 · function

```
UE::Insights::TimingProfiler::FFileActivitySharedState::Tick::__anon255eae010102(const TraceServices::FFileInfo& FileInfo, const TraceServices::IFileActivityProvider::Timeline& Timeline)
```

Лямбда AST · строки 193–263

```
192 Захват лямбды — [this]
194 Объявляет — TSharedPtr<FIoFileActivity> Activity = MakeShared<FIoFileActivity>();
196 Записывает в Activity->Id значение FileInfo.Id
197 Записывает в Activity->Path значение FileInfo.Path
198 Записывает в Activity->StartTime значение +std::numeric_limits<double>::infinity()
199 Записывает в Activity->EndTime значение -std::numeric_limits<double>::infinity()
200 Записывает в Activity->CloseStartTime значение +std::numeric_limits<double>::infinity()
201 Записывает в Activity->CloseEndTime значение +std::numeric_limits<double>::infinity()
202 Записывает в Activity->EventCount значение 0
203 Записывает в Activity->Index значение -1
204 Записывает в Activity->MaxConcurrentEvents значение 0
205 Записывает в Activity->StartingDepth значение 0
207 Объявляет — const int32 ActivityIndex = FileActivities.Num();
208 Вызывает FileActivities.Add(Activity)
209 Вызывает FileActivityMap.Add(FileInfo.Id, Activity)
211 Объявляет — TArray<double> ConcurrentEvents;
212 Вызывает Timeline.EnumerateEvents(-std::numeric_limits<double>::infinity(), +std::numeric_limits<double>::infinity(), [this, &Activity, ActivityIndex, &FileInfo, &Timeline, &ConcurrentEvents](double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FFileActivity* FileActivity) { if (FileActivity->ActivityType != TraceServices::FileActivityType_Close) { // events should be ordered by start time, but Activity->StartTime may not be initialized ensure(Activity->StartTime == +std::numeric_limits<double>::infinity() || EventStartTime >= Activity->StartTime); if (EventStartTime < Activity->StartTime) { Activity->StartTime = EventStartTime; } if (EventEndTime > Activity->EndTime) { Activity->EndTime = EventEndTime; } } else { // The time range for the Close event is stored separated; // this allows us to insert lanes into the idle time between the last read from a file and when the file is actually closed Activity->CloseStartTime = EventStartTime; Activity->CloseEndTime = EventEndTime; } Activity->EventCount++; uint32 LocalDepth = MAX_uint32; for (int32 i = 0; i < ConcurrentEvents.Num(); ++i) { if (EventStartTime >= ConcurrentEvents[i]) { LocalDepth = i; ConcurrentEvents[i] = EventEndTime; break; } } if (LocalDepth == MAX_uint32) { LocalDepth = ConcurrentEvents.Num(); ConcurrentEvents.Add(EventEndTime); Activity->MaxConcurrentEvents = ConcurrentEvents.Num(); } uint32 Type = ((uint32)FileActivity->ActivityType & 0x0F) | (FileActivity->Failed ? 0x80 : 0); AllIoEvents.Add(FIoTimingEvent{ EventStartTime, EventEndTime, LocalDepth, Type, FileActivity->Offset, FileActivity->Size, FileActivity->ActualSize, ActivityIndex, FileActivity->FileHandle, FileActivity->ReadWriteHandle }); return TraceServices::EEventEnumerate::Continue; })
262 Возвращает true
```

<a id="sym-978683"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::Tick::__anon255eae010102::__anon255eae010202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 214 · function

```
UE::Insights::TimingProfiler::FFileActivitySharedState::Tick::__anon255eae010102::__anon255eae010202(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FFileActivity* FileActivity)
```

Лямбда AST · строки 214–260

```
213 Захват лямбды — [this, &Activity, ActivityIndex, &FileInfo, &Timeline, &ConcurrentEvents]
215 Если (FileActivity->ActivityType != TraceServices::FileActivityType_Close)
218   Вызывает ensure(Activity->StartTime == +std::numeric_limits<double>::infinity() || EventStartTime >= Activity->StartTime)
219   Если (EventStartTime < Activity->StartTime)
221     Записывает в Activity->StartTime значение EventStartTime
224   Если (EventEndTime > Activity->EndTime)
226     Записывает в Activity->EndTime значение EventEndTime
229 Иначе
233   Записывает в Activity->CloseStartTime значение EventStartTime
234   Записывает в Activity->CloseEndTime значение EventEndTime
237 Операция — Activity->EventCount++
239 Объявляет — uint32 LocalDepth = MAX_uint32;
240 Цикл — for (int32 i = 0; i < ConcurrentEvents.Num(); ++i)
242   Если (EventStartTime >= ConcurrentEvents[i])
244     Записывает в LocalDepth значение i
245     Записывает в ConcurrentEvents[i] значение EventEndTime
246     Выходит из ближайшего цикла или switch — break;
250 Если (LocalDepth == MAX_uint32)
252   Записывает в LocalDepth значение ConcurrentEvents.Num()
253   Вызывает ConcurrentEvents.Add(EventEndTime)
254   Записывает в Activity->MaxConcurrentEvents значение ConcurrentEvents.Num()
257 Объявляет — uint32 Type = ((uint32)FileActivity->ActivityType & 0x0F) | (FileActivity->Failed ? 0x80 : 0);
258 Вызывает AllIoEvents.Add(FIoTimingEvent{ EventStartTime, EventEndTime, LocalDepth, Type, FileActivity->Offset, FileActivity->Size, FileActivity->ActualSize, ActivityIndex, FileActivity->FileHandle, FileActivity->ReadWriteHandle })
259 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-978684"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::Tick::__anon255eae010302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 274 · function

```
UE::Insights::TimingProfiler::FFileActivitySharedState::Tick::__anon255eae010302(const TSharedPtr<FIoFileActivity>& A, const TSharedPtr<FIoFileActivity>& B)
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — []
274 Возвращает A->StartTime < B->StartTime
```

<a id="sym-978685"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::Tick::__anon255eae010402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 277 · function

```
UE::Insights::TimingProfiler::FFileActivitySharedState::Tick::__anon255eae010402(const FIoTimingEvent& A, const FIoTimingEvent& B)
```

Лямбда AST · строки 277–277

```
277 Захват лямбды — []
277 Возвращает A.StartTime < B.StartTime
```

<a id="sym-978686"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 377 · function

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::ExtendOtherTracksFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InOutMenuBuilder)
```

AST · строки 377–397

```
379 Если (&InSession != TimingView)
381   Завершает вызов без значения
384 Вызывает BuildSubMenu(InOutMenuBuilder)
```

<a id="sym-978687"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::BindCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 401 · function

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::BindCommands()
```

AST · строки 401–438

```
403 Вызывает FFileActivityTimingViewCommands::Register()
405 Объявляет — TSharedPtr<FUICommandList> CommandList = TimingView->GetCommandList();
406 Вызывает ensure(CommandList.IsValid())
409 Вызывает CommandList->MapAction( FFileActivityTimingViewCommands::Get().ShowHideAllIoTracks, FExecuteAction::CreateSP(this, &FFileActivitySharedState::ShowHideAllIoTracks), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FFileActivitySharedState::IsAllIoTracksToggleOn))
415 Вызывает CommandList->MapAction( FFileActivityTimingViewCommands::Get().ShowHideIoOverviewTrack, FExecuteAction::CreateSP(this, &FFileActivitySharedState::ShowHideIoOverviewTrack), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FFileActivitySharedState::IsIoOverviewTrackVisible))
421 Вызывает CommandList->MapAction( FFileActivityTimingViewCommands::Get().ToggleOnlyErrors, FExecuteAction::CreateSP(this, &FFileActivitySharedState::ToggleOnlyErrors), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FFileActivitySharedState::IsOnlyErrorsToggleOn))
427 Вызывает CommandList->MapAction( FFileActivityTimingViewCommands::Get().ShowHideIoActivityTrack, FExecuteAction::CreateSP(this, &FFileActivitySharedState::ShowHideIoActivityTrack), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FFileActivitySharedState::IsIoActivityTrackVisible))
433 Вызывает CommandList->MapAction( FFileActivityTimingViewCommands::Get().ToggleBackgroundEvents, FExecuteAction::CreateSP(this, &FFileActivitySharedState::ToggleBackgroundEvents), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FFileActivitySharedState::AreBackgroundEventsVisible))
```

<a id="sym-978688"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::BuildSubMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 442 · function

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::BuildSubMenu(FMenuBuilder & InOutMenuBuilder)
```

AST · строки 442–475

```
444 Вызывает InOutMenuBuilder.BeginSection("File Activity", LOCTEXT("ContextMenu_Section_FileActivity", "File Activity"))
449 Вызывает FInsightsMenuBuilder::AddMenuEntry(InOutMenuBuilder, FUIAction( FExecuteAction::CreateSP(this, &FFileActivitySharedState::ShowHideIoOverviewTrack), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FFileActivitySharedState::IsIoOverviewTrackVisible)), FFileActivityTimingViewCommands::Get().ShowHideIoOverviewTrack->GetLabel(), FFileActivityTimingViewCommands::Get().ShowHideIoOverviewTrack->GetDescription(), FFileActivityTimingViewCommands::Get().ShowHideAllIoTracks->GetInputText().ToUpper(), // use same key binding EUserInterfaceActionType::ToggleButton)
459 Вызывает InOutMenuBuilder.AddMenuEntry(FFileActivityTimingViewCommands::Get().ToggleOnlyErrors)
462 Вызывает FInsightsMenuBuilder::AddMenuEntry(InOutMenuBuilder, FUIAction( FExecuteAction::CreateSP(this, &FFileActivitySharedState::ShowHideIoActivityTrack), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FFileActivitySharedState::IsIoActivityTrackVisible)), FFileActivityTimingViewCommands::Get().ShowHideIoActivityTrack->GetLabel(), FFileActivityTimingViewCommands::Get().ShowHideIoActivityTrack->GetDescription(), FFileActivityTimingViewCommands::Get().ShowHideAllIoTracks->GetInputText().ToUpper(), // use same key binding EUserInterfaceActionType::ToggleButton)
472 Вызывает InOutMenuBuilder.AddMenuEntry(FFileActivityTimingViewCommands::Get().ToggleBackgroundEvents)
474 Вызывает InOutMenuBuilder.EndSection()
```

<a id="sym-978689"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::SetAllIoTracksToggle

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 479 · function

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::SetAllIoTracksToggle(bool bOnOff)
```

AST · строки 479–501

```
481 Записывает в bShowHideAllIoTracks значение bOnOff
483 Если (IoOverviewTrack.IsValid())
485   Вызывает IoOverviewTrack->SetVisibilityFlag(bShowHideAllIoTracks)
487 Если (IoActivityTrack.IsValid())
489   Вызывает IoActivityTrack->SetVisibilityFlag(bShowHideAllIoTracks)
492 Если (TimingView)
494   Вызывает TimingView->HandleTrackVisibilityChanged()
497 Если (bShowHideAllIoTracks)
499   Вызывает RequestUpdate()
```

<a id="sym-978690"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::IsIoOverviewTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 505 · function

```
bool UE::Insights::TimingProfiler::FFileActivitySharedState::IsIoOverviewTrackVisible() const
```

AST · строки 505–508

```
507 Возвращает IoOverviewTrack && IoOverviewTrack->IsVisible()
```

<a id="sym-978691"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::ShowHideIoOverviewTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 512 · function

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::ShowHideIoOverviewTrack()
```

AST · строки 512–536

```
514 Если (IoOverviewTrack.IsValid())
516   Вызывает IoOverviewTrack->ToggleVisibility()
519 Если (TimingView)
521   Вызывает TimingView->HandleTrackVisibilityChanged()
524 Объявляет — const bool bIsOverviewTrackVisible = IsIoOverviewTrackVisible();
525 Объявляет — const bool bIsActivityTrackVisible = IsIoActivityTrackVisible();
527 Если (bIsOverviewTrackVisible == bIsActivityTrackVisible)
529   Записывает в bShowHideAllIoTracks значение bIsOverviewTrackVisible
532 Если (bIsOverviewTrackVisible)
534   Вызывает RequestUpdate()
```

<a id="sym-978692"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::IsIoActivityTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 540 · function

```
bool UE::Insights::TimingProfiler::FFileActivitySharedState::IsIoActivityTrackVisible() const
```

AST · строки 540–543

```
542 Возвращает IoActivityTrack && IoActivityTrack->IsVisible()
```

<a id="sym-978693"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::ShowHideIoActivityTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 547 · function

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::ShowHideIoActivityTrack()
```

AST · строки 547–571

```
549 Если (IoActivityTrack.IsValid())
551   Вызывает IoActivityTrack->ToggleVisibility()
554 Если (TimingView)
556   Вызывает TimingView->HandleTrackVisibilityChanged()
559 Объявляет — const bool bIsOverviewTrackVisible = IsIoOverviewTrackVisible();
560 Объявляет — const bool bIsActivityTrackVisible = IsIoActivityTrackVisible();
562 Если (bIsOverviewTrackVisible == bIsActivityTrackVisible)
564   Записывает в bShowHideAllIoTracks значение bIsOverviewTrackVisible
567 Если (bIsActivityTrackVisible)
569   Вызывает RequestUpdate()
```

<a id="sym-978694"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::IsOnlyErrorsToggleOn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 575 · function

```
bool UE::Insights::TimingProfiler::FFileActivitySharedState::IsOnlyErrorsToggleOn() const
```

AST · строки 575–578

```
577 Возвращает IoOverviewTrack && IoOverviewTrack->IsOnlyErrorsToggleOn()
```

<a id="sym-978695"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::ToggleOnlyErrors

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 582 · function

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::ToggleOnlyErrors()
```

AST · строки 582–588

```
584 Если (IoOverviewTrack)
586   Вызывает IoOverviewTrack->ToggleOnlyErrors()
```

<a id="sym-978696"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::AreBackgroundEventsVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 592 · function

```
bool UE::Insights::TimingProfiler::FFileActivitySharedState::AreBackgroundEventsVisible() const
```

AST · строки 592–595

```
594 Возвращает IoActivityTrack && IoActivityTrack->AreBackgroundEventsVisible()
```

<a id="sym-978697"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::ToggleBackgroundEvents

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.cpp, строка 599 · function

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::ToggleBackgroundEvents()
```

AST · строки 599–605

```
601 Если (IoActivityTrack)
603   Вызывает IoActivityTrack->ToggleBackgroundEvents()
```

<a id="sym-978698"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::FFileActivitySharedState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 66 · function

```
UE::Insights::TimingProfiler::FFileActivitySharedState::FFileActivitySharedState(STimingView * InTimingView)
```

AST · строки 66–66

```
66 Инициализирует — : TimingView(InTimingView)
66 Пустое тело функции.
```

<a id="sym-978699"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::~FFileActivitySharedState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 67 · prototype

```
UE::Insights::TimingProfiler::FFileActivitySharedState::~FFileActivitySharedState()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978700"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 72 · prototype

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::OnBeginSession(Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0979.md#sym-978679)

<a id="sym-978701"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::OnEndSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 73 · prototype

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::OnEndSession(Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0979.md#sym-978680)

<a id="sym-978702"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 74 · prototype

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::Tick(Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0979.md#sym-978681)

<a id="sym-978703"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 75 · prototype

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::ExtendOtherTracksFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InOutMenuBuilder)
```

[Разбор связанной реализации](symbols-0979.md#sym-978686)

<a id="sym-978704"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::BindCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 79 · prototype

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::BindCommands()
```

[Разбор связанной реализации](symbols-0979.md#sym-978687)

<a id="sym-978705"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::GetAllEvents

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 81 · function

```
const TArray<FIoTimingEvent> & UE::Insights::TimingProfiler::FFileActivitySharedState::GetAllEvents() const
```

Границы Ctags · строки 81–81

```
81 Возвращает AllIoEvents
```

<a id="sym-978706"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::RequestUpdate

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 83 · function

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::RequestUpdate()
```

Выполняет присваивание bForceIoEventsUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–83

```
83 Записывает в bForceIoEventsUpdate значение true
```

<a id="sym-978707"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::IsAllIoTracksToggleOn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 85 · function

```
bool UE::Insights::TimingProfiler::FFileActivitySharedState::IsAllIoTracksToggleOn() const
```

AST · строки 85–85

```
85 Возвращает bShowHideAllIoTracks
```

<a id="sym-978708"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::SetAllIoTracksToggle

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 86 · prototype

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::SetAllIoTracksToggle(bool bOnOff)
```

[Разбор связанной реализации](symbols-0979.md#sym-978689)

<a id="sym-978709"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::ShowAllIoTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 87 · function

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::ShowAllIoTracks()
```

Передаёт управление SetAllIoTracksToggle с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает SetAllIoTracksToggle(true)
```

<a id="sym-978710"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::HideAllIoTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 88 · function

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::HideAllIoTracks()
```

Передаёт управление SetAllIoTracksToggle с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает SetAllIoTracksToggle(false)
```

<a id="sym-978711"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::ShowHideAllIoTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 89 · function

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::ShowHideAllIoTracks()
```

AST · строки 89–89

```
89 Вызывает SetAllIoTracksToggle(!IsAllIoTracksToggleOn())
```

<a id="sym-978712"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::IsIoOverviewTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 91 · prototype

```
bool UE::Insights::TimingProfiler::FFileActivitySharedState::IsIoOverviewTrackVisible() const
```

[Разбор связанной реализации](symbols-0979.md#sym-978690)

<a id="sym-978713"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::ShowHideIoOverviewTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 92 · prototype

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::ShowHideIoOverviewTrack()
```

[Разбор связанной реализации](symbols-0979.md#sym-978691)

<a id="sym-978714"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::IsIoActivityTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 94 · prototype

```
bool UE::Insights::TimingProfiler::FFileActivitySharedState::IsIoActivityTrackVisible() const
```

[Разбор связанной реализации](symbols-0979.md#sym-978692)

<a id="sym-978715"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::ShowHideIoActivityTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 95 · prototype

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::ShowHideIoActivityTrack()
```

[Разбор связанной реализации](symbols-0979.md#sym-978693)

<a id="sym-978716"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::IsOnlyErrorsToggleOn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 97 · prototype

```
bool UE::Insights::TimingProfiler::FFileActivitySharedState::IsOnlyErrorsToggleOn() const
```

[Разбор связанной реализации](symbols-0979.md#sym-978694)

<a id="sym-978717"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::ToggleOnlyErrors

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 98 · prototype

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::ToggleOnlyErrors()
```

[Разбор связанной реализации](symbols-0979.md#sym-978695)

<a id="sym-978718"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::AreBackgroundEventsVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 100 · prototype

```
bool UE::Insights::TimingProfiler::FFileActivitySharedState::AreBackgroundEventsVisible() const
```

[Разбор связанной реализации](symbols-0979.md#sym-978696)

<a id="sym-978719"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::ToggleBackgroundEvents

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 101 · prototype

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::ToggleBackgroundEvents()
```

[Разбор связанной реализации](symbols-0979.md#sym-978697)

<a id="sym-978720"></a>

## UE::Insights::TimingProfiler::FFileActivitySharedState::BuildSubMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FileActivitySharedState.h, строка 106 · prototype

```
void UE::Insights::TimingProfiler::FFileActivitySharedState::BuildSubMenu(FMenuBuilder & InOutMenuBuilder)
```

[Разбор связанной реализации](symbols-0979.md#sym-978688)

<a id="sym-978721"></a>

## UE::Insights::TimingProfiler::FFrameStatsHelper::ComputeFrameStatsForTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameStatsHelper.cpp, строка 16 · function

```
void UE::Insights::TimingProfiler::FFrameStatsHelper::ComputeFrameStatsForTimer(TArray<FFrameStatsCachedEvent> & FrameStatsEvents,uint32 TimerId,const TSet<uint32> & Timelines)
```

AST · строки 16–44

```
18 Если (FrameStatsEvents.Num() == 0)
20   Завершает вызов без значения
23 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
24 Если (Session.IsValid())
26   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
27   Если (TimingProfilerProvider)
29     Вызывает Session->ReadAccessCheck()
30     Объявляет — const double SessionDuration = Session->GetDurationSeconds();
32     Перебор — for (uint32 TimelineIndex : Timelines)
34       Вызывает TimingProfilerProvider->ReadTimeline(TimelineIndex, [&FrameStatsEvents, TimerId, SessionDuration, TimingProfilerProvider] (const TraceServices::ITimingProfilerTimeline& Timeline) { const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader(); ProcessTimeline(FrameStatsEvents, TimerId, 0.0, SessionDuration, Timeline, TimerReader); })
```

<a id="sym-978722"></a>

## UE::Insights::TimingProfiler::FFrameStatsHelper::ComputeFrameStatsForTimer::__anon5dd3bdf60102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameStatsHelper.cpp, строка 37 · function

```
UE::Insights::TimingProfiler::FFrameStatsHelper::ComputeFrameStatsForTimer::__anon5dd3bdf60102(const TraceServices::ITimingProfilerTimeline& Timeline)
```

Лямбда AST · строки 37–40

```
35 Захват лямбды — [&FrameStatsEvents, TimerId, SessionDuration, TimingProfilerProvider]
38 Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
39 Вызывает ProcessTimeline(FrameStatsEvents, TimerId, 0.0, SessionDuration, Timeline, TimerReader)
```

<a id="sym-978723"></a>

## UE::Insights::TimingProfiler::FFrameStatsHelper::ComputeFrameStatsForTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameStatsHelper.cpp, строка 48 · function

```
void UE::Insights::TimingProfiler::FFrameStatsHelper::ComputeFrameStatsForTimer(TArray<FFrameStatsCachedEvent> & FrameStatsEvents,uint32 TimerId)
```

AST · строки 48–73

```
50 Если (FrameStatsEvents.Num() == 0)
52   Завершает вызов без значения
55 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
56 Если (Session.IsValid())
58   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
59   Если (TimingProfilerProvider)
61     Вызывает Session->ReadAccessCheck()
62     Объявляет — const double SessionDuration = Session->GetDurationSeconds();
64     Вызывает TimingProfilerProvider->EnumerateTimelines( [&FrameStatsEvents, TimerId, SessionDuration, TimingProfilerProvider] (const TraceServices::ITimingProfilerTimeline& Timeline) { const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader(); ProcessTimeline(FrameStatsEvents, TimerId, 0.0, SessionDuration, Timeline, TimerReader); })
```

<a id="sym-978724"></a>

## UE::Insights::TimingProfiler::FFrameStatsHelper::ComputeFrameStatsForTimer::__anon5dd3bdf60202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameStatsHelper.cpp, строка 67 · function

```
UE::Insights::TimingProfiler::FFrameStatsHelper::ComputeFrameStatsForTimer::__anon5dd3bdf60202(const TraceServices::ITimingProfilerTimeline& Timeline)
```

Лямбда AST · строки 67–70

```
65 Захват лямбды — [&FrameStatsEvents, TimerId, SessionDuration, TimingProfilerProvider]
68 Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
69 Вызывает ProcessTimeline(FrameStatsEvents, TimerId, 0.0, SessionDuration, Timeline, TimerReader)
```

<a id="sym-978725"></a>

## UE::Insights::TimingProfiler::FFrameStatsHelper::ComputeFrameStatsForTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameStatsHelper.cpp, строка 77 · function

```
void UE::Insights::TimingProfiler::FFrameStatsHelper::ComputeFrameStatsForTimer(TArray<FFrameStatsCachedEvent> & FrameStatsEvents,uint32 TimerId,const TraceServices::ITimingProfilerTimeline & Timeline)
```

AST · строки 77–97

```
79 Если (FrameStatsEvents.Num() == 0)
81   Завершает вызов без значения
84 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
85 Если (Session.IsValid())
87   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
88   Если (TimingProfilerProvider)
90     Вызывает Session->ReadAccessCheck()
91     Объявляет — const double SessionDuration = Session->GetDurationSeconds();
93     Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
94     Вызывает ProcessTimeline(FrameStatsEvents, TimerId, 0.0, SessionDuration, Timeline, TimerReader)
```

<a id="sym-978726"></a>

## UE::Insights::TimingProfiler::FFrameStatsHelper::ProcessTimeline

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameStatsHelper.cpp, строка 101 · function

```
void UE::Insights::TimingProfiler::FFrameStatsHelper::ProcessTimeline(TArray<FFrameStatsCachedEvent> & FrameStatsEvents,uint32 TimerId,double StartTime,double EndTime,const TraceServices::ITimingProfilerTimeline & Timeline,const TraceServices::ITimingProfilerTimerReader & TimerReader)
```

AST · строки 101–199

```
109 Операция — struct FEnumerateAsyncTaskData { double StartTime; int32 NestedDepth = 0; }
115 Объявляет — TArray<FEnumerateAsyncTaskData> DataArray;
117 Объявляет — TraceServices::ITimingProfilerTimeline::EnumerateAsyncParams Params;
118 Записывает в Params.IntervalStart значение StartTime
119 Записывает в Params.IntervalEnd значение EndTime
120 Записывает в Params.Resolution значение 0.0
121 Записывает в Params.SetupCallback значение [&DataArray] (uint32 NumTasks) { DataArray.AddDefaulted(NumTasks); }
127 Записывает в Params.EventCallback значение [&TimerReader, &FrameStatsEvents, TimerId, &DataArray] (bool bIsEnter, double Time, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { if (Timer->Id == TimerId) { FEnumerateAsyncTaskData& CurrentTaskData = DataArray[TaskIndex]; if (bIsEnter) { if (CurrentTaskData.NestedDepth == 0) { CurrentTaskData.StartTime = Time; } ++CurrentTaskData.NestedDepth; } else { check(CurrentTaskData.NestedDepth > 0); if (--CurrentTaskData.NestedDepth > 0) { return TraceServices::EEventEnumerate::Continue; } int32 Index = Algo::UpperBoundBy(FrameStatsEvents, CurrentTaskData.StartTime, &FFrameStatsCachedEvent::FrameStartTime); if (Index > 0) { --Index; } // This can happen when the event is between frames. if (CurrentTaskData.StartTime > FrameStatsEvents[Index].FrameEndTime) { Index++; if (Index >= FrameStatsEvents.Num()) { return TraceServices::EEventEnumerate::Continue; } } double EndTime = Time; do { FFrameStatsCachedEvent& Entry = FrameStatsEvents[Index]; if (EndTime < Entry.FrameStartTime) { return TraceServices::EEventEnumerate::Continue; } if (CurrentTaskData.StartTime < Entry.FrameStartTime) { CurrentTaskData.StartTime = Entry.FrameStartTime; } const double Duration = FMath::Min(EndTime, Entry.FrameEndTime) - CurrentTaskData.StartTime; ensure(Duration >= 0.0f); for (double Value = Entry.Duration.load(); !Entry.Duration.compare_exchange_strong(Value, Value + Duration);); Index++; } while (Index < FrameStatsEvents.Num()); } } } return TraceServices::EEventEnumerate::Continue; }
198 Вызывает Timeline.EnumerateEventsDownSampledAsync(Params)
```

<a id="sym-978727"></a>

## UE::Insights::TimingProfiler::FFrameStatsHelper::ProcessTimeline::__anon5dd3bdf60302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameStatsHelper.cpp, строка 124 · function

```
UE::Insights::TimingProfiler::FFrameStatsHelper::ProcessTimeline::__anon5dd3bdf60302(uint32 NumTasks)
```

Лямбда AST · строки 124–126

```
122 Захват лямбды — [&DataArray]
125 Вызывает DataArray.AddDefaulted(NumTasks)
```

<a id="sym-978728"></a>

## UE::Insights::TimingProfiler::FFrameStatsHelper::ProcessTimeline::__anon5dd3bdf60402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameStatsHelper.cpp, строка 130 · function

```
UE::Insights::TimingProfiler::FFrameStatsHelper::ProcessTimeline::__anon5dd3bdf60402(bool bIsEnter, double Time, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex)
```

Лямбда AST · строки 130–196

```
128 Захват лямбды — [&TimerReader, &FrameStatsEvents, TimerId, &DataArray]
131 Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex);
132 Если (ensure(Timer != nullptr))
134   Если (Timer->Id == TimerId)
136     Объявляет — FEnumerateAsyncTaskData& CurrentTaskData = DataArray[TaskIndex];
137     Если (bIsEnter)
139       Если (CurrentTaskData.NestedDepth == 0)
141         Записывает в CurrentTaskData.StartTime значение Time
144       Операция — ++CurrentTaskData.NestedDepth
146     Иначе
148       Вызывает check(CurrentTaskData.NestedDepth > 0)
149       Если (--CurrentTaskData.NestedDepth > 0)
151         Возвращает TraceServices::EEventEnumerate::Continue
154       Объявляет — int32 Index = Algo::UpperBoundBy(FrameStatsEvents, CurrentTaskData.StartTime, &FFrameStatsCachedEvent::FrameStartTime);
155       Если (Index > 0)
157         Операция — --Index
161       Если (CurrentTaskData.StartTime > FrameStatsEvents[Index].FrameEndTime)
163         Операция — Index++
164         Если (Index >= FrameStatsEvents.Num())
166           Возвращает TraceServices::EEventEnumerate::Continue
170       Объявляет — double EndTime = Time;
171       Тело цикла — do
173         Объявляет — FFrameStatsCachedEvent& Entry = FrameStatsEvents[Index];
175         Если (EndTime < Entry.FrameStartTime)
177           Возвращает TraceServices::EEventEnumerate::Continue
180         Если (CurrentTaskData.StartTime < Entry.FrameStartTime)
182           Записывает в CurrentTaskData.StartTime значение Entry.FrameStartTime
185         Объявляет — const double Duration = FMath::Min(EndTime, Entry.FrameEndTime) - CurrentTaskData.StartTime;
186         Вызывает ensure(Duration >= 0.0f)
187         Цикл — for (double Value = Entry.Duration.load(); !Entry.Duration.compare_exchange_strong(Value, Value + Duration);)
187           Операция — ;
189         Операция — Index++
171       Условие продолжения — (Index < FrameStatsEvents.Num())
195 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-978729"></a>

## UE::Insights::TimingProfiler::FFrameStatsCachedEvent::FFrameStatsCachedEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameStatsHelper.h, строка 19 · function

```
UE::Insights::TimingProfiler::FFrameStatsCachedEvent::FFrameStatsCachedEvent()
```

AST · строки 19–24

```
20 Инициализирует — : FrameStartTime(0.0) , FrameEndTime(0.0)
23 Вызывает Duration.store(0.0)
```

<a id="sym-978730"></a>

## UE::Insights::TimingProfiler::FFrameStatsCachedEvent::FFrameStatsCachedEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameStatsHelper.h, строка 26 · function

```
UE::Insights::TimingProfiler::FFrameStatsCachedEvent::FFrameStatsCachedEvent(const FFrameStatsCachedEvent & Other)
```

AST · строки 26–31

```
27 Инициализирует — : FrameStartTime(Other.FrameStartTime) , FrameEndTime(Other.FrameEndTime)
30 Вызывает Duration.store(Other.Duration.load())
```

<a id="sym-978731"></a>

## UE::Insights::TimingProfiler::FFrameStatsHelper::ComputeFrameStatsForTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameStatsHelper.h, строка 43 · prototype

```
void UE::Insights::TimingProfiler::FFrameStatsHelper::ComputeFrameStatsForTimer(TArray<FFrameStatsCachedEvent> & FrameStatsEvents,uint32 TimerId,const TSet<uint32> & Timelines)
```

[Разбор связанной реализации](symbols-0979.md#sym-978721)

<a id="sym-978732"></a>

## UE::Insights::TimingProfiler::FFrameStatsHelper::ComputeFrameStatsForTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameStatsHelper.h, строка 44 · prototype

```
void UE::Insights::TimingProfiler::FFrameStatsHelper::ComputeFrameStatsForTimer(TArray<FFrameStatsCachedEvent> & FrameStatsEvents,uint32 TimerId)
```

[Разбор связанной реализации](symbols-0979.md#sym-978723)

<a id="sym-978733"></a>

## UE::Insights::TimingProfiler::FFrameStatsHelper::ComputeFrameStatsForTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameStatsHelper.h, строка 45 · prototype

```
void UE::Insights::TimingProfiler::FFrameStatsHelper::ComputeFrameStatsForTimer(TArray<FFrameStatsCachedEvent> & FrameStatsEvents,uint32 TimerId,const TraceServices::ITimingProfilerTimeline & Timeline)
```

[Разбор связанной реализации](symbols-0979.md#sym-978725)

<a id="sym-978734"></a>

## UE::Insights::TimingProfiler::FFrameStatsHelper::ProcessTimeline

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameStatsHelper.h, строка 48 · prototype

```
void UE::Insights::TimingProfiler::FFrameStatsHelper::ProcessTimeline(TArray<FFrameStatsCachedEvent> & FrameStatsEvents,uint32 TimerId,double StartTime,double EndTime,const TraceServices::ITimingProfilerTimeline & Timeline,const TraceServices::ITimingProfilerTimerReader & TimerReader)
```

[Разбор связанной реализации](symbols-0979.md#sym-978726)

<a id="sym-978735"></a>

## UE::Insights::TimingProfiler::FFrameTimingViewCommands::FFrameTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 37 · function

```
UE::Insights::TimingProfiler::FFrameTimingViewCommands::FFrameTimingViewCommands()
```

AST · строки 37–44

```
38 Инициализирует — : TCommands<FFrameTimingViewCommands>( TEXT("FrameTimingViewCommands"), NSLOCTEXT("Contexts", "FrameTimingViewCommands", "Insights - Timing View - Frames"), NAME_None, FInsightsStyle::GetStyleSetName())
43 Пустое тело функции.
```

<a id="sym-978736"></a>

## UE::Insights::TimingProfiler::FFrameTimingViewCommands::~FFrameTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 48 · function

```
UE::Insights::TimingProfiler::FFrameTimingViewCommands::~FFrameTimingViewCommands()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-978737"></a>

## UE::Insights::TimingProfiler::FFrameTimingViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 56 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::TimingProfiler::FFrameTimingViewCommands::RegisterCommands()
```

AST · строки 56–63

```
58 Вызывает UI_COMMAND(ShowHideAllFrameTracks, "Frame Tracks", "Shows/hides all Frame tracks.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::R))
```

<a id="sym-978738"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::GetFrameTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 70 · function

```
UE_ENABLE_OPTIMIZATION_SHIP TSharedPtr<FFrameTimingTrack> UE::Insights::TimingProfiler::FFrameSharedState::GetFrameTrack(uint32 InFrameType)
```

AST · строки 70–74

```
72 Объявляет — TSharedPtr<FFrameTimingTrack>*const TrackPtrPtr = FrameTracks.Find(InFrameType);
73 Возвращает TrackPtrPtr ? *TrackPtrPtr : nullptr
```

<a id="sym-978739"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::IsFrameTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 78 · function

```
bool UE::Insights::TimingProfiler::FFrameSharedState::IsFrameTrackVisible(uint32 InFrameType) const
```

AST · строки 78–82

```
80 Объявляет — const TSharedPtr<FFrameTimingTrack>*const TrackPtrPtr = FrameTracks.Find(InFrameType);
81 Возвращает TrackPtrPtr && (*TrackPtrPtr)->IsVisible()
```

<a id="sym-978740"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 86 · function

```
void UE::Insights::TimingProfiler::FFrameSharedState::OnBeginSession(Timing::ITimingViewSession & InSession)
```

AST · строки 86–95

```
88 Если (&InSession != TimingView)
90   Завершает вызов без значения
93 Записывает в bShowHideAllFrameTracks значение false
94 Вызывает FrameTracks.Reset()
```

<a id="sym-978741"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::OnEndSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 99 · function

```
void UE::Insights::TimingProfiler::FFrameSharedState::OnEndSession(Timing::ITimingViewSession & InSession)
```

AST · строки 99–108

```
101 Если (&InSession != TimingView)
103   Завершает вызов без значения
106 Записывает в bShowHideAllFrameTracks значение false
107 Вызывает FrameTracks.Reset()
```

<a id="sym-978742"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 112 · function

```
void UE::Insights::TimingProfiler::FFrameSharedState::Tick(Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 112–154

```
114 Если (&InSession != TimingView)
116   Завершает вызов без значения
119 Объявляет — bool bTracksOrderChanged = false;
120 Объявляет — int32 Order = FTimingTrackOrder::First + 300;
121 Объявляет — constexpr int32 OrderIncrement = 10;
122 Операция — static_assert(FTimingTrackOrder::GroupRange > 100 + OrderIncrement * TraceFrameType_Count, "Order group range too small");
125 Цикл — for (uint32 FrameType = 0; FrameType < TraceFrameType_Count; ++FrameType)
127   Объявляет — TSharedPtr<FFrameTimingTrack>* TrackPtrPtr = FrameTracks.Find(FrameType);
128   Если (!TrackPtrPtr)
130     Объявляет — const FString TrackName = FFrameTimingTrack::GetFrameTrackName(FrameType);
131     Объявляет — TSharedPtr<FFrameTimingTrack> Track = MakeShared<FFrameTimingTrack>(*this, TrackName, FrameType);
132     Вызывает Track->SetOrder(Order)
133     Вызывает FrameTracks.Add(FrameType, Track)
134     Вызывает Track->SetVisibilityFlag(bShowHideAllFrameTracks)
135     Вызывает InSession.AddScrollableTrack(Track)
137   Иначе
139     Объявляет — TSharedPtr<FFrameTimingTrack> Track = *TrackPtrPtr;
140     Если (Track->GetOrder() != Order)
142       Вызывает Track->SetOrder(Order)
143       Записывает в bTracksOrderChanged значение true
147   Обновляет Order операцией += с OrderIncrement
150 Если (bTracksOrderChanged)
152   Вызывает InSession.InvalidateScrollableTracksOrder()
```

<a id="sym-978743"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 158 · function

```
void UE::Insights::TimingProfiler::FFrameSharedState::ExtendOtherTracksFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InOutMenuBuilder)
```

AST · строки 158–170

```
160 Если (&InSession != TimingView)
162   Завершает вызов без значения
165 Вызывает InOutMenuBuilder.BeginSection("FrameTracks", LOCTEXT("ContextMenu_Section_FrameTracks", "Frames"))
167 Вызывает InOutMenuBuilder.AddMenuEntry(FFrameTimingViewCommands::Get().ShowHideAllFrameTracks)
169 Вызывает InOutMenuBuilder.EndSection()
```

<a id="sym-978744"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::BindCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 174 · function

```
void UE::Insights::TimingProfiler::FFrameSharedState::BindCommands()
```

AST · строки 174–186

```
176 Вызывает FFrameTimingViewCommands::Register()
178 Объявляет — TSharedPtr<FUICommandList> CommandList = TimingView->GetCommandList();
179 Вызывает ensure(CommandList.IsValid())
181 Вызывает CommandList->MapAction( FFrameTimingViewCommands::Get().ShowHideAllFrameTracks, FExecuteAction::CreateSP(this, &FFrameSharedState::ShowHideAllFrameTracks), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FFrameSharedState::IsAllFrameTracksToggleOn))
```

<a id="sym-978745"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::SetAllFrameTracksToggle

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 190 · function

```
void UE::Insights::TimingProfiler::FFrameSharedState::SetAllFrameTracksToggle(bool bOnOff)
```

AST · строки 190–204

```
192 Записывает в bShowHideAllFrameTracks значение bOnOff
194 Перебор — for (const auto& KV : FrameTracks)
196   Объявляет — FFrameTimingTrack& Track = *KV.Value;
197   Вызывает Track.SetVisibilityFlag(bShowHideAllFrameTracks)
200 Если (TimingView)
202   Вызывает TimingView->HandleTrackVisibilityChanged()
```

<a id="sym-978746"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 210 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FFrameTimingTrack)
```

Границы Ctags · строки 210–222

```
216 Вызывает FTimingEventsTrack::Reset()
218 Вызывает Header.Reset()
219 Вызывает Header.SetCanBeCollapsed(true)
220 Вызывает Header.SetIsCollapsed(true)
221 Вызывает Header.UpdateSize()
```

<a id="sym-978747"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::BuildDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 226 · function

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 226–256

```
228 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
229 Если (Session.IsValid())
231   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
232   Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(*Session.Get());
234   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
236   Объявляет — const TArray64<double>& FrameStartTimes = FramesProvider.GetFrameStartTimes(static_cast<ETraceFrameType>(FrameType));
238   Объявляет — const int64 StartLowerBound = Algo::LowerBound(FrameStartTimes, Viewport.GetStartTime());
239   Объявляет — const uint64 StartIndex = (StartLowerBound > 0) ? StartLowerBound - 1 : 0;
241   Объявляет — const int64 EndLowerBound = Algo::LowerBound(FrameStartTimes, Viewport.GetEndTime());
242   Объявляет — const uint64 EndIndex = EndLowerBound;
244   Объявляет — const uint32 Color = FFrameTrackDrawHelper::GetColor32ByFrameType(FrameType);
246   Вызывает FramesProvider.EnumerateFrames(static_cast<ETraceFrameType>(FrameType), StartIndex, EndIndex, [this, Color, &Builder] (const TraceServices::FFrame& Frame) { constexpr uint32 Depth = 0; const FString FrameName = GetShortFrameName(Frame.Index); const uint64 IndexAsFrameType = Frame.Index; Builder.AddEvent(Frame.StartTime, Frame.EndTime, Depth, *FrameName, IndexAsFrameType, Color); })
```

<a id="sym-978748"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::BuildDrawState::__anon3b4519840102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 249 · function

```
UE::Insights::TimingProfiler::FFrameTimingTrack::BuildDrawState::__anon3b4519840102(const TraceServices::FFrame& Frame)
```

Лямбда AST · строки 249–254

```
247 Захват лямбды — [this, Color, &Builder]
250 Объявляет — constexpr uint32 Depth = 0;
251 Объявляет — const FString FrameName = GetShortFrameName(Frame.Index);
252 Объявляет — const uint64 IndexAsFrameType = Frame.Index;
253 Вызывает Builder.AddEvent(Frame.StartTime, Frame.EndTime, Depth, *FrameName, IndexAsFrameType, Color)
```

<a id="sym-978749"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::BuildFilteredDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 260 · function

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 260–300

```
262 Объявляет — const TSharedPtr<ITimingEventFilter> EventFilterPtr = Context.GetEventFilter();
263 Если (EventFilterPtr.IsValid() && EventFilterPtr->FilterTrack(*this))
265   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
266   Если (Session.IsValid())
268     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
269     Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(*Session.Get());
271     Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
273     Объявляет — const TArray64<double>& FrameStartTimes = FramesProvider.GetFrameStartTimes(static_cast<ETraceFrameType>(FrameType));
275     Объявляет — const int64 StartLowerBound = Algo::LowerBound(FrameStartTimes, Viewport.GetStartTime());
276     Объявляет — const uint64 StartIndex = (StartLowerBound > 0) ? StartLowerBound - 1 : 0;
278     Объявляет — const int64 EndLowerBound = Algo::LowerBound(FrameStartTimes, Viewport.GetEndTime());
279     Объявляет — const uint64 EndIndex = EndLowerBound;
281     Объявляет — const uint32 Color = FFrameTrackDrawHelper::GetColor32ByFrameType(FrameType);
283     Вызывает FramesProvider.EnumerateFrames(static_cast<ETraceFrameType>(FrameType), StartIndex, EndIndex, [this, Color, &Builder, &EventFilterPtr] (const TraceServices::FFrame& Frame) { constexpr uint32 Depth = 0; const uint64 IndexAsEventType = Frame.Index; FTimingEvent TimingEvent(SharedThis(this), Frame.StartTime, Frame.EndTime, Depth, IndexAsEventType); if (EventFilterPtr->FilterEvent(TimingEvent)) { const FString FrameName = GetShortFrameName(Frame.Index); Builder.AddEvent(Frame.StartTime, Frame.EndTime, Depth, *FrameName, IndexAsEventType, Color); } })
```

<a id="sym-978750"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::BuildFilteredDrawState::__anon3b4519840202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 286 · function

```
UE::Insights::TimingProfiler::FFrameTimingTrack::BuildFilteredDrawState::__anon3b4519840202(const TraceServices::FFrame& Frame)
```

Лямбда AST · строки 286–297

```
284 Захват лямбды — [this, Color, &Builder, &EventFilterPtr]
287 Объявляет — constexpr uint32 Depth = 0;
288 Объявляет — const uint64 IndexAsEventType = Frame.Index;
290 Объявляет — FTimingEvent TimingEvent(SharedThis(this), Frame.StartTime, Frame.EndTime, Depth, IndexAsEventType);
292 Если (EventFilterPtr->FilterEvent(TimingEvent))
294   Объявляет — const FString FrameName = GetShortFrameName(Frame.Index);
295   Вызывает Builder.AddEvent(Frame.StartTime, Frame.EndTime, Depth, *FrameName, IndexAsEventType, Color)
```

<a id="sym-978751"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 304 · function

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::Update(const ITimingTrackUpdateContext & Context)
```

AST · строки 304–311

```
306 Вызывает FTimingEventsTrack::Update(Context)
308 Вызывает Header.SetFontScale(Context.GetGeometry().Scale)
309 Вызывает Header.UpdateSize()
310 Вызывает Header.Update(Context)
```

<a id="sym-978752"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::PostUpdate

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 315 · function

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 315–320

```
317 Вызывает FTimingEventsTrack::PostUpdate(Context)
319 Вызывает Header.PostUpdate(Context)
```

<a id="sym-978753"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::Draw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 324 · function

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 324–332

```
326 Если (GetHeight() > 0)
328   Вызывает DrawEvents(Context, 1.0f)
330   Вызывает Header.Draw(Context)
```

<a id="sym-978754"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 336 · function

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

AST · строки 336–356

```
338 Если (!Header.IsCollapsed())
340   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
341   Вызывает DrawMarkers(Context, Viewport.GetPosY(), Viewport.GetHeight())
344 Объявляет — const TSharedPtr<const ITimingEvent> SelectedEventPtr = Context.GetSelectedEvent();
345 Если (SelectedEventPtr.IsValid() && SelectedEventPtr->CheckTrack(this) && SelectedEventPtr->Is<FTimingEvent>())
349   Объявляет — const FTimingEvent& SelectedEvent = SelectedEventPtr->As<FTimingEvent>();
350   Объявляет — const ITimingViewDrawHelper& Helper = Context.GetHelper();
351   Объявляет — const float FontScale = Context.GetDrawContext().Geometry.Scale;
352   Вызывает DrawSelectedEventInfo(SelectedEvent, Context.GetViewport(), Context.GetDrawContext(), Helper.GetWhiteBrush(), Helper.GetEventFont())
355 Вызывает Header.PostDraw(Context)
```

<a id="sym-978755"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::DrawSelectedEventInfo

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 360 · function

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::DrawSelectedEventInfo(const FTimingEvent & SelectedEvent,const FTimingTrackViewport & Viewport,const FDrawContext & DrawContext,const FSlateBrush * WhiteBrush,const FSlateFontInfo & Font) const
```

AST · строки 360–387

```
362 Вызывает FindFrame(SelectedEvent, [this, &SelectedEvent, &Font, &Viewport, &DrawContext, &WhiteBrush] (double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FFrame& InFoundFrame) { //const double Duration = SelectedEvent.GetDuration(); const double Duration = InFoundFrame.EndTime - InFoundFrame.StartTime; const FString Str = GetCompleteFrameName(InFoundFrame.Index, Duration); const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService(); const float FontScale = DrawContext.Geometry.Scale; const FVector2D Size = FontMeasureService->Measure(Str, Font, FontScale) / FontScale; const float W = static_cast<float>(Size.X); const float H = static_cast<float>(Size.Y); const float X = Viewport.GetWidth() - W - 23.0f; const float Y = Viewport.GetPosY() + Viewport.GetHeight() - H - 18.0f; const FLinearColor BackgroundColor(0.05f, 0.05f, 0.05f, 1.0f); const FLinearColor TextColor(0.7f, 0.7f, 0.7f, 1.0f); DrawContext.DrawBox(X - 8.0f, Y - 2.0f, W + 16.0f, H + 4.0f, WhiteBrush, BackgroundColor); DrawContext.LayerId++; DrawContext.DrawText(X, Y, Str, Font, TextColor); DrawContext.LayerId++; })
```

<a id="sym-978756"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::DrawSelectedEventInfo::__anon3b4519840302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 365 · function

```
UE::Insights::TimingProfiler::FFrameTimingTrack::DrawSelectedEventInfo::__anon3b4519840302(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FFrame& InFoundFrame)
```

Лямбда AST · строки 365–386

```
363 Захват лямбды — [this, &SelectedEvent, &Font, &Viewport, &DrawContext, &WhiteBrush]
367 Объявляет — const double Duration = InFoundFrame.EndTime - InFoundFrame.StartTime;
368 Объявляет — const FString Str = GetCompleteFrameName(InFoundFrame.Index, Duration);
370 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
371 Объявляет — const float FontScale = DrawContext.Geometry.Scale;
372 Объявляет — const FVector2D Size = FontMeasureService->Measure(Str, Font, FontScale) / FontScale;
373 Объявляет — const float W = static_cast<float>(Size.X);
374 Объявляет — const float H = static_cast<float>(Size.Y);
375 Объявляет — const float X = Viewport.GetWidth() - W - 23.0f;
376 Объявляет — const float Y = Viewport.GetPosY() + Viewport.GetHeight() - H - 18.0f;
378 Объявляет — const FLinearColor BackgroundColor(0.05f, 0.05f, 0.05f, 1.0f);
379 Объявляет — const FLinearColor TextColor(0.7f, 0.7f, 0.7f, 1.0f);
381 Вызывает DrawContext.DrawBox(X - 8.0f, Y - 2.0f, W + 16.0f, H + 4.0f, WhiteBrush, BackgroundColor)
382 Операция — DrawContext.LayerId++
384 Вызывает DrawContext.DrawText(X, Y, Str, Font, TextColor)
385 Операция — DrawContext.LayerId++
```

<a id="sym-978757"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::OnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 391 · function

```
FReply UE::Insights::TimingProfiler::FFrameTimingTrack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 391–405

```
393 Объявляет — FReply Reply = FReply::Unhandled();
395 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
397   Если (IsVisible() && IsHeaderHovered())
399     Вызывает ToggleCollapsed()
400     Записывает в Reply значение FReply::Handled()
404 Возвращает Reply
```

<a id="sym-978758"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 409 · function

```
FReply UE::Insights::TimingProfiler::FFrameTimingTrack::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат OnMouseButtonDown с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-978759"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 416 · function

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 416–438

```
418 Если (InTooltipEvent.CheckTrack(this) && InTooltipEvent.Is<FTimingEvent>())
420   Объявляет — const FTimingEvent& TooltipEvent = InTooltipEvent.As<FTimingEvent>();
422   Вызывает FindFrame(TooltipEvent, [this, &InOutTooltip, &TooltipEvent] (double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FFrame& InFoundFrame) { InOutTooltip.ResetContent(); const FString FrameName = GetFrameName(FrameType, InFoundFrame.Index); InOutTooltip.AddTitle(FrameName); //const double Duration = TooltipEvent.GetDuration(); const double Duration = InFoundFrame.EndTime - InFoundFrame.StartTime; InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), FormatTimeAuto(Duration)); InOutTooltip.UpdateLayout(); })
```

<a id="sym-978760"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::InitTooltip::__anon3b4519840402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 425 · function

```
UE::Insights::TimingProfiler::FFrameTimingTrack::InitTooltip::__anon3b4519840402(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FFrame& InFoundFrame)
```

Лямбда AST · строки 425–436

```
423 Захват лямбды — [this, &InOutTooltip, &TooltipEvent]
426 Вызывает InOutTooltip.ResetContent()
428 Объявляет — const FString FrameName = GetFrameName(FrameType, InFoundFrame.Index);
429 Вызывает InOutTooltip.AddTitle(FrameName)
432 Объявляет — const double Duration = InFoundFrame.EndTime - InFoundFrame.StartTime;
433 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), FormatTimeAuto(Duration))
435 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-978761"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::SearchEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 442 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FFrameTimingTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 442–455

```
444 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
446 Вызывает FindFrame(InSearchParameters, [this, &FoundEvent] (double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FFrame& InFoundFrame) { const uint64 IndexAsEventType = InFoundFrame.Index; // storing the frame index as event type FoundEvent = MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth, IndexAsEventType); })
454 Возвращает FoundEvent
```

<a id="sym-978762"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::SearchEvent::__anon3b4519840502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 449 · function

```
UE::Insights::TimingProfiler::FFrameTimingTrack::SearchEvent::__anon3b4519840502(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FFrame& InFoundFrame)
```

Лямбда AST · строки 449–452

```
447 Захват лямбды — [this, &FoundEvent]
450 Объявляет — const uint64 IndexAsEventType = InFoundFrame.Index;
451 Записывает в FoundEvent значение MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth, IndexAsEventType)
```

<a id="sym-978763"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::OnEventSelected

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 459 · function

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::OnEventSelected(const ITimingEvent & InSelectedEvent) const
```

AST · строки 459–466

```
460 Пустое тело функции.
```

<a id="sym-978764"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::OnClipboardCopyEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 470 · function

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::OnClipboardCopyEvent(const ITimingEvent & InSelectedEvent) const
```

AST · строки 470–482

```
472 Если (InSelectedEvent.CheckTrack(this) && InSelectedEvent.Is<FTimingEvent>())
474   Объявляет — const FTimingEvent& TrackEvent = InSelectedEvent.As<FTimingEvent>();
476   Объявляет — const uint64 FrameIndex = TrackEvent.GetType();
477   Объявляет — const FString FrameName = GetFrameName(FrameType, FrameIndex);
480   Вызывает FPlatformApplicationMisc::ClipboardCopy(*FrameName)
```

<a id="sym-978765"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 486 · function

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 486–502

```
488 Вызывает MenuBuilder.BeginSection(TEXT("Misc"))
490 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ContextMenu_ToggleCollapsed", "Collapsed"), LOCTEXT("ContextMenu_ToggleCollapsed_Desc", "Whether the vertical marker lines (the start and the end of each frame) are collapsed or expanded."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FFrameTimingTrack::ToggleCollapsed), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FFrameTimingTrack::IsCollapsed)), NAME_None, EUserInterfaceActionType::ToggleButton )
501 Вызывает MenuBuilder.EndSection()
```

<a id="sym-978766"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::FindFrame

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 506 · function

```
bool UE::Insights::TimingProfiler::FFrameTimingTrack::FindFrame(const FTimingEvent & InTimingEvent,TFunctionRef<void (double,double,uint32,const TraceServices::FFrame &)> InFoundPredicate) const
```

AST · строки 506–518

```
508 Объявляет — auto MatchEvent = [&InTimingEvent](double InStartTime, double InEndTime, uint32 InDepth) { return InDepth == InTimingEvent.GetDepth() && InStartTime == InTimingEvent.GetStartTime() && InEndTime == InTimingEvent.GetEndTime(); };
515 Объявляет — FTimingEventSearchParameters SearchParameters(InTimingEvent.GetStartTime(), InTimingEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch, MatchEvent);
516 Записывает в SearchParameters.SearchHandle значение &InTimingEvent.GetSearchHandle()
517 Возвращает FindFrame(SearchParameters, InFoundPredicate)
```

<a id="sym-978767"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::FindFrame::__anon3b4519840602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 509 · function

```
UE::Insights::TimingProfiler::FFrameTimingTrack::FindFrame::__anon3b4519840602(double InStartTime, double InEndTime, uint32 InDepth)
```

Лямбда AST · строки 509–513

```
508 Захват лямбды — [&InTimingEvent]
510 Возвращает InDepth == InTimingEvent.GetDepth() && InStartTime == InTimingEvent.GetStartTime() && InEndTime == InTimingEvent.GetEndTime()
```

<a id="sym-978768"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::FindFrame

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 522 · function

```
bool UE::Insights::TimingProfiler::FFrameTimingTrack::FindFrame(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const TraceServices::FFrame &)> InFoundPredicate) const
```

AST · строки 522–571

```
524 Возвращает TTimingEventSearch<TraceServices::FFrame>::Search( InParameters, // Search Predicate [this] (TTimingEventSearch<TraceServices::FFrame>::FContext& InContext) { TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession(); if (Session.IsValid()) { TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get()); const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(*Session.Get()); const TArray64<double>& FrameStartTimes = FramesProvider.GetFrameStartTimes(static_cast<ETraceFrameType>(FrameType)); const int64 StartLowerBound = Algo::LowerBound(FrameStartTimes, InContext.GetParameters().StartTime); const uint64 StartIndex = (StartLowerBound > 0) ? StartLowerBound - 1 : 0; const int64 EndLowerBound = Algo::LowerBound(FrameStartTimes, InContext.GetParameters().EndTime); const uint64 EndIndex = EndLowerBound; FramesProvider.EnumerateFrames(static_cast<ETraceFrameType>(FrameType), StartIndex, EndIndex, [&InContext] (const TraceServices::FFrame& Frame) { if (Frame.StartTime < InContext.GetParameters().EndTime && Frame.EndTime > InContext.GetParameters().StartTime) { constexpr uint32 Depth = 0; InContext.Check(Frame.StartTime, Frame.EndTime, Depth, Frame); } }); } }, // No Filter Predicate // Found Predicate InFoundPredicate, // No Payload Matched Predicate // Cache SearchCache )
```

<a id="sym-978769"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::FindFrame::__anon3b4519840702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 531 · function

```
UE::Insights::TimingProfiler::FFrameTimingTrack::FindFrame::__anon3b4519840702(TTimingEventSearch<TraceServices::FFrame>::FContext& InContext)
```

Лямбда AST · строки 531–558

```
529 Захват лямбды — [this]
532 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
533 Если (Session.IsValid())
535   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
536   Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(*Session.Get());
538   Объявляет — const TArray64<double>& FrameStartTimes = FramesProvider.GetFrameStartTimes(static_cast<ETraceFrameType>(FrameType));
540   Объявляет — const int64 StartLowerBound = Algo::LowerBound(FrameStartTimes, InContext.GetParameters().StartTime);
541   Объявляет — const uint64 StartIndex = (StartLowerBound > 0) ? StartLowerBound - 1 : 0;
543   Объявляет — const int64 EndLowerBound = Algo::LowerBound(FrameStartTimes, InContext.GetParameters().EndTime);
544   Объявляет — const uint64 EndIndex = EndLowerBound;
546   Вызывает FramesProvider.EnumerateFrames(static_cast<ETraceFrameType>(FrameType), StartIndex, EndIndex, [&InContext] (const TraceServices::FFrame& Frame) { if (Frame.StartTime < InContext.GetParameters().EndTime && Frame.EndTime > InContext.GetParameters().StartTime) { constexpr uint32 Depth = 0; InContext.Check(Frame.StartTime, Frame.EndTime, Depth, Frame); } })
```

<a id="sym-978770"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::FindFrame::__anon3b4519840702::__anon3b4519840802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 549 · function

```
UE::Insights::TimingProfiler::FFrameTimingTrack::FindFrame::__anon3b4519840702::__anon3b4519840802(const TraceServices::FFrame& Frame)
```

Лямбда AST · строки 549–556

```
547 Захват лямбды — [&InContext]
550 Если (Frame.StartTime < InContext.GetParameters().EndTime && Frame.EndTime > InContext.GetParameters().StartTime)
553   Объявляет — constexpr uint32 Depth = 0;
554   Вызывает InContext.Check(Frame.StartTime, Frame.EndTime, Depth, Frame)
```

<a id="sym-978771"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::GetShortFrameName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 575 · function

```
const FString UE::Insights::TimingProfiler::FFrameTimingTrack::GetShortFrameName(const uint64 InFrameIndex) const
```

AST с фрагментами · строки 575–578

```
577 Возвращает FString::Printf(TEXT("%" UINT64_FMT), InFrameIndex)
```

<a id="sym-978772"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::GetFrameName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 582 · function

```
FString UE::Insights::TimingProfiler::FFrameTimingTrack::GetFrameName(const uint32 FrameType,const uint64 InFrameIndex)
```

AST с фрагментами · строки 582–585

```
584 Возвращает FString::Printf(TEXT("%s Frame %" UINT64_FMT), FFrameTrackDrawHelper::FrameTypeToString(FrameType), InFrameIndex)
```

<a id="sym-978773"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::GetCompleteFrameName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 589 · function

```
const FString UE::Insights::TimingProfiler::FFrameTimingTrack::GetCompleteFrameName(const uint64 InFrameIndex,const double InFrameDuration) const
```

AST с фрагментами · строки 589–592

```
591 Возвращает FString::Printf(TEXT("%s Frame %" UINT64_FMT " (%s)"), FFrameTrackDrawHelper::FrameTypeToString(FrameType), InFrameIndex, *FormatTimeAuto(InFrameDuration))
```

<a id="sym-978774"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::GetFrameTrackName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.cpp, строка 596 · function

```
FString UE::Insights::TimingProfiler::FFrameTimingTrack::GetFrameTrackName(uint32 FrameType)
```

AST · строки 596–599

```
598 Возвращает FString::Printf(TEXT("%s Frames"), FFrameTrackDrawHelper::FrameTypeToString(FrameType))
```

<a id="sym-978775"></a>

## UE::Insights::TimingProfiler::FFrameTimingViewCommands::FFrameTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 35 · prototype

```
UE::Insights::TimingProfiler::FFrameTimingViewCommands::FFrameTimingViewCommands()
```

[Разбор связанной реализации](symbols-0979.md#sym-978735)

<a id="sym-978776"></a>

## UE::Insights::TimingProfiler::FFrameTimingViewCommands::~FFrameTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 36 · prototype

```
UE::Insights::TimingProfiler::FFrameTimingViewCommands::~FFrameTimingViewCommands()
```

[Разбор связанной реализации](symbols-0979.md#sym-978736)

<a id="sym-978777"></a>

## UE::Insights::TimingProfiler::FFrameTimingViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 37 · prototype

```
void UE::Insights::TimingProfiler::FFrameTimingViewCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-978778"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::FFrameSharedState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 48 · function

```
UE::Insights::TimingProfiler::FFrameSharedState::FFrameSharedState(STimingView * InTimingView)
```

AST · строки 48–48

```
48 Инициализирует — : TimingView(InTimingView)
48 Пустое тело функции.
```

<a id="sym-978779"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::~FFrameSharedState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 49 · prototype

```
UE::Insights::TimingProfiler::FFrameSharedState::~FFrameSharedState()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978780"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::GetFrameTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 51 · prototype

```
TSharedPtr<FFrameTimingTrack> UE::Insights::TimingProfiler::FFrameSharedState::GetFrameTrack(uint32 InFrameType)
```

Реализация для этой записи пока не установлена.

<a id="sym-978781"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::IsFrameTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 53 · prototype

```
bool UE::Insights::TimingProfiler::FFrameSharedState::IsFrameTrackVisible(uint32 InFrameType) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978739)

<a id="sym-978782"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 58 · prototype

```
void UE::Insights::TimingProfiler::FFrameSharedState::OnBeginSession(Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0979.md#sym-978740)

<a id="sym-978783"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::OnEndSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 59 · prototype

```
void UE::Insights::TimingProfiler::FFrameSharedState::OnEndSession(Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0979.md#sym-978741)

<a id="sym-978784"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 60 · prototype

```
void UE::Insights::TimingProfiler::FFrameSharedState::Tick(Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0979.md#sym-978742)

<a id="sym-978785"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 61 · prototype

```
void UE::Insights::TimingProfiler::FFrameSharedState::ExtendOtherTracksFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0979.md#sym-978743)

<a id="sym-978786"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::BindCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 65 · prototype

```
void UE::Insights::TimingProfiler::FFrameSharedState::BindCommands()
```

[Разбор связанной реализации](symbols-0979.md#sym-978744)

<a id="sym-978787"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::IsAllFrameTracksToggleOn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 67 · function

```
bool UE::Insights::TimingProfiler::FFrameSharedState::IsAllFrameTracksToggleOn() const
```

AST · строки 67–67

```
67 Возвращает bShowHideAllFrameTracks
```

<a id="sym-978788"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::SetAllFrameTracksToggle

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 68 · prototype

```
void UE::Insights::TimingProfiler::FFrameSharedState::SetAllFrameTracksToggle(bool bOnOff)
```

[Разбор связанной реализации](symbols-0979.md#sym-978745)

<a id="sym-978789"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::ShowAllFrameTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 69 · function

```
void UE::Insights::TimingProfiler::FFrameSharedState::ShowAllFrameTracks()
```

Передаёт управление SetAllFrameTracksToggle с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает SetAllFrameTracksToggle(true)
```

<a id="sym-978790"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::HideAllFrameTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 70 · function

```
void UE::Insights::TimingProfiler::FFrameSharedState::HideAllFrameTracks()
```

Передаёт управление SetAllFrameTracksToggle с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает SetAllFrameTracksToggle(false)
```

<a id="sym-978791"></a>

## UE::Insights::TimingProfiler::FFrameSharedState::ShowHideAllFrameTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 71 · function

```
void UE::Insights::TimingProfiler::FFrameSharedState::ShowHideAllFrameTracks()
```

AST · строки 71–71

```
71 Вызывает SetAllFrameTracksToggle(!IsAllFrameTracksToggleOn())
```

<a id="sym-978792"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::FFrameTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 89 · function

```
UE::Insights::TimingProfiler::FFrameTimingTrack::FFrameTimingTrack(FFrameSharedState & InSharedState,const FString & InName,uint32 InFrameType)
```

AST · строки 89–95

```
90 Инициализирует — : FTimingEventsTrack(InName) , FrameType(InFrameType) , Header(*this)
94 Вызывает Reset()
```

<a id="sym-978793"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::~FFrameTimingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 97 · prototype

```
UE::Insights::TimingProfiler::FFrameTimingTrack::~FFrameTimingTrack()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978794"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::GetFrameType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 101 · function

```
uint32 UE::Insights::TimingProfiler::FFrameTimingTrack::GetFrameType() const
```

AST · строки 101–101

```
101 Возвращает FrameType
```

<a id="sym-978795"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::IsCollapsed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 104 · function

```
bool UE::Insights::TimingProfiler::FFrameTimingTrack::IsCollapsed() const
```

Возвращает результат Header.IsCollapsed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает Header.IsCollapsed()
```

<a id="sym-978796"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::Expand

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 105 · function

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::Expand()
```

Передаёт управление Header.SetIsCollapsed с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 105–105

```
105 Вызывает Header.SetIsCollapsed(false)
```

<a id="sym-978797"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::Collapse

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 106 · function

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::Collapse()
```

Передаёт управление Header.SetIsCollapsed с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 106–106

```
106 Вызывает Header.SetIsCollapsed(true)
```

<a id="sym-978798"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::ToggleCollapsed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 107 · function

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::ToggleCollapsed()
```

Передаёт управление Header.ToggleCollapsed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает Header.ToggleCollapsed()
```

<a id="sym-978799"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::GetShortFrameName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 109 · prototype

```
const FString UE::Insights::TimingProfiler::FFrameTimingTrack::GetShortFrameName(const uint64 FrameIndex) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978771)

<a id="sym-978800"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::GetFrameName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 110 · prototype

```
FString UE::Insights::TimingProfiler::FFrameTimingTrack::GetFrameName(const uint32 FrameType,const uint64 FrameIndex)
```

[Разбор связанной реализации](symbols-0979.md#sym-978772)

<a id="sym-978801"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::GetCompleteFrameName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 111 · prototype

```
const FString UE::Insights::TimingProfiler::FFrameTimingTrack::GetCompleteFrameName(const uint64 FrameIndex,const double FrameDuration) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978773)

<a id="sym-978802"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::GetFrameTrackName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 113 · prototype

```
FString UE::Insights::TimingProfiler::FFrameTimingTrack::GetFrameTrackName(uint32 FrameType)
```

[Разбор связанной реализации](symbols-0979.md#sym-978774)

<a id="sym-978803"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 118 · prototype

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::Reset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 94](symbols-0979.md#sym-978792)

<a id="sym-978804"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::BuildDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 120 · prototype

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978747)

<a id="sym-978805"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::BuildFilteredDrawState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 121 · prototype

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978749)

<a id="sym-978806"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 123 · prototype

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::Update(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978751)

<a id="sym-978807"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::PostUpdate

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 124 · prototype

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0979.md#sym-978752)

<a id="sym-978808"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::Draw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 126 · prototype

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978753)

<a id="sym-978809"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 127 · prototype

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978754)

<a id="sym-978810"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::OnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 129 · prototype

```
FReply UE::Insights::TimingProfiler::FFrameTimingTrack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0979.md#sym-978757)

<a id="sym-978811"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 130 · prototype

```
FReply UE::Insights::TimingProfiler::FFrameTimingTrack::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0979.md#sym-978758)

<a id="sym-978812"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 132 · prototype

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978759)

<a id="sym-978813"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::SearchEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 134 · prototype

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FFrameTimingTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978761)

<a id="sym-978814"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::OnEventSelected

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 136 · prototype

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::OnEventSelected(const ITimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978763)

<a id="sym-978815"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::OnClipboardCopyEvent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 137 · prototype

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::OnClipboardCopyEvent(const ITimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978764)

<a id="sym-978816"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 138 · prototype

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0979.md#sym-978765)

<a id="sym-978817"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::DrawSelectedEventInfo

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 143 · prototype

```
void UE::Insights::TimingProfiler::FFrameTimingTrack::DrawSelectedEventInfo(const FTimingEvent & SelectedEvent,const FTimingTrackViewport & Viewport,const FDrawContext & DrawContext,const FSlateBrush * WhiteBrush,const FSlateFontInfo & Font) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978755)

<a id="sym-978818"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::FindFrame

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 145 · prototype

```
bool UE::Insights::TimingProfiler::FFrameTimingTrack::FindFrame(const FTimingEvent & InTimingEvent,TFunctionRef<void (double,double,uint32,const TraceServices::FFrame &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978766)

<a id="sym-978819"></a>

## UE::Insights::TimingProfiler::FFrameTimingTrack::FindFrame

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTimingTrack.h, строка 146 · prototype

```
bool UE::Insights::TimingProfiler::FFrameTimingTrack::FindFrame(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const TraceServices::FFrame &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978768)

<a id="sym-978820"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.cpp, строка 33 · function

```
FFrameTrackSeries UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FTimerFrameStatsTrackSeries)
```

Границы Ctags · строки 33–54

```
46 Записывает в SampleW значение Viewport.GetSampleWidth()
47 Записывает в FramesPerSample значение Viewport.GetNumFramesPerSample()
48 Записывает в NumSamples значение FMath::Max(0, FMath::CeilToInt(Viewport.GetWidth() / SampleW))
49 Записывает в FirstFrameIndex значение Viewport.GetFirstFrameIndex()
51 Записывает в Series.NumAggregatedFrames значение 0
52 Вызывает Series.Samples.Reset()
53 Вызывает Series.Samples.AddDefaulted(NumSamples)
```

<a id="sym-978821"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeriesBuilder::AddFrame

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.cpp, строка 58 · function

```
void UE::Insights::TimingProfiler::FFrameTrackSeriesBuilder::AddFrame(const TraceServices::FFrame & Frame)
```

AST · строки 58–89

```
60 Операция — NumAddedFrames++
62 Объявляет — const int32 FrameIndex = IntCastChecked<int32>(Frame.Index);
64 Объявляет — int32 SampleIndex = (FrameIndex - FirstFrameIndex) / FramesPerSample;
65 Если (SampleIndex >= 0 && SampleIndex < NumSamples)
67   Объявляет — FFrameTrackSample& Sample = Series.Samples[SampleIndex];
68   Операция — Sample.NumFrames++
70   Объявляет — double Duration = Frame.EndTime - Frame.StartTime;
71   Обновляет Sample.TotalDuration операцией += с Duration
72   Если (Frame.StartTime < Sample.StartTime)
74     Записывает в Sample.StartTime значение Frame.StartTime
76   Если (Frame.EndTime > Sample.EndTime)
78     Записывает в Sample.EndTime значение Frame.EndTime
80   Если (Duration > Sample.LargestFrameDuration)
82     Записывает в Sample.LargestFrameIndex значение FrameIndex
83     Записывает в Sample.LargestFrameStartTime значение Frame.StartTime
84     Записывает в Sample.LargestFrameDuration значение Duration
87   Операция — Series.NumAggregatedFrames++
```

<a id="sym-978822"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::FFrameTrackDrawHelper

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.cpp, строка 95 · function

```
UE::Insights::TimingProfiler::FFrameTrackDrawHelper::FFrameTrackDrawHelper(const FDrawContext & InDrawContext,const FFrameTrackViewport & InViewport)
```

AST · строки 95–103

```
96 Инициализирует — : DrawContext(InDrawContext) , Viewport(InViewport) , WhiteBrush(FAppStyle::Get().GetBrush("WhiteBrush")) , HoveredFrameBorderBrush(FInsightsStyle::Get().GetBrush("HoveredEventBorder")) , NumFrames(0) , NumDrawSamples(0)
102 Пустое тело функции.
```

<a id="sym-978823"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::DrawBackground

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.cpp, строка 107 · function

```
void UE::Insights::TimingProfiler::FFrameTrackDrawHelper::DrawBackground() const
```

AST · строки 107–120

```
109 Объявляет — const FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
111 Объявляет — const float X0 = 0.0f;
112 Объявляет — const float X1 = ViewportX.GetMinPos() - ViewportX.GetPos();
113 Объявляет — const float X2 = ViewportX.GetMaxPos() - ViewportX.GetPos();
114 Объявляет — const float X3 = FMath::CeilToFloat(Viewport.GetWidth());
116 Объявляет — const float Y = 0.0f;
117 Объявляет — const float H = FMath::CeilToFloat(Viewport.GetHeight());
119 Вызывает FDrawHelpers::DrawBackground(DrawContext, WhiteBrush, X0, X1, X2, X3, Y, H)
```

<a id="sym-978824"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::FrameTypeToString

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.cpp, строка 124 · function

```
const TCHAR * UE::Insights::TimingProfiler::FFrameTrackDrawHelper::FrameTypeToString(int32 FrameType)
```

AST · строки 124–132

```
126 Выбор ветви — switch (FrameType)
128   Ветка TraceFrameType_Game
128     Возвращает TEXT("Game")
129   Ветка TraceFrameType_Rendering
129     Возвращает TEXT("Rendering")
130   Ветка default
130     Возвращает TEXT("Unknown")
```

<a id="sym-978825"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::FrameTypeToText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.cpp, строка 136 · function

```
FText UE::Insights::TimingProfiler::FFrameTrackDrawHelper::FrameTypeToText(int32 FrameType)
```

AST · строки 136–144

```
138 Выбор ветви — switch (FrameType)
140   Ветка TraceFrameType_Game
140     Возвращает LOCTEXT("GameFrame", "Game Frame")
141   Ветка TraceFrameType_Rendering
141     Возвращает LOCTEXT("RenderingFrame", "Rendering Frame")
142   Ветка default
142     Возвращает LOCTEXT("UnknownFrame", "Unknown Frame")
```

<a id="sym-978826"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::GetColor32ByFrameType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.cpp, строка 148 · function

```
uint32 UE::Insights::TimingProfiler::FFrameTrackDrawHelper::GetColor32ByFrameType(int32 FrameType)
```

AST · строки 148–156

```
150 Выбор ветви — switch (FrameType)
152   Ветка TraceFrameType_Game
152     Возвращает 0xFF5555FF
153   Ветка TraceFrameType_Rendering
153     Возвращает 0xFFFF5555
154   Ветка default
154     Возвращает 0xFF666666
```

<a id="sym-978827"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::GetColorByFrameType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.cpp, строка 160 · function

```
FLinearColor UE::Insights::TimingProfiler::FFrameTrackDrawHelper::GetColorByFrameType(int32 FrameType)
```

AST · строки 160–169

```
162 Объявляет — constexpr float Alpha = 0.9f;
163 Выбор ветви — switch (FrameType)
165   Ветка TraceFrameType_Game
165     Возвращает FLinearColor(0.75f, 1.0f, 1.0f, Alpha)
166   Ветка TraceFrameType_Rendering
166     Возвращает FLinearColor(1.0f, 0.75f, 0.75f, Alpha)
167   Ветка default
167     Возвращает FLinearColor(1.0f, 1.0f, 1.0f, Alpha)
```

<a id="sym-978828"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::DrawCached

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.cpp, строка 173 · function

```
void UE::Insights::TimingProfiler::FFrameTrackDrawHelper::DrawCached(const FFrameTrackSeries & Series) const
```

AST · строки 173–255

```
175 Если (Series.GetNumAggregatedFrames() == 0)
177   Завершает вызов без значения
180 Обновляет NumFrames операцией += с Series.GetNumAggregatedFrames()
182 Объявляет — FLinearColor SeriesColor = Series.GetColor();
184 Объявляет — const float SampleW = Viewport.GetSampleWidth();
185 Объявляет — const int32 NumSamples = Series.GetNumSamples();
187 Объявляет — const FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
189 Объявляет — const float ViewHeight = FMath::RoundToFloat(Viewport.GetHeight());
190 Объявляет — const float BaselineY = FMath::RoundToFloat(ViewportY.GetOffsetForValue(0.0));
192 Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; SampleIndex++)
194   Объявляет — const FFrameTrackSample& Sample = Series.GetSample(SampleIndex);
195   Если (Sample.NumFrames == 0)
197     Переходит к следующей итерации — continue;
200   Операция — NumDrawSamples++
202   Объявляет — const float X = static_cast<float>(SampleIndex) * SampleW;
203   Объявляет — float ValueY;
205   Объявляет — FLinearColor ColorFill = SeriesColor;
207   Если (Sample.LargestFrameDuration == std::numeric_limits<double>::infinity())
209     Записывает в ValueY значение ViewHeight
210     Записывает в ColorFill.R значение 0.0f
211     Записывает в ColorFill.G значение 0.0f
212     Записывает в ColorFill.B значение 0.0f
214   Иначе
216     Записывает в ValueY значение FMath::RoundToFloat(ViewportY.GetOffsetForValue(Sample.LargestFrameDuration))
217     Если (Sample.LargestFrameDuration > UpperThresholdTime)
219       Обновляет ColorFill.G операцией *= с 0.5f
220       Обновляет ColorFill.B операцией *= с 0.5f
222     Иначе
222       Если (Sample.LargestFrameDuration > LowerThresholdTime)
224         Обновляет ColorFill.B операцией *= с 0.5f
228   Если (ValueY > BaselineY + ViewHeight)
230     Записывает в ValueY значение BaselineY + ViewHeight
233   Объявляет — const float H = ValueY - BaselineY;
234   Объявляет — const float Y = ViewHeight - H;
236   Объявляет — const FLinearColor ColorBorder(ColorFill.R * 0.75f, ColorFill.G * 0.75f, ColorFill.B * 0.75f, 1.0);
238   Если (SampleW > 2.0f)
240     Вызывает DrawContext.DrawBox(X + 1.0f, Y + 1.0f, SampleW - 2.0f, H - 2.0f, WhiteBrush, ColorFill)
243     Вызывает DrawContext.DrawBox(X, Y, 1.0, H, WhiteBrush, ColorBorder)
244     Вызывает DrawContext.DrawBox(X + SampleW - 1.0f, Y, 1.0, H, WhiteBrush, ColorBorder)
245     Вызывает DrawContext.DrawBox(X + 1.0f, Y, SampleW - 2.0f, 1.0f, WhiteBrush, ColorBorder)
246     Вызывает DrawContext.DrawBox(X + 1.0f, Y + H - 1.0f, SampleW - 2.0f, 1.0f, WhiteBrush, ColorBorder)
248   Иначе
250     Вызывает DrawContext.DrawBox(X, Y, SampleW, H, WhiteBrush, ColorBorder)
254 Операция — DrawContext.LayerId++
```

<a id="sym-978829"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::DrawHoveredSample

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.cpp, строка 259 · function

```
void UE::Insights::TimingProfiler::FFrameTrackDrawHelper::DrawHoveredSample(const FFrameTrackSample & Sample) const
```

AST · строки 259–287

```
261 Объявляет — const float SampleW = Viewport.GetSampleWidth();
262 Объявляет — const int32 FramesPerSample = Viewport.GetNumFramesPerSample();
263 Объявляет — const int32 FirstFrameIndex = Viewport.GetFirstFrameIndex();
264 Объявляет — const int32 SampleIndex = (Sample.LargestFrameIndex - FirstFrameIndex) / FramesPerSample;
265 Объявляет — const float X = static_cast<float>(SampleIndex) * SampleW;
267 Объявляет — const FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
269 Объявляет — const float ViewHeight = FMath::RoundToFloat(Viewport.GetHeight());
270 Объявляет — const float BaselineY = FMath::RoundToFloat(ViewportY.GetOffsetForValue(0.0));
272 Объявляет — float ValueY;
273 Если (Sample.LargestFrameDuration == std::numeric_limits<double>::infinity())
275   Записывает в ValueY значение ViewHeight
277 Иначе
279   Записывает в ValueY значение FMath::RoundToFloat(ViewportY.GetOffsetForValue(Sample.LargestFrameDuration))
281 Объявляет — const float H = ValueY - BaselineY;
282 Объявляет — const float Y = ViewHeight - H;
284 Объявляет — const FLinearColor ColorBorder(1.0f, 1.0f, 0.0f, 1.0);
285 Вызывает DrawContext.DrawBox(X - 1.0f, Y - 1.0f, SampleW + 2.0f, H + 2.0f, HoveredFrameBorderBrush, ColorBorder)
286 Операция — DrawContext.LayerId++
```

<a id="sym-978830"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::DrawHighlightedInterval

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.cpp, строка 291 · function

```
void UE::Insights::TimingProfiler::FFrameTrackDrawHelper::DrawHighlightedInterval(const FFrameTrackSeries & Series,const double StartTime,const double EndTime) const
```

AST · строки 291–349

```
293 Объявляет — const int32 NumSamples = Series.GetNumSamples();
296 Объявляет — int32 Index1 = 0;
297 Объявляет — int32 Index2 = NumSamples - 1;
298 Цикл с условием — while (Index1 < NumSamples && Series.GetSample(Index1).EndTime < StartTime)
300   Операция — Index1++
302 Цикл с условием — while (Index2 >= Index1 && Series.GetSample(Index2).StartTime > EndTime)
304   Операция — Index2--
307 Если (Index1 <= Index2)
309   Объявляет — const float SampleW = Viewport.GetSampleWidth();
310   Объявляет — float X1 = static_cast<float>(Index1) * SampleW;
311   Объявляет — float X2 = static_cast<float>(Index2 + 1) * SampleW;
313   Объявляет — constexpr float Y1 = 0.0f;
314   Объявляет — const float Y2 = Viewport.GetHeight();
315   Объявляет — constexpr float D = 2.0f;
316   Объявляет — constexpr float H = 10.0f;
318   Объявляет — const FLinearColor Color(1.0f, 1.0f, 1.0f, 1.0f);
320   Если (X1 >= 0.0f && X1 < Viewport.GetWidth() - 2.0f)
323     Вызывает DrawContext.DrawBox(X1 - D, Y1, D, H, WhiteBrush, Color)
324     Вызывает DrawContext.DrawBox(X1 - D, Y2 - H, D, H, WhiteBrush, Color)
327   Если (X2 >= -2.0f && X2 < Viewport.GetWidth())
330     Вызывает DrawContext.DrawBox(X2, Y1, D, H, WhiteBrush, Color)
331     Вызывает DrawContext.DrawBox(X2, Y2 - H, D, H, WhiteBrush, Color)
334   Если (X1 < 0)
336     Записывает в X1 значение 0.0f
338   Если (X2 > Viewport.GetWidth())
340     Записывает в X2 значение Viewport.GetWidth()
342   Если (X1 < X2)
345     Вызывает DrawContext.DrawBox(X1, Y1, X2 - X1, D, WhiteBrush, Color)
346     Вызывает DrawContext.DrawBox(X1, Y2 - D, X2 - X1, D, WhiteBrush, Color)
```

<a id="sym-978831"></a>

## UE::Insights::TimingProfiler::FFrameTrackSample::FFrameTrackSample

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 43 · function

```
UE::Insights::TimingProfiler::FFrameTrackSample::FFrameTrackSample()
```

AST · строки 43–51

```
44 Инициализирует — : NumFrames(0) , TotalDuration(0.0) , StartTime(DBL_MAX) , EndTime(-DBL_MAX) , LargestFrameIndex(0) , LargestFrameStartTime(0.0) , LargestFrameDuration(0.0)
51 Пустое тело функции.
```

<a id="sym-978832"></a>

## UE::Insights::TimingProfiler::FFrameTrackSample::FFrameTrackSample

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 53 · prototype

```
UE::Insights::TimingProfiler::FFrameTrackSample::FFrameTrackSample(const FFrameTrackSample &)
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978833"></a>

## UE::Insights::TimingProfiler::FFrameTrackSample::operator =

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 54 · prototype

```
FFrameTrackSample & UE::Insights::TimingProfiler::FFrameTrackSample::operator =(const FFrameTrackSample &)
```

Явное объявление · строки 54–54

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-978834"></a>

## UE::Insights::TimingProfiler::FFrameTrackSample::FFrameTrackSample

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 56 · prototype

```
UE::Insights::TimingProfiler::FFrameTrackSample::FFrameTrackSample(FFrameTrackSample &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978835"></a>

## UE::Insights::TimingProfiler::FFrameTrackSample::operator =

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 57 · prototype

```
FFrameTrackSample & UE::Insights::TimingProfiler::FFrameTrackSample::operator =(FFrameTrackSample &&)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-978836"></a>

## UE::Insights::TimingProfiler::FFrameTrackSample::Equals

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 59 · function

```
bool UE::Insights::TimingProfiler::FFrameTrackSample::Equals(const FFrameTrackSample & Other) const
```

AST · строки 59–68

```
61 Возвращает NumFrames == Other.NumFrames && TotalDuration == Other.TotalDuration && StartTime == Other.StartTime && EndTime == Other.EndTime && LargestFrameIndex == Other.LargestFrameIndex && LargestFrameStartTime == Other.LargestFrameStartTime && LargestFrameDuration == Other.LargestFrameDuration
```

<a id="sym-978837"></a>

## UE::Insights::TimingProfiler::FFrameTrackSample::AreEquals

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 70 · function

```
bool UE::Insights::TimingProfiler::FFrameTrackSample::AreEquals(const FFrameTrackSample & A,const FFrameTrackSample & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает A.Equals(B)
```

<a id="sym-978838"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeries::FFrameTrackSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 85 · function

```
UE::Insights::TimingProfiler::FFrameTrackSeries::FFrameTrackSeries(int32 InFrameType)
```

AST · строки 85–91

```
86 Инициализирует — : FrameType(InFrameType) , bIsVisible(true) , NumAggregatedFrames(0) , Samples()
90 Пустое тело функции.
```

<a id="sym-978839"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeries::~FFrameTrackSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 92 · prototype

```
UE::Insights::TimingProfiler::FFrameTrackSeries::~FFrameTrackSeries()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978840"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeries::GetFrameType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 94 · function

```
int32 UE::Insights::TimingProfiler::FFrameTrackSeries::GetFrameType() const
```

AST · строки 94–94

```
94 Возвращает FrameType
```

<a id="sym-978841"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeries::IsVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 96 · function

```
bool UE::Insights::TimingProfiler::FFrameTrackSeries::IsVisible() const
```

AST · строки 96–96

```
96 Возвращает bIsVisible
```

<a id="sym-978842"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeries::SetVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 97 · function

```
void UE::Insights::TimingProfiler::FFrameTrackSeries::SetVisibility(bool bOnOff)
```

Выполняет присваивание bIsVisible из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–97

```
97 Записывает в bIsVisible значение bOnOff
```

<a id="sym-978843"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeries::GetNumAggregatedFrames

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 100 · function

```
int32 UE::Insights::TimingProfiler::FFrameTrackSeries::GetNumAggregatedFrames() const
```

AST · строки 100–100

```
100 Возвращает NumAggregatedFrames
```

<a id="sym-978844"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeries::SetNumAggregatedFrames

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 102 · function

```
void UE::Insights::TimingProfiler::FFrameTrackSeries::SetNumAggregatedFrames(int32 InNumAggregatedFrames)
```

Выполняет присваивание NumAggregatedFrames из InNumAggregatedFrames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в NumAggregatedFrames значение InNumAggregatedFrames
```

<a id="sym-978845"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeries::GetNumSamples

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 105 · function

```
int32 UE::Insights::TimingProfiler::FFrameTrackSeries::GetNumSamples() const
```

Возвращает результат Samples.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает Samples.Num()
```

<a id="sym-978846"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeries::GetSample

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 107 · function

```
FFrameTrackSample & UE::Insights::TimingProfiler::FFrameTrackSeries::GetSample(int32 InIndex)
```

Возвращает результат индексирования Samples значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Samples.

Границы Ctags · строки 107–107

```
107 Возвращает Samples[InIndex]
```

<a id="sym-978847"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeries::GetSample

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 108 · function

```
const FFrameTrackSample & UE::Insights::TimingProfiler::FFrameTrackSeries::GetSample(int32 InIndex) const
```

Возвращает результат индексирования Samples значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Samples.

Границы Ctags · строки 108–108

```
108 Возвращает Samples[InIndex]
```

<a id="sym-978848"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeries::GetSamples

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 110 · function

```
TArray<FFrameTrackSample> & UE::Insights::TimingProfiler::FFrameTrackSeries::GetSamples()
```

Границы Ctags · строки 110–110

```
110 Возвращает Samples
```

<a id="sym-978849"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeries::GetColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 112 · function

```
FLinearColor UE::Insights::TimingProfiler::FFrameTrackSeries::GetColor() const
```

AST · строки 112–112

```
112 Возвращает Color
```

<a id="sym-978850"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeries::SetColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 113 · function

```
void UE::Insights::TimingProfiler::FFrameTrackSeries::SetColor(const FLinearColor & InColor)
```

Выполняет присваивание Color из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–113

```
113 Записывает в Color значение InColor
```

<a id="sym-978851"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeries::GetName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 115 · function

```
FText UE::Insights::TimingProfiler::FFrameTrackSeries::GetName() const
```

AST · строки 115–115

```
115 Возвращает Name
```

<a id="sym-978852"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeries::SetName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 116 · function

```
void UE::Insights::TimingProfiler::FFrameTrackSeries::SetName(const FText & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–116

```
116 Записывает в Name значение InName
```

<a id="sym-978853"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeries::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 118 · function

```
void UE::Insights::TimingProfiler::FFrameTrackSeries::Reset()
```

AST · строки 118–118

```
118 Записывает в NumAggregatedFrames значение 0
118 Вызывает Samples.Reset()
```

<a id="sym-978854"></a>

## UE::Insights::TimingProfiler::FTimerFrameStatsTrackSeries::FTimerFrameStatsTrackSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 140 · function

```
UE::Insights::TimingProfiler::FTimerFrameStatsTrackSeries::FTimerFrameStatsTrackSeries(int32 InFrameType,uint32 InTimerId)
```

AST · строки 140–144

```
141 Инициализирует — : FFrameTrackSeries(InFrameType) , TimerId(InTimerId)
143 Пустое тело функции.
```

<a id="sym-978855"></a>

## UE::Insights::TimingProfiler::FTimerFrameStatsTrackSeries::~FTimerFrameStatsTrackSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 145 · prototype

```
UE::Insights::TimingProfiler::FTimerFrameStatsTrackSeries::~FTimerFrameStatsTrackSeries()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978856"></a>

## UE::Insights::TimingProfiler::FTimerFrameStatsTrackSeries::GetTimerId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 147 · function

```
uint32 UE::Insights::TimingProfiler::FTimerFrameStatsTrackSeries::GetTimerId() const
```

AST · строки 147–147

```
147 Возвращает TimerId
```

<a id="sym-978857"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeriesBuilder::FFrameTrackSeriesBuilder

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 158 · prototype

```
UE::Insights::TimingProfiler::FFrameTrackSeriesBuilder::FFrameTrackSeriesBuilder(FFrameTrackSeries & InSeries,const FFrameTrackViewport & InViewport)
```

Реализация для этой записи пока не установлена.

<a id="sym-978858"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeriesBuilder::FFrameTrackSeriesBuilder

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 163 · prototype

```
UE::Insights::TimingProfiler::FFrameTrackSeriesBuilder::FFrameTrackSeriesBuilder(const FFrameTrackSeriesBuilder &)
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-978859"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeriesBuilder::operator =

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 164 · prototype

```
FFrameTrackSeriesBuilder & UE::Insights::TimingProfiler::FFrameTrackSeriesBuilder::operator =(const FFrameTrackSeriesBuilder &)
```

Явное объявление · строки 164–164

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-978860"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeriesBuilder::AddFrame

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 166 · prototype

```
void UE::Insights::TimingProfiler::FFrameTrackSeriesBuilder::AddFrame(const TraceServices::FFrame & Frame)
```

[Разбор связанной реализации](symbols-0979.md#sym-978821)

<a id="sym-978861"></a>

## UE::Insights::TimingProfiler::FFrameTrackSeriesBuilder::GetNumAddedFrames

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 168 · function

```
int32 UE::Insights::TimingProfiler::FFrameTrackSeriesBuilder::GetNumAddedFrames() const
```

AST · строки 168–168

```
168 Возвращает NumAddedFrames
```

<a id="sym-978862"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::FFrameTrackDrawHelper

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 188 · prototype

```
UE::Insights::TimingProfiler::FFrameTrackDrawHelper::FFrameTrackDrawHelper(const FDrawContext & InDrawContext,const FFrameTrackViewport & InViewport)
```

[Разбор связанной реализации](symbols-0979.md#sym-978822)

<a id="sym-978863"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::FFrameTrackDrawHelper

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 193 · prototype

```
UE::Insights::TimingProfiler::FFrameTrackDrawHelper::FFrameTrackDrawHelper(const FFrameTrackDrawHelper &)
```

Явное объявление · строки 193–193

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-978864"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::operator =

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 194 · prototype

```
FFrameTrackDrawHelper & UE::Insights::TimingProfiler::FFrameTrackDrawHelper::operator =(const FFrameTrackDrawHelper &)
```

Явное объявление · строки 194–194

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-978865"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::SetThresholds

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 196 · function

```
void UE::Insights::TimingProfiler::FFrameTrackDrawHelper::SetThresholds(double InUpperThresholdTime,double InLowerThresholdTime)
```

AST · строки 196–200

```
198 Записывает в UpperThresholdTime значение InUpperThresholdTime
199 Записывает в LowerThresholdTime значение InLowerThresholdTime
```

<a id="sym-978866"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::DrawBackground

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 202 · prototype

```
void UE::Insights::TimingProfiler::FFrameTrackDrawHelper::DrawBackground() const
```

[Разбор связанной реализации](symbols-0979.md#sym-978823)

<a id="sym-978867"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::DrawCached

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 203 · prototype

```
void UE::Insights::TimingProfiler::FFrameTrackDrawHelper::DrawCached(const FFrameTrackSeries & Series) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978828)

<a id="sym-978868"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::DrawHoveredSample

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 204 · prototype

```
void UE::Insights::TimingProfiler::FFrameTrackDrawHelper::DrawHoveredSample(const FFrameTrackSample & Sample) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978829)

<a id="sym-978869"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::DrawHighlightedInterval

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 205 · prototype

```
void UE::Insights::TimingProfiler::FFrameTrackDrawHelper::DrawHighlightedInterval(const FFrameTrackSeries & Series,const double StartTime,const double EndTime) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978830)

<a id="sym-978870"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::FrameTypeToString

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 207 · prototype

```
const TCHAR * UE::Insights::TimingProfiler::FFrameTrackDrawHelper::FrameTypeToString(int32 FrameType)
```

[Разбор связанной реализации](symbols-0979.md#sym-978824)

<a id="sym-978871"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::FrameTypeToText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 208 · prototype

```
FText UE::Insights::TimingProfiler::FFrameTrackDrawHelper::FrameTypeToText(int32 FrameType)
```

[Разбор связанной реализации](symbols-0979.md#sym-978825)

<a id="sym-978872"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::GetColor32ByFrameType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 209 · prototype

```
uint32 UE::Insights::TimingProfiler::FFrameTrackDrawHelper::GetColor32ByFrameType(int32 FrameType)
```

[Разбор связанной реализации](symbols-0979.md#sym-978826)

<a id="sym-978873"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::GetColorByFrameType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 210 · prototype

```
FLinearColor UE::Insights::TimingProfiler::FFrameTrackDrawHelper::GetColorByFrameType(int32 FrameType)
```

[Разбор связанной реализации](symbols-0979.md#sym-978827)

<a id="sym-978874"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::GetNumFrames

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 212 · function

```
int32 UE::Insights::TimingProfiler::FFrameTrackDrawHelper::GetNumFrames() const
```

AST · строки 212–212

```
212 Возвращает NumFrames
```

<a id="sym-978875"></a>

## UE::Insights::TimingProfiler::FFrameTrackDrawHelper::GetNumDrawSamples

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackHelper.h, строка 213 · function

```
int32 UE::Insights::TimingProfiler::FFrameTrackDrawHelper::GetNumDrawSamples() const
```

AST · строки 213–213

```
213 Возвращает NumDrawSamples
```

<a id="sym-978876"></a>

## UE::Insights::TimingProfiler::FFrameTrackViewport::FFrameTrackViewport

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackViewport.h, строка 21 · function

```
UE::Insights::TimingProfiler::FFrameTrackViewport::FFrameTrackViewport()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Reset()
```

<a id="sym-978877"></a>

## UE::Insights::TimingProfiler::FFrameTrackViewport::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackViewport.h, строка 26 · function

```
void UE::Insights::TimingProfiler::FFrameTrackViewport::Reset()
```

AST · строки 26–30

```
28 Вызывает HorizontalAxisViewport.Reset()
29 Вызывает VerticalAxisViewport.Reset()
```

<a id="sym-978878"></a>

## UE::Insights::TimingProfiler::FFrameTrackViewport::GetHorizontalAxisViewport

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackViewport.h, строка 32 · function

```
const FAxisViewportInt32 & UE::Insights::TimingProfiler::FFrameTrackViewport::GetHorizontalAxisViewport() const
```

Границы Ctags · строки 32–32

```
32 Возвращает HorizontalAxisViewport
```

<a id="sym-978879"></a>

## UE::Insights::TimingProfiler::FFrameTrackViewport::GetHorizontalAxisViewport

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackViewport.h, строка 33 · function

```
FAxisViewportInt32 & UE::Insights::TimingProfiler::FFrameTrackViewport::GetHorizontalAxisViewport()
```

Границы Ctags · строки 33–33

```
33 Возвращает HorizontalAxisViewport
```

<a id="sym-978880"></a>

## UE::Insights::TimingProfiler::FFrameTrackViewport::GetVerticalAxisViewport

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackViewport.h, строка 35 · function

```
const FAxisViewportDouble & UE::Insights::TimingProfiler::FFrameTrackViewport::GetVerticalAxisViewport() const
```

Границы Ctags · строки 35–35

```
35 Возвращает VerticalAxisViewport
```

<a id="sym-978881"></a>

## UE::Insights::TimingProfiler::FFrameTrackViewport::GetVerticalAxisViewport

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackViewport.h, строка 36 · function

```
FAxisViewportDouble & UE::Insights::TimingProfiler::FFrameTrackViewport::GetVerticalAxisViewport()
```

Границы Ctags · строки 36–36

```
36 Возвращает VerticalAxisViewport
```

<a id="sym-978882"></a>

## UE::Insights::TimingProfiler::FFrameTrackViewport::GetWidth

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackViewport.h, строка 38 · function

```
float UE::Insights::TimingProfiler::FFrameTrackViewport::GetWidth() const
```

Возвращает результат HorizontalAxisViewport.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает HorizontalAxisViewport.GetSize()
```

<a id="sym-978883"></a>

## UE::Insights::TimingProfiler::FFrameTrackViewport::GetHeight

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackViewport.h, строка 39 · function

```
float UE::Insights::TimingProfiler::FFrameTrackViewport::GetHeight() const
```

Возвращает результат VerticalAxisViewport.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает VerticalAxisViewport.GetSize()
```

<a id="sym-978884"></a>

## UE::Insights::TimingProfiler::FFrameTrackViewport::SetSize

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackViewport.h, строка 41 · function

```
bool UE::Insights::TimingProfiler::FFrameTrackViewport::SetSize(const float InWidth,const float InHeight)
```

AST · строки 41–51

```
43 Объявляет — const bool bWidthChanged = HorizontalAxisViewport.SetSize(InWidth);
44 Объявляет — const bool bHeightChanged = VerticalAxisViewport.SetSize(InHeight);
45 Если (bWidthChanged || bHeightChanged)
47   Вызывает OnSizeChanged()
48   Возвращает true
50 Возвращает false
```

<a id="sym-978885"></a>

## UE::Insights::TimingProfiler::FFrameTrackViewport::GetSampleWidth

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackViewport.h, строка 53 · function

```
float UE::Insights::TimingProfiler::FFrameTrackViewport::GetSampleWidth() const
```

Возвращает результат HorizontalAxisViewport.GetSampleSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает HorizontalAxisViewport.GetSampleSize()
```

<a id="sym-978886"></a>

## UE::Insights::TimingProfiler::FFrameTrackViewport::GetNumFramesPerSample

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackViewport.h, строка 54 · function

```
int32 UE::Insights::TimingProfiler::FFrameTrackViewport::GetNumFramesPerSample() const
```

Возвращает результат HorizontalAxisViewport.GetNumSamplesPerPixel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает HorizontalAxisViewport.GetNumSamplesPerPixel()
```

<a id="sym-978887"></a>

## UE::Insights::TimingProfiler::FFrameTrackViewport::GetFirstFrameIndex

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackViewport.h, строка 55 · function

```
int32 UE::Insights::TimingProfiler::FFrameTrackViewport::GetFirstFrameIndex() const
```

Возвращает результат HorizontalAxisViewport.GetValueAtOffset с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает HorizontalAxisViewport.GetValueAtOffset(0.0f)
```

<a id="sym-978888"></a>

## UE::Insights::TimingProfiler::FFrameTrackViewport::OnSizeChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/FrameTrackViewport.h, строка 58 · function

```
void UE::Insights::TimingProfiler::FFrameTrackViewport::OnSizeChanged()
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-978889"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.cpp, строка 18 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FGpuFenceRelation)
```

Границы Ctags · строки 18–28

```
24 Записывает в SourceTime значение InSourceTime
25 Записывает в SourceQueueId значение InSourceQueueId
26 Записывает в TargetTime значение InTargetTime
27 Записывает в TargetQueueId значение InTargetQueueId
```

<a id="sym-978890"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::Draw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.cpp, строка 32 · function

```
void UE::Insights::TimingProfiler::FGpuFenceRelation::Draw(const FDrawContext & DrawContext,const FTimingTrackViewport & Viewport,const ITimingViewDrawHelper & Helper,const ITimingEventRelation::EDrawFilter Filter)
```

AST · строки 32–203

```
34 Объявляет — int32 LayerId = Helper.GetRelationLayerId();
36 Объявляет — TSharedPtr<const FBaseTimingTrack> SourceTrackShared = SourceTrack.Pin();
37 Объявляет — TSharedPtr<const FBaseTimingTrack> TargetTrackShared = TargetTrack.Pin();
39 Если (!SourceTrackShared.IsValid() || !TargetTrackShared.IsValid())
41   Завершает вызов без значения
44 Если (Filter == ITimingEventRelation::EDrawFilter::BetweenScrollableTracks)
46   Если (SourceTrackShared->GetLocation() != ETimingTrackLocation::Scrollable || TargetTrackShared->GetLocation() != ETimingTrackLocation::Scrollable)
49     Завершает вызов без значения
53 Если (Filter == ITimingEventRelation::EDrawFilter::BetweenDockedTracks)
55   Если (SourceTrackShared->GetLocation() == ETimingTrackLocation::Scrollable && TargetTrackShared->GetLocation() == ETimingTrackLocation::Scrollable)
58     Завершает вызов без значения
61   Записывает в LayerId значение DrawContext.LayerId
64 Объявляет — const int32 OutlineLayerId = LayerId - 1;
66 Объявляет — float X1 = Viewport.TimeToSlateUnitsRounded(SourceTime);
67 Объявляет — float X2 = Viewport.TimeToSlateUnitsRounded(TargetTime);
68 Если (FMath::Max(X1, X2) < 0.0f || FMath::Min(X1, X2) > Viewport.GetWidth())
70   Завершает вызов без значения
73 Если (!SourceTrackShared->IsVisible() && !TargetTrackShared->IsVisible())
75   Завершает вызов без значения
78 Объявляет — const int32 MaxEventDepth = (int32)TimingProfiler::FTimingProfilerManager::Get()->GetEventDepthLimit() - 1;
80 Объявляет — float Y1 = 0.0f;
81 Объявляет — float Y2 = 0.0f;
82 Если (SourceTrackShared->IsVisible())
84   Объявляет — int32 ActualSourceDepth = FMath::Min(SourceDepth, MaxEventDepth);
85   Записывает в Y1 значение SourceTrackShared->GetPosY()
86   Объявляет — float ChildTracksHeight = SourceTrackShared->GetChildTracksTopHeight(Viewport.GetLayout());
87   Если (ActualSourceDepth >= 0)
89     Обновляет Y1 операцией += с Viewport.GetLayout().GetLaneY(ActualSourceDepth) + Viewport.GetLayout().EventH / 2.0f
91   Иначе
91     Если (ChildTracksHeight > 0.0f)
93       Обновляет Y1 операцией -= с Viewport.GetLayout().EventH / 2.0f
95   Обновляет Y1 операцией += с ChildTracksHeight
97 Иначе
99   Записывает в Y1 значение TargetTrackShared->GetPosY()
102 Если (TargetTrackShared->IsVisible())
104   Объявляет — int32 ActualTargetDepth = FMath::Min(TargetDepth, MaxEventDepth);
105   Записывает в Y2 значение TargetTrackShared->GetPosY()
106   Объявляет — float ChildTracksHeight = TargetTrackShared->GetChildTracksTopHeight(Viewport.GetLayout());
107   Если (ActualTargetDepth >= 0)
109     Обновляет Y2 операцией += с Viewport.GetLayout().GetLaneY(ActualTargetDepth) + Viewport.GetLayout().EventH / 2.0f
111   Иначе
111     Если (ChildTracksHeight > 0.0f)
113       Обновляет Y2 операцией -= с Viewport.GetLayout().EventH / 2.0f
115   Обновляет Y2 операцией += с ChildTracksHeight
117 Иначе
119   Записывает в Y2 значение SourceTrackShared->GetPosY()
122 Объявляет — const FVector2D StartPoint = FVector2D(X1, Y1);
123 Объявляет — const FVector2D EndPoint = FVector2D(X2, Y2);
124 Объявляет — const double Distance = FVector2D::Distance(StartPoint, EndPoint);
126 Объявляет — constexpr double LineHeightAtStart = 4.0;
127 Объявляет — constexpr double LineLengthAtStart = 4.0;
128 Объявляет — constexpr double LineLengthAtEnd = 12.0;
130 Объявляет — const FVector2D StartDir(FMath::Max(static_cast<double>(X2 - X1), 4.0 * (LineLengthAtStart + LineLengthAtEnd)), 0.0);
132 Объявляет — constexpr float OutlineThickness = 5.0f;
133 Объявляет — constexpr float LineThickness = 3.0f;
135 Объявляет — constexpr double ArrowDirectionLen = 10.0;
136 Объявляет — constexpr double ArrowRotationAngle = 20.0;
137 Объявляет — FVector2D ArrowDirection(-ArrowDirectionLen, 0.0);
139 Объявляет — auto ToLiniarColorNoAlpha = [](uint32 Value) { const float R = static_cast<float>((Value & 0xFF000000) >> 24) / 255.0f; const float G = static_cast<float>((Value & 0x00FF0000) >> 16) / 255.0f; const float B = static_cast<float>((Value & 0x0000FF00) >> 8) / 255.0f; return FLinearColor(R, G, B); };
147 Объявляет — const FLinearColor OutlineColor(0.0f, 0.0f, 0.0f, 1.0f);
148 Объявляет — const FLinearColor Color = ToLiniarColorNoAlpha(0xFF0000FF);
150 Объявляет — TArray<FVector2D> LinePoints;
151 Вызывает LinePoints.Add(StartPoint + FVector2D(0.0, -LineHeightAtStart / 2.0))
152 Вызывает LinePoints.Add(StartPoint + FVector2D(0.0, +LineHeightAtStart / 2.0))
153 Вызывает DrawContext.DrawLines(OutlineLayerId, 0.0f, 0.0f, LinePoints, OutlineColor, /*bAntialias=*/ true, OutlineThickness)
154 Вызывает DrawContext.DrawLines(LayerId, 0.0f, 0.0f, LinePoints, Color, /*bAntialias=*/ true, LineThickness)
156 Объявляет — constexpr double MinDistance = 1.5 * (LineLengthAtStart + LineLengthAtEnd);
157 Объявляет — constexpr double MaxDistance = 10000.0;
158 Если (Distance > MinDistance && Distance < MaxDistance && !FMath::IsNearlyEqual(StartPoint.Y, EndPoint.Y))
160   Объявляет — FVector2D SplineStart(StartPoint.X + LineLengthAtStart, StartPoint.Y);
161   Объявляет — FVector2D SplineEnd(EndPoint.X - LineLengthAtEnd, EndPoint.Y);
162   Вызывает DrawContext.DrawSpline(OutlineLayerId, 0.0f, 0.0f, SplineStart, StartDir, SplineEnd, StartDir, OutlineThickness, OutlineColor)
163   Вызывает DrawContext.DrawSpline(LayerId, 0.0f, 0.0f, SplineStart, StartDir, SplineEnd, StartDir, LineThickness, Color)
165   Вызывает LinePoints.Empty()
166   Вызывает LinePoints.Add(StartPoint)
167   Вызывает LinePoints.Add(SplineStart)
168   Вызывает DrawContext.DrawLines(OutlineLayerId, 0.0f, 0.0f, LinePoints, OutlineColor, /*bAntialias=*/ true, OutlineThickness)
169   Вызывает DrawContext.DrawLines(LayerId, 0.0f, 0.0f, LinePoints, Color, /*bAntialias=*/ true, LineThickness)
171   Вызывает LinePoints.Empty()
172   Вызывает LinePoints.Add(SplineEnd)
173   Вызывает LinePoints.Add(EndPoint)
174   Вызывает DrawContext.DrawLines(OutlineLayerId, 0.0f, 0.0f, LinePoints, OutlineColor, /*bAntialias=*/ true, OutlineThickness)
175   Вызывает DrawContext.DrawLines(LayerId, 0.0f, 0.0f, LinePoints, Color, /*bAntialias=*/ true, LineThickness)
177 Иначе
179   Вызывает LinePoints.Empty()
180   Вызывает LinePoints.Add(StartPoint)
181   Вызывает LinePoints.Add(EndPoint)
182   Вызывает DrawContext.DrawLines(OutlineLayerId, 0.0f, 0.0f, LinePoints, OutlineColor, /*bAntialias=*/ true, OutlineThickness)
183   Вызывает DrawContext.DrawLines(LayerId, 0.0f, 0.0f, LinePoints, Color, /*bAntialias=*/ true, LineThickness)
185   Записывает в ArrowDirection значение StartPoint - EndPoint
186   Вызывает ArrowDirection.Normalize()
187   Обновляет ArrowDirection операцией *= с ArrowDirectionLen
190 Объявляет — FVector2D ArrowOrigin = EndPoint;
192 Вызывает LinePoints.Empty()
193 Вызывает LinePoints.Add(ArrowOrigin)
194 Вызывает LinePoints.Add(ArrowOrigin + ArrowDirection.GetRotated(-ArrowRotationAngle))
195 Вызывает DrawContext.DrawLines(OutlineLayerId, 0.0f, 0.0f, LinePoints, OutlineColor, /*bAntialias=*/ true, OutlineThickness)
196 Вызывает DrawContext.DrawLines(LayerId, 0.0f, 0.0f, LinePoints, Color, /*bAntialias=*/ true, LineThickness)
198 Вызывает LinePoints.Empty()
199 Вызывает LinePoints.Add(ArrowOrigin)
200 Вызывает LinePoints.Add(ArrowOrigin + ArrowDirection.GetRotated(ArrowRotationAngle))
201 Вызывает DrawContext.DrawLines(OutlineLayerId, 0.0f, 0.0f, LinePoints, OutlineColor, /*bAntialias=*/ true, OutlineThickness)
202 Вызывает DrawContext.DrawLines(LayerId, 0.0f, 0.0f, LinePoints, Color, /*bAntialias=*/ true, LineThickness)
```

<a id="sym-978891"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::Draw::__anondbf8c8270102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.cpp, строка 140 · function

```
UE::Insights::TimingProfiler::FGpuFenceRelation::Draw::__anondbf8c8270102(uint32 Value)
```

Лямбда AST · строки 140–145

```
139 Захват лямбды — []
141 Объявляет — const float R = static_cast<float>((Value & 0xFF000000) >> 24) / 255.0f;
142 Объявляет — const float G = static_cast<float>((Value & 0x00FF0000) >> 16) / 255.0f;
143 Объявляет — const float B = static_cast<float>((Value & 0x0000FF00) >> 8) / 255.0f;
144 Возвращает FLinearColor(R, G, B)
```

<a id="sym-978892"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::FGpuFenceRelation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.h, строка 17 · prototype

```
UE::Insights::TimingProfiler::FGpuFenceRelation::FGpuFenceRelation(double InSourceTime,int32 InSourceQueueId,double InTargetTime,int32 InTargetQueueId)
```

Реализация для этой записи пока не установлена.

<a id="sym-978893"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::~FGpuFenceRelation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.h, строка 18 · prototype

```
UE::Insights::TimingProfiler::FGpuFenceRelation::~FGpuFenceRelation()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978894"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::Draw

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.h, строка 20 · prototype

```
void UE::Insights::TimingProfiler::FGpuFenceRelation::Draw(const FDrawContext & DrawContext,const FTimingTrackViewport & Viewport,const ITimingViewDrawHelper & Helper,const ITimingEventRelation::EDrawFilter Filter)
```

[Разбор связанной реализации](symbols-0979.md#sym-978890)

<a id="sym-978895"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::SetSourceTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.h, строка 22 · function

```
void UE::Insights::TimingProfiler::FGpuFenceRelation::SetSourceTrack(TSharedPtr<const FBaseTimingTrack> InSourceTrack)
```

Выполняет присваивание SourceTrack из InSourceTrack. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–22

```
22 Записывает в SourceTrack значение InSourceTrack
```

<a id="sym-978896"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::GetSourceTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.h, строка 23 · function

```
TSharedPtr<const FBaseTimingTrack> UE::Insights::TimingProfiler::FGpuFenceRelation::GetSourceTrack()
```

Возвращает результат SourceTrack.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает SourceTrack.Pin()
```

<a id="sym-978897"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::SetTargetTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.h, строка 25 · function

```
void UE::Insights::TimingProfiler::FGpuFenceRelation::SetTargetTrack(TSharedPtr<const FBaseTimingTrack> InTargetTrack)
```

Выполняет присваивание TargetTrack из InTargetTrack. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в TargetTrack значение InTargetTrack
```

<a id="sym-978898"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::GetTargetTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.h, строка 26 · function

```
TSharedPtr<const FBaseTimingTrack> UE::Insights::TimingProfiler::FGpuFenceRelation::GetTargetTrack()
```

Возвращает результат TargetTrack.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TargetTrack.Pin()
```

<a id="sym-978899"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::GetSourceTime

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.h, строка 28 · function

```
double UE::Insights::TimingProfiler::FGpuFenceRelation::GetSourceTime()
```

AST · строки 28–28

```
28 Возвращает SourceTime
```

<a id="sym-978900"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::GetSourceQueueId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.h, строка 29 · function

```
int32 UE::Insights::TimingProfiler::FGpuFenceRelation::GetSourceQueueId()
```

AST · строки 29–29

```
29 Возвращает SourceQueueId
```

<a id="sym-978901"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::SetSourceDepth

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.h, строка 30 · function

```
void UE::Insights::TimingProfiler::FGpuFenceRelation::SetSourceDepth(int32 InDepth)
```

Выполняет присваивание SourceDepth из InDepth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в SourceDepth значение InDepth
```

<a id="sym-978902"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::GetSourceDepth

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.h, строка 31 · function

```
int32 UE::Insights::TimingProfiler::FGpuFenceRelation::GetSourceDepth()
```

AST · строки 31–31

```
31 Возвращает SourceDepth
```

<a id="sym-978903"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::GetTargetTime

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.h, строка 33 · function

```
double UE::Insights::TimingProfiler::FGpuFenceRelation::GetTargetTime()
```

AST · строки 33–33

```
33 Возвращает TargetTime
```

<a id="sym-978904"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::GetTargetQueueId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.h, строка 34 · function

```
int32 UE::Insights::TimingProfiler::FGpuFenceRelation::GetTargetQueueId()
```

AST · строки 34–34

```
34 Возвращает TargetQueueId
```

<a id="sym-978905"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::SetTargetDepth

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.h, строка 35 · function

```
void UE::Insights::TimingProfiler::FGpuFenceRelation::SetTargetDepth(int32 InDepth)
```

Выполняет присваивание TargetDepth из InDepth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в TargetDepth значение InDepth
```

<a id="sym-978906"></a>

## UE::Insights::TimingProfiler::FGpuFenceRelation::GetTargetDepth

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/GpuFenceRelation.h, строка 36 · function

```
int32 UE::Insights::TimingProfiler::FGpuFenceRelation::GetTargetDepth()
```

AST · строки 36–36

```
36 Возвращает TargetDepth
```

<a id="sym-978907"></a>

## UE::Insights::TimingProfiler::FStatsAggregationTask::FStatsAggregationTask

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.cpp, строка 20 · function

```
UE::Insights::TimingProfiler::FStatsAggregationTask::FStatsAggregationTask(IStatsAggregationWorker * InWorker,TSharedPtr<TraceServices::FCancellationToken> InCancellationToken)
```

AST · строки 20–25

```
21 Инициализирует — : CancellationToken(InCancellationToken) , Worker(InWorker)
24 Вызывает check(Worker != nullptr)
```

<a id="sym-978908"></a>

## UE::Insights::TimingProfiler::FStatsAggregationTask::~FStatsAggregationTask

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.cpp, строка 27 · function

```
UE::Insights::TimingProfiler::FStatsAggregationTask::~FStatsAggregationTask()
```

AST · строки 27–27

```
27 Операция — delete Worker
```

<a id="sym-978909"></a>

## UE::Insights::TimingProfiler::FStatsAggregationTask::GetWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.cpp, строка 29 · function

```
IStatsAggregationWorker * UE::Insights::TimingProfiler::FStatsAggregationTask::GetWorker()
```

AST · строки 29–29

```
29 Возвращает Worker
```

<a id="sym-978910"></a>

## UE::Insights::TimingProfiler::FStatsAggregationTask::DoWork

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.cpp, строка 31 · function

```
void UE::Insights::TimingProfiler::FStatsAggregationTask::DoWork()
```

Передаёт управление Worker->DoWork с аргументами CancellationToken. Сам вызов записан как отдельная инструкция.

AST · строки 31–31

```
31 Вызывает Worker->DoWork(CancellationToken)
```

<a id="sym-978911"></a>

## UE::Insights::TimingProfiler::FStatsAggregationTask::GetStatId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.cpp, строка 33 · function

```
TStatId UE::Insights::TimingProfiler::FStatsAggregationTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FStatsAggregationTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FStatsAggregationTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-978912"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::FStatsAggregator

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.cpp, строка 47 · function

```
UE::Insights::TimingProfiler::FStatsAggregator::FStatsAggregator(const FString InLogName)
```

AST · строки 47–59

```
48 Инициализирует — : LogName(InLogName) , IntervalStartTime(0.0) , IntervalEndTime(0.0) , AsyncTask(nullptr) , bIsStartRequested(false) , bIsFinished(false) , AllOpsStopwatch() , CurrentOpStopwatch() , OperationCount(0)
58 Записывает в CancellationToken значение MakeShared<TraceServices::FCancellationToken>()
```

<a id="sym-978913"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::~FStatsAggregator

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.cpp, строка 63 · function

```
UE::Insights::TimingProfiler::FStatsAggregator::~FStatsAggregator()
```

Передаёт управление ResetAsyncTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает ResetAsyncTask()
```

<a id="sym-978914"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::ResetAsyncTask

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.cpp, строка 70 · function

```
void UE::Insights::TimingProfiler::FStatsAggregator::ResetAsyncTask()
```

AST · строки 70–84

```
73 Если (AsyncTask)
75   Если (!AsyncTask->Cancel())
77     Вызывает CancellationToken->Cancel()
78     Вызывает AsyncTask->EnsureCompletion()
81   Операция — delete AsyncTask
82   Записывает в AsyncTask значение nullptr
```

<a id="sym-978915"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::Start

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.cpp, строка 88 · function

```
void UE::Insights::TimingProfiler::FStatsAggregator::Start()
```

AST · строки 88–102

```
90 Если (IntervalStartTime < IntervalEndTime)
92   Если (!AsyncTask)
94     Вызывает AllOpsStopwatch.Restart()
95     Записывает в OperationCount значение 0
98   Вызывает UE_LOGF(LogTimingProfiler, Log, "[%ls] Request async aggregation (op %d) [%fs to %fs] (%fs)...", *LogName, OperationCount + 1, IntervalStartTime, IntervalEndTime, IntervalEndTime - IntervalStartTime)
100   Записывает в bIsStartRequested значение true
```

<a id="sym-978916"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::Cancel

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.cpp, строка 106 · function

```
void UE::Insights::TimingProfiler::FStatsAggregator::Cancel()
```

AST · строки 106–113

```
108 Если (AsyncTask)
110   Вызывает UE_LOGF(LogTimingProfiler, Log, "[%ls] Cancel requested for async aggregation (op %d)...", *LogName, OperationCount)
111   Вызывает CancellationToken->Cancel()
```

<a id="sym-978917"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.cpp, строка 117 · function

```
void UE::Insights::TimingProfiler::FStatsAggregator::Tick(TSharedPtr<const TraceServices::IAnalysisSession> InSession,const double InCurrentTime,const float InDeltaTime,TFunctionRef<void ()> OnFinishedCallback)
```

AST · строки 117–186

```
122 Если (AsyncTask && AsyncTask->IsDone())
124   Объявляет — double FinishedDuration = 0.0;
126   Если (!bIsStartRequested && !CancellationToken->ShouldCancel())
128     Объявляет — FStopwatch FinishedStopwatch;
129     Вызывает FinishedStopwatch.Start()
131     Записывает в bIsFinished значение true
132     Вызывает OnFinishedCallback()
133     Записывает в bIsFinished значение false
135     Вызывает FinishedStopwatch.Stop()
136     Записывает в FinishedDuration значение FinishedStopwatch.GetAccumulatedTime()
138     Вызывает AllOpsStopwatch.Stop()
141   Операция — delete AsyncTask
142   Записывает в AsyncTask значение nullptr
144   Вызывает CurrentOpStopwatch.Stop()
145   Объявляет — const double CurrentOpDuration = CurrentOpStopwatch.GetAccumulatedTime();
147   Вызывает AllOpsStopwatch.Update()
148   Объявляет — const double AllOpsDuration = AllOpsStopwatch.GetAccumulatedTime();
150   Вызывает UE_LOGF(LogTimingProfiler, Log, "[%ls] Aggregated stats computed in %.4fs (%.4fs + %.4fs)%ls%ls - total: %.4fs (%d ops)", *LogName, CurrentOpDuration, CurrentOpDuration - FinishedDuration, FinishedDuration, CancellationToken->ShouldCancel() ? TEXT(" - CANCELED") : TEXT(""), bIsStartRequested ? TEXT(" - IGNORED") : TEXT(""), AllOpsDuration, OperationCount)
158 Если (bIsStartRequested)
160   Если (AsyncTask)
162     Если (!CancellationToken->ShouldCancel())
165       Вызывает UE_LOGF(LogTimingProfiler, Log, "[%ls] Cancel previous async aggregation (op %d)...", *LogName, OperationCount)
166       Вызывает CancellationToken->Cancel()
169   Иначе
171     Вызывает CurrentOpStopwatch.Restart()
172     Операция — ++OperationCount
174     Записывает в bIsStartRequested значение false
175     Вызывает CancellationToken->Reset()
177     Вызывает UE_LOGF(LogTimingProfiler, Log, "[%ls] Start async aggregation (op %d)...", *LogName, OperationCount)
179     Объявляет — IStatsAggregationWorker* Worker = CreateWorker(InSession);
180     Вызывает check(Worker)
182     Записывает в AsyncTask значение new FStatsAggregationAsyncTask(Worker, CancellationToken)
183     Вызывает AsyncTask->StartBackgroundTask()
```

<a id="sym-978918"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::GetCurrentOperationName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.cpp, строка 190 · function

```
FText UE::Insights::TimingProfiler::FStatsAggregator::GetCurrentOperationName() const
```

Возвращает результат LOCTEXT с аргументами "OperationName", "Computing aggregated stats". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает LOCTEXT("OperationName", "Computing aggregated stats")
```

<a id="sym-978919"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::GetWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.cpp, строка 197 · function

```
IStatsAggregationWorker * UE::Insights::TimingProfiler::FStatsAggregator::GetWorker() const
```

AST · строки 197–203

```
200 Вызывает check(bIsFinished && AsyncTask && AsyncTask->IsDone())
202 Возвращает AsyncTask->GetTask().GetWorker()
```

<a id="sym-978920"></a>

## UE::Insights::TimingProfiler::IStatsAggregator::Start

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 31 · prototype

```
void UE::Insights::TimingProfiler::IStatsAggregator::Start()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-978921"></a>

## UE::Insights::TimingProfiler::IStatsAggregator::Cancel

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 32 · prototype

```
void UE::Insights::TimingProfiler::IStatsAggregator::Cancel()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-978922"></a>

## UE::Insights::TimingProfiler::IStatsAggregator::IsCancelRequested

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 34 · prototype

```
bool UE::Insights::TimingProfiler::IStatsAggregator::IsCancelRequested() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-978923"></a>

## UE::Insights::TimingProfiler::IStatsAggregationWorker::~IStatsAggregationWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 42 · prototype

```
UE::Insights::TimingProfiler::IStatsAggregationWorker::~IStatsAggregationWorker()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-978924"></a>

## UE::Insights::TimingProfiler::IStatsAggregationWorker::DoWork

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 43 · prototype

```
void UE::Insights::TimingProfiler::IStatsAggregationWorker::DoWork(TSharedPtr<TraceServices::FCancellationToken> CancellationToken)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-978925"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::FStatsAggregator

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 56 · prototype

```
UE::Insights::TimingProfiler::FStatsAggregator::FStatsAggregator(const FString InLogName)
```

[Разбор связанной реализации](symbols-0979.md#sym-978912)

<a id="sym-978926"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::~FStatsAggregator

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 57 · prototype

```
UE::Insights::TimingProfiler::FStatsAggregator::~FStatsAggregator()
```

[Разбор связанной реализации](symbols-0979.md#sym-978913)

<a id="sym-978927"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::GetIntervalStartTime

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 59 · function

```
double UE::Insights::TimingProfiler::FStatsAggregator::GetIntervalStartTime() const
```

AST · строки 59–59

```
59 Возвращает IntervalStartTime
```

<a id="sym-978928"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::GetIntervalEndTime

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 60 · function

```
double UE::Insights::TimingProfiler::FStatsAggregator::GetIntervalEndTime() const
```

AST · строки 60–60

```
60 Возвращает IntervalEndTime
```

<a id="sym-978929"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::IsEmptyTimeInterval

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 61 · function

```
bool UE::Insights::TimingProfiler::FStatsAggregator::IsEmptyTimeInterval() const
```

Результат определяет оператор >= для левого операнда IntervalStartTime и правого операнда IntervalEndTime.

AST · строки 61–61

```
61 Возвращает IntervalStartTime >= IntervalEndTime
```

<a id="sym-978930"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::SetTimeInterval

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 63 · function

```
void UE::Insights::TimingProfiler::FStatsAggregator::SetTimeInterval(double InStartTime,double InEndTime)
```

AST · строки 63–67

```
65 Записывает в IntervalStartTime значение InStartTime
66 Записывает в IntervalEndTime значение InEndTime
```

<a id="sym-978931"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 69 · prototype

```
void UE::Insights::TimingProfiler::FStatsAggregator::Tick(TSharedPtr<const TraceServices::IAnalysisSession> InSession,const double InCurrentTime,const float InDeltaTime,TFunctionRef<void ()> OnFinishedCallback)
```

[Разбор связанной реализации](symbols-0979.md#sym-978917)

<a id="sym-978932"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::Start

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 74 · prototype

```
void UE::Insights::TimingProfiler::FStatsAggregator::Start()
```

[Разбор связанной реализации](symbols-0979.md#sym-978915)

<a id="sym-978933"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::Cancel

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 75 · prototype

```
void UE::Insights::TimingProfiler::FStatsAggregator::Cancel()
```

[Разбор связанной реализации](symbols-0979.md#sym-978916)

<a id="sym-978934"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::IsCancelRequested

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 77 · function

```
bool UE::Insights::TimingProfiler::FStatsAggregator::IsCancelRequested() const
```

Возвращает результат CancellationToken->ShouldCancel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает CancellationToken->ShouldCancel()
```

<a id="sym-978935"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::IsRunning

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 78 · function

```
bool UE::Insights::TimingProfiler::FStatsAggregator::IsRunning() const
```

Результат определяет оператор != для левого операнда AsyncTask и правого операнда nullptr.

AST · строки 78–78

```
78 Возвращает AsyncTask != nullptr
```

<a id="sym-978936"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::GetAllOperationsDuration

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 80 · function

```
double UE::Insights::TimingProfiler::FStatsAggregator::GetAllOperationsDuration()
```

AST · строки 80–80

```
80 Вызывает AllOpsStopwatch.Update()
80 Возвращает AllOpsStopwatch.GetAccumulatedTime()
```

<a id="sym-978937"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::GetCurrentOperationDuration

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 81 · function

```
double UE::Insights::TimingProfiler::FStatsAggregator::GetCurrentOperationDuration()
```

AST · строки 81–81

```
81 Вызывает CurrentOpStopwatch.Update()
81 Возвращает CurrentOpStopwatch.GetAccumulatedTime()
```

<a id="sym-978938"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::GetOperationCount

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 82 · function

```
uint32 UE::Insights::TimingProfiler::FStatsAggregator::GetOperationCount() const
```

AST · строки 82–82

```
82 Возвращает OperationCount
```

<a id="sym-978939"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::GetCurrentOperationName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 84 · prototype

```
FText UE::Insights::TimingProfiler::FStatsAggregator::GetCurrentOperationName() const
```

[Разбор связанной реализации](symbols-0979.md#sym-978918)

<a id="sym-978940"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::CreateWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 89 · prototype

```
IStatsAggregationWorker * UE::Insights::TimingProfiler::FStatsAggregator::CreateWorker(TSharedPtr<const TraceServices::IAnalysisSession> InSession)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-978941"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::IsFinished

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 92 · function

```
bool UE::Insights::TimingProfiler::FStatsAggregator::IsFinished() const
```

AST · строки 92–92

```
92 Возвращает bIsFinished
```

<a id="sym-978942"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::GetWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 95 · prototype

```
IStatsAggregationWorker * UE::Insights::TimingProfiler::FStatsAggregator::GetWorker() const
```

[Разбор связанной реализации](symbols-0979.md#sym-978919)

Комментарий исходника

```
Gets the worker object. It can only be called from OnFinishedCallback.
```

<a id="sym-978943"></a>

## UE::Insights::TimingProfiler::FStatsAggregator::ResetAsyncTask

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsAggregator.h, строка 98 · prototype

```
void UE::Insights::TimingProfiler::FStatsAggregator::ResetAsyncTask()
```

[Разбор связанной реализации](symbols-0979.md#sym-978914)

<a id="sym-978944"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByStatsType::FStatsNodeSortingByStatsType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.cpp, строка 27 · function

```
UE::Insights::TimingProfiler::FStatsNodeSortingByStatsType::FStatsNodeSortingByStatsType(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 27–35

```
28 Инициализирует — : FTableCellValueSorter( FName(TEXT("ByStatsType")), LOCTEXT("Sorting_ByStatsType_Name", "By Type"), LOCTEXT("Sorting_ByStatsType_Title", "Sort By Type"), LOCTEXT("Sorting_ByStatsType_Desc", "Sort by counter type."), InColumnRef)
34 Пустое тело функции.
```

<a id="sym-978945"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByStatsType::Sort

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.cpp, строка 39 · function

```
void UE::Insights::TimingProfiler::FStatsNodeSortingByStatsType::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 39–83

```
41 Если (SortMode == ESortMode::Ascending)
43   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FStatsNode::TypeName); const EStatsNodeType ValueA = reinterpret_cast<FStatsNode*>(A.Get())->GetType(); INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FStatsNode::TypeName); const EStatsNodeType ValueB = reinterpret_cast<FStatsNode*>(B.Get())->GetType(); if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by node type (ascending). return ValueA < ValueB; } })
62 Иначе
64   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FStatsNode::TypeName); const EStatsNodeType ValueA = reinterpret_cast<FStatsNode*>(A.Get())->GetType(); INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FStatsNode::TypeName); const EStatsNodeType ValueB = reinterpret_cast<FStatsNode*>(B.Get())->GetType(); if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by node type (descending). return ValueB < ValueA; } })
```

<a id="sym-978946"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByStatsType::Sort::__anonec7a9c2f0102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.cpp, строка 44 · function

```
bool UE::Insights::TimingProfiler::FStatsNodeSortingByStatsType::Sort::__anonec7a9c2f0102(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 44–60

```
43 Захват лямбды — []
45 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FStatsNode::TypeName)
46 Объявляет — const EStatsNodeType ValueA = reinterpret_cast<FStatsNode*>(A.Get())->GetType();
48 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FStatsNode::TypeName)
49 Объявляет — const EStatsNodeType ValueB = reinterpret_cast<FStatsNode*>(B.Get())->GetType();
51 Если (ValueA == ValueB)
53   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
55 Иначе
58   Возвращает ValueA < ValueB
```

<a id="sym-978947"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByStatsType::Sort::__anonec7a9c2f0202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.cpp, строка 65 · function

```
bool UE::Insights::TimingProfiler::FStatsNodeSortingByStatsType::Sort::__anonec7a9c2f0202(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 65–81

```
64 Захват лямбды — []
66 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FStatsNode::TypeName)
67 Объявляет — const EStatsNodeType ValueA = reinterpret_cast<FStatsNode*>(A.Get())->GetType();
69 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FStatsNode::TypeName)
70 Объявляет — const EStatsNodeType ValueB = reinterpret_cast<FStatsNode*>(B.Get())->GetType();
72 Если (ValueA == ValueB)
74   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
76 Иначе
79   Возвращает ValueB < ValueA
```

<a id="sym-978948"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByDataType::FStatsNodeSortingByDataType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.cpp, строка 89 · function

```
UE::Insights::TimingProfiler::FStatsNodeSortingByDataType::FStatsNodeSortingByDataType(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 89–97

```
90 Инициализирует — : FTableCellValueSorter( FName(TEXT("ByDataType")), LOCTEXT("Sorting_ByDataType_Name", "By Data Type"), LOCTEXT("Sorting_ByDataType_Title", "Sort By Data Type"), LOCTEXT("Sorting_ByDataType_Desc", "Sort by data type of counter values."), InColumnRef)
96 Пустое тело функции.
```

<a id="sym-978949"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByDataType::Sort

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.cpp, строка 101 · function

```
void UE::Insights::TimingProfiler::FStatsNodeSortingByDataType::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 101–145

```
103 Если (SortMode == ESortMode::Ascending)
105   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FStatsNode::TypeName); const EStatsNodeDataType ValueA = reinterpret_cast<FStatsNode*>(A.Get())->GetDataType(); INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FStatsNode::TypeName); const EStatsNodeDataType ValueB = reinterpret_cast<FStatsNode*>(B.Get())->GetDataType(); if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by data type (ascending). return ValueA < ValueB; } })
124 Иначе
126   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FStatsNode::TypeName); const EStatsNodeDataType ValueA = reinterpret_cast<FStatsNode*>(A.Get())->GetDataType(); INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FStatsNode::TypeName); const EStatsNodeDataType ValueB = reinterpret_cast<FStatsNode*>(B.Get())->GetDataType(); if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by data type (descending). return ValueB < ValueA; } })
```

<a id="sym-978950"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByDataType::Sort::__anonec7a9c2f0302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.cpp, строка 106 · function

```
bool UE::Insights::TimingProfiler::FStatsNodeSortingByDataType::Sort::__anonec7a9c2f0302(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 106–122

```
105 Захват лямбды — []
107 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FStatsNode::TypeName)
108 Объявляет — const EStatsNodeDataType ValueA = reinterpret_cast<FStatsNode*>(A.Get())->GetDataType();
110 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FStatsNode::TypeName)
111 Объявляет — const EStatsNodeDataType ValueB = reinterpret_cast<FStatsNode*>(B.Get())->GetDataType();
113 Если (ValueA == ValueB)
115   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
117 Иначе
120   Возвращает ValueA < ValueB
```

<a id="sym-978951"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByDataType::Sort::__anonec7a9c2f0402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.cpp, строка 127 · function

```
bool UE::Insights::TimingProfiler::FStatsNodeSortingByDataType::Sort::__anonec7a9c2f0402(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 127–143

```
126 Захват лямбды — []
128 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FStatsNode::TypeName)
129 Объявляет — const EStatsNodeDataType ValueA = reinterpret_cast<FStatsNode*>(A.Get())->GetDataType();
131 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FStatsNode::TypeName)
132 Объявляет — const EStatsNodeDataType ValueB = reinterpret_cast<FStatsNode*>(B.Get())->GetDataType();
134 Если (ValueA == ValueB)
136   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
138 Иначе
141   Возвращает ValueB < ValueA
```

<a id="sym-978952"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByCount::FStatsNodeSortingByCount

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.cpp, строка 151 · function

```
UE::Insights::TimingProfiler::FStatsNodeSortingByCount::FStatsNodeSortingByCount(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 151–159

```
152 Инициализирует — : FTableCellValueSorter( FName(TEXT("ByCount")), LOCTEXT("Sorting_ByCount_Name", "By Count"), LOCTEXT("Sorting_ByCount_Title", "Sort By Count"), LOCTEXT("Sorting_ByCount_Desc", "Sort by aggregated value count."), InColumnRef)
158 Пустое тело функции.
```

<a id="sym-978953"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByCount::Sort

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.cpp, строка 163 · function

```
void UE::Insights::TimingProfiler::FStatsNodeSortingByCount::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 163–207

```
165 Если (SortMode == ESortMode::Ascending)
167   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FStatsNode::TypeName); const uint64 ValueA = reinterpret_cast<FStatsNode*>(A.Get())->GetAggregatedStats().Count; INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FStatsNode::TypeName); const uint64 ValueB = reinterpret_cast<FStatsNode*>(B.Get())->GetAggregatedStats().Count; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by instance count (ascending). return ValueA < ValueB; } })
186 Иначе
188   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FStatsNode::TypeName); const uint64 ValueA = reinterpret_cast<FStatsNode*>(A.Get())->GetAggregatedStats().Count; INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FStatsNode::TypeName); const uint64 ValueB = reinterpret_cast<FStatsNode*>(B.Get())->GetAggregatedStats().Count; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by instance count (descending). return ValueB < ValueA; } })
```

<a id="sym-978954"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByCount::Sort::__anonec7a9c2f0502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.cpp, строка 168 · function

```
bool UE::Insights::TimingProfiler::FStatsNodeSortingByCount::Sort::__anonec7a9c2f0502(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 168–184

```
167 Захват лямбды — []
169 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FStatsNode::TypeName)
170 Объявляет — const uint64 ValueA = reinterpret_cast<FStatsNode*>(A.Get())->GetAggregatedStats().Count;
172 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FStatsNode::TypeName)
173 Объявляет — const uint64 ValueB = reinterpret_cast<FStatsNode*>(B.Get())->GetAggregatedStats().Count;
175 Если (ValueA == ValueB)
177   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
179 Иначе
182   Возвращает ValueA < ValueB
```

<a id="sym-978955"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByCount::Sort::__anonec7a9c2f0602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.cpp, строка 189 · function

```
bool UE::Insights::TimingProfiler::FStatsNodeSortingByCount::Sort::__anonec7a9c2f0602(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 189–205

```
188 Захват лямбды — []
190 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FStatsNode::TypeName)
191 Объявляет — const uint64 ValueA = reinterpret_cast<FStatsNode*>(A.Get())->GetAggregatedStats().Count;
193 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FStatsNode::TypeName)
194 Объявляет — const uint64 ValueB = reinterpret_cast<FStatsNode*>(B.Get())->GetAggregatedStats().Count;
196 Если (ValueA == ValueB)
198   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
200 Иначе
203   Возвращает ValueB < ValueA
```

<a id="sym-978956"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByStatsType::FStatsNodeSortingByStatsType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.h, строка 25 · prototype

```
UE::Insights::TimingProfiler::FStatsNodeSortingByStatsType::FStatsNodeSortingByStatsType(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0979.md#sym-978944)

<a id="sym-978957"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByStatsType::Sort

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.h, строка 27 · prototype

```
void UE::Insights::TimingProfiler::FStatsNodeSortingByStatsType::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978945)

<a id="sym-978958"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByDataType::FStatsNodeSortingByDataType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.h, строка 35 · prototype

```
UE::Insights::TimingProfiler::FStatsNodeSortingByDataType::FStatsNodeSortingByDataType(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0979.md#sym-978948)

<a id="sym-978959"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByDataType::Sort

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.h, строка 37 · prototype

```
void UE::Insights::TimingProfiler::FStatsNodeSortingByDataType::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978949)

<a id="sym-978960"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByCount::FStatsNodeSortingByCount

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.h, строка 45 · prototype

```
UE::Insights::TimingProfiler::FStatsNodeSortingByCount::FStatsNodeSortingByCount(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0979.md#sym-978952)

<a id="sym-978961"></a>

## UE::Insights::TimingProfiler::FStatsNodeSortingByCount::Sort

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsGroupingAndSorting.h, строка 47 · prototype

```
void UE::Insights::TimingProfiler::FStatsNodeSortingByCount::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978953)

<a id="sym-978962"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 17 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FStatsNode)
```

Границы Ctags · строки 17–37

```
30 Объявляет — const uint32 HashColor = GetCounterId() * 0x2c2c57ed;
31 Записывает в Color.R значение ((HashColor >> 16) & 0xFF) / 255.0f
32 Записывает в Color.G значение ((HashColor >> 8) & 0xFF) / 255.0f
33 Записывает в Color.B значение ((HashColor ) & 0xFF) / 255.0f
34 Записывает в Color.A значение 1.0f
36 Вызывает ResetAggregatedStats()
```

<a id="sym-978963"></a>

## UE::Insights::TimingProfiler::FStatsNode::FStatsNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 41 · function

```
UE::Insights::TimingProfiler::FStatsNode::FStatsNode(const FText & InDisplayName)
```

AST · строки 41–51

```
42 Инициализирует — : FBaseTreeNode(true) , DisplayName(InDisplayName) , CounterId(InvalidCounterId) , Type(EStatsNodeType::Group) , DataType(EStatsNodeDataType::InvalidOrMax) , Color(0.0f, 0.0f, 0.0f, 1.0f) , bIsAddedToGraph(false)
50 Вызывает ResetAggregatedStats()
```

<a id="sym-978964"></a>

## UE::Insights::TimingProfiler::FStatsNode::~FStatsNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 55 · function

```
UE::Insights::TimingProfiler::FStatsNode::~FStatsNode()
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-978965"></a>

## UE::Insights::TimingProfiler::FStatsNode::ResetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 61 · function

```
void UE::Insights::TimingProfiler::FStatsNode::ResetAggregatedStats()
```

Передаёт управление AggregatedStats.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает AggregatedStats.Reset()
```

<a id="sym-978966"></a>

## UE::Insights::TimingProfiler::FStatsNode::SetAggregatedStatsDouble

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 68 · function

```
void UE::Insights::TimingProfiler::FStatsNode::SetAggregatedStatsDouble(uint64 InCount,const TAggregatedStats<double> & InAggregatedStats)
```

AST · строки 68–73

```
70 Записывает в AggregatedStats.Count значение InCount
71 Записывает в AggregatedStats.DoubleStats значение InAggregatedStats
72 Вызывает UpdateAggregatedStatsInt64FromDouble()
```

<a id="sym-978967"></a>

## UE::Insights::TimingProfiler::FStatsNode::SetAggregatedStatsInt64

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 77 · function

```
void UE::Insights::TimingProfiler::FStatsNode::SetAggregatedStatsInt64(uint64 InCount,const TAggregatedStats<int64> & InAggregatedStats)
```

AST · строки 77–82

```
79 Записывает в AggregatedStats.Count значение InCount
80 Записывает в AggregatedStats.Int64Stats значение InAggregatedStats
81 Вызывает UpdateAggregatedStatsDoubleFromInt64()
```

<a id="sym-978968"></a>

## UE::Insights::TimingProfiler::FStatsNode::UpdateAggregatedStatsInt64FromDouble

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 86 · function

```
void UE::Insights::TimingProfiler::FStatsNode::UpdateAggregatedStatsInt64FromDouble()
```

AST · строки 86–98

```
88 Объявляет — TAggregatedStats<int64>& Int64Stats = AggregatedStats.Int64Stats;
89 Объявляет — TAggregatedStats<double>& DoubleStats = AggregatedStats.DoubleStats;
91 Записывает в Int64Stats.Sum значение static_cast<int64>(DoubleStats.Sum)
92 Записывает в Int64Stats.Min значение static_cast<int64>(DoubleStats.Min)
93 Записывает в Int64Stats.Max значение static_cast<int64>(DoubleStats.Max)
94 Записывает в Int64Stats.Average значение static_cast<int64>(DoubleStats.Average)
95 Записывает в Int64Stats.Median значение static_cast<int64>(DoubleStats.Median)
96 Записывает в Int64Stats.LowerQuartile значение static_cast<int64>(DoubleStats.LowerQuartile)
97 Записывает в Int64Stats.UpperQuartile значение static_cast<int64>(DoubleStats.UpperQuartile)
```

<a id="sym-978969"></a>

## UE::Insights::TimingProfiler::FStatsNode::UpdateAggregatedStatsDoubleFromInt64

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 102 · function

```
void UE::Insights::TimingProfiler::FStatsNode::UpdateAggregatedStatsDoubleFromInt64()
```

AST · строки 102–114

```
104 Объявляет — TAggregatedStats<double>& DoubleStats = AggregatedStats.DoubleStats;
105 Объявляет — TAggregatedStats<int64>& Int64Stats = AggregatedStats.Int64Stats;
107 Записывает в DoubleStats.Sum значение static_cast<double>(Int64Stats.Sum)
108 Записывает в DoubleStats.Min значение static_cast<double>(Int64Stats.Min)
109 Записывает в DoubleStats.Max значение static_cast<double>(Int64Stats.Max)
110 Записывает в DoubleStats.Average значение static_cast<double>(Int64Stats.Average)
111 Записывает в DoubleStats.Median значение static_cast<double>(Int64Stats.Median)
112 Записывает в DoubleStats.LowerQuartile значение static_cast<double>(Int64Stats.LowerQuartile)
113 Записывает в DoubleStats.UpperQuartile значение static_cast<double>(Int64Stats.UpperQuartile)
```

<a id="sym-978970"></a>

## UE::Insights::TimingProfiler::FStatsNode::FormatAggregatedStatsValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 145 · function

```
const FText UE::Insights::TimingProfiler::FStatsNode::FormatAggregatedStatsValue(double ValueDbl,int64 ValueInt,bool bForTooltip) const
```

AST · строки 145–267

```
147 Если (AggregatedStats.Count == 0)
149   Возвращает NAText
152 Если (GetDataType() == EStatsNodeDataType::Double)
155   Если (GetMetaGroupName() == FStatsNodeMetaGroupName::Time)
157     Если (bForTooltip)
159       Возвращает FText::FromString(FormatTimeAuto(ValueDbl, 2))
161     Иначе
163       Возвращает FText::FromString(FormatTimeAuto(ValueDbl, 1))
166   Иначе
166     Если (GetMetaGroupName() == FStatsNodeMetaGroupName::Percent)
168       Объявляет — FNumberFormattingOptions FormattingOptions;
169       Записывает в FormattingOptions.MaximumFractionalDigits значение 2
170       Возвращает FText::Format(LOCTEXT("Counter_FractionValueFmt", "{0}"), FText::AsPercent(ValueDbl, &FormattingOptions))
172     Иначе
172       Если (GetMetaGroupName() == FStatsNodeMetaGroupName::Bandwidth)
174         Объявляет — FNumberFormattingOptions FormattingOptions;
175         Записывает в FormattingOptions.MaximumFractionalDigits значение 2
176         Если (ValueInt < 1024)
178           Возвращает FText::Format(LOCTEXT("Counter_BwValueFmt1", "{0} B/s"), FText::AsNumber(ValueDbl, &FormattingOptions))
180         Иначе
183           Возвращает FText::Format(LOCTEXT("Counter_BwValueFmt2", "{0}/s"), FText::AsMemory(ValueInt, &FormattingOptions))
186       Иначе
188         Объявляет — FNumberFormattingOptions FormattingOptions;
189         Записывает в FormattingOptions.MaximumFractionalDigits значение bForTooltip ? 12 : 6
190         Возвращает FText::AsNumber(ValueDbl, &FormattingOptions)
193 Иначе
193   Если (GetDataType() == EStatsNodeDataType::Int64)
196     Если (GetMetaGroupName() == FStatsNodeMetaGroupName::Memory)
198       Если (ValueInt > 0)
200         Если (bForTooltip)
202           Если (ValueInt < 1024)
204             Возвращает FText::Format(LOCTEXT("Counter_MemValueFmt1", "{0} bytes"), FText::AsNumber(ValueInt))
206           Иначе
208             Объявляет — FNumberFormattingOptions FormattingOptions;
209             Записывает в FormattingOptions.MaximumFractionalDigits значение 2
210             Возвращает FText::Format(LOCTEXT("Counter_MemValueFmt2", "{0} ({1} bytes)"), FText::AsMemory(ValueInt, &FormattingOptions), FText::AsNumber(ValueInt))
213         Иначе
215           Объявляет — FNumberFormattingOptions FormattingOptions;
216           Записывает в FormattingOptions.MaximumFractionalDigits значение 1
217           Возвращает FText::AsMemory(ValueInt, &FormattingOptions)
220       Иначе
220         Если (ValueInt == 0)
222           Возвращает FText::FromString(TEXT("0"))
224         Иначе
226           Если (bForTooltip)
228             Если (-ValueInt < 1024)
230               Возвращает FText::Format(LOCTEXT("Counter_NegMemValueFmt1", "-{0} bytes"), FText::AsNumber(-ValueInt))
232             Иначе
234               Объявляет — FNumberFormattingOptions FormattingOptions;
235               Записывает в FormattingOptions.MaximumFractionalDigits значение 2
236               Возвращает FText::Format(LOCTEXT("Counter_NegMemValueFmt2", "-{0} (-{1} bytes)"), FText::AsMemory(-ValueInt, &FormattingOptions), FText::AsNumber(-ValueInt))
239           Иначе
241             Объявляет — FNumberFormattingOptions FormattingOptions;
242             Записывает в FormattingOptions.MaximumFractionalDigits значение 1
243             Возвращает FText::Format(LOCTEXT("Counter_NegMemValueFmt3", "-{0}"), FText::AsMemory(-ValueInt, &FormattingOptions))
247     Иначе
247       Если (GetMetaGroupName() == FStatsNodeMetaGroupName::Bandwidth)
249         Объявляет — FNumberFormattingOptions FormattingOptions;
250         Записывает в FormattingOptions.MaximumFractionalDigits значение 2
251         Если (ValueInt < 1024)
253           Возвращает FText::Format(LOCTEXT("Counter_BwValueFmt1", "{0} B/s"), FText::AsNumber(ValueInt))
255         Иначе
257           Возвращает FText::Format(LOCTEXT("Counter_BwValueFmt2", "{0}/s"), FText::AsMemory(ValueInt, &FormattingOptions))
260       Иначе
262         Возвращает FText::AsNumber(ValueInt)
266 Возвращает NAText
```

<a id="sym-978971"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsSum

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 271 · function

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsSum(bool bForTooltip) const
```

AST · строки 271–279

```
274 Если (GetMetaGroupName() == FStatsNodeMetaGroupName::Bandwidth || GetMetaGroupName() == FStatsNodeMetaGroupName::Percent)
276   Возвращает NAText
278 Возвращает FormatAggregatedStatsValue(AggregatedStats.DoubleStats.Sum, AggregatedStats.Int64Stats.Sum, bForTooltip)
```

<a id="sym-978972"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsMin

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 283 · function

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsMin(bool bForTooltip) const
```

Возвращает результат FormatAggregatedStatsValue с аргументами AggregatedStats.DoubleStats.Min, AggregatedStats.Int64Stats.Min, bForTooltip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает FormatAggregatedStatsValue(AggregatedStats.DoubleStats.Min, AggregatedStats.Int64Stats.Min, bForTooltip)
```

<a id="sym-978973"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsMax

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 290 · function

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsMax(bool bForTooltip) const
```

Возвращает результат FormatAggregatedStatsValue с аргументами AggregatedStats.DoubleStats.Max, AggregatedStats.Int64Stats.Max, bForTooltip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает FormatAggregatedStatsValue(AggregatedStats.DoubleStats.Max, AggregatedStats.Int64Stats.Max, bForTooltip)
```

<a id="sym-978974"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsAverage

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 297 · function

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsAverage(bool bForTooltip) const
```

Возвращает результат FormatAggregatedStatsValue с аргументами AggregatedStats.DoubleStats.Average, AggregatedStats.Int64Stats.Average, bForTooltip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает FormatAggregatedStatsValue(AggregatedStats.DoubleStats.Average, AggregatedStats.Int64Stats.Average, bForTooltip)
```

<a id="sym-978975"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsMedian

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 304 · function

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsMedian(bool bForTooltip) const
```

Возвращает результат FormatAggregatedStatsValue с аргументами AggregatedStats.DoubleStats.Median, AggregatedStats.Int64Stats.Median, bForTooltip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает FormatAggregatedStatsValue(AggregatedStats.DoubleStats.Median, AggregatedStats.Int64Stats.Median, bForTooltip)
```

<a id="sym-978976"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsLowerQuartile

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 311 · function

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsLowerQuartile(bool bForTooltip) const
```

Возвращает результат FormatAggregatedStatsValue с аргументами AggregatedStats.DoubleStats.LowerQuartile, AggregatedStats.Int64Stats.LowerQuartile, bForTooltip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает FormatAggregatedStatsValue(AggregatedStats.DoubleStats.LowerQuartile, AggregatedStats.Int64Stats.LowerQuartile, bForTooltip)
```

<a id="sym-978977"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsUpperQuartile

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 318 · function

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsUpperQuartile(bool bForTooltip) const
```

Возвращает результат FormatAggregatedStatsValue с аргументами AggregatedStats.DoubleStats.UpperQuartile, AggregatedStats.Int64Stats.UpperQuartile, bForTooltip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает FormatAggregatedStatsValue(AggregatedStats.DoubleStats.UpperQuartile, AggregatedStats.Int64Stats.UpperQuartile, bForTooltip)
```

<a id="sym-978978"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsDiff

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.cpp, строка 325 · function

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsDiff(bool bForTooltip) const
```

Возвращает результат FormatAggregatedStatsValue с аргументами AggregatedStats.DoubleStats.Max - AggregatedStats.DoubleStats.Min, AggregatedStats.Int64Stats.Max - AggregatedStats.Int64Stats.Min, bForTooltip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает FormatAggregatedStatsValue(AggregatedStats.DoubleStats.Max - AggregatedStats.DoubleStats.Min, AggregatedStats.Int64Stats.Max - AggregatedStats.Int64Stats.Min, bForTooltip)
```

<a id="sym-978979"></a>

## UE::Insights::TimingProfiler::TAggregatedStats::TAggregatedStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 78 · function

```
UE::Insights::TimingProfiler::TAggregatedStats::TAggregatedStats()
```

AST · строки 78–87

```
79 Инициализирует — : Sum(0) , Min(0) , Max(0) , Average(0) , Median(0) , LowerQuartile(0) , UpperQuartile(0)
86 Пустое тело функции.
```

<a id="sym-978980"></a>

## UE::Insights::TimingProfiler::TAggregatedStats::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 89 · function

```
void UE::Insights::TimingProfiler::TAggregatedStats::Reset()
```

AST · строки 89–98

```
91 Записывает в Sum значение 0
92 Записывает в Min значение 0
93 Записывает в Max значение 0
94 Записывает в Average значение 0
95 Записывает в Median значение 0
96 Записывает в LowerQuartile значение 0
97 Записывает в UpperQuartile значение 0
```

<a id="sym-978981"></a>

## UE::Insights::TimingProfiler::FAggregatedStats::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 107 · function

```
void UE::Insights::TimingProfiler::FAggregatedStats::Reset()
```

AST · строки 107–112

```
109 Записывает в Count значение 0
110 Вызывает DoubleStats.Reset()
111 Вызывает Int64Stats.Reset()
```

<a id="sym-978982"></a>

## UE::Insights::TimingProfiler::FStatsNode::FStatsNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 144 · prototype

```
UE::Insights::TimingProfiler::FStatsNode::FStatsNode(uint32 InCounterId,const FText & InDisplayName,const FName InMetaGroupName,EStatsNodeType InType,EStatsNodeDataType InDataType)
```

Комментарий исходника

```
Initialization constructor for the stats node.
```

<a id="sym-978983"></a>

## UE::Insights::TimingProfiler::FStatsNode::FStatsNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 147 · prototype

```
UE::Insights::TimingProfiler::FStatsNode::FStatsNode(const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0979.md#sym-978963)

Комментарий исходника

```
Initialization constructor for the group node.
```

<a id="sym-978984"></a>

## UE::Insights::TimingProfiler::FStatsNode::~FStatsNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 149 · prototype

```
UE::Insights::TimingProfiler::FStatsNode::~FStatsNode()
```

[Разбор связанной реализации](symbols-0979.md#sym-978964)

<a id="sym-978985"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 151 · function

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetDisplayName() const
```

AST · строки 151–154

```
153 Возвращает DisplayName
```

<a id="sym-978986"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetCounterId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 159 · function

```
uint32 UE::Insights::TimingProfiler::FStatsNode::GetCounterId() const
```

AST · строки 159–162

```
161 Возвращает CounterId
```

<a id="sym-978987"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetMetaGroupName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 167 · function

```
const FName & UE::Insights::TimingProfiler::FStatsNode::GetMetaGroupName() const
```

Границы Ctags · строки 167–170

```
169 Возвращает MetaGroupName
```

<a id="sym-978988"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 175 · function

```
EStatsNodeType UE::Insights::TimingProfiler::FStatsNode::GetType() const
```

AST · строки 175–178

```
177 Возвращает Type
```

<a id="sym-978989"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetDataType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 183 · function

```
const EStatsNodeDataType UE::Insights::TimingProfiler::FStatsNode::GetDataType() const
```

AST · строки 183–186

```
185 Возвращает DataType
```

<a id="sym-978990"></a>

## UE::Insights::TimingProfiler::FStatsNode::SetDataType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 190 · function

```
void UE::Insights::TimingProfiler::FStatsNode::SetDataType(EStatsNodeDataType InDataType)
```

Выполняет присваивание DataType из InDataType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–193

```
192 Записывает в DataType значение InDataType
```

<a id="sym-978991"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 198 · function

```
FLinearColor UE::Insights::TimingProfiler::FStatsNode::GetColor() const
```

AST · строки 198–201

```
200 Возвращает Color
```

<a id="sym-978992"></a>

## UE::Insights::TimingProfiler::FStatsNode::SetColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 203 · function

```
void UE::Insights::TimingProfiler::FStatsNode::SetColor(const FLinearColor & InColor)
```

Выполняет присваивание Color из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–206

```
205 Записывает в Color значение InColor
```

<a id="sym-978993"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetDefaultSortOrder

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 208 · function

```
uint32 UE::Insights::TimingProfiler::FStatsNode::GetDefaultSortOrder() const
```

AST · строки 208–211

```
210 Возвращает CounterId
```

<a id="sym-978994"></a>

## UE::Insights::TimingProfiler::FStatsNode::IsAddedToGraph

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 213 · function

```
bool UE::Insights::TimingProfiler::FStatsNode::IsAddedToGraph() const
```

AST · строки 213–216

```
215 Возвращает bIsAddedToGraph
```

<a id="sym-978995"></a>

## UE::Insights::TimingProfiler::FStatsNode::SetAddedToGraphFlag

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 218 · function

```
void UE::Insights::TimingProfiler::FStatsNode::SetAddedToGraphFlag(bool bOnOff)
```

Выполняет присваивание bIsAddedToGraph из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 218–221

```
220 Записывает в bIsAddedToGraph значение bOnOff
```

<a id="sym-978996"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 226 · function

```
const FAggregatedStats & UE::Insights::TimingProfiler::FStatsNode::GetAggregatedStats() const
```

Границы Ctags · строки 226–226

```
226 Возвращает AggregatedStats
```

<a id="sym-978997"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 227 · function

```
FAggregatedStats & UE::Insights::TimingProfiler::FStatsNode::GetAggregatedStats()
```

Границы Ctags · строки 227–227

```
227 Возвращает AggregatedStats
```

<a id="sym-978998"></a>

## UE::Insights::TimingProfiler::FStatsNode::ResetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 229 · prototype

```
void UE::Insights::TimingProfiler::FStatsNode::ResetAggregatedStats()
```

[Разбор связанной реализации](symbols-0979.md#sym-978965)

<a id="sym-978999"></a>

## UE::Insights::TimingProfiler::FStatsNode::SetAggregatedStatsDouble

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 231 · prototype

```
void UE::Insights::TimingProfiler::FStatsNode::SetAggregatedStatsDouble(uint64 InCount,const TAggregatedStats<double> & InAggregatedStats)
```

[Разбор связанной реализации](symbols-0979.md#sym-978966)

<a id="sym-979000"></a>

## UE::Insights::TimingProfiler::FStatsNode::SetAggregatedStatsInt64

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 232 · prototype

```
void UE::Insights::TimingProfiler::FStatsNode::SetAggregatedStatsInt64(uint64 InCount,const TAggregatedStats<int64> & InAggregatedStats)
```

[Разбор связанной реализации](symbols-0979.md#sym-978967)

