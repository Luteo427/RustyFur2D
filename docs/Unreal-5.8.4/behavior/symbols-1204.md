# Записи 1203001–1204000

[По модулям](README.md) · [Предыдущий том](symbols-1203.md) · [Следующий том](symbols-1205.md)

<a id="sym-1203001"></a>

## WriteVarUIntToArchive

Source/Runtime/Core/Private/Serialization/VarInt.cpp, строка 43 · function

```
void WriteVarUIntToArchive(FArchive & Ar,uint64 Value)
```

AST · строки 43–48

```
45 Объявляет — uint8 Buffer[9];
46 Объявляет — const uint32 Size = WriteVarUInt(Value, Buffer);
47 Вызывает Ar.Serialize(Buffer, Size)
```

<a id="sym-1203002"></a>

## SerializeVarUInt

Source/Runtime/Core/Private/Serialization/VarInt.cpp, строка 50 · function

```
void SerializeVarUInt(FArchive & Ar,uint64 & Value)
```

AST · строки 50–60

```
52 Если (Ar.IsLoading())
54   Записывает в Value значение ReadVarUIntFromArchive(Ar)
56 Иначе
58   Вызывает WriteVarUIntToArchive(Ar, Value)
```

<a id="sym-1203003"></a>

## UE::Stats::FHitchTrackingStatScope::ReportHitch

Source/Runtime/Core/Private/Stats/HitchTrackingStatScope.cpp, строка 13 · function

```
void UE::Stats::FHitchTrackingStatScope::ReportHitch()
```

AST · строки 13–31

```
15 Если (StatString)
17   Объявляет — float Delta = float(FGameThreadHitchHeartBeat::Get().GetCurrentTime() - FGameThreadHitchHeartBeat::Get().GetFrameStartTime()) * 1000.0f;
19   Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
20   Объявляет — const bool isGT = CurrentThreadId == GGameThreadId;
21   Объявляет — const FString& ThreadString = FThreadManager::GetThreadName(CurrentThreadId);
22   Объявляет — FString StackString = StatString;
24   Если (!isGT && (StackString == TEXT("STAT_EventWait") || StackString == TEXT("STAT_FQueuedThread_Run_WaitForWork")))
26     Завершает вызов без значения
29   Вызывает UE_LOGF(LogCore, Error, "Leaving stat scope on hitch (+%8.2fms) [%ls] %ls", Delta, *ThreadString, *StackString)
```

<a id="sym-1203004"></a>

## UE::Stats::Private::FStatIgnoreList::Get

Source/Runtime/Core/Private/Stats/StatIgnoreList.cpp, строка 30 · function

```
FStatIgnoreList & UE::Stats::Private::FStatIgnoreList::Get()
```

Границы Ctags · строки 30–34

```
32 Объявляет — static FStatIgnoreList Instance;
33 Возвращает Instance
```

<a id="sym-1203005"></a>

## UE::Stats::Private::FStatIgnoreList::Initialize

Source/Runtime/Core/Private/Stats/StatIgnoreList.cpp, строка 36 · function

```
void UE::Stats::Private::FStatIgnoreList::Initialize(TMap<uint32,ETaskTag> && InIgnoreMap)
```

AST · строки 36–41

```
38 Вызывает check(!bInitialized)
39 Записывает в IgnoreMap значение MoveTemp(InIgnoreMap)
40 Вызывает bInitialized.store(true, std::memory_order_release)
```

<a id="sym-1203006"></a>

## UE::Stats::Private::FStatIgnoreList::IsStatOrGroupIgnored

Source/Runtime/Core/Private/Stats/StatIgnoreList.cpp, строка 43 · function

```
bool UE::Stats::Private::FStatIgnoreList::IsStatOrGroupIgnored(uint32 StatNameHash,uint32 GroupNameHash)
```

AST · строки 43–66

```
45 Если (bInitialized.load(std::memory_order_acquire))
47   Объявляет — ETaskTag CurrentThread = ETaskTag::ENone;
48   Если (const ETaskTag* IgnoredThreads = IgnoreMap.Find(StatNameHash))
52     Записывает в CurrentThread значение FTaskTagScope::GetCurrentTag()
53     Возвращает ((*IgnoredThreads & CurrentThread) == CurrentThread)
56   Если (GroupNameHash != 0)
58     Если (const ETaskTag* IgnoredThreads = IgnoreMap.Find(GroupNameHash))
60       Записывает в CurrentThread значение CurrentThread == ETaskTag::ENone ? FTaskTagScope::GetCurrentTag() : CurrentThread
61       Возвращает ((*IgnoredThreads & CurrentThread) == CurrentThread)
65 Возвращает false
```

<a id="sym-1203007"></a>

## UE::Stats::InitializeIgnoreList

Source/Runtime/Core/Private/Stats/StatIgnoreList.cpp, строка 77 · function

```
void UE::Stats::InitializeIgnoreList()
```

AST · строки 77–137

```
79 Если (!GConfig)
81   Завершает вызов без значения
84 Объявляет — static constexpr const TCHAR* SectionName = TEXT("Stats.PerThreadIgnoreList");
86 Объявляет — bool bIgnoreListEnabled = false;
87 Вызывает GConfig->GetBool(SectionName, TEXT("IgnoreListEnabled"), bIgnoreListEnabled, GEngineIni)
88 Если (!bIgnoreListEnabled)
90   Завершает вызов без значения
93 Объявляет — const auto ParseIgnoreList = [](const TCHAR* ListName, TMap<uint32, ETaskTag>& OutIgnoreMap) { TArray<FString> IgnoredEntries; if (GConfig->GetArray(SectionName, ListName, IgnoredEntries, GEngineIni) == 0) { return; } TMap<FStringView, ETaskTag> NameToIgnoredThreadsMap; for (FStringView Entry : IgnoredEntries) { FStringView Name, ThreadsString; if (UE::String::SplitFirst(Entry, TEXTVIEW(":"), Name, ThreadsString)) { ETaskTag& IgnoredThreads = NameToIgnoredThreadsMap.FindOrAdd(Name); UE::String::ParseTokens(ThreadsString, TEXTVIEW("|"), [&IgnoredThreads](FStringView ThreadName) { if (const ETaskTag* Tag = Private::NamedThreadMap.Find(ThreadName.TrimStartAndEnd())) { IgnoredThreads |= *Tag; } }); } } for (const TPair<FStringView, ETaskTag>& Pair : NameToIgnoredThreadsMap) { if (Pair.Value != ETaskTag::ENone) { const uint32 Hash = UE::HashStringFNV1a32(Pair.Key); OutIgnoreMap.Add(Hash, Pair.Value); } } };
130 Объявляет — TMap<uint32, ETaskTag> IgnoreMap;
133 Вызывает ParseIgnoreList(TEXT("IgnoredStats"), IgnoreMap)
134 Вызывает ParseIgnoreList(TEXT("IgnoredGroups"), IgnoreMap)
136 Вызывает Private::FStatIgnoreList::Get().Initialize(MoveTemp(IgnoreMap))
```

<a id="sym-1203008"></a>

## UE::Stats::InitializeIgnoreList::__anon4aab37250102

Source/Runtime/Core/Private/Stats/StatIgnoreList.cpp, строка 94 · function

```
UE::Stats::InitializeIgnoreList::__anon4aab37250102(const TCHAR* ListName, TMap<uint32, ETaskTag>& OutIgnoreMap)
```

Лямбда AST · строки 94–128

```
93 Захват лямбды — []
95 Объявляет — TArray<FString> IgnoredEntries;
96 Если (GConfig->GetArray(SectionName, ListName, IgnoredEntries, GEngineIni) == 0)
98   Завершает вызов без значения
101 Объявляет — TMap<FStringView, ETaskTag> NameToIgnoredThreadsMap;
103 Перебор — for (FStringView Entry : IgnoredEntries)
105   Объявляет — FStringView Name, ThreadsString;
106   Если (UE::String::SplitFirst(Entry, TEXTVIEW(":"), Name, ThreadsString))
108     Объявляет — ETaskTag& IgnoredThreads = NameToIgnoredThreadsMap.FindOrAdd(Name);
110     Вызывает UE::String::ParseTokens(ThreadsString, TEXTVIEW("|"), [&IgnoredThreads](FStringView ThreadName) { if (const ETaskTag* Tag = Private::NamedThreadMap.Find(ThreadName.TrimStartAndEnd())) { IgnoredThreads |= *Tag; } })
120 Перебор — for (const TPair<FStringView, ETaskTag>& Pair : NameToIgnoredThreadsMap)
122   Если (Pair.Value != ETaskTag::ENone)
124     Объявляет — const uint32 Hash = UE::HashStringFNV1a32(Pair.Key);
125     Вызывает OutIgnoreMap.Add(Hash, Pair.Value)
```

<a id="sym-1203009"></a>

## UE::Stats::InitializeIgnoreList::__anon4aab37250102::__anon4aab37250202

Source/Runtime/Core/Private/Stats/StatIgnoreList.cpp, строка 111 · function

```
UE::Stats::InitializeIgnoreList::__anon4aab37250102::__anon4aab37250202(FStringView ThreadName)
```

Лямбда AST · строки 111–116

```
110 Захват лямбды — [&IgnoredThreads]
112 Если (const ETaskTag* Tag = Private::NamedThreadMap.Find(ThreadName.TrimStartAndEnd()))
114   Обновляет IgnoredThreads операцией |= с *Tag
```

<a id="sym-1203010"></a>

## UE::Stats::IsStatOrGroupIgnoredOnCurrentThread

Source/Runtime/Core/Private/Stats/StatIgnoreList.cpp, строка 139 · function

```
bool UE::Stats::IsStatOrGroupIgnoredOnCurrentThread(uint32 StatNameHash,uint32 GroupNameHash)
```

AST · строки 139–142

```
141 Возвращает Private::FStatIgnoreList::Get().IsStatOrGroupIgnored(StatNameHash, GroupNameHash)
```

<a id="sym-1203011"></a>

## LexFromString

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 58 · function

```
void LexFromString(EStatCompareBy::Type & OutValue,const TCHAR * Buffer)
```

AST · строки 58–70

```
60 Записывает в OutValue значение EStatCompareBy::Sum
62 Если (FCString::Stricmp(Buffer, TEXT("CallCount")) == 0)
64   Записывает в OutValue значение EStatCompareBy::CallCount
66 Иначе
66   Если (FCString::Stricmp(Buffer, TEXT("Name")) == 0)
68     Записывает в OutValue значение EStatCompareBy::Name
```

<a id="sym-1203012"></a>

## FGroupSort::operator ()

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 77 · function

```
bool FGroupSort::operator ()(FStatMessage const & A,FStatMessage const & B) const
```

AST · строки 77–114

```
79 Объявляет — FName GroupA = A.NameAndInfo.GetGroupName();
80 Объявляет — FName GroupB = B.NameAndInfo.GetGroupName();
82 Если (GroupA == GroupB)
85   Если (A.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle) && !B.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle))
87     Возвращает true
89   Если (!A.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle) && B.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle))
91     Возвращает false
94   Если (A.NameAndInfo.GetFlag(EStatMetaFlags::IsMemory) && !B.NameAndInfo.GetFlag(EStatMetaFlags::IsMemory))
96     Возвращает true
98   Если (!A.NameAndInfo.GetFlag(EStatMetaFlags::IsMemory) && B.NameAndInfo.GetFlag(EStatMetaFlags::IsMemory))
100     Возвращает false
103   Возвращает A.NameAndInfo.GetRawName().GetComparisonIndex() > B.NameAndInfo.GetRawName().GetComparisonIndex()
105 Если (GroupA == NAME_None)
107   Возвращает false
109 Если (GroupB == NAME_None)
111   Возвращает true
113 Возвращает GroupA.GetComparisonIndex() > GroupB.GetComparisonIndex()
```

<a id="sym-1203013"></a>

## FGroupFilter::FGroupFilter

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 125 · function

```
FGroupFilter::FGroupFilter(TSet<FName> const & InEnabledItems,FString InRootFilter,FHUDGroupManager * InHudGroupManager)
```

AST · строки 125–131

```
126 Инициализирует — : EnabledItems(InEnabledItems) , RootFilter(InRootFilter) , HudGroupManager(InHudGroupManager)
130 Записывает в RootValidCount значение RootFilter.IsEmpty() ? 1 : 0
```

<a id="sym-1203014"></a>

## FGroupFilter::Keep

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 133 · function

```
bool FGroupFilter::Keep(FStatMessage const & Item)
```

AST · строки 133–151

```
135 Объявляет — const FName MessageName = Item.NameAndInfo.GetRawName();
137 Если (!RootFilter.IsEmpty())
139   Объявляет — EStatOperation::Type Op = Item.NameAndInfo.GetField<EStatOperation>();
140   Если (Op == EStatOperation::ChildrenStart && IsRoot(MessageName))
142     Операция — RootValidCount++
144   Иначе
144     Если (Op == EStatOperation::ChildrenEnd && IsRoot(MessageName))
146       Операция — RootValidCount--
150 Возвращает EnabledItems.Contains(MessageName) && RootValidCount
```

<a id="sym-1203015"></a>

## FGroupFilter::~FGroupFilter

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 153 · function

```
FGroupFilter::~FGroupFilter()
```

AST · строки 153–156

```
155 Вызывает ensure(RootValidCount >= 0 || RootFilter.IsEmpty())
```

<a id="sym-1203016"></a>

## FGroupFilter::IsRoot

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 158 · prototype

```
bool FGroupFilter::IsRoot(const FName & MessageName) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203050)

<a id="sym-1203017"></a>

## FBudgetData::Process

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 168 · function

```
void FBudgetData::Process()
```

AST · строки 168–178

```
170 Объявляет — FString ChildPrefix("-");
171 Перебор — for (FString& Stat : Stats)
173   Если (Stat.RemoveFromStart(ChildPrefix))
175     Вызывает NonAccumulatingStats.Add(FName(*Stat))
```

<a id="sym-1203018"></a>

## FStatParams::FStatParams

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 188 · function

```
FStatParams::FStatParams(const TCHAR * Cmd=nullptr)
```

AST · строки 188–197

```
189 Инициализирует — : Group( Cmd, TEXT("group="), NAME_None ) , SortBy( Cmd, TEXT("sortby="), EStatCompareBy::Sum ) , Root(Cmd, TEXT("root="), NAME_None) , MaxHistoryFrames( Cmd, TEXT("maxhistoryframes="), 60 ) , MaxHierarchyDepth( Cmd, TEXT("maxdepth="), 4 ) , CullMs( Cmd, TEXT( "ms=" ), 0.2f ) , bReset( FCString::Stristr( Cmd, TEXT("-reset") ) != nullptr ) , bSlowMode( false )
197 Пустое тело функции.
```

<a id="sym-1203019"></a>

## FStatParams::ShouldReset

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 202 · function

```
bool FStatParams::ShouldReset() const
```

AST · строки 202–205

```
204 Возвращает bReset
```

<a id="sym-1203020"></a>

## FStatSlowParams::FStatSlowParams

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 249 · function

```
FStatSlowParams::FStatSlowParams(const TCHAR * Cmd=nullptr)
```

AST · строки 249–258

```
250 Инициализирует — : FStatParams( Cmd )
252 Объявляет — static FName NAME_Slow = "Slow";
253 Записывает в Group значение TParsedValueWithDefault<FName>( nullptr, nullptr, NAME_Slow )
254 Записывает в CullMs значение TParsedValueWithDefault<float>( Cmd, TEXT( "ms=" ), 1.0f )
255 Записывает в MaxHierarchyDepth значение TParsedValueWithDefault<int32>( Cmd, TEXT( "maxdepth=" ), 4 )
256 Записывает в bSlowMode значение true
257 Записывает в bReset значение true
```

<a id="sym-1203021"></a>

## DumpHistoryFrame

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 261 · function

```
void DumpHistoryFrame(FStatsThreadState const & StatsData,int64 TargetFrame,float InDumpCull=0.0f,int32 MaxDepth=MAX_int32,TCHAR const * Filter=NULL)
```

AST с фрагментами · строки 261–334

```
263 Вызывает UE_LOGF(LogStats, Log, "Single Frame %lld ---------------------------------", TargetFrame)
264 Если (InDumpCull == 0.0f)
266   Вызывает UE_LOGF(LogStats, Log, "Full data, use -ms=5, for example to show just the stack data with a 5ms threshhold.")
268 Иначе
270   Вызывает UE_LOGF(LogStats, Log, "Culled to %fms, use -ms=0, for all data and aggregates.", InDumpCull)
273 Вызывает UE_LOGF(LogStats, Log, "Stack ---------------")
274 Объявляет — FRawStatStackNode Stack;
275 Вызывает StatsData.UncondenseStackStats(TargetFrame, Stack)
276 Вызывает Stack.AddSelf()
277 Если (InDumpCull != 0.0f)
279   Вызывает Stack.CullByCycles( int64( InDumpCull / FPlatformTime::ToMilliseconds( 1 ) ) )
281 Вызывает Stack.CullByDepth( MaxDepth )
282 Вызывает Stack.DebugPrint(Filter)
284 Если (InDumpCull == 0.0f)
286   Вызывает UE_LOGF(LogStats, Log, "Inclusive aggregate stack data---------------")
287   Объявляет — TArray<FStatMessage> Stats;
288   Вызывает StatsData.GetInclusiveAggregateStackStats(TargetFrame, Stats)
289   Вызывает Stats.Sort(FGroupSort())
290   Объявляет — FName LastGroup = NAME_None;
291   Цикл — for (int32 Index = 0; Index < Stats.Num(); Index++)
293     Объявляет — FStatMessage const& Meta = Stats[Index];
294     Если (LastGroup != Meta.NameAndInfo.GetGroupName())
296       Записывает в LastGroup значение Meta.NameAndInfo.GetGroupName()
297       Вызывает UE_LOGF(LogStats, Log, "%ls", *LastGroup.ToString())
299     Вызывает UE_LOGF(LogStats, Log, "  %ls", *FStatsUtils::DebugPrint(Meta))
302   Вызывает UE_LOGF(LogStats, Log, "Exclusive aggregate stack data---------------")
303   Вызывает Stats.Empty()
304   Вызывает StatsData.GetExclusiveAggregateStackStats(TargetFrame, Stats)
305   Вызывает Stats.Sort(FGroupSort())
306   Записывает в LastGroup значение NAME_None
307   Цикл — for (int32 Index = 0; Index < Stats.Num(); Index++)
309     Объявляет — FStatMessage const& Meta = Stats[Index];
310     Если (LastGroup != Meta.NameAndInfo.GetGroupName())
312       Записывает в LastGroup значение Meta.NameAndInfo.GetGroupName()
313       Вызывает UE_LOGF(LogStats, Log, "%ls", *LastGroup.ToString())
315     Вызывает UE_LOGF(LogStats, Log, "  %ls", *FStatsUtils::DebugPrint(Meta))
318   Вызывает UE_LOGF(LogStats, Log, "Inclusive aggregate stack data with thread breakdown ---------------")
319   Вызывает Stats.Empty()
320   Объявляет — TMap<FName, TArray<FStatMessage>> ByThread;
321   Вызывает StatsData.GetInclusiveAggregateStackStats(TargetFrame, Stats, nullptr, false, &ByThread)
322   Цикл — for(TMap<FName, TArray<FStatMessage>>::TConstIterator It(ByThread); It; ++It)
324     Объявляет — const FName ShortThreadName = FStatNameAndInfo::GetShortNameFrom(It.Key());
325     Вызывает UE_LOGF(LogStats, Log, "  %ls", *ShortThreadName.ToString())
327     Объявляет — const TArray<FStatMessage>& StatMessages = It.Value();
328     Перебор — for(const FStatMessage& Meta : Stats)
330       Вызывает UE_LOGF(LogStats, Log, "    %ls", *FStatsUtils::DebugPrint(Meta))
```

<a id="sym-1203022"></a>

## DumpNonFrame

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 336 · function

```
void DumpNonFrame(FStatsThreadState const & StatsData,const FName OptionalGroup)
```

AST · строки 336–367

```
338 Если (OptionalGroup == NAME_None)
340   Вызывает UE_LOGF(LogStats, Log, "Full non-frame data ---------------------------------")
342 Иначе
344   Вызывает UE_LOGF(LogStats, Log, "Filtered non-frame data ---------------------------------")
347 Объявляет — TArray<FStatMessage> Stats;
348 Цикл — for (auto It = StatsData.NotClearedEveryFrame.CreateConstIterator(); It; ++It)
350   Если (OptionalGroup == NAME_None || OptionalGroup == It.Value().NameAndInfo.GetGroupName())
352     Вызывает Stats.Add(It.Value())
355 Вызывает Stats.Sort(FGroupSort())
356 Объявляет — FName LastGroup = NAME_None;
357 Цикл — for (int32 Index = 0; Index < Stats.Num(); Index++)
359   Объявляет — FStatMessage const& Meta = Stats[Index];
360   Если (LastGroup != Meta.NameAndInfo.GetGroupName())
362     Записывает в LastGroup значение Meta.NameAndInfo.GetGroupName()
363     Вызывает UE_LOGF(LogStats, Log, "%ls", *LastGroup.ToString())
365   Вызывает UE_LOGF(LogStats, Log, "  %ls", *FStatsUtils::DebugPrint(Meta))
```

<a id="sym-1203023"></a>

## GetHumanReadableCallstack

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 370 · function

```
FString GetHumanReadableCallstack(const TArray<FStatNameAndInfo> & StatsStack)
```

AST · строки 370–406

```
372 Объявляет — FString Result;
374 Цикл — for (int32 Index = StatsStack.Num() - 1; Index >= 0; --Index)
376   Объявляет — const FStatNameAndInfo& NameAndInfo = StatsStack[Index];
378   Объявляет — const FString ShortName = NameAndInfo.GetShortName().GetPlainNameString();
379   Объявляет — FString Desc = NameAndInfo.GetDescription();
380   Вызывает Desc.TrimStartInline()
383   Объявляет — const FName GroupName = NameAndInfo.GetGroupName();
384   Если (GroupName == TEXT( "STATGROUP_Threads" ))
386     Вызывает Desc.Empty()
389   Если (Desc.Len() == 0)
391     Обновляет Result операцией += с ShortName
393   Иначе
395     Обновляет Result операцией += с Desc
398   Если (Index > 0)
400     Обновляет Result операцией += с TEXT( " <- " )
404 Вызывает Result.ReplaceInline( TEXT( "STAT_" ), TEXT( "" ), ESearchCase::CaseSensitive )
405 Возвращает Result
```

<a id="sym-1203024"></a>

## DumpEventsHistoryIfThreadValid

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 409 · function

```
void DumpEventsHistoryIfThreadValid(TArray<FEventData> & EventsHistoryForFrame,const FName ThreadName,float MinDurationToDisplay)
```

AST · строки 409–436

```
411 Объявляет — bool bIgnoreGameAndRender = false;
412 Если (ThreadName == NAME_None)
414   Записывает в bIgnoreGameAndRender значение true
417 Вызывает UE_LOGF( LogStats, Log, "Displaying events history for %ls", *ThreadName.GetPlainNameString() )
418 Цикл — for( int32 Index = 0; Index < EventsHistoryForFrame.Num(); ++Index )
420   Объявляет — const FEventData& EventStats = EventsHistoryForFrame[Index];
421   Если (EventStats.DurationMS < MinDurationToDisplay)
423     Выходит из ближайшего цикла или switch — break;
426   Объявляет — const FName EventThreadName = EventStats.WaitStackStats[0].GetShortName();
427   Если (EventThreadName == ThreadName || bIgnoreGameAndRender)
429     Вызывает UE_LOGF( LogStats, Log, "Duration: %.2f MS", EventStats.DurationMS )
430     Вызывает UE_LOGF( LogStats, Log, " Wait   : %ls", *GetHumanReadableCallstack( EventStats.WaitStackStats ) )
431     Вызывает UE_LOGF( LogStats, Log, " Trigger: %ls", *GetHumanReadableCallstack( EventStats.TriggerStackStats ) )
433     Вызывает EventsHistoryForFrame.RemoveAt( Index--, EAllowShrinking::No)
```

<a id="sym-1203025"></a>

## DumpEvents

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 441 · function

```
void DumpEvents(int64 TargetFrame,float DumpEventsCullMS,bool bDisplayAllThreads)
```

AST с фрагментами · строки 441–492

```
443 Объявляет — FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
446 Объявляет — const TArray<FStatMessage> Data = Stats.GetCondensedHistory( TargetFrame );
449 Операция — struct FSortByDurationMS { FORCEINLINE bool operator()( const FEventData& A, const FEventData& B ) const { // Sort descending return B.DurationMS < A.DurationMS; } }
458 Объявляет — TArray<FEventData> EventsHistoryForFrame;
459 Перебор — for( const auto& It : Stats.EventsHistory )
461   Если (It.Value.Frame >= TargetFrame /*- STAT_FRAME_SLOP*/ && It.Value.HasValidStacks() && It.Value.DurationMS > DumpEventsCullMS)
463     Вызывает EventsHistoryForFrame.Add( It.Value )
468 Если (EventsHistoryForFrame.Num() == 0)
470   Завершает вызов без значения
473 Вызывает UE_LOGF( LogStats, Log, "----------------------------------------" )
474 Вызывает UE_LOGF( LogStats, Log, "Events history: Single frame %lld, greater than %2.1f ms", TargetFrame, DumpEventsCullMS )
477 Вызывает EventsHistoryForFrame.Sort( FSortByDurationMS() )
480 Вызывает DumpEventsHistoryIfThreadValid( EventsHistoryForFrame, NAME_GameThread, DumpEventsCullMS )
483 Вызывает DumpEventsHistoryIfThreadValid( EventsHistoryForFrame, NAME_RenderThread, DumpEventsCullMS )
485 Если (bDisplayAllThreads)
488   Вызывает DumpEventsHistoryIfThreadValid( EventsHistoryForFrame, NAME_None, DumpEventsCullMS )
491 Вызывает UE_LOGF( LogStats, Log, "----------------------------------------" )
```

<a id="sym-1203026"></a>

## DumpEvents::FSortByDurationMS::operator ()

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 451 · function

```
bool DumpEvents::FSortByDurationMS::operator ()(const FEventData & A,const FEventData & B) const
```

Результат определяет оператор < для левого операнда B.DurationMS и правого операнда A.DurationMS.

AST · строки 451–455

```
454 Возвращает B.DurationMS < A.DurationMS
```

<a id="sym-1203027"></a>

## DumpEventsOnce

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 494 · function

```
void DumpEventsOnce(int64 TargetFrame,float DumpEventsCullMS,bool bDisplayAllThreads)
```

AST · строки 494–500

```
496 Объявляет — FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
497 Вызывает DumpEvents( TargetFrame, DumpEventsCullMS, bDisplayAllThreads )
498 Вызывает StatsPrimaryEnableSubtract()
499 Вызывает Stats.NewFrameDelegate.Remove( DumpEventsDelegateHandle )
```

<a id="sym-1203028"></a>

## DumpCPUSummary

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 502 · function

```
void DumpCPUSummary(FStatsThreadState const & StatsData,int64 TargetFrame)
```

AST · строки 502–660

```
504 Вызывает UE_LOGF(LogStats, Log, "CPU Summary: Single Frame %lld ---------------------------------", TargetFrame)
506 Операция — struct FTimeInfo { int32 StartCalls; int32 StopCalls; int32 Recursion; FTimeInfo() : StartCalls(0) , StopCalls(0) , Recursion(0) { } }
519 Объявляет — TMap<FName, TMap<FName, FStatMessage> > StallsPerThreads;
520 Объявляет — TMap<FName, FTimeInfo> Timing;
521 Объявляет — TMap<FName, FStatMessage> ThisFrameMetaData;
522 Объявляет — TArray<FStatMessage> const& Data = StatsData.GetCondensedHistory(TargetFrame);
524 Объявляет — static FName NAME_STATGROUP_CPUStalls("STATGROUP_CPUStalls");
525 Объявляет — static FName Total("Total");
527 Объявляет — int32 Level = 0;
528 Объявляет — FName LastThread;
529 Цикл — for (int32 Index = 0; Index < Data.Num(); Index++)
531   Объявляет — FStatMessage const& Item = Data[Index];
532   Объявляет — FName LongName = Item.NameAndInfo.GetRawName();
535   Объявляет — const FString Desc = Item.NameAndInfo.GetDescription();
536   Объявляет — bool bIsThread = Desc.StartsWith( FStatConstants::ThreadNameMarker );
537   Объявляет — bool bIsStall = !bIsThread && Desc.StartsWith("CPU Stall");
539   Объявляет — EStatOperation::Type Op = Item.NameAndInfo.GetField<EStatOperation>();
540   Если ((Op == EStatOperation::ChildrenStart || Op == EStatOperation::ChildrenEnd || Op == EStatOperation::Leaf) && Item.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle))
543     Объявляет — FTimeInfo& ItemTime = Timing.FindOrAdd(LongName);
544     Если (Op == EStatOperation::ChildrenStart)
546       Операция — ItemTime.StartCalls++
547       Операция — ItemTime.Recursion++
548       Операция — Level++
549       Если (bIsThread)
551         Записывает в LastThread значение LongName
554     Иначе
556       Если (Op == EStatOperation::ChildrenEnd)
558         Операция — ItemTime.StopCalls++
559         Операция — ItemTime.Recursion--
560         Операция — Level--
561         Если (bIsThread)
564           Объявляет — FStatMessage* Result = ThisFrameMetaData.Find(LongName);
565           Если (!Result)
567             Записывает в Result значение &ThisFrameMetaData.Add(LongName, Item)
568             Вызывает Result->NameAndInfo.SetField<EStatOperation>(EStatOperation::Set)
569             Вызывает Result->NameAndInfo.SetFlag(EStatMetaFlags::IsPackedCCAndDuration, true)
570             Вызывает Result->Clear()
572           Вызывает FStatsUtils::AccumulateStat(*Result, Item, EStatOperation::Add)
575           Объявляет — FStatMessage* TotalResult = ThisFrameMetaData.Find(Total);
576           Если (!TotalResult)
578             Записывает в TotalResult значение &ThisFrameMetaData.Add(Total, Item)
579             Вызывает TotalResult->NameAndInfo.SetRawName(Total)
580             Вызывает TotalResult->NameAndInfo.SetField<EStatOperation>(EStatOperation::Set)
581             Вызывает TotalResult->NameAndInfo.SetFlag(EStatMetaFlags::IsPackedCCAndDuration, true)
582             Вызывает TotalResult->Clear()
584           Вызывает FStatsUtils::AccumulateStat(*TotalResult, Item, EStatOperation::Add, true)
586           Записывает в LastThread значение NAME_None
589       Вызывает check(!bIsStall || (!ItemTime.Recursion && LastThread != NAME_None))
590       Если (!ItemTime.Recursion)
592         Если (LastThread != NAME_None && bIsStall)
595           Объявляет — TMap<FName, FStatMessage>& ThreadStats = StallsPerThreads.FindOrAdd(LastThread);
596           Объявляет — FStatMessage* ThreadResult = ThreadStats.Find(LongName);
597           Если (!ThreadResult)
599             Записывает в ThreadResult значение &ThreadStats.Add(LongName, Item)
600             Вызывает ThreadResult->NameAndInfo.SetField<EStatOperation>(EStatOperation::Set)
601             Вызывает ThreadResult->NameAndInfo.SetFlag(EStatMetaFlags::IsPackedCCAndDuration, true)
602             Вызывает ThreadResult->Clear()
604           Вызывает FStatsUtils::AccumulateStat(*ThreadResult, Item, EStatOperation::Add)
607           Объявляет — FStatMessage* Result = ThisFrameMetaData.Find(LastThread);
608           Если (!Result)
610             Записывает в Result значение &ThisFrameMetaData.Add(LastThread, Item)
611             Вызывает Result->NameAndInfo.SetRawName(LastThread)
612             Вызывает Result->NameAndInfo.SetField<EStatOperation>(EStatOperation::Set)
613             Вызывает Result->NameAndInfo.SetFlag(EStatMetaFlags::IsPackedCCAndDuration, true)
614             Вызывает Result->Clear()
616           Вызывает FStatsUtils::AccumulateStat(*Result, Item, EStatOperation::Subtract, true)
619           Объявляет — FStatMessage* TotalResult = ThisFrameMetaData.Find(Total);
620           Если (!TotalResult)
622             Записывает в TotalResult значение &ThisFrameMetaData.Add(Total, Item)
623             Вызывает TotalResult->NameAndInfo.SetRawName(Total)
624             Вызывает TotalResult->NameAndInfo.SetField<EStatOperation>(EStatOperation::Set)
625             Вызывает TotalResult->NameAndInfo.SetFlag(EStatMetaFlags::IsPackedCCAndDuration, true)
626             Вызывает TotalResult->Clear()
628           Вызывает FStatsUtils::AccumulateStat(*TotalResult, Item, EStatOperation::Subtract, true)
636 Объявляет — const FStatMessage* TotalStat = NULL;
637 Цикл — for (TMap<FName, FStatMessage>::TConstIterator ThreadIt(ThisFrameMetaData); ThreadIt; ++ThreadIt)
639   Объявляет — const FStatMessage& Item = ThreadIt.Value();
640   Если (Item.NameAndInfo.GetRawName() == Total)
642     Записывает в TotalStat значение &Item
644   Иначе
646     Вызывает UE_LOGF(LogStats, Log, "%ls%ls", FCString::Spc(2), *FStatsUtils::DebugPrint(Item))
647     Объявляет — TMap<FName, FStatMessage>& ThreadStats = StallsPerThreads.FindOrAdd(ThreadIt.Key());
648     Цикл — for (TMap<FName, FStatMessage>::TConstIterator ItStall(ThreadStats); ItStall; ++ItStall)
650       Объявляет — const FStatMessage& Stall = ItStall.Value();
651       Вызывает UE_LOGF(LogStats, Log, "%ls%ls", FCString::Spc(4), *FStatsUtils::DebugPrint(Stall))
655 Если (TotalStat)
657   Вызывает UE_LOGF(LogStats, Log, "----------------------------------------")
658   Вызывает UE_LOGF(LogStats, Log, "%ls%ls", FCString::Spc(2), *FStatsUtils::DebugPrint(*TotalStat))
```

<a id="sym-1203029"></a>

## DumpCPUSummary::FTimeInfo::FTimeInfo

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 511 · function

```
DumpCPUSummary::FTimeInfo::FTimeInfo()
```

AST · строки 511–517

```
512 Инициализирует — : StartCalls(0) , StopCalls(0) , Recursion(0)
515 Пустое тело функции.
```

<a id="sym-1203030"></a>

## DumpHitch

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 665 · function

```
void DumpHitch(int64 Frame)
```

AST · строки 665–744

```
672 Объявляет — static int64 LastHitchFrame = -(MAX_STAT_LAG + STAT_FRAME_SLOP);
673 Если ( LastHitchFrame + (MAX_STAT_LAG + STAT_FRAME_SLOP) > Frame )
675   Завершает вызов без значения
678 Объявляет — FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
679 Вызывает SCOPE_CYCLE_COUNTER(STAT_HitchScan)
682 Объявляет — const double GameThreadTime = FPlatformTime::ToSeconds((uint32)Stats.GetFastThreadFrameTime(Frame, EThreadType::Game));
683 Объявляет — const double RenderThreadTime = FPlatformTime::ToSeconds((uint32)Stats.GetFastThreadFrameTime(Frame, EThreadType::Renderer));
684 Объявляет — const float HitchThresholdSecs = GHitchThresholdMS * 0.001f;
686 Если ((GameThreadTime > HitchThresholdSecs) || (RenderThreadTime > HitchThresholdSecs))
688   Операция — HitchIndex++
689   Объявляет — double ThisHitch = FMath::Max<double>(GameThreadTime, RenderThreadTime) * 1000.0;
690   Обновляет TotalHitchTime операцией += с ThisHitch
691   Вызывает UE_LOGF(LogStats, Log, "------------------Thread Hitch %d, Frame %lld  %6.1fms ---------------", HitchIndex, Frame, ThisHitch)
692   Объявляет — FRawStatStackNode Stack;
693   Вызывает Stats.UncondenseStackStats(Frame, Stack)
694   Вызывает Stack.AddNameHierarchy()
695   Вызывает Stack.AddSelf()
697   Объявляет — const float MinTimeToReportInSecs = DumpCull / 1000.0f;
698   Объявляет — const int64 MinCycles = int64(MinTimeToReportInSecs / FPlatformTime::GetSecondsPerCycle());
699   Объявляет — FRawStatStackNode* GameThread = NULL;
700   Объявляет — FRawStatStackNode* RenderThread = NULL;
701   Объявляет — bool bDumpAllThreads = GCVarDumpHitchesAllThreads.GetValueOnAnyThread() != 0;
702   Цикл — for( auto ChildIter = Stack.Children.CreateConstIterator(); ChildIter; ++ChildIter )
704     Объявляет — const FName ThreadName = ChildIter.Value()->Meta.NameAndInfo.GetShortName();
706     Если ( ThreadName == FName( NAME_GameThread ) )
708       Записывает в GameThread значение ChildIter.Value()
709       Вызывает UE_LOGF( LogStats, Log, "------------------ Game Thread %.2fms", GameThreadTime * 1000.0f )
710       Вызывает GameThread->CullByCycles( MinCycles )
711       Вызывает GameThread->DebugPrint(nullptr, 127)
713     Иначе
713       Если ( ThreadName == FName( NAME_RenderThread ) )
715         Записывает в RenderThread значение ChildIter.Value()
716         Вызывает UE_LOGF( LogStats, Log, "------------------ Render Thread (%ls) %.2fms", *RenderThread->Meta.NameAndInfo.GetRawName().ToString(), RenderThreadTime * 1000.0f )
717         Вызывает RenderThread->CullByCycles( MinCycles )
718         Вызывает RenderThread->DebugPrint(nullptr, 127)
720       Иначе
720         Если (bDumpAllThreads)
722           Объявляет — FRawStatStackNode* OtherThread = ChildIter.Value();
723           Вызывает UE_LOGF(LogStats, Log, "------------------ OTHER Thread (%ls)", *OtherThread->Meta.NameAndInfo.GetRawName().ToString())
724           Вызывает OtherThread->CullByCycles(MinCycles)
725           Вызывает OtherThread->DebugPrint()
729   Если ( !GameThread )
731     Вызывает UE_LOGF( LogStats, Warning, "No game thread?!" )
734   Если ( !RenderThread )
736     Вызывает UE_LOGF( LogStats, Warning, "No render thread." )
739   Записывает в LastHitchFrame значение Frame
742   Вызывает DumpEvents( Frame, 1.0f, false )
```

<a id="sym-1203031"></a>

## HandleToggleCommandBroadcast

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 748 · function

```
bool HandleToggleCommandBroadcast(const FName & InStatName,bool & bOutCurrentEnabled,bool & bOutOthersEnabled)
```

AST · строки 748–782

```
752 Записывает в bOutCurrentEnabled значение true
753 Записывает в bOutOthersEnabled значение false
756 Объявляет — static const FName NAME_NoGroup = FName("STATGROUP_None");
757 Если (InStatName == NAME_NoGroup)
760   Вызывает FCoreDelegates::StatDisableAll.Broadcast(true)
762   Возвращает false
766 Объявляет — FString StatString = InStatName.ToString();
767 Вызывает StatString.RemoveFromStart("STATGROUP_")
768 Если (FCoreDelegates::StatCheckEnabled.IsBound())
770   Вызывает FCoreDelegates::StatCheckEnabled.Broadcast(*StatString, bOutCurrentEnabled, bOutOthersEnabled)
771   Если (!bOutCurrentEnabled)
773     Вызывает FCoreDelegates::StatEnabled.Broadcast(*StatString)
775   Иначе
777     Вызывает FCoreDelegates::StatDisabled.Broadcast(*StatString)
781 Возвращает true
```

<a id="sym-1203032"></a>

## FLatestGameThreadStatsData::NewData

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 786 · function

```
void FLatestGameThreadStatsData::NewData(FGameThreadStatsData * Data)
```

AST · строки 786–790

```
788 Операция — delete Latest
789 Записывает в Latest значение Data
```

<a id="sym-1203033"></a>

## FLatestGameThreadStatsData::Get

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 792 · function

```
FLatestGameThreadStatsData & FLatestGameThreadStatsData::Get()
```

Границы Ctags · строки 792–796

```
794 Объявляет — static FLatestGameThreadStatsData Singleton;
795 Возвращает Singleton
```

<a id="sym-1203034"></a>

## FStatGroupGameThreadNotifier::Get

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 798 · function

```
FStatGroupGameThreadNotifier & FStatGroupGameThreadNotifier::Get()
```

Границы Ctags · строки 798–802

```
800 Объявляет — static FStatGroupGameThreadNotifier Singleton;
801 Возвращает Singleton
```

<a id="sym-1203035"></a>

## FInternalGroup::FInternalGroup

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 807 · function

```
FInternalGroup::FInternalGroup(const FName InGroupName,const FName InGroupCategory,const EStatDisplayMode::Type InDisplayMode,bool InCompareByName,TSet<FName> & InEnabledItems,const FString & InGroupDescription,TMap<FName,float> * InThreadBudgetMap=nullptr,TSet<FName> * InBudgetIgnore=nullptr)
```

AST · строки 807–827

```
808 Инициализирует — : GroupName( InGroupName ) , GroupCategory(InGroupCategory) , GroupDescription( InGroupDescription ) , DisplayMode( InDisplayMode ) , bCompareByName( InCompareByName ) , SortOrder( NextCounter++ )
816 Вызывает Exchange( EnabledItems, InEnabledItems )
818 Если (InThreadBudgetMap)
820   Вызывает Exchange(ThreadBudgetMap, *InThreadBudgetMap)
823 Если (InBudgetIgnore)
825   Вызывает Exchange(BudgetIgnoreStats, *InBudgetIgnore)
```

<a id="sym-1203036"></a>

## FHUDGroupManager::FHUDGroupManager

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 914 · function

```
FHUDGroupManager::FHUDGroupManager(FStatsThreadState const & InStats)
```

AST · строки 914–920

```
915 Инициализирует — : NumTotalStackFrames(0) , LatestFrame(-2) , Stats(InStats) , bEnabled(false)
919 Пустое тело функции.
```

<a id="sym-1203037"></a>

## FHUDGroupManager::HandleCommand

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 923 · function

```
void FHUDGroupManager::HandleCommand(const FStatParams & InParams,const bool bHierarchy)
```

AST · строки 923–1084

```
925 Объявляет — bool bCurrentEnabled, bOthersEnabled;
927 Объявляет — bool bResetData = false;
928 Если (Params.bSlowMode != InParams.bSlowMode)
930   Записывает в bResetData значение true
933 Если (Params.BudgetSection != InParams.BudgetSection)
935   Записывает в bResetData значение true
938 Записывает в Params значение InParams
939 Записывает в Params.bReset значение bResetData
941 Вызывает RootFilterCache.Empty()
943 Если ( Params.ShouldReset() )
946   Перебор — for (const auto& It : EnabledGroups)
948     Вызывает HandleToggleCommandBroadcast( It.Key, bCurrentEnabled, bOthersEnabled )
951   Вызывает EnabledGroups.Empty()
952   Вызывает History.Empty()
953   Записывает в NumTotalStackFrames значение 0
956 Вызывает ResizeFramesHistory( Params.MaxHistoryFrames.Get() )
958 Объявляет — const FName MaybeGroupFName = FName(*(FString("STATGROUP_") + Params.Group.Get().GetPlainNameString()));
959 Объявляет — const bool bResults = HandleToggleCommandBroadcast( MaybeGroupFName, bCurrentEnabled, bOthersEnabled );
960 Если (!bResults)
963   Вызывает EnabledGroups.Empty()
965 Иначе
968   Объявляет — const bool bGroupStat = Stats.Groups.Contains(MaybeGroupFName);
969   Если (bGroupStat)
972     Если (FInternalGroup* InternalGroup = EnabledGroups.Find(MaybeGroupFName))
975       Если (bCurrentEnabled && !bOthersEnabled)
977         Если ((InternalGroup->DisplayMode & EStatDisplayMode::Hierarchical) && !bHierarchy)
979           Записывает в InternalGroup->DisplayMode значение EStatDisplayMode::Flat
981         Иначе
981           Если ((InternalGroup->DisplayMode & EStatDisplayMode::Flat) && bHierarchy)
983             Записывает в InternalGroup->DisplayMode значение EStatDisplayMode::Hierarchical
985           Иначе
987             Вызывает EnabledGroups.Remove(MaybeGroupFName)
988             Записывает в NumTotalStackFrames значение 0
992     Иначе
995       Объявляет — TSet<FName> EnabledItems;
996       Вызывает GetStatsForGroup(EnabledItems, MaybeGroupFName)
998       Объявляет — const FStatMessage& Group = Stats.ShortNameToLongName.FindChecked(MaybeGroupFName);
999       Объявляет — const FName GroupCategory = Group.NameAndInfo.GetGroupCategory();
1000       Объявляет — const FString GroupDescription = Group.NameAndInfo.GetDescription();
1001       Объявляет — const bool bSortByName = Group.NameAndInfo.GetSortByName();
1003       Вызывает EnabledGroups.Add(MaybeGroupFName, FInternalGroup(MaybeGroupFName, GroupCategory, bHierarchy ? EStatDisplayMode::Hierarchical : EStatDisplayMode::Flat, bSortByName, EnabledItems, GroupDescription))
1006   Иначе
1006     Если (Params.bSlowMode)
1008       Объявляет — const bool bEnabledSlowMode = EnabledGroups.Contains( MaybeGroupFName );
1009       Если (bEnabledSlowMode)
1011         Вызывает EnabledGroups.Remove( MaybeGroupFName )
1012         Записывает в NumTotalStackFrames значение 0
1014       Иначе
1016         Объявляет — TSet<FName> EmptySet = TSet<FName>();
1017         Вызывает EnabledGroups.Add( MaybeGroupFName, FInternalGroup( MaybeGroupFName, NAME_None, EStatDisplayMode::Hierarchical, false, EmptySet, TEXT( "Hierarchy for game and render" ) ) )
1020     Иначе
1020       Если (Params.BudgetSection != NAME_None)
1022         Объявляет — const bool bEnabledBudgetMode = EnabledGroups.Num() > 0;
1023         Если (bEnabledBudgetMode)
1025           Перебор — for (const auto& It : EnabledGroups)
1027             Вызывает HandleToggleCommandBroadcast(It.Key, bCurrentEnabled, bOthersEnabled)
1030           Вызывает EnabledGroups.Empty()
1031           Записывает в NumTotalStackFrames значение 0
1033         Иначе
1035           Объявляет — TMap<FName, float> ThreadBudgetMap;
1036           Объявляет — TArray<FName> StatShortNames;
1037           Объявляет — TSet<FName> NonAccumulatingStats;
1039           Объявляет — FScopeLock BudgetLock(&BudgetStatMapCS);
1040           Если (FBudgetData* BudgetData = BudgetStatMapping.Find(Params.BudgetSection))
1042             Перебор — for(const FString& StatEntry : BudgetData->Stats)
1044               Вызывает StatShortNames.Add(FName(*StatEntry))
1047             Записывает в NonAccumulatingStats значение BudgetData->NonAccumulatingStats
1048             Записывает в ThreadBudgetMap значение BudgetData->ThreadBudgetMap
1053           Объявляет — TSet<FName> EmptyStatSet;
1054           Объявляет — FName BudgetGroupName(Params.BudgetSection);
1055           Вызывает EnabledGroups.Add(BudgetGroupName, FInternalGroup(Params.BudgetSection, NAME_None, EStatDisplayMode::Flat, false, EmptyStatSet, TEXT("Budget"), &ThreadBudgetMap, &NonAccumulatingStats))
1056           Вызывает HandleToggleCommandBroadcast( BudgetGroupName, bCurrentEnabled, bOthersEnabled )
1062 Если ( EnabledGroups.Num() && !bEnabled )
1064   Записывает в bEnabled значение true
1065   Записывает в NewFrameDelegateHandle значение Stats.NewFrameDelegate.AddRaw( this, &FHUDGroupManager::NewFrame )
1066   Вызывает StatsPrimaryEnableAdd()
1068 Иначе
1068   Если ( !EnabledGroups.Num() && bEnabled )
1070     Вызывает Stats.NewFrameDelegate.Remove( NewFrameDelegateHandle )
1071     Вызывает StatsPrimaryEnableSubtract()
1072     Записывает в bEnabled значение false
1074     Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.StatsToGame"), STAT_FSimpleDelegateGraphTask_StatsToGame, STATGROUP_TaskGraphTasks)
1078     Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady ( FSimpleDelegateGraphTask::FDelegate::CreateRaw(&FLatestGameThreadStatsData::Get(), &FLatestGameThreadStatsData::NewData, (FGameThreadStatsData*)nullptr), GET_STATID(STAT_FSimpleDelegateGraphTask_StatsToGame), nullptr, ENamedThreads::GameThread )
```

<a id="sym-1203038"></a>

## FHUDGroupManager::LazyInitBudgetGroup

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1087 · function

```
void FHUDGroupManager::LazyInitBudgetGroup()
```

AST · строки 1087–1108

```
1089 Объявляет — FName BudgetGroupName(Params.BudgetSection);
1090 Если (FInternalGroup* InternalGroup = EnabledGroups.Find(BudgetGroupName))
1092   Если (InternalGroup->EnabledItems.Num() > 0)
1094     Завершает вызов без значения
1097   Объявляет — TArray<FName> StatShortNames;
1098   Объявляет — FScopeLock BudgetLock(&BudgetStatMapCS);
1099   Если (FBudgetData* BudgetData = BudgetStatMapping.Find(Params.BudgetSection))
1101     Перебор — for (const FString& StatEntry : BudgetData->Stats)
1103       Вызывает StatShortNames.Add(FName(*StatEntry))
1106   Вызывает GetStatsForNames(InternalGroup->EnabledItems, StatShortNames)
```

<a id="sym-1203039"></a>

## FHUDGroupManager::ResizeFramesHistory

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1110 · function

```
void FHUDGroupManager::ResizeFramesHistory(int32 MaxFrames)
```

Передаёт управление History.Empty с аргументами MaxFrames + 1. Сам вызов записан как отдельная инструкция.

AST · строки 1110–1113

```
1112 Вызывает History.Empty(MaxFrames + 1)
```

<a id="sym-1203040"></a>

## FHUDGroupManager::LinearizeStackForItems

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1115 · function

```
void FHUDGroupManager::LinearizeStackForItems(const FComplexRawStatStackNode & StackNode,const TSet<FName> & EnabledItems,TArray<FComplexStatMessage> & out_HistoryStack,TArray<int32> & out_Indentation,int32 Depth)
```

AST · строки 1115–1129

```
1117 Объявляет — const bool bToBeAdded = EnabledItems.Contains( StackNode.ComplexStat.NameAndInfo.GetRawName() );
1118 Если ( bToBeAdded )
1120   Вызывает out_HistoryStack.Add( StackNode.ComplexStat )
1121   Вызывает out_Indentation.Add( Depth )
1124 Цикл — for( auto It = StackNode.Children.CreateConstIterator(); It; ++It )
1126   Объявляет — const FComplexRawStatStackNode& Child = *It.Value();
1127   Вызывает LinearizeStackForItems( Child, EnabledItems, out_HistoryStack, out_Indentation, Depth+1 )
```

<a id="sym-1203041"></a>

## FHUDGroupManager::LinearizeSlowStackForItems

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1131 · function

```
void FHUDGroupManager::LinearizeSlowStackForItems(const FComplexRawStatStackNode & StackNode,TArray<FComplexStatMessage> & out_HistoryStack,TArray<int32> & out_Indentation,int32 Depth)
```

AST · строки 1131–1146

```
1134 Объявляет — const bool bToBeAdded = Depth > 0;
1135 Если (bToBeAdded)
1137   Вызывает out_HistoryStack.Add( StackNode.ComplexStat )
1138   Вызывает out_Indentation.Add( Depth )
1141 Цикл — for (auto It = StackNode.Children.CreateConstIterator(); It; ++It)
1143   Объявляет — const FComplexRawStatStackNode& Child = *It.Value();
1144   Вызывает LinearizeSlowStackForItems( Child, out_HistoryStack, out_Indentation, Depth + 1 )
```

<a id="sym-1203042"></a>

## FHUDGroupManager::NewFrame

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1148 · function

```
void FHUDGroupManager::NewFrame(int64 TargetFrame)
```

AST с фрагментами · строки 1148–1620

```
1150 Вызывает SCOPE_CYCLE_COUNTER(STAT_HUDGroup)
1151 Вызывает check(bEnabled)
1154 Объявляет — FHudFrame& NewFrame = History.FindOrAdd( TargetFrame );
1156 Объявляет — FName RootName = Params.Root.Get();
1157 Объявляет — FString RootString = (RootName == NAME_None) ? FString() : RootName.ToString();
1159 Объявляет — const bool bUseSlowMode = Params.bSlowMode;
1160 Объявляет — const bool bUseBudgetMode = Params.BudgetSection != NAME_None;
1162 Если (bUseSlowMode)
1165   Вызывает Stats.UncondenseStackStats( TargetFrame, NewFrame.HierarchyInclusive, nullptr, nullptr )
1167   Цикл — for (auto ChildIt = NewFrame.HierarchyInclusive.Children.CreateIterator(); ChildIt; ++ChildIt)
1169     Объявляет — const FName ThreadName = ChildIt.Value()->Meta.NameAndInfo.GetShortName();
1171     Если (ThreadName == NAME_GameThread)
1173       Переходит к следующей итерации — continue;
1175     Иначе
1175       Если (ThreadName == NAME_RenderThread)
1177         Переходит к следующей итерации — continue;
1180     Операция — delete ChildIt.Value()
1181     Вызывает ChildIt.RemoveCurrent()
1184 Иначе
1186   Если (bUseBudgetMode)
1188     Вызывает LazyInitBudgetGroup()
1191   Объявляет — TSet<FName> HierEnabledItems;
1192   Цикл — for( auto It = EnabledGroups.CreateIterator(); It; ++It )
1194     Если (It.Value().ThreadBudgetMap.Num() == 0)
1196       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_GetStatsForGroup_EveryFrame)
1197       Вызывает GetStatsForGroup(It.Value().EnabledItems, It.Key())
1200     Вызывает HierEnabledItems.Append(It.Value().EnabledItems)
1204   Объявляет — FGroupFilter Filter(HierEnabledItems, RootString, this);
1207   Вызывает Stats.UncondenseStackStats( TargetFrame, NewFrame.HierarchyInclusive, &Filter, &NewFrame.NonStackStats )
1210   Вызывает SCOPE_CYCLE_COUNTER(STAT_GetFlatAggregates)
1211   Вызывает Stats.GetInclusiveAggregateStackStats( TargetFrame, NewFrame.InclusiveAggregate, &Filter, false, &NewFrame.InclusiveAggregateThreadBreakdown )
1212   Вызывает Stats.GetExclusiveAggregateStackStats( TargetFrame, NewFrame.ExclusiveAggregate, &Filter, false )
1215   Объявляет — const TCHAR* TaskGraphWorkerPrefixes[] = { TEXT("TaskGraphThread"), TEXT("Foreground Worker #"), TEXT("Background Worker #") };
1221   Объявляет — TArray<FStatMessage> MergedTaskGraphThreads;
1222   Цикл — for(TMap<FName, TArray<FStatMessage>>::TIterator It(NewFrame.InclusiveAggregateThreadBreakdown); It; ++It)
1224     Объявляет — const FString ThreadName = FStatNameAndInfo::GetShortNameFrom(It.Key()).ToString();
1225     Перебор — for (const TCHAR* Prefix : TaskGraphWorkerPrefixes)
1227       Если (ThreadName.StartsWith(Prefix))
1229         Вызывает FStatsUtils::AddMergeStatArray(MergedTaskGraphThreads, It.Value())
1230         Вызывает It.RemoveCurrent()
1231         Выходит из ближайшего цикла или switch — break;
1236   Если (MergedTaskGraphThreads.Num())
1238     Вызывает NewFrame.InclusiveAggregateThreadBreakdown.Add(FName("MergedTaskGraphThreads"), MergedTaskGraphThreads)
1243 Вызывает NewFrame.HierarchyInclusive.AddSelf()
1245 Вызывает NewFrame.HierarchyInclusive.CullByCycles( int64( 0.001f / FPlatformTime::GetSecondsPerCycle() * 0.1f ) )
1246 Вызывает NewFrame.HierarchyInclusive.CullByDepth( Params.MaxHierarchyDepth.Get() )
1249 Если ( NumTotalStackFrames == 0 )
1251   Записывает в TotalHierarchyInclusive значение NewFrame.HierarchyInclusive
1253 Иначе
1255   Вызывает TotalHierarchyInclusive.MergeAdd( NewFrame.HierarchyInclusive )
1259 Если ( NumTotalStackFrames == 0 )
1261   Записывает в TotalAggregateInclusive значение NewFrame.InclusiveAggregate
1262   Записывает в TotalAggregateInclusiveThreadBreakdown значение NewFrame.InclusiveAggregateThreadBreakdown
1264 Иначе
1266   Вызывает FStatsUtils::AddMergeStatArray( TotalAggregateInclusive, NewFrame.InclusiveAggregate )
1267   Цикл — for(TMap<FName, TArray<FStatMessage>>::TConstIterator It(NewFrame.InclusiveAggregateThreadBreakdown); It; ++It)
1269     Вызывает FStatsUtils::AddMergeStatArray(TotalAggregateInclusiveThreadBreakdown.FindOrAdd(It.Key()), It.Value())
1274 Если ( NumTotalStackFrames == 0 )
1276   Записывает в TotalNonStackStats значение NewFrame.NonStackStats
1278 Иначе
1280   Вызывает FStatsUtils::AddMergeStatArray( TotalNonStackStats, NewFrame.NonStackStats )
1282 Операция — NumTotalStackFrames ++
1285 Операция — struct FStatValueComparer { FORCEINLINE_STATS bool operator()( const FStatMessage& A, const FStatMessage& B ) const { // We assume that stat data type may be only int64 or double. const EStatDataType::Type DataTypeA = A.NameAndInfo.GetField<EStatDataType>(); const EStatDataType::Type DataTypeB = B.NameAndInfo.GetField<EStatDataType>(); const bool bAIsInt = DataTypeA == EStatDataType::ST_int64; const bool bBIsInt = DataTypeB == EStatDataType::ST_int64; const bool bAIsDbl = DataTypeA == EStatDataType::ST_double; const bool bBIsDbl = DataTypeB == EStatDataType::ST_double; const double ValueA = bAIsInt ? double(A.GetValue_int64()) : A.GetValue_double(); const double ValueB = bBIsInt ? double(B.GetValue_int64()) : B.GetValue_double(); return ValueA == ValueB ? FStatNameComparer<FStatMessage>()(A,B) : ValueA > ValueB; } }
1303 Операция — struct FStatNameAndValueComparer { FStatNameComparer<FStatMessage> NameComparer; FStatValueComparer ValueComparer; FORCEINLINE_STATS bool operator()( const FStatMessage& A, const FStatMessage& B ) const { const bool bSortAByName = A.NameAndInfo.GetSortByName(); const bool bSortBByName = B.NameAndInfo.GetSortByName(); // If both use the same sort method, use the appropriate comparer, otherwise sort by name goes first. if (bSortAByName) { return bSortBByName ? NameComparer(A, B) : true; } else { return bSortBByName ? false : ValueComparer(A, B); } } }
1324 Если (!bUseBudgetMode)
1327   Объявляет — EStatCompareBy::Type StatCompare = Params.SortBy.Get();
1329   Если (StatCompare == EStatCompareBy::Sum)
1331     Вызывает TotalHierarchyInclusive.Sort(FStatDurationComparer<FRawStatStackNode>())
1332     Вызывает TotalAggregateInclusive.Sort(FStatDurationComparer<FStatMessage>())
1333     Цикл — for(TMap<FName, TArray<FStatMessage>>::TIterator It(TotalAggregateInclusiveThreadBreakdown); It; ++It)
1335       Вызывает It.Value().Sort(FStatDurationComparer<FStatMessage>())
1338   Иначе
1338     Если (StatCompare == EStatCompareBy::CallCount)
1340       Вызывает TotalHierarchyInclusive.Sort(FStatCallCountComparer<FRawStatStackNode>())
1341       Вызывает TotalAggregateInclusive.Sort(FStatCallCountComparer<FStatMessage>())
1342       Цикл — for (TMap<FName, TArray<FStatMessage>>::TIterator It(TotalAggregateInclusiveThreadBreakdown); It; ++It)
1344         Вызывает It.Value().Sort(FStatCallCountComparer<FStatMessage>())
1347     Иначе
1347       Если (StatCompare == EStatCompareBy::Name)
1349         Вызывает TotalHierarchyInclusive.Sort(FStatNameComparer<FRawStatStackNode>())
1350         Вызывает TotalAggregateInclusive.Sort(FStatNameComparer<FStatMessage>())
1351         Цикл — for (TMap<FName, TArray<FStatMessage>>::TIterator It(TotalAggregateInclusiveThreadBreakdown); It; ++It)
1353           Вызывает It.Value().Sort(FStatNameComparer<FStatMessage>())
1358   Объявляет — int32 NumGroupsUsingCompareByName = 0;
1359   Цикл — for (auto It = EnabledGroups.CreateIterator(); It; ++It)
1361     Если (It.Value().bCompareByName)
1363       Операция — ++NumGroupsUsingCompareByName
1368   Если (NumGroupsUsingCompareByName == EnabledGroups.Num() || StatCompare == EStatCompareBy::Name)
1370     Вызывает TotalNonStackStats.Sort(FStatNameComparer<FStatMessage>())
1373   Иначе
1373     Если (NumGroupsUsingCompareByName == 0)
1375       Вызывает TotalNonStackStats.Sort(FStatValueComparer())
1378     Иначе
1380       Вызывает TotalNonStackStats.Sort(FStatNameAndValueComparer())
1385 Если ( TargetFrame - LatestFrame > 1 )
1387   Вызывает ResizeFramesHistory( Params.MaxHistoryFrames.Get() )
1390 Вызывает RemoveFramesOutOfHistory(TargetFrame)
1392 Объявляет — const int32 NumFrames = History.Num();
1393 Вызывает check(NumFrames <= Params.MaxHistoryFrames.Get())
1394 Если ( NumFrames > 0 )
1396   Объявляет — FGameThreadStatsData* ToGame = new FGameThreadStatsData(false, GRenderStats);
1397   Записывает в ToGame->RootFilter значение RootString
1401   Вызывает AggregatedHierarchyHistory.CopyNameHierarchy( TotalHierarchyInclusive )
1404   Вызывает AggregatedFlatHistory.Reset( TotalAggregateInclusive.Num() )
1405   Цикл — for( int32 Index = 0; Index < TotalAggregateInclusive.Num(); ++Index )
1407     Объявляет — const FStatMessage& StatMessage = TotalAggregateInclusive[Index];
1408     Вызывает AggregatedFlatHistory.Emplace(StatMessage)
1412   Вызывает AggregatedFlatHistoryThreadBreakdown.Reset()
1413   Цикл — for(TMap<FName, TArray<FStatMessage>>::TConstIterator It(TotalAggregateInclusiveThreadBreakdown); It; ++It)
1415     Объявляет — TArray<FComplexStatMessage>& AggregatedFlatHistoryThreadBreakdownArray = AggregatedFlatHistoryThreadBreakdown.Add(It.Key());
1416     Перебор — for (const FStatMessage& StatMessage : It.Value())
1418       Вызывает AggregatedFlatHistoryThreadBreakdownArray.Emplace(StatMessage)
1423   Вызывает AggregatedNonStackStatsHistory.Reset( TotalNonStackStats.Num() )
1424   Цикл — for( int32 Index = 0; Index < TotalNonStackStats.Num(); ++Index )
1426     Объявляет — const FStatMessage& StatMessage = TotalNonStackStats[Index];
1427     Вызывает AggregatedNonStackStatsHistory.Emplace(StatMessage)
1431   Цикл — for( auto FrameIt = History.CreateConstIterator(); FrameIt; ++FrameIt )
1433     Вызывает SCOPE_CYCLE_COUNTER(STAT_Accumulate)
1434     Объявляет — const FHudFrame& Frame = FrameIt.Value();
1436     Вызывает AggregatedHierarchyHistory.MergeAddAndMinMax( Frame.HierarchyInclusive )
1438     Вызывает FComplexStatUtils::MergeAddAndMinMaxArray( AggregatedFlatHistory, Frame.InclusiveAggregate, EComplexStatField::IncSum, EComplexStatField::IncMax, EComplexStatField::IncMin )
1440     Цикл — for (TMap<FName, TArray<FStatMessage>>::TConstIterator It(Frame.InclusiveAggregateThreadBreakdown); It; ++It)
1442       Вызывает FComplexStatUtils::MergeAddAndMinMaxArray( AggregatedFlatHistoryThreadBreakdown.FindChecked(It.Key()), It.Value(), EComplexStatField::IncSum, EComplexStatField::IncMax, EComplexStatField::IncMin)
1445     Вызывает FComplexStatUtils::MergeAddAndMinMaxArray( AggregatedFlatHistory, Frame.ExclusiveAggregate, EComplexStatField::ExcSum, EComplexStatField::ExcMax, EComplexStatField::ExcMin)
1446     Вызывает FComplexStatUtils::MergeAddAndMinMaxArray( AggregatedNonStackStatsHistory, Frame.NonStackStats, EComplexStatField::IncSum, EComplexStatField::IncMax, EComplexStatField::IncMin)
1450   Вызывает AggregatedHierarchyHistory.Divide( NumFrames )
1451   Вызывает AggregatedHierarchyHistory.CopyExclusivesFromSelf()
1452   Если (Params.CullMs.Get() != 0.0f)
1454     Вызывает AggregatedHierarchyHistory.CullByCycles( int64( Params.CullMs.Get() / FPlatformTime::ToMilliseconds( 1 ) ) )
1456   Вызывает AggregatedHierarchyHistory.CullByDepth( Params.MaxHierarchyDepth.Get() )
1459   Вызывает AggregatedHierarchyHistory.Children.KeySort(FNameLexicalLess())
1461   Вызывает FComplexStatUtils::DiviveStatArray( AggregatedFlatHistory, NumFrames, EComplexStatField::IncSum, EComplexStatField::IncAve )
1462   Вызывает FComplexStatUtils::DiviveStatArray( AggregatedFlatHistory, NumFrames, EComplexStatField::ExcSum, EComplexStatField::ExcAve )
1464   Цикл — for(TMap<FName, TArray<FComplexStatMessage>>::TIterator It(AggregatedFlatHistoryThreadBreakdown); It; ++It)
1466     Вызывает FComplexStatUtils::DiviveStatArray(It.Value(), NumFrames, EComplexStatField::IncSum, EComplexStatField::IncAve)
1469   Вызывает FComplexStatUtils::DiviveStatArray( AggregatedNonStackStatsHistory, NumFrames, EComplexStatField::IncSum, EComplexStatField::IncAve )
1473   Объявляет — TArray<const FInternalGroup*> SortedInternalGroups;
1474   Вызывает SortedInternalGroups.Reserve(EnabledGroups.Num())
1475   Перебор — for (auto const& [Name, InternalGroup] : EnabledGroups)
1477     Вызывает SortedInternalGroups.Add(&InternalGroup)
1480   Вызывает SortedInternalGroups.Sort([](const FInternalGroup& LHS, const FInternalGroup& RHS) { return LHS.SortOrder >= RHS.SortOrder; })
1486   Перебор — for (const FInternalGroup* InternalGroupPtr : SortedInternalGroups)
1488     Объявляет — const FInternalGroup& InternalGroup = *InternalGroupPtr;
1489     Объявляет — const FName& GroupName = InternalGroup.GroupName;
1492     Вызывает ToGame->ActiveStatGroups.Add(new FActiveStatGroupInfo())
1493     Объявляет — FActiveStatGroupInfo& HudGroup = ToGame->ActiveStatGroups.Last();
1495     Вызывает ToGame->GroupNames.Add( GroupName )
1496     Вызывает ToGame->GroupDescriptions.Add( InternalGroup.GroupDescription )
1497     Записывает в HudGroup.ThreadBudgetMap значение InternalGroup.ThreadBudgetMap
1498     Записывает в HudGroup.BudgetIgnoreStats значение InternalGroup.BudgetIgnoreStats
1500     Если (Params.bSlowMode)
1503       Вызывает LinearizeSlowStackForItems( AggregatedHierarchyHistory, HudGroup.HierAggregate, HudGroup.Indentation, 0 )
1505     Иначе
1507       Если ( InternalGroup.DisplayMode & EStatDisplayMode::Hierarchical )
1510         Вызывает LinearizeStackForItems( AggregatedHierarchyHistory, InternalGroup.EnabledItems, HudGroup.HierAggregate, HudGroup.Indentation, 0 )
1513       Если ( InternalGroup.DisplayMode & EStatDisplayMode::Flat )
1516         Цикл — for( int32 Index = 0; Index < AggregatedFlatHistory.Num(); ++Index )
1518           Объявляет — const FComplexStatMessage& AggregatedStatMessage = AggregatedFlatHistory[Index];
1519           Объявляет — const bool bIsNonStackStat = !AggregatedStatMessage.NameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration);
1520           Объявляет — const bool bToBeAdded = InternalGroup.EnabledItems.Contains( AggregatedStatMessage.NameAndInfo.GetRawName() );
1521           Если ( bToBeAdded )
1523             Вызывает HudGroup.FlatAggregate.Add( AggregatedStatMessage )
1527         Цикл — for(TMap<FName, TArray<FComplexStatMessage>>::TConstIterator It(AggregatedFlatHistoryThreadBreakdown); It; ++It)
1529           Объявляет — const TArray<FComplexStatMessage>& SrcArray = It.Value();
1531           Перебор — for(const FComplexStatMessage& AggregatedStatMessage : SrcArray)
1533             Объявляет — const bool bToBeAdded = InternalGroup.EnabledItems.Contains(AggregatedStatMessage.NameAndInfo.GetRawName());
1534             Если (bToBeAdded)
1536               Объявляет — TArray<FComplexStatMessage>& DestArray = HudGroup.FlatAggregateThreadBreakdown.FindOrAdd(It.Key());
1537               Вызывает DestArray.Add( AggregatedStatMessage )
1544       Цикл — for( int32 Index = 0; Index < AggregatedNonStackStatsHistory.Num(); ++Index )
1546         Объявляет — const FComplexStatMessage& AggregatedStatMessage = AggregatedNonStackStatsHistory[Index];
1547         Объявляет — const bool bIsMemory = AggregatedStatMessage.NameAndInfo.GetFlag( EStatMetaFlags::IsMemory );
1548         Объявляет — const bool bIsGpu = AggregatedStatMessage.NameAndInfo.GetFlag( EStatMetaFlags::IsGPU );
1550         Объявляет — TArray<FComplexStatMessage>& Dest = bIsGpu ? HudGroup.GpuStatsAggregate : (bIsMemory ? HudGroup.MemoryAggregate : HudGroup.CountersAggregate);
1552         Объявляет — const bool bToBeAdded = InternalGroup.EnabledItems.Contains( AggregatedStatMessage.NameAndInfo.GetRawName() );
1553         Если ( bToBeAdded )
1555           Вызывает Dest.Add(AggregatedStatMessage)
1561     Перебор — for (auto& HierIt : HudGroup.HierAggregate)
1563       Объявляет — FComplexStatMessage& StatMessage = HierIt;
1564       Объявляет — const FString StatDescription = StatMessage.NameAndInfo.GetDescription();
1565       Если (StatDescription.Contains( FStatConstants::ThreadNameMarker ))
1567         Вызывает StatMessage.NameAndInfo.SetRawName( StatMessage.NameAndInfo.GetShortName() )
1572   Цикл — for (auto It = Stats.MemoryPoolToCapacityLongName.CreateConstIterator(); It; ++It)
1574     Объявляет — const FName LongName = It.Value();
1577     Объявляет — const FString LongNameStr = LongName.ToString();
1578     Объявляет — const int32 Open = LongNameStr.Find("[");
1579     Объявляет — const int32 Close = LongNameStr.Find("]");
1580     Если (Open >= 0 && Close >= 0 && Open + 1 < Close)
1582       Объявляет — FString Abbrev = LongNameStr.Mid(Open + 1, Close - Open - 1);
1583       Вызывает ToGame->PoolAbbreviation.Add(It.Key(), Abbrev)
1587     Объявляет — FStatMessage const* Result = Stats.NotClearedEveryFrame.Find(LongName);
1588     Если (Result && Result->NameAndInfo.GetFlag(EStatMetaFlags::IsMemory))
1590       Объявляет — const int64 Capacity = Result->GetValue_int64();
1591       Если (Capacity > 0)
1593         Вызывает ToGame->PoolCapacity.Add(It.Key(), Capacity)
1599   Объявляет — const TIndirectArray<FActiveStatGroupInfo>& ActiveGroups = ToGame->ActiveStatGroups;
1600   Перебор — for(const FActiveStatGroupInfo& GroupInfo : ActiveGroups)
1602     Перебор — for(const FComplexStatMessage& StatMessage : GroupInfo.FlatAggregate)
1604       Объявляет — const FName StatName = StatMessage.GetShortName();
1605       Вызывает ToGame->NameToStatMap.Add(StatName, &StatMessage)
1610   Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.StatsHierToGame"), STAT_FSimpleDelegateGraphTask_StatsHierToGame, STATGROUP_TaskGraphTasks)
1614   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady ( FSimpleDelegateGraphTask::FDelegate::CreateRaw(&FLatestGameThreadStatsData::Get(), &FLatestGameThreadStatsData::NewData, ToGame), GET_STATID(STAT_FSimpleDelegateGraphTask_StatsHierToGame), nullptr, ENamedThreads::GameThread )
```

<a id="sym-1203043"></a>

## FHUDGroupManager::NewFrame::FStatValueComparer::operator ()

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1287 · function

```
FORCEINLINE_STATS bool FHUDGroupManager::NewFrame::FStatValueComparer::operator ()(const FStatMessage & A,const FStatMessage & B) const
```

AST · строки 1287–1301

```
1290 Объявляет — const EStatDataType::Type DataTypeA = A.NameAndInfo.GetField<EStatDataType>();
1291 Объявляет — const EStatDataType::Type DataTypeB = B.NameAndInfo.GetField<EStatDataType>();
1292 Объявляет — const bool bAIsInt = DataTypeA == EStatDataType::ST_int64;
1293 Объявляет — const bool bBIsInt = DataTypeB == EStatDataType::ST_int64;
1294 Объявляет — const bool bAIsDbl = DataTypeA == EStatDataType::ST_double;
1295 Объявляет — const bool bBIsDbl = DataTypeB == EStatDataType::ST_double;
1297 Объявляет — const double ValueA = bAIsInt ? double(A.GetValue_int64()) : A.GetValue_double();
1298 Объявляет — const double ValueB = bBIsInt ? double(B.GetValue_int64()) : B.GetValue_double();
1300 Возвращает ValueA == ValueB ? FStatNameComparer<FStatMessage>()(A,B) : ValueA > ValueB
```

<a id="sym-1203044"></a>

## FHUDGroupManager::NewFrame::FStatNameAndValueComparer::operator ()

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1308 · function

```
FORCEINLINE_STATS bool FHUDGroupManager::NewFrame::FStatNameAndValueComparer::operator ()(const FStatMessage & A,const FStatMessage & B) const
```

AST · строки 1308–1321

```
1310 Объявляет — const bool bSortAByName = A.NameAndInfo.GetSortByName();
1311 Объявляет — const bool bSortBByName = B.NameAndInfo.GetSortByName();
1313 Если (bSortAByName)
1315   Возвращает bSortBByName ? NameComparer(A, B) : true
1317 Иначе
1319   Возвращает bSortBByName ? false : ValueComparer(A, B)
```

<a id="sym-1203045"></a>

## FHUDGroupManager::NewFrame::__anon4e5c90770102

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1481 · function

```
FHUDGroupManager::NewFrame::__anon4e5c90770102(const FInternalGroup& LHS, const FInternalGroup& RHS)
```

Лямбда AST · строки 1481–1483

```
1480 Захват лямбды — []
1482 Возвращает LHS.SortOrder >= RHS.SortOrder
```

<a id="sym-1203046"></a>

## FHUDGroupManager::RemoveFramesOutOfHistory

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1622 · function

```
void FHUDGroupManager::RemoveFramesOutOfHistory(int64 TargetFrame)
```

AST · строки 1622–1633

```
1624 Записывает в LatestFrame значение TargetFrame
1625 Цикл — for (auto It = History.CreateIterator(); It; ++It)
1627   Если (int32(LatestFrame - It.Key()) >= Params.MaxHistoryFrames.Get())
1629     Вызывает It.RemoveCurrent()
1632 Вызывает check(History.Num() <= Params.MaxHistoryFrames.Get())
```

<a id="sym-1203047"></a>

## FHUDGroupManager::GetStatsForNames

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1635 · function

```
void FHUDGroupManager::GetStatsForNames(TSet<FName> & out_EnabledItems,const TArray<FName> & ShortNames)
```

AST · строки 1635–1645

```
1637 Перебор — for (const FName& ShortName : ShortNames)
1639   Вызывает out_EnabledItems.Add(ShortName)
1640   Если (FStatMessage const* LongName = Stats.ShortNameToLongName.Find(ShortName))
1642     Вызывает out_EnabledItems.Add(LongName->NameAndInfo.GetRawName())
```

<a id="sym-1203048"></a>

## FHUDGroupManager::GetStatsForGroup

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1647 · function

```
void FHUDGroupManager::GetStatsForGroup(TSet<FName> & out_EnabledItems,const FName GroupName)
```

AST · строки 1647–1658

```
1649 Вызывает out_EnabledItems.Reset()
1651 Объявляет — TArray<FName> GroupItems;
1652 Вызывает Stats.Groups.MultiFind( GroupName, GroupItems )
1654 Вызывает GetStatsForNames(out_EnabledItems, GroupItems)
1656 Вызывает out_EnabledItems.Add(NAME_Self)
1657 Вызывает out_EnabledItems.Add(NAME_OtherChildren)
```

<a id="sym-1203049"></a>

## FHUDGroupManager::Get

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1660 · function

```
FHUDGroupManager & FHUDGroupManager::Get(FStatsThreadState const & Stats)
```

Границы Ctags · строки 1660–1664

```
1662 Объявляет — static FHUDGroupManager Singleton(Stats);
1663 Возвращает Singleton
```

<a id="sym-1203050"></a>

## FGroupFilter::IsRoot

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1667 · function

```
bool FGroupFilter::IsRoot(const FName & MessageName) const
```

AST · строки 1667–1681

```
1669 Объявляет — bool bIsRoot = false;
1670 Если (bool* bResult = HudGroupManager->RootFilterCache.Find(MessageName))
1672   Записывает в bIsRoot значение *bResult
1674 Иначе
1676   Записывает в bIsRoot значение MessageName.ToString().Contains(RootFilter)
1677   Вызывает HudGroupManager->RootFilterCache.Add(MessageName, bIsRoot)
1680 Возвращает bIsRoot
```

<a id="sym-1203051"></a>

## DumpFrame

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1694 · function

```
void DumpFrame(int64 Frame)
```

AST · строки 1694–1702

```
1696 Объявляет — FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
1697 Объявляет — int64 Latest = Stats.GetLatestValidFrame();
1698 Вызывает check(Latest > 0)
1699 Вызывает DumpHistoryFrame(Stats, Latest, DumpCull, GMaxDepth, *GNameFilter)
1700 Вызывает Stats.NewFrameDelegate.Remove(GDumpFrameDelegateHandle)
1701 Вызывает StatsPrimaryEnableSubtract()
```

<a id="sym-1203052"></a>

## DumpCPU

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1704 · function

```
void DumpCPU(int64 Frame)
```

AST · строки 1704–1712

```
1706 Объявляет — FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
1707 Объявляет — int64 Latest = Stats.GetLatestValidFrame();
1708 Вызывает check(Latest > 0)
1709 Вызывает DumpCPUSummary(Stats, Latest)
1710 Вызывает Stats.NewFrameDelegate.Remove(GDumpCPUDelegateHandle)
1711 Вызывает StatsPrimaryEnableSubtract()
```

<a id="sym-1203053"></a>

## FDumpMultiple::FDumpMultiple

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1726 · function

```
FDumpMultiple::FDumpMultiple()
```

AST · строки 1726–1736

```
1727 Инициализирует — : Stats(FStatsThreadState::GetLocalState()) , bAverage(true) , bSum(false) , NumFrames(0) , NumFramesToGo(0) , Stack(NULL)
1734 Вызывает StatsPrimaryEnableAdd()
1735 Записывает в NewFrameDelegateHandle значение Stats.NewFrameDelegate.AddRaw(this, &FDumpMultiple::NewFrame)
```

<a id="sym-1203054"></a>

## FDumpMultiple::~FDumpMultiple

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1738 · function

```
FDumpMultiple::~FDumpMultiple()
```

AST · строки 1738–1782

```
1740 Если (Stack && NumFrames)
1742   Если (bAverage)
1744     Если (NumFrames > 1)
1746       Вызывает Stack->Divide(NumFrames)
1748     Вызывает UE_LOGF(LogStats, Log, "------------------ %d frames, average ---------------", NumFrames )
1750   Иначе
1750     Если (bSum)
1752       Вызывает UE_LOGF(LogStats, Log, "------------------ %d frames, sum ---------------", NumFrames )
1754     Иначе
1756       Вызывает UE_LOGF(LogStats, Log, "------------------ %d frames, max ---------------", NumFrames )
1758   Вызывает Stack->AddNameHierarchy()
1759   Вызывает Stack->AddSelf()
1760   Если (DumpCull != 0.0f)
1762     Вызывает Stack->CullByCycles( int64( DumpCull / FPlatformTime::ToMilliseconds( 1 ) ) )
1764   Если (!GNameFilter.IsEmpty() && !GLeafFilter.IsEmpty())
1766     Вызывает UE_LOGF(LogStats, Log, "You can't have both a root and a leaf filter (though this wouldn't be hard to add).")
1768   Иначе
1768     Если (!GLeafFilter.IsEmpty())
1770       Вызывает Stack->DebugPrintLeafFilter(*GLeafFilter)
1772     Иначе
1774       Вызывает Stack->DebugPrint(*GNameFilter, GMaxDepth)
1776   Операция — delete Stack
1777   Записывает в Stack значение NULL
1779 Вызывает Stats.NewFrameDelegate.Remove(NewFrameDelegateHandle)
1780 Вызывает StatsPrimaryEnableSubtract()
1781 Записывает в DumpMultiple значение NULL
```

<a id="sym-1203055"></a>

## FDumpMultiple::NewFrame

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1784 · function

```
void FDumpMultiple::NewFrame(int64 TargetFrame)
```

AST · строки 1784–1809

```
1786 Если (!Stack)
1788   Записывает в Stack значение new FRawStatStackNode()
1789   Вызывает Stats.UncondenseStackStats(TargetFrame, *Stack)
1791 Иначе
1793   Объявляет — FRawStatStackNode FrameStack;
1794   Вызывает Stats.UncondenseStackStats(TargetFrame, FrameStack)
1795   Если (bAverage || bSum)
1797     Вызывает Stack->MergeAdd(FrameStack)
1799   Иначе
1801     Вызывает Stack->MergeMax(FrameStack)
1804 Операция — NumFrames++
1805 Если (NumFrames >= NumFramesToGo)
1807   Операция — delete this
```

<a id="sym-1203056"></a>

## FDumpSpam::FDumpSpam

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1822 · function

```
FDumpSpam::FDumpSpam()
```

AST · строки 1822–1830

```
1823 Инициализирует — : Stats(FStatsThreadState::GetLocalState()) , TotalCount(0) , NumPackets(0)
1827 Вызывает FThreadStats::EnableRawStats()
1828 Вызывает StatsPrimaryEnableAdd()
1829 Записывает в NewRawStatPacketDelegateHandle значение Stats.NewRawStatPacket.AddRaw(this, &FDumpSpam::NewFrame)
```

<a id="sym-1203057"></a>

## FDumpSpam::~FDumpSpam

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1832 · function

```
FDumpSpam::~FDumpSpam()
```

AST · строки 1832–1847

```
1834 Вызывает FThreadStats::DisableRawStats()
1835 Вызывает StatsPrimaryEnableSubtract()
1836 Вызывает UE_LOGF(LogStats, Log, "------------------ %d packets, %d total messages ---------------", NumPackets, TotalCount)
1838 Вызывает Counts.ValueSort(TGreater<int32>())
1840 Перебор — for (auto& Pair : Counts)
1842   Вызывает UE_LOGF(LogStats, Log, "%10d	  %ls", Pair.Value, *Pair.Key.ToString())
1845 Вызывает Stats.NewRawStatPacket.Remove(NewRawStatPacketDelegateHandle)
1846 Записывает в DumpSpam значение NULL
```

<a id="sym-1203058"></a>

## FDumpSpam::NewFrame

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1849 · function

```
void FDumpSpam::NewFrame(const FStatPacket * Packet)
```

AST · строки 1849–1866

```
1851 Операция — NumPackets++
1852 Обновляет TotalCount операцией += с Packet->StatMessages.Num()
1853 Перебор — for( const FStatMessage& Message : Packet->StatMessages )
1855   Объявляет — FName Name = Message.NameAndInfo.GetRawName();
1856   Объявляет — int32* Existing = Counts.Find(Name);
1857   Если (Existing)
1859     Операция — (*Existing)++
1861   Иначе
1863     Вызывает Counts.Add(Name, 1)
```

<a id="sym-1203059"></a>

## PrintStatsHelpToOutputDevice

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1870 · function

```
void PrintStatsHelpToOutputDevice(FOutputDevice & Ar)
```

AST · строки 1870–1913

```
1872 Вызывает Ar.Log( TEXT("Empty stat command!"))
1873 Вызывает Ar.Log( TEXT("Here is the brief list of stats console commands"))
1874 Вызывает Ar.Log( TEXT("stat dumpframe [-ms=5.0] [-root=empty] [-depth=maxint] - dumps a frame of stats"))
1875 Вызывает Ar.Log( TEXT("	stat dumpframe -ms=.001 -root=initviews"))
1876 Вызывает Ar.Log( TEXT("	stat dumpframe -ms=.001 -root=shadow"))
1878 Вызывает Ar.Log( TEXT("stat dumpave|dumpmax|dumpsum  [-start | -stop | -num=30] [-ms=5.0] [-depth=maxint] - aggregate stats over multiple frames"))
1879 Вызывает Ar.Log( TEXT("stat dumphitches - toggles dumping hitches"))
1880 Вызывает Ar.Log( TEXT("stat dumpevents [-ms=0.2] [-all] - dumps events history for slow events, -all adds other threads besides game and render"))
1881 Вызывает Ar.Log( TEXT("stat dumpnonframe - dumps non-frame stats, usually memory stats"))
1882 Вызывает Ar.Log( TEXT("stat dumpcpu - dumps cpu stats"))
1884 Вызывает Ar.Log( TEXT("stat groupname[+] - toggles displaying stats group, + enables hierarchical display"))
1885 Вызывает Ar.Log( TEXT("stat hier -group=groupname [-sortby=name] [-maxhistoryframes=60] [-reset] [-maxdepth=4]"))
1886 Вызывает Ar.Log( TEXT("	- groupname is a stat group like initviews or statsystem"))
1887 Вызывает Ar.Log( TEXT("	- sortby can be name (by stat FName), callcount (by number of calls, only for scoped cycle counters), num(by total inclusive time)"))
1888 Вызывает Ar.Log( TEXT("	- maxhistoryframes (default 60, number of frames used to generate the stats displayed on the hud)"))
1889 Вызывает Ar.Log( TEXT("	- reset (reset the accumulated history)"))
1890 Вызывает Ar.Log( TEXT("	- maxdepth (default 4, maximum depth for the hierarchy)"))
1891 Вызывает Ar.Log( TEXT("stat none - disables drawing all stats groups"))
1893 Вызывает Ar.Log( TEXT("stat group list|listall|enable name|disable name|none|all|default - manages stats groups"))
1895 Ветка препроцессора — #if WITH_ENGINE
1897   Вызывает Ar.Log( TEXT( "stat display -font=small[tiny]" ) )
1898   Вызывает Ar.Log( TEXT( "	Changes stats rendering display options" ) )
1901 Ветка препроцессора — #if UE_ENABLE_STATS_FILE_DEPRECATED_IN_5_8
1902   Вызывает Ar.Log( TEXT("stat startfile - starts dumping a capture"))
1903   Вызывает Ar.Log( TEXT("stat stopfile - stops dumping a capture (regular, raw, memory)"))
1904   Вызывает Ar.Log( TEXT("stat startfileraw - starts dumping a raw capture"))
1905   Вызывает Ar.Log( TEXT("stat testfile - loads the last saved capture and dumps first, middle and last frame"))
1908 Вызывает Ar.Log( TEXT("stat toggledebug - toggles tracking the most memory expensive stats"))
1910 Вызывает Ar.Log( TEXT( "stat slow [-ms=1.0] [-depth=4] - toggles displaying the game and render thread stats" ) )
1912 Вызывает Ar.Log( TEXT("stat namedmarker #markername# - adds a custom marker to the stats stream"))
```

<a id="sym-1203060"></a>

## StatCmd

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 1918 · function

```
void StatCmd(FString InCmd,bool bStatCommand,FOutputDevice * Ar)
```

AST с фрагментами · строки 1918–2256

```
1920 Объявляет — const TCHAR* Cmd = *InCmd;
1921 Если (bStatCommand)
1923   Ветка препроцессора — #if STATS
1924     Объявляет — FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
1925     Записывает в DumpCull значение 1.0f
1926     Записывает в GMaxDepth значение MAX_int32
1927     Вызывает GNameFilter.Empty()
1928     Вызывает GLeafFilter.Empty()
1930     Вызывает FParse::Value(Cmd, TEXT("ROOT="), GNameFilter)
1931     Вызывает FParse::Value(Cmd, TEXT("LEAF="), GLeafFilter)
1932     Вызывает FParse::Value(Cmd, TEXT("MS="), DumpCull)
1933     Вызывает FParse::Value(Cmd, TEXT("DEPTH="), GMaxDepth)
1934     Если (FParse::Command(&Cmd, TEXT("DUMPFRAME")))
1936       Вызывает StatsPrimaryEnableAdd()
1937       Записывает в GDumpFrameDelegateHandle значение Stats.NewFrameDelegate.AddStatic(&DumpFrame)
1939     Иначе
1939       Если (FParse::Command(&Cmd, TEXT("DUMPNONFRAME")))
1941         Объявляет — FString MaybeGroup;
1942         Вызывает FParse::Token(Cmd, MaybeGroup, false)
1944         Вызывает DumpNonFrame(Stats, MaybeGroup.Len() == 0 ? NAME_None : FName(*(FString("STATGROUP_") + MaybeGroup)))
1946       Иначе
1946         Если (FParse::Command(&Cmd, TEXT("DUMPCPU")))
1948           Вызывает StatsPrimaryEnableAdd()
1949           Записывает в GDumpCPUDelegateHandle значение Stats.NewFrameDelegate.AddStatic(&DumpCPU)
1951         Иначе
1951           Если (FParse::Command(&Cmd, TEXT("STOP")))
1953             Операция — delete DumpMultiple
1955           Иначе
1955             Если (FParse::Command(&Cmd, TEXT("DUMPAVE")))
1957               Объявляет — bool bIsStart = FString(Cmd).Find(TEXT("-start")) != INDEX_NONE;
1958               Объявляет — bool bIsStop = FString(Cmd).Find(TEXT("-stop")) != INDEX_NONE;
1959               Операция — delete DumpMultiple
1960               Если (!bIsStop)
1962                 Записывает в DumpMultiple значение new FDumpMultiple()
1963                 Записывает в DumpMultiple->NumFramesToGo значение bIsStart ? MAX_int32 : 30
1964                 Вызывает FParse::Value(Cmd, TEXT("NUM="), DumpMultiple->NumFramesToGo)
1965                 Записывает в DumpMultiple->bAverage значение true
1966                 Записывает в DumpMultiple->bSum значение false
1969             Иначе
1969               Если (FParse::Command(&Cmd, TEXT("DUMPMAX")))
1971                 Объявляет — bool bIsStart = FString(Cmd).Find(TEXT("-start")) != INDEX_NONE;
1972                 Объявляет — bool bIsStop = FString(Cmd).Find(TEXT("-stop")) != INDEX_NONE;
1973                 Операция — delete DumpMultiple
1974                 Если (!bIsStop)
1976                   Записывает в DumpMultiple значение new FDumpMultiple()
1977                   Записывает в DumpMultiple->NumFramesToGo значение bIsStart ? MAX_int32 : 30
1978                   Вызывает FParse::Value(Cmd, TEXT("NUM="), DumpMultiple->NumFramesToGo)
1979                   Записывает в DumpMultiple->bAverage значение false
1980                   Записывает в DumpMultiple->bSum значение false
1983               Иначе
1983                 Если (FParse::Command(&Cmd, TEXT("DUMPSUM")))
1985                   Объявляет — bool bIsStart = FString(Cmd).Find(TEXT("-start")) != INDEX_NONE;
1986                   Объявляет — bool bIsStop = FString(Cmd).Find(TEXT("-stop")) != INDEX_NONE;
1987                   Операция — delete DumpMultiple
1988                   Если (!bIsStop)
1990                     Записывает в DumpMultiple значение new FDumpMultiple()
1991                     Записывает в DumpMultiple->NumFramesToGo значение bIsStart ? MAX_int32 : 30
1992                     Вызывает FParse::Value(Cmd, TEXT("NUM="), DumpMultiple->NumFramesToGo)
1993                     Записывает в DumpMultiple->bAverage значение false
1994                     Записывает в DumpMultiple->bSum значение true
1997                 Иначе
1997                   Если (FParse::Command(&Cmd, TEXT("DUMPSPAM")))
1999                     Объявляет — bool bIsStart = FString(Cmd).Find(TEXT("-start")) != INDEX_NONE;
2000                     Объявляет — bool bIsStop = FString(Cmd).Find(TEXT("-stop")) != INDEX_NONE;
2001                     Операция — delete DumpSpam
2002                     Если (!bIsStop)
2004                       Записывает в DumpSpam значение new FDumpSpam()
2007                   Иначе
2007                     Если (FParse::Command(&Cmd, TEXT("DUMPHITCHES")))
2009                       Объявляет — static bool bToggle = false;
2010                       Объявляет — static FDelegateHandle DumpHitchDelegateHandle;
2012                       Объявляет — bool bIsStart = FString(Cmd).Find(TEXT("-start")) != INDEX_NONE;
2013                       Объявляет — bool bIsStop = FString(Cmd).Find(TEXT("-stop")) != INDEX_NONE;
2015                       Если (bIsStart && bToggle)
2016                         Завершает вызов без значения
2018                       Если (bIsStop && !bToggle)
2019                         Завершает вызов без значения
2021                       Записывает в bToggle значение !bToggle
2022                       Если (bToggle)
2024                         Вызывает StatsPrimaryEnableAdd()
2025                         Записывает в HitchIndex значение 0
2026                         Записывает в TotalHitchTime значение 0.0
2027                         Записывает в DumpHitchDelegateHandle значение Stats.NewFrameDelegate.AddStatic(&DumpHitch)
2029                       Иначе
2031                         Вызывает StatsPrimaryEnableSubtract()
2032                         Вызывает Stats.NewFrameDelegate.Remove(DumpHitchDelegateHandle)
2033                         Вызывает UE_LOGF(LogStats, Log, "**************************** %d hitches	%8.0fms total hitch time", HitchIndex, TotalHitchTime)
2035                       Если (Ar)
2037                         Вызывает Ar->Logf(TEXT("dumphitches set to %d"), bToggle)
2040                     Иначе
2040                       Если (FParse::Command(&Cmd, TEXT("DumpEvents")))
2042                         Объявляет — float DumpEventsCullMS = 0.1f;
2043                         Вызывает FParse::Value(Cmd, TEXT("MS="), DumpEventsCullMS)
2044                         Объявляет — const bool bDisplayAllThreads = FParse::Param(Cmd, TEXT("all"));
2046                         Вызывает StatsPrimaryEnableAdd()
2047                         Записывает в DumpEventsDelegateHandle значение Stats.NewFrameDelegate.AddStatic(&DumpEventsOnce, DumpEventsCullMS, bDisplayAllThreads)
2049     Ветка препроцессора — #if UE_ENABLE_STATS_FILE_DEPRECATED_IN_5_8
2050       Объявляет — else if (FParse::Command(&Cmd, TEXT("STARTFILE")))
2052       Объявляет — FString Filename;
2053       Вызывает FParse::Token(Cmd, Filename, false)
2054       Вызывает FCommandStatsFile::Get().Start(Filename)
2056       Объявляет — else if (FParse::Command(&Cmd, TEXT("StartFileRaw")))
2058       Вызывает FThreadStats::EnableRawStats()
2059       Объявляет — FString Filename;
2060       Вызывает FParse::Token(Cmd, Filename, false)
2061       Вызывает FCommandStatsFile::Get().StartRaw(Filename)
2063       Объявляет — else if (FParse::Command(&Cmd, TEXT("STOPFILE")) || FParse::Command(&Cmd, TEXT("StopFileRaw")))
2067       Вызывает FCommandStatsFile::Get().Stop()
2068       Вызывает FThreadStats::DisableRawStats()
2070       Вызывает Stats.ResetStatsForRawStats()
2074       Если (FTaskGraphInterface::IsRunning())
2077         Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady ( FSimpleDelegateGraphTask::FDelegate::CreateRaw(&FLatestGameThreadStatsData::Get(), &FLatestGameThreadStatsData::NewData, (FGameThreadStatsData*)nullptr), TStatId(), nullptr, ENamedThreads::GameThread )
2083       Иначе
2085         Вызывает FLatestGameThreadStatsData::Get().NewData(nullptr)
2088       Объявляет — else if (FParse::Command(&Cmd, TEXT("TESTFILE")))
2090       Вызывает FCommandStatsFile::Get().TestLastSaved()
2093     Объявляет — else if (FParse::Command(&Cmd, TEXT("testdisable")))
2095     Вызывает FThreadStats::PrimaryDisableForever()
2097     Объявляет — else if (FParse::Command(&Cmd, TEXT("none")))
2099     Объявляет — FStatParams Params;
2100     Вызывает FHUDGroupManager::Get(Stats).HandleCommand(Params, false)
2102     Объявляет — else if (FParse::Command(&Cmd, TEXT("group")))
2104     Вызывает IStatGroupEnableManager::Get().StatGroupEnableManagerCommand(Cmd)
2106     Объявляет — else if (FParse::Command(&Cmd, TEXT("toggledebug")))
2108     Вызывает FStatsThreadState::GetLocalState().ToggleFindMemoryExtensiveStats()
2110     Объявляет — else if (FParse::Command(&Cmd, TEXT("namedmarker")))
2112     Объявляет — FString MarkerName;
2113     Вызывает FParse::Token(Cmd, MarkerName, false)
2115     Операция — struct FLocal { static void OnGameThread(FString InMarkerName) { const FName NAME_Marker = FName(*InMarkerName); STAT_ADD_CUSTOMMESSAGE_NAME(STAT_NamedMarker, NAME_Marker); UE_LOGF(LogStats, Log, "Added from console STAT_NamedMarker: %ls", *InMarkerName); } }
2125     Если (!MarkerName.IsEmpty())
2128       Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady ( FSimpleDelegateGraphTask::FDelegate::CreateStatic(&FLocal::OnGameThread, MarkerName), TStatId(), nullptr, ENamedThreads::GameThread )
2136     Объявляет — else if (FParse::Command(&Cmd, TEXT("hier")))
2138     Объявляет — FStatParams Params(Cmd);
2139     Вызывает FHUDGroupManager::Get(Stats).HandleCommand(Params, true)
2141     Объявляет — else if (FParse::Command(&Cmd, TEXT("slow")))
2143     Объявляет — FStatSlowParams Params(Cmd);
2144     Вызывает FHUDGroupManager::Get(Stats).HandleCommand(Params, true)
2146     Объявляет — else if (FParse::Command(&Cmd, TEXT("gpu")))
2149     Если (FCoreDelegates::StatCheckEnabled.IsBound())
2152       Объявляет — TSet<FName> GpuStatGroups;
2153       Перебор — for (auto const& [GroupName, StatName] : Stats.Groups)
2155         Объявляет — FName Category = Stats.ShortNameToLongName.FindChecked(StatName).NameAndInfo.GetGroupCategory();
2156         Если (Category == FStatNameAndInfo::GpuStatCategory)
2158           Вызывает GpuStatGroups.Add(GroupName)
2162       Если (GpuStatGroups.Num() > 0)
2165         Объявляет — bool bAllEnabled = true;
2166         Перебор — for (FName Group : GpuStatGroups)
2168           Объявляет — FString GroupName = Group.ToString();
2169           Вызывает GroupName.RemoveFromStart(TEXT("STATGROUP_"))
2171           Объявляет — bool bEnabled = false, bOtherEnabled = false;
2172           Вызывает FCoreDelegates::StatCheckEnabled.Broadcast(*GroupName, bEnabled, bOtherEnabled)
2174           Если (!bEnabled)
2176             Записывает в bAllEnabled значение false
2177             Выходит из ближайшего цикла или switch — break;
2181         Объявляет — bool bShouldBeEnabled = !bAllEnabled;
2184         Перебор — for (FName Group : GpuStatGroups)
2186           Объявляет — FString GroupName = Group.ToString();
2187           Вызывает GroupName.RemoveFromStart(TEXT("STATGROUP_"))
2189           Объявляет — bool bEnabled = false, bOtherEnabled = false;
2190           Вызывает FCoreDelegates::StatCheckEnabled.Broadcast(*GroupName, bEnabled, bOtherEnabled)
2192           Если (bEnabled != bShouldBeEnabled)
2194             Объявляет — FStatParams Params(Cmd);
2195             Вызывает Params.Group.Set(*GroupName)
2197             Вызывает FHUDGroupManager::Get(Stats).HandleCommand(Params, false)
2203     Операция — else
2206   Объявляет — FString MaybeGroup;
2207   Вызывает FParse::Token(Cmd, MaybeGroup, false)
2209   Если (MaybeGroup.Len() > 0)
2212     Объявляет — const int32 PlusPos = MaybeGroup.Len() - 1;
2213     Объявляет — const bool bHierarchy = MaybeGroup[MaybeGroup.Len() - 1] == TEXT('+');
2214     Если (bHierarchy)
2216       Вызывает MaybeGroup.RemoveAt(PlusPos, EAllowShrinking::No)
2219     Объявляет — const FName MaybeGroupFName = FName(*MaybeGroup);
2220     Ветка препроцессора — #if STATS
2222       Объявляет — FStatParams Params(Cmd);
2223       Вызывает Params.Group.Set(MaybeGroupFName)
2224       Вызывает FHUDGroupManager::Get(Stats).HandleCommand(Params, bHierarchy)
2226       Записывает в GRenderStats значение !FParse::Command(&Cmd, TEXT("-nodisplay"))
2227       Ветка препроцессора — #else
2229         Объявляет — bool bCurrentEnabled, bOthersEnabled;
2230         Вызывает HandleToggleCommandBroadcast(MaybeGroupFName, bCurrentEnabled, bOthersEnabled)
2233   Иначе
2239 Иначе
2241   Объявляет — FString MaybeBudget;
2242   Вызывает FParse::Token(Cmd, MaybeBudget, false)
2244   Если (MaybeBudget.Len() > 0)
2246     Ветка препроцессора — #if STATS
2248       Объявляет — FStatParams Params(Cmd);
2249       Записывает в Params.BudgetSection значение *MaybeBudget
2250       Вызывает Params.Group.Set(FName("Budget"))
2251       Объявляет — FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
2252       Вызывает FHUDGroupManager::Get(Stats).HandleCommand(Params, false)
```

<a id="sym-1203061"></a>

## StatCmd::FLocal::OnGameThread

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 2117 · function

```
void StatCmd::FLocal::OnGameThread(FString InMarkerName)
```

AST · строки 2117–2122

```
2119 Объявляет — const FName NAME_Marker = FName(*InMarkerName);
2120 Вызывает STAT_ADD_CUSTOMMESSAGE_NAME(STAT_NamedMarker, NAME_Marker)
2121 Вызывает UE_LOGF(LogStats, Log, "Added from console STAT_NamedMarker: %ls", *InMarkerName)
```

<a id="sym-1203062"></a>

## FStatCmdCore::Exec_Runtime

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 2263 · function

```
bool FStatCmdCore::Exec_Runtime(UWorld *,const TCHAR * Cmd,FOutputDevice & Ar)
```

Возвращает результат UE::Stats::DirectStatsCommand с аргументами Cmd,true,&Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2263–2267

```
2266 Возвращает UE::Stats::DirectStatsCommand(Cmd,true,&Ar)
```

<a id="sym-1203063"></a>

## UE::Stats::DirectStatsCommand

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 2273 · function

```
bool UE::Stats::DirectStatsCommand(const TCHAR * Cmd,bool bBlockForCompletion,FOutputDevice * Ar)
```

AST с фрагментами · строки 2273–2464

```
2275 Объявляет — bool bResult = false;
2276 Объявляет — const bool bStatCommand = FParse::Command(&Cmd, TEXT("stat"));
2277 Объявляет — const bool bBudgetCommand = FParse::Command(&Cmd, TEXT("budget"));
2279 Если (bStatCommand || bBudgetCommand)
2281   Объявляет — FString AddArgs;
2282   Объявляет — const TCHAR* TempCmd = Cmd;
2284   Объявляет — FString ArgNoWhitespaces = FDefaultValueHelper::RemoveWhitespaces(TempCmd);
2285   Объявляет — const bool bIsEmpty = ArgNoWhitespaces.IsEmpty();
2286   Ветка препроцессора — #if STATS
2287     Записывает в bResult значение true
2289     Если (bStatCommand)
2291       Если (bIsEmpty && Ar)
2293         Вызывает PrintStatsHelpToOutputDevice(*Ar)
2295       Ветка препроцессора — #if UE_ENABLE_STATS_FILE_DEPRECATED_IN_5_8
2296         Объявляет — else if (FParse::Command(&TempCmd, TEXT("STARTFILE")))
2298         Объявляет — FString Filename;
2299         Обновляет AddArgs операцией += с TEXT(" ")
2300         Если (FParse::Line(&TempCmd, Filename, true))
2302           Обновляет AddArgs операцией += с Filename
2304         Иначе
2306           Обновляет AddArgs операцией += с CreateProfileFilename(FStatConstants::StatsFileExtension, true)
2309         Объявляет — else if (FParse::Command(&TempCmd, TEXT("StartFileRaw")))
2311         Обновляет AddArgs операцией += с TEXT(" ")
2312         Обновляет AddArgs операцией += с CreateProfileFilename(FStatConstants::StatsFileRawExtension, true)
2315       Объявляет — else if (FParse::Command(&TempCmd, TEXT("DUMPFRAME")))
2318       Объявляет — else if (FParse::Command(&TempCmd, TEXT("DUMPNONFRAME")))
2321       Объявляет — else if (FParse::Command(&TempCmd, TEXT("DUMPCPU")))
2324       Объявляет — else if (FParse::Command(&TempCmd, TEXT("STOP")))
2327       Объявляет — else if (FParse::Command(&TempCmd, TEXT("DUMPAVE")))
2330       Объявляет — else if (FParse::Command(&TempCmd, TEXT("DUMPMAX")))
2333       Объявляет — else if (FParse::Command(&TempCmd, TEXT("DUMPSUM")))
2336       Объявляет — else if (FParse::Command(&TempCmd, TEXT("DUMPSPAM")))
2339       Объявляет — else if (FParse::Command(&TempCmd, TEXT("DUMPHITCHES")))
2342       Объявляет — else if (FParse::Command(&TempCmd, TEXT("DumpEvents")))
2345       Ветка препроцессора — #if UE_ENABLE_STATS_FILE_DEPRECATED_IN_5_8
2346         Объявляет — else if (FParse::Command(&TempCmd, TEXT("STOPFILE")))
2349         Объявляет — else if (FParse::Command(&TempCmd, TEXT("TESTFILE")))
2353       Объявляет — else if (FParse::Command(&TempCmd, TEXT("testdisable")))
2356       Объявляет — else if (FParse::Command(&TempCmd, TEXT("none")))
2359       Объявляет — else if (FParse::Command(&TempCmd, TEXT("group")))
2362       Объявляет — else if (FParse::Command(&TempCmd, TEXT("hier")))
2365       Объявляет — else if (FParse::Command(&TempCmd, TEXT("net")))
2368       Объявляет — else if (FParse::Command(&TempCmd, TEXT("toggledebug")))
2371       Объявляет — else if (FParse::Command(&TempCmd, TEXT("memoryprofiler")))
2374       Объявляет — else if (FParse::Command(&TempCmd, TEXT("slow")))
2377       Объявляет — else if (FParse::Command(&TempCmd, TEXT("gpu")))
2380       Объявляет — else if (FParse::Command(&TempCmd, TEXT("namedmarker")))
2383       Операция — else { bResult = false
2387       Объявляет — FString MaybeGroup;
2388       Если (FParse::Token(TempCmd, MaybeGroup, false) && MaybeGroup.Len() > 0)
2391         Объявляет — const int32 PlusPos = MaybeGroup.Len() - 1;
2392         Объявляет — const bool bHierarchy = MaybeGroup[MaybeGroup.Len() - 1] == TEXT('+');
2393         Если (bHierarchy)
2395           Вызывает MaybeGroup.RemoveAt(PlusPos, EAllowShrinking::No)
2398         Объявляет — const FName MaybeGroupFName = FName(*(FString("STATGROUP_") + MaybeGroup));
2399         Записывает в bResult значение FStatGroupGameThreadNotifier::Get().StatGroupNames.Contains(MaybeGroupFName)
2403     Иначе
2405       Объявляет — FString BudgetSection;
2406       Объявляет — const TCHAR* TmpCmd = Cmd;
2407       Если (FParse::Token(TmpCmd, BudgetSection, false) && BudgetSection.Len() > 0)
2409         Объявляет — FScopeLock BudgetINILock(&BudgetStatMapCS);
2411         Объявляет — FBudgetData& BudgetData = BudgetStatMapping.FindOrAdd(*BudgetSection);
2412         Записывает в BudgetData значение FBudgetData()
2413         Вызывает GConfig->GetArray(*BudgetSection, TEXT("Stats"), BudgetData.Stats, GEngineIni)
2415         Объявляет — TArray<FString> Lines;
2416         Вызывает GConfig->GetSection(*BudgetSection, Lines, GEngineIni)
2417         Перебор — for (const FString& Line : Lines)
2419           Если (!Line.Contains(TEXT("+Stats=")))
2421             Объявляет — FString ThreadName;
2422             Вызывает Line.Split(FString("="), &ThreadName, nullptr)
2423             Объявляет — float Budget = -1.f;
2424             Если (GConfig->GetFloat(*BudgetSection, *ThreadName, Budget, GEngineIni))
2426               Записывает в BudgetData.ThreadBudgetMap.FindOrAdd(FName(*ThreadName)) значение Budget
2431         Вызывает BudgetData.Process()
2438   Вызывает check(IsInGameThread())
2439   Если (!bIsEmpty)
2441     Объявляет — const FString FullCmd = FString(Cmd) + AddArgs;
2442     Ветка препроцессора — #if STATS
2444       Вызывает FLatestGameThreadStatsData::Get()
2445       Вызывает FStatGroupGameThreadNotifier::Get()
2447       Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.StatCmd"), STAT_FSimpleDelegateGraphTask_StatCmd, STATGROUP_TaskGraphTasks)
2451       Объявляет — UE::Tasks::FTask Task = GStatsPipe.Launch(UE_SOURCE_LOCATION, [FullCmd, bStatCommand, Ar] { StatCmd(FullCmd, bStatCommand, Ar); });
2452       Если (bBlockForCompletion)
2454         Вызывает Task.Wait()
2455         Вызывает GLog->FlushThreadedLogs()
2457       Ветка препроцессора — #else // STATS
2459         Вызывает StatCmd(FullCmd, bStatCommand, Ar)
2463 Возвращает bResult
```

<a id="sym-1203064"></a>

## UE::Stats::DirectStatsCommand::__anon4e5c90770202

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 2451 · function

```
UE::Stats::DirectStatsCommand::__anon4e5c90770202
```

Лямбда AST · строки 2451–2451

```
2451 Захват лямбды — [FullCmd, bStatCommand, Ar]
2451 Вызывает StatCmd(FullCmd, bStatCommand, Ar)
```

<a id="sym-1203065"></a>

## GetPermanentStats_StatsThread

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 2469 · function

```
void GetPermanentStats_StatsThread(TArray<FStatMessage> * OutStats)
```

AST · строки 2469–2483

```
2471 Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.GetPermanentStatsString_StatsThread"), STAT_FSimpleDelegateGraphTask_GetPermanentStatsString_StatsThread, STATGROUP_TaskGraphTasks)
2474 Вызывает SCOPE_CYCLE_COUNTER(STAT_FSimpleDelegateGraphTask_GetPermanentStatsString_StatsThread)
2476 Объявляет — FStatsThreadState& StatsData = FStatsThreadState::GetLocalState();
2477 Объявляет — TArray<FStatMessage>& Stats = *OutStats;
2478 Цикл — for (auto It = StatsData.NotClearedEveryFrame.CreateConstIterator(); It; ++It)
2480   Вызывает Stats.Add(It.Value())
2482 Вызывает Stats.Sort(FGroupSort())
```

<a id="sym-1203066"></a>

## GetPermanentStats

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 2485 · function

```
void GetPermanentStats(TArray<FStatMessage> & OutStats)
```

AST · строки 2485–2490

```
2487 Вызывает GStatsPipe .Launch(UE_SOURCE_LOCATION, [&OutStats] { GetPermanentStats_StatsThread(&OutStats); }) .Wait()
```

<a id="sym-1203067"></a>

## GetPermanentStats::__anon4e5c90770302

Source/Runtime/Core/Private/Stats/StatsCommand.cpp, строка 2488 · function

```
GetPermanentStats::__anon4e5c90770302
```

Лямбда AST · строки 2488–2488

```
2488 Захват лямбды — [&OutStats]
2488 Вызывает GetPermanentStats_StatsThread(&OutStats)
```

<a id="sym-1203068"></a>

## FRawStatStackNode::FRawStatStackNode

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 49 · function

```
FRawStatStackNode::FRawStatStackNode(FRawStatStackNode const & Other)
```

AST · строки 49–57

```
50 Инициализирует — : Meta(Other.Meta)
52 Вызывает Children.Empty(Other.Children.Num())
53 Цикл — for (TMap<FName, FRawStatStackNode*>::TConstIterator It(Other.Children); It; ++It)
55   Вызывает Children.Add(It.Key(), new FRawStatStackNode(*It.Value()))
```

<a id="sym-1203069"></a>

## FRawStatStackNode::MergeMax

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 59 · function

```
void FRawStatStackNode::MergeMax(FRawStatStackNode const & Other)
```

AST · строки 59–78

```
61 Вызывает check(Meta.NameAndInfo.GetRawName() == Other.Meta.NameAndInfo.GetRawName())
62 Если (Meta.NameAndInfo.GetField<EStatDataType>() != EStatDataType::ST_None && Meta.NameAndInfo.GetField<EStatDataType>() != EStatDataType::ST_FName)
64   Вызывает FStatsUtils::AccumulateStat(Meta, Other.Meta, EStatOperation::MaxVal)
66 Цикл — for (TMap<FName, FRawStatStackNode*>::TConstIterator It(Other.Children); It; ++It)
68   Объявляет — FRawStatStackNode* Child = Children.FindRef(It.Key());
69   Если (Child)
71     Вызывает Child->MergeMax(*It.Value())
73   Иначе
75     Вызывает Children.Add(It.Key(), new FRawStatStackNode(*It.Value()))
```

<a id="sym-1203070"></a>

## FRawStatStackNode::MergeAdd

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 80 · function

```
void FRawStatStackNode::MergeAdd(FRawStatStackNode const & Other)
```

AST · строки 80–99

```
82 Вызывает check(Meta.NameAndInfo.GetRawName() == Other.Meta.NameAndInfo.GetRawName())
83 Если (Meta.NameAndInfo.GetField<EStatDataType>() != EStatDataType::ST_None && Meta.NameAndInfo.GetField<EStatDataType>() != EStatDataType::ST_FName)
85   Вызывает FStatsUtils::AccumulateStat(Meta, Other.Meta, EStatOperation::Add)
87 Цикл — for (TMap<FName, FRawStatStackNode*>::TConstIterator It(Other.Children); It; ++It)
89   Объявляет — FRawStatStackNode* Child = Children.FindRef(It.Key());
90   Если (Child)
92     Вызывает Child->MergeAdd(*It.Value())
94   Иначе
96     Вызывает Children.Add(It.Key(), new FRawStatStackNode(*It.Value()))
```

<a id="sym-1203071"></a>

## FRawStatStackNode::Divide

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 101 · function

```
void FRawStatStackNode::Divide(uint32 Div)
```

AST · строки 101–111

```
103 Если (Meta.NameAndInfo.GetField<EStatDataType>() != EStatDataType::ST_None && Meta.NameAndInfo.GetField<EStatDataType>() != EStatDataType::ST_FName)
105   Вызывает FStatsUtils::DivideStat(Meta, Div)
107 Цикл — for (TMap<FName, FRawStatStackNode*>::TIterator It(Children); It; ++It)
109   Вызывает It.Value()->Divide(Div)
```

<a id="sym-1203072"></a>

## FRawStatStackNode::CullByCycles

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 113 · function

```
void FRawStatStackNode::CullByCycles(int64 MinCycles)
```

AST · строки 113–155

```
115 Объявляет — FRawStatStackNode* Culled = nullptr;
116 Объявляет — const int32 NumChildren = Children.Num();
117 Цикл — for (TMap<FName, FRawStatStackNode*>::TIterator It( Children ); It; ++It)
119   Объявляет — FRawStatStackNode* Child = It.Value();
120   Объявляет — const int64 ChildCycles = Child->Meta.GetValue_Duration();
121   Если (FromPackedCallCountDuration_Duration( Child->Meta.GetValue_int64() ) < MinCycles)
124     Если (NumChildren > 1)
126       Если (!Culled)
128         Записывает в Culled значение new FRawStatStackNode( FStatMessage( NAME_OtherChildren, EStatDataType::ST_int64, nullptr, nullptr, nullptr, true, true, false ) )
129         Вызывает Culled->Meta.NameAndInfo.SetFlag( EStatMetaFlags::IsPackedCCAndDuration, true )
130         Вызывает Culled->Meta.Clear()
132       Вызывает FStatsUtils::AccumulateStat( Culled->Meta, Child->Meta, EStatOperation::Add, true )
133       Операция — delete Child
134       Вызывает It.RemoveCurrent()
136     Иначе
139       Цикл — for (TMap<FName, FRawStatStackNode*>::TIterator InnerIt( Child->Children ); InnerIt; ++InnerIt)
141         Операция — delete InnerIt.Value()
142         Вызывает InnerIt.RemoveCurrent()
146   Иначе
146     Если (NumChildren > 0)
148       Вызывает Child->CullByCycles( MinCycles )
151 Если (Culled)
153   Вызывает Children.Add( NAME_OtherChildren, Culled )
```

<a id="sym-1203073"></a>

## FRawStatStackNode::CullByDepth

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 157 · function

```
void FRawStatStackNode::CullByDepth(int32 NoCullLevels)
```

AST · строки 157–174

```
159 Объявляет — FRawStatStackNode* Culled = nullptr;
160 Объявляет — const int32 NumChildren = Children.Num();
161 Цикл — for (TMap<FName, FRawStatStackNode*>::TIterator It( Children ); It; ++It)
163   Объявляет — FRawStatStackNode* Child = It.Value();
164   Если (NoCullLevels < 1)
166     Операция — delete Child
167     Вызывает It.RemoveCurrent()
169   Иначе
171     Вызывает Child->CullByDepth( NoCullLevels - 1 )
```

<a id="sym-1203074"></a>

## FRawStatStackNode::ChildCycles

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 176 · function

```
int64 FRawStatStackNode::ChildCycles() const
```

AST · строки 176–185

```
178 Объявляет — int64 Total = 0;
179 Цикл — for (TMap<FName, FRawStatStackNode*>::TConstIterator It(Children); It; ++It)
181   Объявляет — FRawStatStackNode const* Child = It.Value();
182   Обновляет Total операцией += с FromPackedCallCountDuration_Duration(Child->Meta.GetValue_int64())
184 Возвращает Total
```

<a id="sym-1203075"></a>

## FRawStatStackNode::AddNameHierarchy

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 187 · function

```
void FRawStatStackNode::AddNameHierarchy(int32 CurrentPrefixDepth)
```

AST · строки 187–304

```
189 Если (Children.Num())
191   Если (Children.Num() > 1 && Meta.NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64 && Meta.NameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration))
193     Объявляет — TArray<FRawStatStackNode*> NewChildren;
194     Объявляет — TArray<FRawStatStackNode*> ChildArray;
195     Вызывает Children.GenerateValueArray(ChildArray)
196     Вызывает ChildArray.Sort(FStatNameComparer<FRawStatStackNode>())
197     Объявляет — TArray<TArray<FName> > ChildNames;
198     Вызывает ChildNames.Empty(ChildArray.Num())
199     Вызывает NewChildren.Empty(ChildArray.Num())
201     Объявляет — FString Name;
202     Цикл — for (int32 Index = 0; Index < ChildArray.Num(); Index++)
204       Объявляет — FRawStatStackNode& Child = *ChildArray[Index];
205       Вызывает ChildNames.AddDefaulted()
206       Объявляет — TArray<FName>& ParsedNames = ChildNames[Index];
208       Объявляет — TArray<FString> Parts;
209       Записывает в Name значение Child.Meta.NameAndInfo.GetRawName().ToString()
210       Если (Name.StartsWith(TEXT("//")))
213         Вызывает ParsedNames.Add(Child.Meta.NameAndInfo.GetRawName())
215       Иначе
217         Вызывает Name.ReplaceInline(TEXT("/"), TEXT("."))
218         Вызывает Name.ParseIntoArray(Parts, TEXT("."), true)
219         Вызывает check(Parts.Num())
220         Вызывает ParsedNames.Empty(Parts.Num())
221         Цикл — for (int32 PartIndex = 0; PartIndex < Parts.Num(); PartIndex++)
223           Вызывает ParsedNames.Add(*Parts[PartIndex])
228     Объявляет — int32 StartIndex = 0;
230     Цикл с условием — while (StartIndex < ChildArray.Num())
232       Объявляет — int32 MaxParts = ChildNames[StartIndex].Num() - CurrentPrefixDepth;
233       Объявляет — int32 NumWithCommonRoot = 1;
234       Если (MaxParts > 0)
236         Цикл — for (int32 TestIndex = StartIndex + 1; TestIndex < ChildArray.Num(); TestIndex++)
238           Если (CurrentPrefixDepth >= ChildNames[TestIndex].Num() || ChildNames[TestIndex][CurrentPrefixDepth] != ChildNames[StartIndex][CurrentPrefixDepth])
240             Выходит из ближайшего цикла или switch — break;
242           Операция — NumWithCommonRoot++
245       Если (NumWithCommonRoot < 2 || MaxParts < 1)
247         Вызывает ChildArray[StartIndex]->AddNameHierarchy()
248         Вызывает NewChildren.Add(ChildArray[StartIndex])
249         Операция — StartIndex++
250         Переходит к следующей итерации — continue;
252       Объявляет — int32 MaxCommonality = CurrentPrefixDepth + 1;
253       Объявляет — bool bOk = true;
254       Цикл — for (int32 TestDepth = CurrentPrefixDepth + 1; bOk && TestDepth < ChildNames[StartIndex].Num(); TestDepth++)
256         Цикл — for (int32 TestIndex = StartIndex + 1; bOk && TestIndex < StartIndex + NumWithCommonRoot; TestIndex++)
258           Если (TestDepth >= ChildNames[TestIndex].Num() || ChildNames[TestIndex][TestDepth] != ChildNames[StartIndex][TestDepth])
260             Записывает в bOk значение false
263         Если (bOk)
265           Записывает в MaxCommonality значение TestDepth + 1
268       Объявляет — FString NewName("NameFolder//");
269       Цикл — for (int32 TestDepth = 0; TestDepth < MaxCommonality; TestDepth++)
271         Обновляет NewName операцией += с ChildNames[StartIndex][TestDepth].ToString()
272         Обновляет NewName операцией += с TEXT(".")
274       Обновляет NewName операцией += с TEXT("..")
275       Объявляет — FStatMessage Group(ChildArray[StartIndex]->Meta);
276       Объявляет — FName NewFName(*NewName);
277       Вызывает Group.NameAndInfo.SetRawName(NewFName)
278       Вызывает Group.Clear()
279       Объявляет — FRawStatStackNode* NewNode = new FRawStatStackNode(Group);
280       Вызывает NewChildren.Add(NewNode)
281       Цикл — for (int32 TestIndex = StartIndex; TestIndex < StartIndex + NumWithCommonRoot; TestIndex++)
283         Вызывает FStatsUtils::AccumulateStat(NewNode->Meta, ChildArray[TestIndex]->Meta, EStatOperation::Add, true)
284         Вызывает NewNode->Children.Add(ChildArray[TestIndex]->Meta.NameAndInfo.GetRawName(), ChildArray[TestIndex])
286       Вызывает NewNode->AddNameHierarchy(MaxCommonality)
287       Обновляет StartIndex операцией += с NumWithCommonRoot
289     Вызывает Children.Empty(NewChildren.Num())
290     Цикл — for (int32 Index = 0; Index < NewChildren.Num(); Index++)
292       Вызывает Children.Add(NewChildren[Index]->Meta.NameAndInfo.GetRawName(), NewChildren[Index])
295   Иначе
297     Цикл — for (TMap<FName, FRawStatStackNode*>::TIterator It(Children); It; ++It)
299       Объявляет — FRawStatStackNode* Child = It.Value();
300       Вызывает Child->AddNameHierarchy()
```

<a id="sym-1203076"></a>

## FRawStatStackNode::AddSelf

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 306 · function

```
void FRawStatStackNode::AddSelf()
```

AST · строки 306–330

```
308 Если (Children.Num())
310   Если (Meta.NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64 && Meta.NameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration))
312     Объявляет — FStatMessage Self(Meta);
313     Объявляет — int64 MyTime = Self.GetValue_Duration();
314     Обновляет MyTime операцией -= с ChildCycles()
315     Если (MyTime > 0)
317       Записывает в Self.GetValue_int64() значение ToPackedCallCountDuration( FromPackedCallCountDuration_CallCount(Self.GetValue_int64()), (uint32)MyTime)
320       Вызывает Self.NameAndInfo.SetRawName(NAME_Self)
321       Вызывает Children.Add(NAME_Self, new FRawStatStackNode(Self))
324   Цикл — for (TMap<FName, FRawStatStackNode*>::TIterator It(Children); It; ++It)
326     Объявляет — FRawStatStackNode* Child = It.Value();
327     Вызывает Child->AddSelf()
```

<a id="sym-1203077"></a>

## FRawStatStackNode::DebugPrint

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 332 · function

```
void FRawStatStackNode::DebugPrint(TCHAR const * Filter,int32 InMaxDepth,int32 Depth) const
```

AST · строки 332–372

```
334 Если (Depth <= InMaxDepth)
336   Если (!Filter || !*Filter)
338     Объявляет — FString TmpDebugStr = FStatsUtils::DebugPrint(Meta);
339     Вызывает UE_LOGF(LogStats, Log, "%ls%ls", FCString::Spc(FMath::Min(TCStringSpcHelper<TCHAR>::MAX_SPACES, Depth*2)), *TmpDebugStr)
342   Объявляет — static int64 MinPrint = -1;
343   Если (Children.Num())
345     Объявляет — TArray<FRawStatStackNode*> ChildArray;
346     Вызывает Children.GenerateValueArray(ChildArray)
347     Вызывает ChildArray.Sort( FStatDurationComparer<FRawStatStackNode>() )
348     Цикл — for (int32 Index = 0; Index < ChildArray.Num(); Index++)
350       Если (ChildArray[Index]->Meta.GetValue_Duration() < MinPrint)
352         Выходит из ближайшего цикла или switch — break;
354       Если (Filter && *Filter)
356         Если (ChildArray[Index]->Meta.NameAndInfo.GetRawName().ToString().Contains(Filter))
358           Вызывает ChildArray[Index]->DebugPrint(nullptr, InMaxDepth, 0)
360         Иначе
362           Вызывает ChildArray[Index]->DebugPrint(Filter, InMaxDepth, 0)
365       Иначе
367         Вызывает ChildArray[Index]->DebugPrint(Filter, InMaxDepth, Depth + 1)
```

<a id="sym-1203078"></a>

## FRawStatStackNode::DebugPrintLeafFilter

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 374 · function

```
void FRawStatStackNode::DebugPrintLeafFilter(TCHAR const * Filter) const
```

AST · строки 374–378

```
376 Объявляет — TArray<FString> Stack;
377 Вызывает DebugPrintLeafFilterInner(Filter, 0, Stack)
```

<a id="sym-1203079"></a>

## FRawStatStackNode::DebugPrintLeafFilterInner

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 380 · function

```
void FRawStatStackNode::DebugPrintLeafFilterInner(TCHAR const * Filter,int32 Depth,TArray<FString> & Stack) const
```

AST · строки 380–425

```
383 Объявляет — FString TmpDebugStr = FStatsUtils::DebugPrint(Meta);
384 Вызывает Stack.Add(TmpDebugStr)
386 Если (!Filter || !*Filter)
388   Объявляет — int32 Offset = 1 + Depth - Stack.Num();
389   Вызывает check(Offset >= 0)
390   Цикл — for (int32 Index = 0; Index < Stack.Num(); Index++)
392     Вызывает UE_LOGF(LogStats, Log, "%ls%ls", FCString::Spc((Index + Offset) * 2), *Stack[Index])
394   Вызывает Stack.Reset()
396 Иначе
398   Объявляет — static int64 MinPrint = -1;
399   Если (Children.Num())
401     Объявляет — TArray<FRawStatStackNode*> ChildArray;
402     Вызывает Children.GenerateValueArray(ChildArray)
403     Вызывает ChildArray.Sort(FStatDurationComparer<FRawStatStackNode>())
404     Цикл — for (int32 Index = 0; Index < ChildArray.Num(); Index++)
406       Если (ChildArray[Index]->Meta.GetValue_Duration() < MinPrint)
408         Выходит из ближайшего цикла или switch — break;
410       Если (ChildArray[Index]->Meta.NameAndInfo.GetRawName().ToString().Contains(Filter))
412         Вызывает ChildArray[Index]->DebugPrintLeafFilterInner(nullptr, Depth + 1, Stack)
414       Иначе
416         Вызывает ChildArray[Index]->DebugPrintLeafFilterInner(Filter, Depth + 1, Stack)
420   Если (Stack.Num())
422     Вызывает Stack.Pop()
```

<a id="sym-1203080"></a>

## FRawStatStackNode::Encode

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 428 · function

```
void FRawStatStackNode::Encode(TArray<FStatMessage> & OutStats) const
```

AST · строки 428–446

```
430 Объявляет — FStatMessage& NewStat = OutStats.Add_GetRef(Meta);
431 Если (Children.Num())
433   Вызывает NewStat.NameAndInfo.SetField<EStatOperation>(EStatOperation::ChildrenStart)
434   Цикл — for (TMap<FName, FRawStatStackNode*>::TConstIterator It(Children); It; ++It)
436     Объявляет — FRawStatStackNode const* Child = It.Value();
437     Вызывает Child->Encode(OutStats)
439   Объявляет — FStatMessage& EndStat = OutStats.Emplace_GetRef(Meta);
440   Вызывает EndStat.NameAndInfo.SetField<EStatOperation>(EStatOperation::ChildrenEnd)
442 Иначе
444   Вызывает NewStat.NameAndInfo.SetField<EStatOperation>(EStatOperation::Leaf)
```

<a id="sym-1203081"></a>

## GetRawStatStackNodeAllocator

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 448 · function

```
TLockFreeFixedSizeAllocator<sizeof (FRawStatStackNode),PLATFORM_CACHE_LINE_SIZE> & GetRawStatStackNodeAllocator()
```

Границы Ctags · строки 448–452

```
450 Объявляет — static TLockFreeFixedSizeAllocator<sizeof(FRawStatStackNode), PLATFORM_CACHE_LINE_SIZE> TheAllocator;
451 Возвращает TheAllocator
```

<a id="sym-1203082"></a>

## FRawStatStackNode::operator new

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 454 · function

```
void * FRawStatStackNode::operator new(size_t Size)
```

AST · строки 454–458

```
456 Вызывает checkSlow(Size == sizeof(FRawStatStackNode))
457 Возвращает GetRawStatStackNodeAllocator().Allocate()
```

<a id="sym-1203083"></a>

## FRawStatStackNode::operator delete

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 460 · function

```
void FRawStatStackNode::operator delete(void * RawMemory)
```

AST · строки 460–463

```
462 Вызывает GetRawStatStackNodeAllocator().Free(RawMemory)
```

<a id="sym-1203084"></a>

## GetRawStatStackNodeAllocatorEx

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 469 · function

```
TLockFreeFixedSizeAllocator<sizeof (FComplexRawStatStackNode),PLATFORM_CACHE_LINE_SIZE> & GetRawStatStackNodeAllocatorEx()
```

Границы Ctags · строки 469–473

```
471 Объявляет — static TLockFreeFixedSizeAllocator<sizeof(FComplexRawStatStackNode), PLATFORM_CACHE_LINE_SIZE> TheAllocatorComplex;
472 Возвращает TheAllocatorComplex
```

<a id="sym-1203085"></a>

## FComplexRawStatStackNode::operator new

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 475 · function

```
void * FComplexRawStatStackNode::operator new(size_t Size)
```

AST · строки 475–479

```
477 Вызывает checkSlow(Size == sizeof(FComplexRawStatStackNode))
478 Возвращает GetRawStatStackNodeAllocatorEx().Allocate()
```

<a id="sym-1203086"></a>

## FComplexRawStatStackNode::operator delete

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 481 · function

```
void FComplexRawStatStackNode::operator delete(void * RawMemory)
```

AST · строки 481–484

```
483 Вызывает GetRawStatStackNodeAllocatorEx().Free(RawMemory)
```

<a id="sym-1203087"></a>

## FComplexRawStatStackNode::FComplexRawStatStackNode

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 486 · function

```
FComplexRawStatStackNode::FComplexRawStatStackNode(const FComplexRawStatStackNode & Other)
```

AST · строки 486–494

```
487 Инициализирует — : ComplexStat(Other.ComplexStat)
489 Вызывает Children.Empty(Other.Children.Num())
490 Цикл — for (auto It = Other.Children.CreateConstIterator(); It; ++It)
492   Вызывает Children.Add(It.Key(), new FComplexRawStatStackNode(*It.Value()))
```

<a id="sym-1203088"></a>

## FComplexRawStatStackNode::FComplexRawStatStackNode

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 496 · function

```
FComplexRawStatStackNode::FComplexRawStatStackNode(const FRawStatStackNode & Other)
```

AST · строки 496–504

```
497 Инициализирует — : ComplexStat(Other.Meta)
499 Вызывает Children.Empty(Other.Children.Num())
500 Цикл — for (auto It = Other.Children.CreateConstIterator(); It; ++It)
502   Вызывает Children.Add(It.Key(), new FComplexRawStatStackNode(*It.Value()))
```

<a id="sym-1203089"></a>

## FComplexRawStatStackNode::MergeAddAndMinMax

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 506 · function

```
void FComplexRawStatStackNode::MergeAddAndMinMax(const FRawStatStackNode & Other)
```

AST · строки 506–522

```
508 Вызывает FComplexStatUtils::AddAndMinMax( ComplexStat, Other.Meta, EComplexStatField::IncSum, EComplexStatField::IncMax, EComplexStatField::IncMin )
510 Цикл — for (auto It = Other.Children.CreateConstIterator(); It; ++It)
512   Объявляет — FComplexRawStatStackNode* Child = Children.FindRef(It.Key());
513   Если (Child)
515     Вызывает Child->MergeAddAndMinMax(*It.Value())
517   Иначе
519     Вызывает Children.Add(It.Key(), new FComplexRawStatStackNode(*It.Value()))
```

<a id="sym-1203090"></a>

## FComplexRawStatStackNode::Divide

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 524 · function

```
void FComplexRawStatStackNode::Divide(uint32 Div)
```

AST · строки 524–534

```
526 Если (ComplexStat.NameAndInfo.GetField<EStatDataType>() != EStatDataType::ST_None && ComplexStat.NameAndInfo.GetField<EStatDataType>() != EStatDataType::ST_FName)
528   Вызывает FComplexStatUtils::DivideStat( ComplexStat, Div, EComplexStatField::IncSum, EComplexStatField::IncAve )
530 Цикл — for (auto It = Children.CreateIterator(); It; ++It)
532   Вызывает It.Value()->Divide(Div)
```

<a id="sym-1203091"></a>

## FComplexRawStatStackNode::CullByCycles

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 536 · function

```
void FComplexRawStatStackNode::CullByCycles(int64 MinCycles)
```

AST · строки 536–571

```
538 Объявляет — FComplexRawStatStackNode* Culled = nullptr;
539 Объявляет — const int32 NumChildren = Children.Num();
540 Цикл — for (auto It = Children.CreateIterator(); It; ++It)
542   Объявляет — FComplexRawStatStackNode* Child = It.Value();
543   Объявляет — const int64 ChildCycles = Child->ComplexStat.GetValue_Duration( EComplexStatField::IncAve );
544   Если (ChildCycles < MinCycles)
547     Если (NumChildren > 1)
549       Операция — delete Child
550       Вызывает It.RemoveCurrent()
552     Иначе
555       Цикл — for (auto ChildIt = Child->Children.CreateIterator(); ChildIt; ++ChildIt)
557         Операция — delete ChildIt.Value()
558         Вызывает ChildIt.RemoveCurrent()
562   Иначе
562     Если (NumChildren > 0)
564       Вызывает Child->CullByCycles( MinCycles )
567 Если (Culled)
569   Вызывает Children.Add( NAME_OtherChildren, Culled )
```

<a id="sym-1203092"></a>

## FComplexRawStatStackNode::CullByDepth

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 573 · function

```
void FComplexRawStatStackNode::CullByDepth(int32 NoCullLevels)
```

AST · строки 573–590

```
575 Объявляет — FComplexRawStatStackNode* Culled = nullptr;
576 Объявляет — const int32 NumChildren = Children.Num();
577 Цикл — for (auto It = Children.CreateIterator(); It; ++It)
579   Объявляет — FComplexRawStatStackNode* Child = It.Value();
580   Если (NoCullLevels < 1)
582     Операция — delete Child
583     Вызывает It.RemoveCurrent()
585   Иначе
587     Вызывает Child->CullByDepth( NoCullLevels - 1 )
```

<a id="sym-1203093"></a>

## FComplexRawStatStackNode::CopyExclusivesFromSelf

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 592 · function

```
void FComplexRawStatStackNode::CopyExclusivesFromSelf()
```

AST · строки 592–609

```
594 Если (Children.Num())
596   Объявляет — const FComplexRawStatStackNode* SelfStat = Children.FindRef( NAME_Self );
597   Если (SelfStat)
599     Записывает в ComplexStat.GetValue_int64( EComplexStatField::ExcAve ) значение SelfStat->ComplexStat.GetValue_int64( EComplexStatField::IncAve )
600     Записывает в ComplexStat.GetValue_int64( EComplexStatField::ExcMax ) значение SelfStat->ComplexStat.GetValue_int64( EComplexStatField::IncMax )
603   Цикл — for (auto It = Children.CreateIterator(); It; ++It)
605     Объявляет — FComplexRawStatStackNode* Child = It.Value();
606     Вызывает Child->CopyExclusivesFromSelf()
```

<a id="sym-1203094"></a>

## FStatPacketArray::Empty

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 615 · function

```
void FStatPacketArray::Empty()
```

AST · строки 615–625

```
617 Объявляет — FStatsThreadState& State = FStatsThreadState::GetLocalState();
619 Цикл — for (int32 Index = 0; Index < Packets.Num(); Index++)
621   Вызывает State.NumStatMessages.Subtract(Packets[Index]->StatMessages.Num())
622   Операция — delete Packets[Index]
624 Вызывает Packets.Empty()
```

<a id="sym-1203095"></a>

## FStatsThreadState::FStatsThreadState

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 627 · function

```
FStatsThreadState::FStatsThreadState(int32 InHistoryFrames)
```

AST · строки 627–638

```
628 Инициализирует — : HistoryFrames(InHistoryFrames) , LastFullFrameMetaAndNonFrame(-1) , LastFullFrameProcessed(-1) , TotalNumStatMessages(0) , MaxNumStatMessages(0) , bFindMemoryExtensiveStats(false) , CurrentGameFrame(1) , CurrentRenderFrame(1) , CurrentEndOfPipeFrame(1)
637 Пустое тело функции.
```

<a id="sym-1203096"></a>

## FStatsThreadState::GetLocalState

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 640 · function

```
FStatsThreadState & FStatsThreadState::GetLocalState()
```

Границы Ctags · строки 640–644

```
642 Объявляет — static FStatsThreadState Singleton;
643 Возвращает Singleton
```

<a id="sym-1203097"></a>

## FStatsThreadState::GetOldestValidFrame

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 646 · function

```
int64 FStatsThreadState::GetOldestValidFrame() const
```

AST · строки 646–657

```
648 Объявляет — int64 Result = -1;
649 Цикл — for (auto It = GoodFrames.CreateConstIterator(); It; ++It)
651   Если ((Result == -1 || *It < Result) && *It <= LastFullFrameMetaAndNonFrame)
653     Записывает в Result значение *It
656 Возвращает Result
```

<a id="sym-1203098"></a>

## FStatsThreadState::GetLatestValidFrame

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 659 · function

```
int64 FStatsThreadState::GetLatestValidFrame() const
```

AST · строки 659–670

```
661 Объявляет — int64 Result = -1;
662 Цикл — for (auto It = GoodFrames.CreateConstIterator(); It; ++It)
664   Если (*It > Result && *It <= LastFullFrameMetaAndNonFrame)
666     Записывает в Result значение *It
669 Возвращает Result
```

<a id="sym-1203099"></a>

## FStatsThreadState::ScanForAdvance

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 679 · function

```
void FStatsThreadState::ScanForAdvance(const FStatMessagesArray & Data)
```

AST · строки 679–784

```
681 Если (CVarSpewStatsSpam.GetValueOnAnyThread())
683   Объявляет — static const int32 FramesPerSpew = 300;
684   Объявляет — static TMap<FName, int32> Profile;
685   Объявляет — static uint64 LastFrame = GFrameCounter;
686   Перебор — for (const FStatMessage& Item : Data)
688     Объявляет — FName ItemName = Item.NameAndInfo.GetRawName();
689     Операция — Profile.FindOrAdd(ItemName)++
691   Если (GFrameCounter > LastFrame + FramesPerSpew)
693     Записывает в LastFrame значение GFrameCounter
694     Вызывает Profile.ValueSort(TGreater<>())
695     Вызывает UE_LOGF(LogStats, Log, "---- stats spam profile -------------")
696     Перебор — for (TPair<FName, int32> Pair : Profile)
698       Объявляет — float PerFrame = float(Pair.Value) / float(FramesPerSpew);
700       Если (PerFrame < 50.0f)
702         Выходит из ближайшего цикла или switch — break;
704       Вызывает UE_LOGF(LogStats, Log, "       %6.0f    %ls", PerFrame, *Pair.Key.ToString())
706     Вызывает Profile.Reset()
709 Перебор — for (const FStatMessage& Item : Data)
711   Объявляет — EStatOperation::Type Op = Item.NameAndInfo.GetField<EStatOperation>();
712   Если (Op == EStatOperation::AdvanceFrameEventGameThread)
714     Вызывает check(Item.NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64)
715     Объявляет — int64 NewGameFrame = Item.GetValue_int64();
717     Если (NewGameFrame < 0)
719       Записывает в NewGameFrame значение -NewGameFrame
720       Вызывает BadFrames.Add(NewGameFrame - 1)
722     Если (CurrentGameFrame > STAT_FRAME_SLOP && CurrentGameFrame + 1 != NewGameFrame)
725       Вызывает check(CurrentGameFrame + 1 < NewGameFrame)
726       Цикл — for (int64 Frame = CurrentGameFrame + 1; Frame <= NewGameFrame; Frame ++)
728         Вызывает BadFrames.Add(Frame - 1)
731     Записывает в CurrentGameFrame значение NewGameFrame
733   Иначе
733     Если (Op == EStatOperation::AdvanceFrameEventRenderThread)
735       Вызывает check(Item.NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64)
736       Объявляет — int64 NewRenderFrame = Item.GetValue_int64();
738       Если (NewRenderFrame < 0)
740         Записывает в NewRenderFrame значение -NewRenderFrame
741         Вызывает BadFrames.Add(NewRenderFrame - 1)
744       Если (CurrentRenderFrame > STAT_FRAME_SLOP && CurrentRenderFrame + 1 != NewRenderFrame)
747         Вызывает check(CurrentRenderFrame + 1 < NewRenderFrame)
748         Цикл — for (int64 Frame = CurrentRenderFrame + 1; Frame <= NewRenderFrame; Frame ++)
750           Вызывает BadFrames.Add(Frame - 1)
753       Записывает в CurrentRenderFrame значение NewRenderFrame
755     Иначе
755       Если (Op == EStatOperation::AdvanceFrameEventEndOfPipe)
757         Вызывает check(Item.NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64)
758         Объявляет — int64 NewEndOfPipeFrame = Item.GetValue_int64();
760         Если (NewEndOfPipeFrame < 0)
762           Записывает в NewEndOfPipeFrame значение -NewEndOfPipeFrame
763           Вызывает BadFrames.Add(NewEndOfPipeFrame - 1)
766         Если (CurrentEndOfPipeFrame > STAT_FRAME_SLOP && CurrentEndOfPipeFrame + 1 != NewEndOfPipeFrame)
769           Вызывает check(CurrentEndOfPipeFrame + 1 < NewEndOfPipeFrame)
770           Цикл — for (int64 Frame = CurrentEndOfPipeFrame + 1; Frame <= NewEndOfPipeFrame; Frame++)
772             Вызывает BadFrames.Add(Frame - 1)
775         Записывает в CurrentEndOfPipeFrame значение NewEndOfPipeFrame
780 Если ( FThreadStats::bIsRawStatsActive )
782   Вызывает BadFrames.Empty()
```

<a id="sym-1203100"></a>

## FStatsThreadState::ScanForAdvance

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 786 · function

```
void FStatsThreadState::ScanForAdvance(FStatPacketArray & NewData)
```

AST · строки 786–824

```
788 Если (!FThreadStats::WillEverCollectData())
790   Завершает вызов без значения
793 Объявляет — uint32 Count = 0;
794 Перебор — for (FStatPacket* Packet : NewData.Packets)
796   Выбор ветви — switch (Packet->ThreadType)
798     Ветка EThreadType::Renderer
799       Вызывает Packet->AssignFrame( CurrentRenderFrame )
800       Выходит из ближайшего цикла или switch — break;
802     Ветка EThreadType::Game
803       Вызывает Packet->AssignFrame( CurrentGameFrame )
804       Выходит из ближайшего цикла или switch — break;
806     Ветка EThreadType::EndOfPipe
807       Вызывает Packet->AssignFrame( CurrentEndOfPipeFrame )
808       Выходит из ближайшего цикла или switch — break;
810     Ветка EThreadType::Other
812       Выходит из ближайшего цикла или switch — break;
814     Ветка default
815       Вызывает checkf( 0, TEXT( "Unknown thread type" ) )
818   Объявляет — const FStatMessagesArray& Data = Packet->StatMessages;
819   Вызывает ScanForAdvance(Data)
820   Обновляет Count операцией += с Data.Num()
822 Вызывает INC_DWORD_STAT_BY(STAT_StatFramePackets, NewData.Packets.Num())
823 Вызывает INC_DWORD_STAT_BY(STAT_StatFrameMessages, Count)
```

<a id="sym-1203101"></a>

## FStatsThreadState::ProcessMetaDataOnly

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 826 · function

```
void FStatsThreadState::ProcessMetaDataOnly(TArray64<FStatMessage> & Data)
```

AST · строки 826–835

```
828 Цикл — for (int64 Index = 0; Index < Data.Num(); Index++)
830   Объявляет — FStatMessage& Item = Data[Index];
831   Объявляет — EStatOperation::Type Op = Item.NameAndInfo.GetField<EStatOperation>();
832   Вызывает check(Op == EStatOperation::SetLongName)
833   Вызывает FindOrAddMetaData(Item)
```

<a id="sym-1203102"></a>

## FStatsThreadState::ToggleFindMemoryExtensiveStats

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 837 · function

```
void FStatsThreadState::ToggleFindMemoryExtensiveStats()
```

AST · строки 837–841

```
839 Записывает в bFindMemoryExtensiveStats значение !bFindMemoryExtensiveStats
840 Вызывает UE_LOGF(LogStats, Log, "bFindMemoryExtensiveStats is %ls now", bFindMemoryExtensiveStats?TEXT("enabled"):TEXT("disabled"))
```

<a id="sym-1203103"></a>

## FStatsThreadState::ProcessNonFrameStats

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 843 · function

```
void FStatsThreadState::ProcessNonFrameStats(FStatMessagesArray & Data,TSet<FName> * NonFrameStatsFound)
```

AST · строки 843–893

```
845 Перебор — for (FStatMessage& Item : Data)
847   Вызывает check(Item.NameAndInfo.GetFlag(EStatMetaFlags::DummyAlwaysOne))
848   Объявляет — EStatOperation::Type Op = Item.NameAndInfo.GetField<EStatOperation>();
849   Вызывает check(Op != EStatOperation::SetLongName)
850   Если (!Item.NameAndInfo.GetFlag(EStatMetaFlags::ShouldClearEveryFrame))
852     Если (!( Op != EStatOperation::CycleScopeStart && Op != EStatOperation::CycleScopeEnd && Op != EStatOperation::ChildrenStart && Op != EStatOperation::ChildrenEnd && Op != EStatOperation::Leaf && Op != EStatOperation::AdvanceFrameEventGameThread && Op != EStatOperation::AdvanceFrameEventRenderThread && Op != EStatOperation::AdvanceFrameEventEndOfPipe ))
863       Вызывает UE_LOGF(LogStats, Fatal, "Stat %ls was not cleared every frame, but was used with a scope cycle counter.", *Item.NameAndInfo.GetRawName().ToString() )
865     Иначе
865       Если (Op == EStatOperation::SpecialMessageMarker)
869       Иначе
871         Объявляет — FStatMessage* Result = NotClearedEveryFrame.Find(Item.NameAndInfo.GetRawName());
872         Если (!Result)
874           Вызывает UE_LOGF( LogStats, Error, "Stat %ls was cleared every frame, but we don't have metadata for it. Data loss." " (N.B. One cause for this can be duplicately named stats)", *Item.NameAndInfo.GetRawName().ToString() )
880         Иначе
882           Если (NonFrameStatsFound)
884             Вызывает NonFrameStatsFound->Add(Item.NameAndInfo.GetRawName())
886           Вызывает FStatsUtils::AccumulateStat(*Result, Item)
887           Записывает в Item значение *Result
888           Вызывает check(Item.NameAndInfo.GetField<EStatOperation>() == EStatOperation::Set)
```

<a id="sym-1203104"></a>

## FStatsThreadState::AddToHistoryAndEmpty

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 895 · function

```
void FStatsThreadState::AddToHistoryAndEmpty(FStatPacketArray & NewData)
```

AST · строки 895–1058

```
897 Если (!FThreadStats::WillEverCollectData())
899   Вызывает NewData.Empty()
900   Вызывает CondensedStackHistory.Empty()
901   Вызывает GoodFrames.Empty()
902   Вызывает BadFrames.Empty()
903   Вызывает NotClearedEveryFrame.Empty()
904   Вызывает ShortNameToLongName.Empty()
905   Вызывает Groups.Empty()
906   Вызывает History.Empty()
907   Вызывает EventsHistory.Empty()
908   Завершает вызов без значения
911 Перебор — for (FStatPacket* Packet : NewData.Packets)
913   Объявляет — int64 FrameNum = Packet->Frame;
914   Объявляет — FStatPacketArray& Frame = History.FindOrAdd(FrameNum);
915   Вызывает Frame.Packets.Add(Packet)
916   Если (FrameNum <= LastFullFrameMetaAndNonFrame && LastFullFrameMetaAndNonFrame != -1)
920     Вызывает ProcessNonFrameStats(Packet->StatMessages, nullptr)
924 Вызывает NewData.RemovePtrsButNoData()
928 Объявляет — TArray<int64> Frames;
929 Вызывает History.GenerateKeyArray(Frames)
930 Вызывает Frames.Sort()
932 Объявляет — int64 LatestFinishedFrame = FMath::Min<int64>(CurrentGameFrame, CurrentRenderFrame, CurrentEndOfPipeFrame) - 1;
934 Перебор — for (int64 FrameNum : Frames)
936   Если (LastFullFrameMetaAndNonFrame < 0)
938     Записывает в LastFullFrameMetaAndNonFrame значение FrameNum - 1
940   Если (FrameNum <= LatestFinishedFrame && FrameNum == LastFullFrameMetaAndNonFrame + 1)
942     Объявляет — FStatPacketArray& Frame = History.FindChecked(FrameNum);
944     Объявляет — FStatPacket const* PacketToCopyForNonFrame = nullptr;
946     Если ( bFindMemoryExtensiveStats )
948       Вызывает FindAndDumpMemoryExtensiveStats(Frame)
951     Объявляет — TSet<FName> NonFrameStatsFound;
952     Перебор — for (FStatPacket* Packet : Frame.Packets)
954       Вызывает ProcessNonFrameStats(Packet->StatMessages, &NonFrameStatsFound)
955       Если (!PacketToCopyForNonFrame && Packet->ThreadType == EThreadType::Game)
957         Записывает в PacketToCopyForNonFrame значение Packet
961     Если (PacketToCopyForNonFrame && !BadFrames.Contains(FrameNum))
964       Объявляет — FStatPacket* NonFramePacket = nullptr;
966       Перебор — for (const TPair<FName, FStatMessage>& It : NotClearedEveryFrame)
968         Если (!NonFrameStatsFound.Contains(It.Key))
970           Если (!NonFramePacket)
972             Записывает в NonFramePacket значение new FStatPacket(*PacketToCopyForNonFrame)
973             Вызывает Frame.Packets.Add(NonFramePacket)
976           Вызывает NonFramePacket->StatMessages.AddElement(It.Value)
980       Если (NonFramePacket)
982         Вызывает NumStatMessages.Add(NonFramePacket->StatMessages.Num())
985       Вызывает GoodFrames.Add(FrameNum)
987     Записывает в LastFullFrameMetaAndNonFrame значение FrameNum
991 Объявляет — const int64 NewLatestFrame = GetLatestValidFrame();
993 Если (NewLatestFrame > 0)
995   Вызывает check(GoodFrames.Contains(NewLatestFrame))
996   Если (NewLatestFrame > LastFullFrameProcessed)
998     Объявляет — int64 FirstNewFrame = FMath::Max<int64>(GetOldestValidFrame(), LastFullFrameProcessed + 1);
1002     Вызывает SCOPE_CYCLE_COUNTER(STAT_StatsBroadcast)
1003     Цикл — for (int64 Frame = FirstNewFrame; Frame <= NewLatestFrame; Frame++ )
1005       Если (IsFrameValid(Frame))
1007         Вызывает NewFrameDelegate.Broadcast(Frame)
1008         Записывает в LastFullFrameProcessed значение Frame
1015 Объявляет — const int64 MinFrameToKeep = LatestFinishedFrame - HistoryFrames;
1017 Цикл — for (auto It = BadFrames.CreateIterator(); It; ++It)
1019   Объявляет — const int64 ThisFrame = *It;
1020   Если (ThisFrame <= LastFullFrameMetaAndNonFrame && ThisFrame < MinFrameToKeep)
1022     Вызывает It.RemoveCurrent()
1025 Цикл — for (auto It = History.CreateIterator(); It; ++It)
1027   Объявляет — const int64 ThisFrame = It.Key();
1028   Если (ThisFrame <= LastFullFrameMetaAndNonFrame && ThisFrame < MinFrameToKeep)
1030     Вызывает It.RemoveCurrent()
1033 Цикл — for (auto It = EventsHistory.CreateIterator(); It; ++It)
1035   Объявляет — const int64 ThisFrame = It.Value().Frame;
1036   Если (ThisFrame <= LastFullFrameProcessed && ThisFrame < MinFrameToKeep)
1038     Вызывает It.RemoveCurrent()
1041 Цикл — for (auto It = CondensedStackHistory.CreateIterator(); It; ++It)
1043   Объявляет — const int64 ThisFrame = It.Key();
1044   Если (ThisFrame <= LastFullFrameProcessed && ThisFrame < MinFrameToKeep)
1046     Операция — delete It.Value()
1047     Вызывает It.RemoveCurrent()
1050 Цикл — for (auto It = GoodFrames.CreateIterator(); It; ++It)
1052   Объявляет — const int64 ThisFrame = *It;
1053   Если (!History.Contains(ThisFrame) && !CondensedStackHistory.Contains(ThisFrame))
1055     Вызывает It.RemoveCurrent()
```

<a id="sym-1203105"></a>

## FStatsThreadState::ProcessRawStats

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1061 · function

```
void FStatsThreadState::ProcessRawStats(FStatPacketArray & NewData)
```

AST · строки 1061–1094

```
1063 Если ( NewRawStatPacket.IsBound() )
1066   Цикл — for (int32 Index = 0; Index < StartupRawStats.Packets.Num(); Index++)
1068     Объявляет — const FStatPacket* StatPacket = StartupRawStats.Packets[Index];
1069     Вызывает NewRawStatPacket.Broadcast(StatPacket)
1071   Вызывает StartupRawStats.Empty()
1074   Цикл — for (int32 Index = 0; Index < NewData.Packets.Num(); Index++)
1076     Объявляет — const FStatPacket* StatPacket = NewData.Packets[Index];
1077     Вызывает NewRawStatPacket.Broadcast(StatPacket)
1081   Вызывает NewData.Empty()
1083 Иначе
1086   Цикл — for (int32 Index = 0; Index < NewData.Packets.Num(); Index++)
1088     Объявляет — FStatPacket* StatPacket = NewData.Packets[Index];
1089     Вызывает StartupRawStats.Packets.Add(StatPacket)
1092   Вызывает NewData.RemovePtrsButNoData()
```

<a id="sym-1203106"></a>

## FStatsThreadState::ResetRawStats

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1096 · function

```
void FStatsThreadState::ResetRawStats()
```

Передаёт управление StartupRawStats.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1096–1100

```
1099 Вызывает StartupRawStats.Empty()
```

<a id="sym-1203107"></a>

## FStatsThreadState::ResetRegularStats

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1102 · function

```
void FStatsThreadState::ResetRegularStats()
```

AST · строки 1102–1114

```
1108 Записывает в LastFullFrameMetaAndNonFrame значение -1
1109 Записывает в LastFullFrameProcessed значение -1
1110 Вызывает History.Empty()
1111 Вызывает CondensedStackHistory.Empty()
1112 Вызывает GoodFrames.Empty()
1113 Вызывает BadFrames.Empty()
```

<a id="sym-1203108"></a>

## FStatsThreadState::UpdateStatMessagesMemoryUsage

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1116 · function

```
void FStatsThreadState::UpdateStatMessagesMemoryUsage()
```

AST · строки 1116–1148

```
1118 Объявляет — const int32 CurrentNumStatMessages = NumStatMessages.GetValue();
1119 Записывает в MaxNumStatMessages значение FMath::Max(MaxNumStatMessages,CurrentNumStatMessages)
1121 Обновляет TotalNumStatMessages операцией += с CurrentNumStatMessages
1122 Вызывает SET_MEMORY_STAT( STAT_StatMessagesMemory, CurrentNumStatMessages*sizeof(FStatMessage) )
1124 Если ( FThreadStats::bIsRawStatsActive )
1126   Объявляет — FGameThreadStatsData* ToGame = new FGameThreadStatsData(true, GRenderStats);
1128   Объявляет — const double InvMB = 1.0f / 1024.0f / 1024.0f;
1131   Объявляет — const FString Current = FString::Printf( TEXT("Current: %.1f"), float(InvMB*double(CurrentNumStatMessages*sizeof(FStatMessage))) );
1132   Объявляет — const FString Max = FString::Printf( TEXT("Max: %.1f"), float(InvMB*double((int64)MaxNumStatMessages*sizeof(FStatMessage))) );
1133   Объявляет — const FString Total = FString::Printf( TEXT("Total: %.1f") , float(InvMB*double(TotalNumStatMessages*sizeof(FStatMessage))) );
1135   Вызывает UE_LOGF(LogStats, Verbose, "%ls, %ls, %ls", *Current, *Max, *Total )
1137   Вызывает ToGame->GroupDescriptions.Add( TEXT("RawStats memory usage (MB)") )
1138   Вызывает ToGame->GroupDescriptions.Add( Current )
1139   Вызывает ToGame->GroupDescriptions.Add( Max )
1140   Вызывает ToGame->GroupDescriptions.Add( Total )
1142   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady ( FSimpleDelegateGraphTask::FDelegate::CreateRaw(&FLatestGameThreadStatsData::Get(), &FLatestGameThreadStatsData::NewData, ToGame), TStatId(), nullptr, ENamedThreads::GameThread )
```

<a id="sym-1203109"></a>

## FStatsThreadState::GetInclusiveAggregateStackStats

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1150 · function

```
void FStatsThreadState::GetInclusiveAggregateStackStats(int64 TargetFrame,TArray<FStatMessage> & OutStats,IItemFilter * Filter,bool bAddNonStackStats,TMap<FName,TArray<FStatMessage>> * OptionalOutThreadBreakdownMap) const
```

AST · строки 1150–1159

```
1157 Объявляет — const TArray<FStatMessage>& CondensedMessages = GetCondensedHistory( TargetFrame );
1158 Вызывает GetInclusiveAggregateStackStats( CondensedMessages, OutStats, Filter, bAddNonStackStats, OptionalOutThreadBreakdownMap )
```

<a id="sym-1203110"></a>

## FStatsThreadState::GetInclusiveAggregateStackStats

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1161 · function

```
void FStatsThreadState::GetInclusiveAggregateStackStats(const TArray<FStatMessage> & CondensedMessages,TArray<FStatMessage> & OutStats,IItemFilter * Filter,bool bAddNonStackStats,TMap<FName,TArray<FStatMessage>> * OptionalOutThreadBreakdownMap) const
```

AST · строки 1161–1302

```
1168 Операция — struct FTimeInfo { int32 StartCalls; int32 StopCalls; int32 Recursion; FTimeInfo() : StartCalls(0) , StopCalls(0) , Recursion(0) { } }
1181 Объявляет — TMap<FName, FTimeInfo> Timing;
1182 Объявляет — TMap<FName, FStatMessage> ThisFrameMetaData;
1183 Объявляет — TMap<FName, TMap<FName, FStatMessage>> ThisFrameMetaDataPerThread;
1184 Объявляет — TMap<FName, FStatMessage> ThreadStarts;
1185 Объявляет — TMap<FName, FStatMessage> ThreadEnds;
1186 Объявляет — TMap<FName, FStatMessage>* ThisFrameMetaDataPerThreadPtr = nullptr;
1187 Объявляет — int32 Depth = 0;
1188 Цикл — for (int32 Index = 0; Index < CondensedMessages.Num(); Index++)
1190   Объявляет — FStatMessage const& Item = CondensedMessages[Index];
1193   Если (OptionalOutThreadBreakdownMap)
1195     Объявляет — EStatOperation::Type Op = Item.NameAndInfo.GetField<EStatOperation>();
1196     Если (Op == EStatOperation::ChildrenStart)
1198       Если (Depth++ == 1)
1200         Объявляет — FName LongName = Item.NameAndInfo.GetRawName();
1201         Вызывает check(ThisFrameMetaDataPerThreadPtr == nullptr)
1202         Вызывает ThreadStarts.Add(LongName, Item)
1203         Записывает в ThisFrameMetaDataPerThreadPtr значение &ThisFrameMetaDataPerThread.FindOrAdd(LongName)
1206     Иначе
1206       Если (Op == EStatOperation::ChildrenEnd)
1208         Если (--Depth == 1)
1210           Объявляет — FName LongName = Item.NameAndInfo.GetRawName();
1211           Вызывает ThreadEnds.Add(LongName, Item)
1212           Вызывает check(ThisFrameMetaDataPerThreadPtr)
1213           Записывает в ThisFrameMetaDataPerThreadPtr значение nullptr
1218   Если (!Filter || Filter->Keep(Item))
1220     Объявляет — FName LongName = Item.NameAndInfo.GetRawName();
1222     Объявляет — EStatOperation::Type Op = Item.NameAndInfo.GetField<EStatOperation>();
1223     Если ((Op == EStatOperation::ChildrenStart || Op == EStatOperation::ChildrenEnd || Op == EStatOperation::Leaf) && Item.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle))
1226       Объявляет — FStatMessage* Result = ThisFrameMetaData.Find(LongName);
1227       Если (!Result)
1229         Записывает в Result значение &ThisFrameMetaData.Add(LongName, Item)
1230         Вызывает Result->NameAndInfo.SetField<EStatOperation>(EStatOperation::Set)
1231         Вызывает Result->NameAndInfo.SetFlag(EStatMetaFlags::IsPackedCCAndDuration, true)
1232         Вызывает Result->Clear()
1235       Если (Depth && ThisFrameMetaDataPerThreadPtr)
1237         Объявляет — FStatMessage* ThreadResult = ThisFrameMetaDataPerThreadPtr->Find(LongName);
1238         Если (!ThreadResult)
1240           Записывает в ThreadResult значение &ThisFrameMetaDataPerThreadPtr->Add(LongName, Item)
1241           Вызывает ThreadResult->NameAndInfo.SetField<EStatOperation>(EStatOperation::Set)
1242           Вызывает ThreadResult->NameAndInfo.SetFlag(EStatMetaFlags::IsPackedCCAndDuration, true)
1243           Вызывает ThreadResult->Clear()
1247       Объявляет — FTimeInfo& ItemTime = Timing.FindOrAdd(LongName);
1249       Если (Op == EStatOperation::ChildrenStart)
1251         Операция — ItemTime.StartCalls++
1252         Операция — ItemTime.Recursion++
1254       Иначе
1256         Если (Op == EStatOperation::ChildrenEnd)
1258           Операция — ItemTime.StopCalls++
1259           Операция — ItemTime.Recursion--
1261         Если (!ItemTime.Recursion)
1263           Вызывает FStatsUtils::AccumulateStat(*Result, Item, EStatOperation::Add)
1264           Если (Depth && ThisFrameMetaDataPerThreadPtr)
1266             Объявляет — FStatMessage& ThreadResult = ThisFrameMetaDataPerThreadPtr->FindChecked(LongName);
1267             Вызывает FStatsUtils::AccumulateStat(ThreadResult, Item, EStatOperation::Add)
1273     Иначе
1273       Если ( bAddNonStackStats )
1275         Вызывает FStatsUtils::AddNonStackStats( LongName, Item, Op, ThisFrameMetaData )
1280 Цикл — for (TMap<FName, FStatMessage>::TConstIterator It(ThisFrameMetaData); It; ++It)
1282   Вызывает OutStats.Add(It.Value())
1285 Если (OptionalOutThreadBreakdownMap)
1287   Цикл — for (TMap<FName, TMap<FName, FStatMessage>> ::TConstIterator ItThread(ThisFrameMetaDataPerThread); ItThread; ++ItThread)
1289     Объявляет — const TMap<FName, FStatMessage>& ItemNameToMeta = ItThread.Value();
1290     Объявляет — const FName ThreadName = ItThread.Key();
1292     Если (ItemNameToMeta.Num())
1294       Объявляет — TArray<FStatMessage>& MetaForThread = OptionalOutThreadBreakdownMap->FindOrAdd(ThreadName);
1295       Цикл — for (TMap<FName, FStatMessage>::TConstIterator It(ItemNameToMeta); It; ++It)
1297         Вызывает MetaForThread.Add(It.Value())
```

<a id="sym-1203111"></a>

## FStatsThreadState::GetInclusiveAggregateStackStats::FTimeInfo::FTimeInfo

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1173 · function

```
FStatsThreadState::GetInclusiveAggregateStackStats::FTimeInfo::FTimeInfo()
```

AST · строки 1173–1179

```
1174 Инициализирует — : StartCalls(0) , StopCalls(0) , Recursion(0)
1177 Пустое тело функции.
```

<a id="sym-1203112"></a>

## FStatsThreadState::GetExclusiveAggregateStackStats

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1304 · function

```
void FStatsThreadState::GetExclusiveAggregateStackStats(int64 TargetFrame,TArray<FStatMessage> & OutStats,IItemFilter * Filter,bool bAddNonStackStats) const
```

AST · строки 1304–1312

```
1310 Объявляет — const TArray<FStatMessage>& CondensedMessages = GetCondensedHistory( TargetFrame );
1311 Вызывает GetExclusiveAggregateStackStats( CondensedMessages, OutStats, Filter, bAddNonStackStats )
```

<a id="sym-1203113"></a>

## FStatsThreadState::GetExclusiveAggregateStackStats

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1314 · function

```
void FStatsThreadState::GetExclusiveAggregateStackStats(const TArray<FStatMessage> & CondensedMessages,TArray<FStatMessage> & OutStats,IItemFilter * Filter,bool bAddNonStackStats) const
```

AST · строки 1314–1372

```
1320 Объявляет — TMap<FName, FStatMessage> ThisFrameMetaData;
1321 Объявляет — TArray<FStatMessage> ChildDurationStack;
1323 Цикл — for (int32 Index = 0; Index < CondensedMessages.Num(); Index++)
1325   Объявляет — FStatMessage const& Item = CondensedMessages[Index];
1326   Объявляет — FName LongName = Item.NameAndInfo.GetRawName();
1328   Объявляет — EStatOperation::Type Op = Item.NameAndInfo.GetField<EStatOperation>();
1329   Если ((Op == EStatOperation::ChildrenStart || Op == EStatOperation::ChildrenEnd || Op == EStatOperation::Leaf) && Item.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle))
1331     Объявляет — FStatMessage* Result = ThisFrameMetaData.Find(LongName);
1332     Если (!Result)
1334       Записывает в Result значение &ThisFrameMetaData.Add(LongName, Item)
1335       Вызывает Result->NameAndInfo.SetField<EStatOperation>(EStatOperation::Set)
1336       Вызывает Result->NameAndInfo.SetFlag(EStatMetaFlags::IsPackedCCAndDuration, true)
1337       Вызывает Result->Clear()
1339     Если (Op == EStatOperation::ChildrenStart)
1341       Вызывает ChildDurationStack.Add(FStatMessage(Item))
1343     Иначе
1345       Если (Op == EStatOperation::ChildrenEnd)
1347         Вызывает FStatsUtils::AccumulateStat(*Result, ChildDurationStack.Pop(), EStatOperation::Add)
1349       Иначе
1351         Вызывает FStatsUtils::AccumulateStat(*Result, Item, EStatOperation::Add)
1353       Если (ChildDurationStack.Num())
1355         Вызывает FStatsUtils::AccumulateStat(ChildDurationStack.Top(), Item, EStatOperation::Subtract, true)
1359   Иначе
1359     Если ( bAddNonStackStats )
1361       Вызывает FStatsUtils::AddNonStackStats( LongName, Item, Op, ThisFrameMetaData )
1365 Цикл — for (TMap<FName, FStatMessage>::TConstIterator It(ThisFrameMetaData); It; ++It)
1367   Если (!Filter || Filter->Keep(It.Value()))
1369     Вызывает OutStats.Add(It.Value())
```

<a id="sym-1203114"></a>

## FStatsThreadState::GetCondensedHistory

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1374 · function

```
TArray<FStatMessage> const & FStatsThreadState::GetCondensedHistory(int64 TargetFrame) const
```

Границы Ctags · строки 1374–1388

```
1376 Вызывает check(IsFrameValid(TargetFrame))
1378 Объявляет — TArray<FStatMessage> const* Result = CondensedStackHistory.FindRef(TargetFrame);
1379 Если (Result)
1381   Возвращает *Result
1383 Вызывает SCOPE_CYCLE_COUNTER(STAT_StatsCondense)
1384 Объявляет — TArray<FStatMessage>& OutStats = *CondensedStackHistory.Add(TargetFrame, new TArray<FStatMessage>);
1385 Вызывает Condense(TargetFrame, OutStats)
1386 Вызывает INC_DWORD_STAT_BY(STAT_StatFramePacketsCondensed, OutStats.Num())
1387 Возвращает OutStats
```

<a id="sym-1203115"></a>

## FStatsThreadState::GetRawStackStats

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1390 · function

```
void FStatsThreadState::GetRawStackStats(int64 TargetFrame,FRawStatStackNode & Root,TArray<FStatMessage> * OutNonStackStats) const
```

AST с фрагментами · строки 1390–1539

```
1392 Объявляет — const FStatPacketArray& Frame = GetStatPacketArray( TargetFrame );
1393 Объявляет — TMap<FName, FStatMessage> ThisFrameNonStackStats;
1395 Цикл — for (int32 PacketIndex = 0; PacketIndex < Frame.Packets.Num(); PacketIndex++)
1397   Объявляет — FStatPacket const& Packet = *Frame.Packets[PacketIndex];
1398   Объявляет — const FName ThreadName = GetStatThreadName( Packet );
1400   Объявляет — FRawStatStackNode* ThreadRoot = Root.Children.FindRef(ThreadName);
1401   Если (!ThreadRoot)
1403     Объявляет — FString ThreadIdName = FStatsUtils::BuildUniqueThreadName( Packet.ThreadId );
1404     Записывает в ThreadRoot значение Root.Children.Add( ThreadName, new FRawStatStackNode( FStatMessage( ThreadName, EStatDataType::ST_int64, STAT_GROUP_TO_FStatGroup( STATGROUP_Threads )::GetGroupName(), STAT_GROUP_TO_FStatGroup( STATGROUP_Threads )::GetGroupCategory(), *ThreadIdName, true, true, false ) ) )
1405     Вызывает ThreadRoot->Meta.NameAndInfo.SetFlag(EStatMetaFlags::IsPackedCCAndDuration, true)
1406     Вызывает ThreadRoot->Meta.Clear()
1410   Объявляет — TArray<FStatMessage const*> StartStack;
1411   Объявляет — TArray<FRawStatStackNode*> Stack;
1412   Вызывает Stack.Add(ThreadRoot)
1413   Объявляет — FRawStatStackNode* Current = Stack.Last();
1415   Перебор — for (FStatMessage const& Item : Packet.StatMessages)
1417     Вызывает check(Item.NameAndInfo.GetFlag(EStatMetaFlags::DummyAlwaysOne))
1419     Объявляет — EStatOperation::Type Op = Item.NameAndInfo.GetField<EStatOperation>();
1420     Объявляет — const FName LongName = Item.NameAndInfo.GetRawName();
1421     Если (Op == EStatOperation::CycleScopeStart || Op == EStatOperation::CycleScopeEnd)
1423       Вызывает check(Item.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle))
1424       Если (Op == EStatOperation::CycleScopeStart)
1426         Объявляет — FRawStatStackNode* Result = Current->Children.FindRef(LongName);
1427         Если (!Result)
1429           Записывает в Result значение Current->Children.Add(LongName, new FRawStatStackNode(Item))
1430           Вызывает Result->Meta.NameAndInfo.SetField<EStatOperation>(EStatOperation::Set)
1431           Вызывает Result->Meta.NameAndInfo.SetFlag(EStatMetaFlags::IsPackedCCAndDuration, true)
1432           Вызывает Result->Meta.Clear()
1434         Вызывает Stack.Add(Result)
1435         Вызывает StartStack.Add(&Item)
1436         Записывает в Current значение Result
1438       Если (Op == EStatOperation::CycleScopeEnd)
1440         Объявляет — FStatMessage RootCall = FStatsUtils::ComputeCall(*StartStack.Pop(), Item);
1441         Вызывает FStatsUtils::AccumulateStat(Current->Meta, RootCall, EStatOperation::Add)
1442         Вызывает check(Current->Meta.NameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration))
1443         Вызывает verify(Current == Stack.Pop())
1444         Записывает в Current значение Stack.Last()
1452     Иначе
1452       Если ( Op == EStatOperation::SpecialMessageMarker )
1455         Объявляет — const FName RawName = Item.NameAndInfo.GetRawName();
1457         Объявляет — const uint64 PacketEventIdAndCycles = Item.GetValue_Ptr();
1458         Объявляет — const uint32 EventId = uint32(PacketEventIdAndCycles >> 32);
1459         Объявляет — const uint32 EventCycles = uint32(PacketEventIdAndCycles & MAX_uint32);
1461         Если (RawName == FStatConstants::RAW_EventWaitWithId || RawName==FStatConstants::RAW_EventTriggerWithId)
1463           Если (FStatConstants::RAW_EventWaitWithId == RawName)
1465             Объявляет — TArray<FStatNameAndInfo> EventWaitStack;
1466             Перебор — for (const auto& It : Stack)
1468               Вызывает EventWaitStack.Add( It->Meta.NameAndInfo )
1471             Ветка препроцессора — #if UE_BUILD_DEBUG
1473               Объявляет — FEventData* EventPtr = EventsHistory.Find( EventId );
1474               Если (EventPtr && EventPtr->WaitStackStats.Num() > 0)
1476                 Объявляет — int32 k = 0;
1476                 Операция — k++
1480             Объявляет — FEventData& EventStats = EventsHistory.FindOrAdd( EventId );
1481             Записывает в EventStats.WaitStackStats значение EventWaitStack
1482             Записывает в EventStats.Frame значение EventStats.HasValidStacks() ? TargetFrame : 0
1485           Если (FStatConstants::RAW_EventTriggerWithId == RawName)
1487             Объявляет — TArray<FStatNameAndInfo> EventTriggerStack;
1488             Перебор — for (const auto& It : Stack)
1490               Вызывает EventTriggerStack.Add( It->Meta.NameAndInfo )
1493             Ветка препроцессора — #if UE_BUILD_DEBUG
1495               Объявляет — FEventData* EventPtr = EventsHistory.Find( EventId );
1496               Если (EventPtr && EventPtr->TriggerStackStats.Num() > 0)
1498                 Объявляет — int32 k = 0;
1498                 Операция — k++
1502             Объявляет — FEventData& EventStats = EventsHistory.FindOrAdd( EventId );
1504             Записывает в EventStats.TriggerStackStats значение EventTriggerStack
1505             Записывает в EventStats.Duration значение EventCycles
1506             Записывает в EventStats.DurationMS значение FPlatformTime::ToMilliseconds( EventCycles )
1507             Записывает в EventStats.Frame значение EventStats.HasValidStacks() ? TargetFrame : 0
1510         Иначе
1510           Если (RawName == FStatConstants::RAW_NamedMarker)
1515       Иначе
1515         Если (OutNonStackStats)
1517           Вызывает FStatsUtils::AddNonStackStats( LongName, Item, Op, ThisFrameNonStackStats )
1524 Цикл — for (TMap<FName, FRawStatStackNode*>::TConstIterator ItRoot(Root.Children); ItRoot; ++ItRoot)
1526   Объявляет — FRawStatStackNode* ThreadRoot = ItRoot.Value();
1527   Цикл — for (TMap<FName, FRawStatStackNode*>::TConstIterator It(ThreadRoot->Children); It; ++It)
1529     Обновляет ThreadRoot->Meta.GetValue_int64() операцией += с It.Value()->Meta.GetValue_int64()
1532 Если (OutNonStackStats)
1534   Цикл — for (TMap<FName, FStatMessage>::TConstIterator It(ThisFrameNonStackStats); It; ++It)
1536     Вызывает OutNonStackStats->Add(It.Value())
```

<a id="sym-1203116"></a>

## FStatsThreadState::UncondenseStackStats

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1541 · function

```
void FStatsThreadState::UncondenseStackStats(int64 TargetFrame,FRawStatStackNode & Root,IItemFilter * Filter,TArray<FStatMessage> * OutNonStackStats) const
```

AST · строки 1541–1549

```
1547 Объявляет — const TArray<FStatMessage>& CondensedMessages = GetCondensedHistory( TargetFrame );
1548 Вызывает UncondenseStackStats( CondensedMessages, Root, Filter, OutNonStackStats )
```

<a id="sym-1203117"></a>

## FStatsThreadState::UncondenseStackStats

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1551 · function

```
void FStatsThreadState::UncondenseStackStats(const TArray<FStatMessage> & CondensedMessages,FRawStatStackNode & Root,IItemFilter * Filter,TArray<FStatMessage> * OutNonStackStats) const
```

AST · строки 1551–1614

```
1557 Объявляет — TMap<FName, FStatMessage> ThisFrameNonStackStats;
1560 Объявляет — TArray<FRawStatStackNode*> Stack;
1561 Вызывает Stack.Add(&Root)
1562 Объявляет — FRawStatStackNode* Current = Stack.Last();
1564 Цикл — for (int32 Index = 0; Index < CondensedMessages.Num(); Index++)
1566   Объявляет — FStatMessage const& Item = CondensedMessages[Index];
1567   Если (!Filter || Filter->Keep(Item))
1569     Объявляет — EStatOperation::Type Op = Item.NameAndInfo.GetField<EStatOperation>();
1570     Объявляет — FName LongName = Item.NameAndInfo.GetRawName();
1571     Если (Op == EStatOperation::ChildrenStart || Op == EStatOperation::ChildrenEnd || Op == EStatOperation::Leaf)
1573       Если (LongName != FStatConstants::NAME_ThreadRoot)
1575         Если (Op == EStatOperation::ChildrenStart || Op == EStatOperation::Leaf)
1577           Объявляет — FRawStatStackNode* Result = Current->Children.FindRef(LongName);
1578           Если (!Result)
1580             Записывает в Result значение Current->Children.Add(LongName, new FRawStatStackNode(Item))
1581             Вызывает Result->Meta.NameAndInfo.SetField<EStatOperation>(EStatOperation::Set)
1583           Иначе
1585             Вызывает FStatsUtils::AccumulateStat(Result->Meta, Item, EStatOperation::Add)
1587           Если (Op == EStatOperation::ChildrenStart)
1589             Вызывает Stack.Add(Result)
1590             Записывает в Current значение Result
1593         Если (Op == EStatOperation::ChildrenEnd)
1595           Вызывает verify(Current == Stack.Pop())
1596           Записывает в Current значение Stack.Last()
1600     Иначе
1600       Если (OutNonStackStats)
1602         Вызывает FStatsUtils::AddNonStackStats( LongName, Item, Op, ThisFrameNonStackStats )
1607 Если (OutNonStackStats)
1609   Цикл — for (TMap<FName, FStatMessage>::TConstIterator It(ThisFrameNonStackStats); It; ++It)
1611     Вызывает OutNonStackStats->Add(It.Value())
```

<a id="sym-1203118"></a>

## FStatsThreadState::GetFastThreadFrameTimeInternal

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1616 · function

```
int64 FStatsThreadState::GetFastThreadFrameTimeInternal(int64 TargetFrame,int32 ThreadID,EThreadType::Type Thread) const
```

AST · строки 1616–1656

```
1618 Объявляет — int64 Result = 0;
1620 Объявляет — const FStatPacketArray& Frame = GetStatPacketArray( TargetFrame );
1622 Цикл — for( int32 PacketIndex = 0; PacketIndex < Frame.Packets.Num(); PacketIndex++ )
1624   Объявляет — FStatPacket const& Packet = *Frame.Packets[PacketIndex];
1626   Если ( Packet.ThreadId == ThreadID || Packet.ThreadType == Thread )
1628     Объявляет — const FStatMessagesArray& Data = Packet.StatMessages;
1629     Перебор — for (FStatMessage const& Item : Data)
1631       Объявляет — EStatOperation::Type Op = Item.NameAndInfo.GetField<EStatOperation>();
1632       Объявляет — FName LongName = Item.NameAndInfo.GetRawName();
1633       Если (Op == EStatOperation::CycleScopeStart)
1635         Вызывает check(Item.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle))
1636         Обновляет Result операцией -= с Item.GetValue_int64()
1637         Выходит из ближайшего цикла или switch — break;
1640     Цикл — for (int32 Index = Data.Num() - 1; Index >= 0; Index--)
1642       Объявляет — FStatMessage const& Item = Data[Index];
1643       Объявляет — EStatOperation::Type Op = Item.NameAndInfo.GetField<EStatOperation>();
1644       Объявляет — FName LongName = Item.NameAndInfo.GetRawName();
1645       Если (Op == EStatOperation::CycleScopeEnd)
1648         Вызывает check(Item.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle))
1649         Обновляет Result операцией += с Item.GetValue_int64()
1650         Выходит из ближайшего цикла или switch — break;
1655 Возвращает Result
```

<a id="sym-1203119"></a>

## FStatsThreadState::GetFastThreadFrameTime

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1658 · function

```
int64 FStatsThreadState::GetFastThreadFrameTime(int64 TargetFrame,EThreadType::Type Thread) const
```

Возвращает результат GetFastThreadFrameTimeInternal с аргументами  TargetFrame, 0, Thread . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1658–1661

```
1660 Возвращает GetFastThreadFrameTimeInternal( TargetFrame, 0, Thread )
```

<a id="sym-1203120"></a>

## FStatsThreadState::GetFastThreadFrameTime

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1663 · function

```
int64 FStatsThreadState::GetFastThreadFrameTime(int64 TargetFrame,uint32 ThreadID) const
```

Возвращает результат GetFastThreadFrameTimeInternal с аргументами  TargetFrame, ThreadID, EThreadType::Invalid . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1663–1666

```
1665 Возвращает GetFastThreadFrameTimeInternal( TargetFrame, ThreadID, EThreadType::Invalid )
```

<a id="sym-1203121"></a>

## FStatsThreadState::GetStatThreadName

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1668 · function

```
FName FStatsThreadState::GetStatThreadName(const FStatPacket & Packet) const
```

AST с фрагментами · строки 1668–1706

```
1670 Объявляет — FName ThreadName;
1671 Если ( Packet.ThreadType == EThreadType::Game )
1673   Записывает в ThreadName значение NAME_GameThread
1675 Иначе
1675   Если ( Packet.ThreadType == EThreadType::Renderer )
1677     Записывает в ThreadName значение NAME_RenderThread
1679   Иначе
1679     Если ( Packet.ThreadType == EThreadType::EndOfPipe )
1681       Объявляет — static const FName NAME_EndOfPipe = "EndOfPipe";
1682       Записывает в ThreadName значение NAME_EndOfPipe
1684     Иначе
1684       Если ( Packet.ThreadType == EThreadType::Other )
1686         Объявляет — TMap<uint32, FName>& MutableThreads = const_cast<TMap<uint32, FName>&>(Threads);
1687         Объявляет — FName& NewThreadName = MutableThreads.FindOrAdd( Packet.ThreadId );
1688         Если ( NewThreadName == NAME_None )
1690           Вызывает UE_LOGF( LogStats, Display, "There is no thread with id: %u. Please add thread metadata for this thread.", Packet.ThreadId )
1692           Объявляет — static const FName NAME_UnknownThread = "UnknownThread";
1693           Записывает в NewThreadName значение FName( *FStatsUtils::BuildUniqueThreadName( Packet.ThreadId ) )
1695           Операция — UE_AUTORTFM_OPEN { // This is an unknown thread, but still we need the metadata in the system. FStartupMessages::Get().AddThreadMetadata( NAME_UnknownThread, Packet.ThreadId ); }
1701         Записывает в ThreadName значение NewThreadName
1704 Вызывает check( ThreadName != NAME_None )
1705 Возвращает ThreadName
```

<a id="sym-1203122"></a>

## FStatsThreadState::Condense

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1708 · function

```
void FStatsThreadState::Condense(int64 TargetFrame,TArray<FStatMessage> & OutStats) const
```

AST · строки 1708–1718

```
1710 Вызывает OutStats.Emplace(FStatConstants::AdvanceFrame.GetEncodedName(), EStatOperation::AdvanceFrameEventGameThread, TargetFrame, false)
1711 Вызывает OutStats.Emplace(FStatConstants::AdvanceFrame.GetEncodedName(), EStatOperation::AdvanceFrameEventRenderThread, TargetFrame, false)
1712 Вызывает OutStats.Emplace(FStatConstants::AdvanceFrame.GetEncodedName(), EStatOperation::AdvanceFrameEventEndOfPipe, TargetFrame, false)
1713 Объявляет — FRawStatStackNode Root;
1714 Вызывает GetRawStackStats(TargetFrame, Root, &OutStats)
1715 Объявляет — TArray<FStatMessage> StackStats;
1716 Вызывает Root.Encode(StackStats)
1717 Обновляет OutStats операцией += с StackStats
```

<a id="sym-1203123"></a>

## FStatsThreadState::FindOrAddMetaData

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1720 · function

```
void FStatsThreadState::FindOrAddMetaData(FStatMessage const & Item)
```

AST · строки 1720–1776

```
1722 Объявляет — const FName ShortName = Item.NameAndInfo.GetShortName();
1723 Объявляет — const FName GroupName = Item.NameAndInfo.GetGroupName();
1726 Объявляет — const bool bIsThread = FStatConstants::NAME_ThreadGroup == GroupName;
1727 Если (bIsThread)
1730   Объявляет — const FString Desc = Item.NameAndInfo.GetDescription();
1731   Вызывает Threads.Add(FStatsUtils::ParseThreadID(Desc), ShortName)
1734 Объявляет — FStatMessage* Result = ShortNameToLongName.Find(ShortName);
1735 Если (!Result)
1737   Объявляет — const FName LongName = Item.NameAndInfo.GetRawName();
1739   Вызывает check(ShortName != LongName)
1740   Объявляет — FStatMessage AsSet(Item);
1741   Вызывает AsSet.Clear()
1743   Вызывает ShortNameToLongName.Add(ShortName, AsSet)
1744   Вызывает AsSet.NameAndInfo.SetField<EStatOperation>(EStatOperation::Set)
1745   Вызывает check(Item.NameAndInfo.GetField<EStatMetaFlags>())
1746   Вызывает Groups.Add(GroupName, ShortName)
1747   Если (GroupName != NAME_Groups && !Item.NameAndInfo.GetFlag(EStatMetaFlags::ShouldClearEveryFrame))
1749     Вызывает NotClearedEveryFrame.Add(LongName, AsSet)
1751   Если (Item.NameAndInfo.GetFlag(EStatMetaFlags::IsMemory) && ShortName.ToString().StartsWith(TEXT("MCR_")))
1754     Объявляет — FPlatformMemory::EMemoryCounterRegion Region = FPlatformMemory::EMemoryCounterRegion(Item.NameAndInfo.GetField<EMemoryRegion>());
1755     Если (MemoryPoolToCapacityLongName.Contains(Region))
1757       Вызывает UE_LOGF(LogStats, Warning, "MetaData mismatch. Did you assign a memory pool capacity two different ways? %ls vs %ls", *LongName.ToString(), *MemoryPoolToCapacityLongName[Region].ToString())
1759     Иначе
1761       Вызывает MemoryPoolToCapacityLongName.Add(Region, LongName)
1766   Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.StatsGroupToGame"), STAT_FSimpleDelegateGraphTask_StatsGroupToGame, STATGROUP_TaskGraphTasks)
1770   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady ( FSimpleDelegateGraphTask::FDelegate::CreateRaw(&FStatGroupGameThreadNotifier::Get(), &FStatGroupGameThreadNotifier::NewData, Item.NameAndInfo), GET_STATID(STAT_FSimpleDelegateGraphTask_StatsGroupToGame), nullptr, ENamedThreads::GameThread )
```

<a id="sym-1203124"></a>

## FStatsThreadState::AddMissingStats

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1778 · function

```
void FStatsThreadState::AddMissingStats(TArray<FStatMessage> & Dest,TSet<FName> const & EnabledItems) const
```

AST · строки 1778–1795

```
1780 Объявляет — TSet<FName> NamesToTry(EnabledItems);
1781 Объявляет — TMap<FName, int32> NameToIndex;
1782 Цикл — for (int32 Index = 0; Index < Dest.Num(); Index++)
1784   Вызывает NamesToTry.Remove(Dest[Index].NameAndInfo.GetShortName())
1787 Цикл — for (auto It = NamesToTry.CreateConstIterator(); It; ++It)
1789   Объявляет — FStatMessage const* Zero = ShortNameToLongName.Find(*It);
1790   Если (Zero)
1792     Вызывает Dest.Add(*Zero)
```

<a id="sym-1203125"></a>

## FStatsThreadState::FindAndDumpMemoryExtensiveStats

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1797 · function

```
void FStatsThreadState::FindAndDumpMemoryExtensiveStats(const FStatPacketArray & Frame)
```

AST · строки 1797–1832

```
1799 Объявляет — int32 TotalMessages = 0;
1800 Объявляет — TMap<FName,int32> NameToCount;
1803 Перебор — for( const FStatPacket* StatPacket : Frame.Packets )
1805   Перебор — for( const FStatMessage& Message : StatPacket->StatMessages )
1807     Объявляет — const FName ShortName = Message.NameAndInfo.GetShortName();
1808     Обновляет NameToCount.FindOrAdd(ShortName) операцией += с 1
1809     Операция — TotalMessages++
1814 Вызывает NameToCount.ValueSort( TGreater<uint32>() )
1816 Объявляет — const float MaxPctDisplayed = 0.9f;
1817 Объявляет — int32 CurrentIndex = 0;
1818 Объявляет — int32 DisplayedSoFar = 0;
1819 Вызывает UE_LOGF( LogStats, Warning, "%2ls, %32ls, %5ls", TEXT("No"), TEXT("Name"), TEXT("Count") )
1820 Перебор — for( const auto& It : NameToCount )
1822   Вызывает UE_LOGF( LogStats, Warning, "%2i, %32ls, %5i", CurrentIndex, *It.Key.ToString(), It.Value )
1823   Операция — CurrentIndex++
1824   Обновляет DisplayedSoFar операцией += с It.Value
1826   Объявляет — const float CurrentPct = (float)DisplayedSoFar/(float)TotalMessages;
1827   Если ( CurrentPct > MaxPctDisplayed )
1829     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1203126"></a>

## FStatsUtils::GetNameAndGroup

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1834 · function

```
void FStatsUtils::GetNameAndGroup(FStatMessage const & Item,FString & OutName,FString & OutGroup)
```

AST · строки 1834–1861

```
1836 Объявляет — const FString ShortName = Item.NameAndInfo.GetShortName().ToString();
1837 Объявляет — const FName Group = Item.NameAndInfo.GetGroupName();
1838 Объявляет — const FName Category = Item.NameAndInfo.GetGroupCategory();
1839 Записывает в OutName значение Item.NameAndInfo.GetDescription()
1840 Вызывает OutName.TrimStartInline()
1842 Если (OutName != ShortName)
1844   Если (OutName.Len())
1846     Обновляет OutName операцией += с TEXT(" - ")
1848   Обновляет OutName операцией += с ShortName
1851 Если (Group != NAME_None)
1853   Записывает в OutGroup значение TEXT(" - ")
1854   Обновляет OutGroup операцией += с *Group.ToString()
1856 Если (Category != NAME_None)
1858   Обновляет OutGroup операцией += с TEXT(" - ")
1859   Обновляет OutGroup операцией += с *Category.ToString()
```

<a id="sym-1203127"></a>

## FStatsUtils::DebugPrint

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1863 · function

```
FString FStatsUtils::DebugPrint(FStatMessage const & Item)
```

AST · строки 1863–1901

```
1865 Объявляет — FString Result("Invalid");
1866 Выбор ветви — switch (Item.NameAndInfo.GetField<EStatDataType>())
1868   Ветка EStatDataType::ST_int64
1869     Если (Item.NameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration))
1871       Записывает в Result значение FString::Printf(TEXT("%.3fms (%4d)"), FPlatformTime::ToMilliseconds(FromPackedCallCountDuration_Duration(Item.GetValue_int64())), FromPackedCallCountDuration_CallCount(Item.GetValue_int64()))
1873     Иначе
1873       Если (Item.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle))
1875         Записывает в Result значение FString::Printf(TEXT("%.3fms"), FPlatformTime::ToMilliseconds64(Item.GetValue_int64()))
1877       Иначе
1877         Если (Item.NameAndInfo.GetFlag(EStatMetaFlags::IsMemory))
1879           Записывает в Result значение FString::Printf(TEXT("%.3fMB"), (double)Item.GetValue_int64() / 1024.0 / 1024.0)
1881         Иначе
1883           Записывает в Result значение FString::Printf(TEXT("%llu"), Item.GetValue_int64())
1885     Выходит из ближайшего цикла или switch — break;
1886   Ветка EStatDataType::ST_double
1887     Записывает в Result значение FString::Printf(TEXT("%.1f"), Item.GetValue_double())
1888     Выходит из ближайшего цикла или switch — break;
1889   Ветка EStatDataType::ST_FName
1890     Записывает в Result значение Item.GetValue_FName().ToString()
1891     Выходит из ближайшего цикла или switch — break;
1894 Записывает в Result значение FString(FCString::Spc(FMath::Max<int32>(0, 14 - Result.Len()))) + Result
1896 Объявляет — FString Desc, GroupAndCategory;
1898 Вызывает GetNameAndGroup(Item, Desc, GroupAndCategory)
1900 Возвращает FString::Printf(TEXT("  %s  -  %s%s"), *Result, *Desc, *GroupAndCategory)
```

<a id="sym-1203128"></a>

## FStatsUtils::AddMergeStatArray

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1903 · function

```
void FStatsUtils::AddMergeStatArray(TArray<FStatMessage> & Dest,TArray<FStatMessage> const & Src)
```

AST · строки 1903–1928

```
1905 Объявляет — TMap<FName, int32> NameToIndex;
1906 Цикл — for (int32 Index = 0; Index < Dest.Num(); Index++)
1908   Вызывает NameToIndex.Add(Dest[Index].NameAndInfo.GetRawName(), Index)
1910 Цикл — for (int32 Index = 0; Index < Src.Num(); Index++)
1912   Объявляет — int32* DestIndexPtr = NameToIndex.Find(Src[Index].NameAndInfo.GetRawName());
1913   Объявляет — int32 DestIndex = -1;
1914   Если (DestIndexPtr)
1916     Записывает в DestIndex значение *DestIndexPtr
1918   Иначе
1920     Записывает в DestIndex значение Dest.Num()
1921     Вызывает NameToIndex.Add(Src[Index].NameAndInfo.GetRawName(), DestIndex)
1922     Объявляет — FStatMessage NewMessage(Src[Index]);
1923     Вызывает NewMessage.Clear()
1924     Вызывает Dest.Add(NewMessage)
1926   Вызывает AccumulateStat(Dest[DestIndex], Src[Index], EStatOperation::Add)
```

<a id="sym-1203129"></a>

## FStatsUtils::MaxMergeStatArray

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1930 · function

```
void FStatsUtils::MaxMergeStatArray(TArray<FStatMessage> & Dest,TArray<FStatMessage> const & Src)
```

AST · строки 1930–1955

```
1932 Объявляет — TMap<FName, int32> NameToIndex;
1933 Цикл — for (int32 Index = 0; Index < Dest.Num(); Index++)
1935   Вызывает NameToIndex.Add(Dest[Index].NameAndInfo.GetRawName(), Index)
1937 Цикл — for (int32 Index = 0; Index < Src.Num(); Index++)
1939   Объявляет — int32* DestIndexPtr = NameToIndex.Find(Src[Index].NameAndInfo.GetRawName());
1940   Объявляет — int32 DestIndex = -1;
1941   Если (DestIndexPtr)
1943     Записывает в DestIndex значение *DestIndexPtr
1945   Иначе
1947     Записывает в DestIndex значение Dest.Num()
1948     Вызывает NameToIndex.Add(Src[Index].NameAndInfo.GetRawName(), DestIndex)
1949     Объявляет — FStatMessage NewMessage(Src[Index]);
1950     Вызывает NewMessage.Clear()
1951     Вызывает Dest.Add(NewMessage)
1953   Вызывает AccumulateStat(Dest[DestIndex], Src[Index], EStatOperation::MaxVal)
```

<a id="sym-1203130"></a>

## FStatsUtils::DivideStat

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1957 · function

```
void FStatsUtils::DivideStat(FStatMessage & Dest,uint32 Div)
```

AST · строки 1957–1985

```
1959 Выбор ветви — switch (Dest.NameAndInfo.GetField<EStatDataType>())
1961   Ветка EStatDataType::ST_int64
1962     Если (Dest.NameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration))
1964       Записывает в Dest.GetValue_int64() значение ToPackedCallCountDuration( (FromPackedCallCountDuration_CallCount(Dest.GetValue_int64()) + (Div >> 1)) / Div, (FromPackedCallCountDuration_Duration(Dest.GetValue_int64()) + (Div >> 1)) / Div)
1968     Иначе
1968       Если (Dest.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle))
1970         Записывает в Dest.GetValue_int64() значение (Dest.GetValue_int64() + Div - 1) / Div
1972       Иначе
1974         Объявляет — int64 Val = Dest.GetValue_int64();
1975         Вызывает Dest.NameAndInfo.SetField<EStatDataType>(EStatDataType::ST_double)
1976         Записывает в Dest.GetValue_double() значение (double)(Val) / (double)Div
1978     Выходит из ближайшего цикла или switch — break;
1979   Ветка EStatDataType::ST_double
1980     Обновляет Dest.GetValue_double() операцией /= с (double)Div
1981     Выходит из ближайшего цикла или switch — break;
1982   Ветка default
1983     Вызывает check(0)
```

<a id="sym-1203131"></a>

## FStatsUtils::DivideStatArray

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1987 · function

```
void FStatsUtils::DivideStatArray(TArray<FStatMessage> & DestArray,uint32 Div)
```

AST · строки 1987–1994

```
1989 Цикл — for (int32 Index = 0; Index < DestArray.Num(); Index++)
1991   Объявляет — FStatMessage &Dest = DestArray[Index];
1992   Вызывает DivideStat(Dest, Div)
```

<a id="sym-1203132"></a>

## FStatsUtils::AccumulateStat

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 1996 · function

```
void FStatsUtils::AccumulateStat(FStatMessage & Dest,FStatMessage const & Item,EStatOperation::Type Op,bool bAllowNameMismatch)
```

AST · строки 1996–2071

```
1998 Вызывает check(bAllowNameMismatch || Dest.NameAndInfo.GetRawName() == Item.NameAndInfo.GetRawName())
2000 Если (Op == EStatOperation::Invalid)
2002   Записывает в Op значение Item.NameAndInfo.GetField<EStatOperation>()
2004 Вызывает check(Dest.NameAndInfo.GetField<EStatDataType>() == Item.NameAndInfo.GetField<EStatDataType>())
2005 Вызывает check(Dest.NameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration) == Item.NameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration))
2006 Выбор ветви — switch (Item.NameAndInfo.GetField<EStatDataType>())
2008   Ветка EStatDataType::ST_int64
2009     Выбор ветви — switch (Op)
2011       Ветка EStatOperation::Set
2012         Записывает в Dest.GetValue_int64() значение Item.GetValue_int64()
2013         Выходит из ближайшего цикла или switch — break;
2014       Ветка EStatOperation::Clear
2015         Записывает в Dest.GetValue_int64() значение 0
2016         Выходит из ближайшего цикла или switch — break;
2017       Ветка EStatOperation::Add
2018         Обновляет Dest.GetValue_int64() операцией += с Item.GetValue_int64()
2019         Выходит из ближайшего цикла или switch — break;
2020       Ветка EStatOperation::Subtract
2021         Если (Dest.NameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration))
2024           Записывает в Dest.GetValue_int64() значение ToPackedCallCountDuration( FromPackedCallCountDuration_CallCount(Dest.GetValue_int64()), FromPackedCallCountDuration_Duration(Dest.GetValue_int64()) - FromPackedCallCountDuration_Duration(Item.GetValue_int64()))
2028         Иначе
2030           Обновляет Dest.GetValue_int64() операцией -= с Item.GetValue_int64()
2032         Выходит из ближайшего цикла или switch — break;
2033       Ветка EStatOperation::MaxVal
2034         Вызывает StatOpMaxVal_Int64( Dest.NameAndInfo, Dest.GetValue_int64(), Item.GetValue_int64() )
2035         Выходит из ближайшего цикла или switch — break;
2036       Ветка default
2037         Вызывает check(0)
2039     Выходит из ближайшего цикла или switch — break;
2041   Ветка EStatDataType::ST_double
2042     Выбор ветви — switch (Op)
2044       Ветка EStatOperation::Set
2045         Записывает в Dest.GetValue_double() значение Item.GetValue_double()
2046         Выходит из ближайшего цикла или switch — break;
2047       Ветка EStatOperation::Clear
2048         Записывает в Dest.GetValue_double() значение 0
2049         Выходит из ближайшего цикла или switch — break;
2050       Ветка EStatOperation::Add
2051         Обновляет Dest.GetValue_double() операцией += с Item.GetValue_double()
2052         Выходит из ближайшего цикла или switch — break;
2053       Ветка EStatOperation::Subtract
2054         Обновляет Dest.GetValue_double() операцией -= с Item.GetValue_double()
2055         Выходит из ближайшего цикла или switch — break;
2056       Ветка EStatOperation::MaxVal
2057         Записывает в Dest.GetValue_double() значение FMath::Max<double>(Dest.GetValue_double(), Item.GetValue_double())
2058         Выходит из ближайшего цикла или switch — break;
2059       Ветка default
2060         Вызывает check(0)
2062     Выходит из ближайшего цикла или switch — break;
2065   Ветка EStatDataType::ST_Ptr
2066     Выходит из ближайшего цикла или switch — break;
2068   Ветка default
2069     Вызывает check(0)
```

<a id="sym-1203133"></a>

## FStatsUtils::FromEscapedString

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 2073 · function

```
FString FStatsUtils::FromEscapedString(const TCHAR * Escaped)
```

AST · строки 2073–2104

```
2075 Объявляет — FString Result;
2076 Объявляет — FString Input(Escaped);
2077 Цикл с условием — while (Input.Len())
2080   Объявляет — int32 Index = Input.Find(TEXT("$"), ESearchCase::CaseSensitive);
2081   Если (Index == INDEX_NONE)
2083     Обновляет Result операцией += с Input
2084     Выходит из ближайшего цикла или switch — break;
2086   Обновляет Result операцией += с Input.Left(Index)
2087   Вызывает Input.RightChopInline(Index + 1, EAllowShrinking::No)
2091   Объявляет — int32 IndexEnd = Input.Find(TEXT("$"), ESearchCase::CaseSensitive);
2092   Если (IndexEnd == INDEX_NONE)
2094     Вызывает checkStats(0)
2095     Обновляет Result операцией += с Input
2096     Выходит из ближайшего цикла или switch — break;
2098   Объявляет — FString Number = Input.Left(IndexEnd);
2099   Вызывает Input.RightChopInline(IndexEnd + 1, EAllowShrinking::No)
2100   Вызывает Result.AppendChar(TCHAR(uint32(FCString::Atoi64(*Number))))
2103 Возвращает Result
```

<a id="sym-1203134"></a>

## FStatsUtils::ToEscapedString

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 2106 · function

```
void FStatsUtils::ToEscapedString(FStringView Input,FStringBuilderBase & Output)
```

AST · строки 2106–2124

```
2108 Объявляет — constexpr FAsciiSet InvalidChars = FAsciiSet(INVALID_NAME_CHARACTERS) + '$';
2109 Цикл с условием — while (true)
2111   Объявляет — FStringView ValidInput = FAsciiSet::FindPrefixWithout(Input, InvalidChars);
2112   Вызывает Output.Append(ValidInput)
2114   Если (ValidInput.end() == Input.end())
2116     Выходит из ближайшего цикла или switch — break;
2120   Операция — Output << '$' << static_cast<uint32>(*ValidInput.end()) << '$'
2122   Вызывает Input.RemovePrefix(ValidInput.Len() + 1)
```

<a id="sym-1203135"></a>

## FComplexStatUtils::AddAndMinMax

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 2127 · function

```
void FComplexStatUtils::AddAndMinMax(FComplexStatMessage & Dest,const FStatMessage & Item,EComplexStatField::Type SumIndex,EComplexStatField::Type MaxIndex,EComplexStatField::Type MinIndex)
```

AST · строки 2127–2175

```
2129 Вызывает check(Dest.NameAndInfo.GetRawName() == Item.NameAndInfo.GetRawName())
2132 Если ( Dest.NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_None )
2134   Объявляет — const EStatDataType::Type ItemStatDataType = Item.NameAndInfo.GetField<EStatDataType>();
2135   Вызывает Dest.NameAndInfo.SetField<EStatDataType>(ItemStatDataType)
2136   Если ( ItemStatDataType == EStatDataType::ST_int64 )
2138     Записывает в Dest.GetValue_int64(MinIndex) значение INT64_MAX
2140   Иначе
2140     Если ( ItemStatDataType == EStatDataType::ST_double )
2142       Записывает в Dest.GetValue_double(MinIndex) значение DBL_MAX
2146 Объявляет — const EStatDataType::Type StatDataType = Dest.NameAndInfo.GetField<EStatDataType>();
2149 Если ( StatDataType != EStatDataType::ST_None && StatDataType != EStatDataType::ST_FName )
2151   Если ( StatDataType == EStatDataType::ST_int64 )
2153     Обновляет Dest.GetValue_int64(SumIndex) операцией += с Item.GetValue_int64()
2155   Иначе
2155     Если ( StatDataType == EStatDataType::ST_double )
2157       Обновляет Dest.GetValue_double(SumIndex) операцией += с Item.GetValue_double()
2162 Если ( StatDataType != EStatDataType::ST_None && StatDataType != EStatDataType::ST_FName)
2164   Если ( StatDataType == EStatDataType::ST_int64 )
2166     Вызывает FStatsUtils::StatOpMaxVal_Int64( Dest.NameAndInfo, Dest.GetValue_int64(MaxIndex), Item.GetValue_int64() )
2167     Вызывает FStatsUtils::StatOpMinVal_Int64( Dest.NameAndInfo, Dest.GetValue_int64(MinIndex), Item.GetValue_int64() )
2169   Иначе
2169     Если ( StatDataType == EStatDataType::ST_double )
2171       Записывает в Dest.GetValue_double(MaxIndex) значение FMath::Max<double>(Dest.GetValue_double(MaxIndex), Item.GetValue_double())
2172       Записывает в Dest.GetValue_double(MinIndex) значение FMath::Min<double>(Dest.GetValue_double(MinIndex), Item.GetValue_double())
```

<a id="sym-1203136"></a>

## FComplexStatUtils::DivideStat

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 2177 · function

```
void FComplexStatUtils::DivideStat(FComplexStatMessage & Dest,uint32 Div,EComplexStatField::Type SumIndex,EComplexStatField::Type DestIndex)
```

AST · строки 2177–2208

```
2179 Выбор ветви — switch (Dest.NameAndInfo.GetField<EStatDataType>())
2181   Ветка EStatDataType::ST_int64
2182     Если (Dest.NameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration))
2184       Объявляет — const int64 PackedCCAndDuration = ToPackedCallCountDuration( (FromPackedCallCountDuration_CallCount(Dest.GetValue_int64(SumIndex)) + (Div >> 1)) / Div, (FromPackedCallCountDuration_Duration(Dest.GetValue_int64(SumIndex)) + (Div >> 1)) / Div);
2188       Записывает в Dest.GetValue_int64(DestIndex) значение PackedCCAndDuration
2190     Иначе
2190       Если (Dest.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle))
2192         Записывает в Dest.GetValue_int64(DestIndex) значение (Dest.GetValue_int64(SumIndex) + Div - 1) / Div
2194       Иначе
2196         Объявляет — const int64 Val = Dest.GetValue_int64(SumIndex);
2199         Вызывает Dest.FixStatData( EStatDataType::ST_double )
2201         Записывает в Dest.GetValue_double(DestIndex) значение (double)(Val) / (double)Div
2203     Выходит из ближайшего цикла или switch — break;
2204   Ветка EStatDataType::ST_double
2205     Записывает в Dest.GetValue_double(DestIndex) значение Dest.GetValue_double(SumIndex) / (double)Div
2206     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1203137"></a>

## FComplexStatUtils::MergeAddAndMinMaxArray

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 2210 · function

```
void FComplexStatUtils::MergeAddAndMinMaxArray(TArray<FComplexStatMessage> & Dest,const TArray<FStatMessage> & Source,EComplexStatField::Type SumIndex,EComplexStatField::Type MaxIndex,EComplexStatField::Type MinIndex)
```

AST · строки 2210–2224

```
2212 Объявляет — TMap<FName, int32> NameToIndex;
2213 Цикл — for( int32 Index = 0; Index < Dest.Num(); Index++ )
2215   Объявляет — const FName RawName = Dest[Index].NameAndInfo.GetRawName();
2216   Вызывает NameToIndex.Add( RawName, Index )
2219 Цикл — for( int32 Index = 0; Index < Source.Num(); Index++ )
2221   Объявляет — const int32& DestIndex = NameToIndex.FindChecked( Source[Index].NameAndInfo.GetRawName() );
2222   Вызывает FComplexStatUtils::AddAndMinMax( Dest[DestIndex], Source[Index], SumIndex, MaxIndex, MinIndex )
```

<a id="sym-1203138"></a>

## FComplexStatUtils::DiviveStatArray

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 2226 · function

```
void FComplexStatUtils::DiviveStatArray(TArray<FComplexStatMessage> & Dest,uint32 Div,EComplexStatField::Type SumIndex,EComplexStatField::Type DestIndex)
```

AST · строки 2226–2233

```
2228 Цикл — for( int32 Index = 0; Index < Dest.Num(); Index++ )
2230   Объявляет — FComplexStatMessage &Aggregated = Dest[Index];
2231   Вызывает FComplexStatUtils::DivideStat( Aggregated, Div, SumIndex, DestIndex )
```

<a id="sym-1203139"></a>

## CheckForRegisteredStatGroups

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 2236 · function

```
void CheckForRegisteredStatGroups()
```

AST · строки 2236–2239

```
2238 Вызывает FStatGroupGameThreadNotifier::Get().SendData()
```

<a id="sym-1203140"></a>

## ClearPendingStatGroups

Source/Runtime/Core/Private/Stats/StatsData.cpp, строка 2242 · function

```
void ClearPendingStatGroups()
```

AST · строки 2242–2245

```
2244 Вызывает FStatGroupGameThreadNotifier::Get().ClearData()
```

<a id="sym-1203141"></a>

## FAsyncStatsWrite::FAsyncStatsWrite

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 48 · function

```
FAsyncStatsWrite::FAsyncStatsWrite(IStatsWriteFile * InStatsWriteFile)
```

AST · строки 48–52

```
49 Инициализирует — : Outer( InStatsWriteFile )
51 Вызывает Exchange( Data, InStatsWriteFile->OutData )
```

<a id="sym-1203142"></a>

## FAsyncStatsWrite::DoWork

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 55 · function

```
void FAsyncStatsWrite::DoWork()
```

AST · строки 55–71

```
57 Вызывает check( Data.Num() )
58 Объявляет — FArchive& Ar = *Outer->File;
61 Объявляет — const int64 TotalSize = Ar.TotalSize();
63 Записывает в Outer->FileSize значение TotalSize
64 Вызывает Ar.Seek( TotalSize )
65 Объявляет — const int64 FrameFileOffset = Ar.Tell();
67 Объявляет — FCompressedStatsData CompressedData( Data, Outer->CompressedData );
68 Операция — Ar << CompressedData
70 Вызывает Outer->FinalizeSavingData( FrameFileOffset )
```

<a id="sym-1203143"></a>

## FAsyncStatsWrite::GetStatId

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 73 · function

```
TStatId FAsyncStatsWrite::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами  FAsyncStatsWrite, STATGROUP_ThreadPoolAsyncTasks . Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT( FAsyncStatsWrite, STATGROUP_ThreadPoolAsyncTasks )
```

<a id="sym-1203144"></a>

## FStatsLoadedState::ProcessMetaDataAndLeaveDataOnly

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 83 · function

```
void FStatsLoadedState::ProcessMetaDataAndLeaveDataOnly(TArray<FStatMessage> & CondensedMessages)
```

AST · строки 83–100

```
85 Цикл — for (int32 Index = 0; Index < CondensedMessages.Num(); Index++)
87   Объявляет — FStatMessage& Item = CondensedMessages[Index];
88   Объявляет — EStatOperation::Type Op = Item.NameAndInfo.GetField<EStatOperation>();
89   Если (Op == EStatOperation::SetLongName)
91     Вызывает FindOrAddMetaData( Item )
93   Иначе
93     Если (Op == EStatOperation::AdvanceFrameEventGameThread)
96       Вызывает CondensedMessages.RemoveAt( 0, Index, EAllowShrinking::Yes )
97       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1203145"></a>

## FStatsLoadedState::AddFrameFromCondensedMessages

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 102 · function

```
void FStatsLoadedState::AddFrameFromCondensedMessages(TArray<FStatMessage> & CondensedMessages)
```

AST · строки 102–135

```
105 Вызывает AdvanceFrameForLoad( CondensedMessages )
107 Объявляет — const int64 MinFrameToKeep = CurrentGameFrame - HistoryFrames;
109 Если (!CondensedStackHistory.Contains( CurrentGameFrame ))
111   Объявляет — TArray<FStatMessage>* Save = new TArray<FStatMessage>();
112   Вызывает Exchange( *Save, CondensedMessages )
114   Цикл — for (auto It = CondensedStackHistory.CreateIterator(); It; ++It)
116     Объявляет — const int64 ThisFrame = It.Key();
117     Если (ThisFrame < MinFrameToKeep)
119       Операция — delete It.Value()
120       Вызывает It.RemoveCurrent()
123   Цикл — for (auto It = GoodFrames.CreateIterator(); It; ++It)
125     Объявляет — const int64 ThisFrame = *It;
126     Если (!CondensedStackHistory.Contains( ThisFrame ))
128       Вызывает It.RemoveCurrent()
132   Вызывает CondensedStackHistory.Add( CurrentGameFrame, Save )
133   Вызывает GoodFrames.Add( CurrentGameFrame )
```

<a id="sym-1203146"></a>

## FStatsLoadedState::GetOldestValidFrame

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 137 · function

```
int64 FStatsLoadedState::GetOldestValidFrame() const
```

AST · строки 137–144

```
139 Если (MaxFrameSeen < 0 || MinFrameSeen < 0)
141   Возвращает -1
143 Возвращает MinFrameSeen
```

<a id="sym-1203147"></a>

## FStatsLoadedState::GetLatestValidFrame

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 146 · function

```
int64 FStatsLoadedState::GetLatestValidFrame() const
```

AST · строки 146–157

```
148 Если (MaxFrameSeen < 0 || MinFrameSeen < 0)
150   Возвращает -1
152 Если (MaxFrameSeen > MinFrameSeen)
154   Возвращает MaxFrameSeen - 1
156 Возвращает MaxFrameSeen
```

<a id="sym-1203148"></a>

## FStatsLoadedState::AdvanceFrameForLoad

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 159 · function

```
void FStatsLoadedState::AdvanceFrameForLoad(TArray<FStatMessage> & CondensedMessages)
```

AST · строки 159–182

```
162 Вызывает check( CondensedMessages.Num() >= 2 )
163 Объявляет — const FStatMessage& AdvanceGameThread = CondensedMessages[0];
166 Вызывает check( AdvanceGameThread.NameAndInfo.GetField<EStatOperation>() == EStatOperation::AdvanceFrameEventGameThread )
167 Вызывает check( AdvanceGameThread.NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64 )
168 Вызывает check( AdvanceGameThread.GetValue_int64() > 0 )
170 Записывает в CurrentGameFrame значение AdvanceGameThread.GetValue_int64()
171 Записывает в CurrentRenderFrame значение CurrentGameFrame
172 Записывает в CurrentEndOfPipeFrame значение CurrentGameFrame
174 Если (CurrentGameFrame > MaxFrameSeen)
176   Записывает в MaxFrameSeen значение CurrentGameFrame
178 Если (MinFrameSeen < 0)
180   Записывает в MinFrameSeen значение CurrentGameFrame
```

<a id="sym-1203149"></a>

## FStatsWriteStream::WriteMetadata

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 188 · function

```
void FStatsWriteStream::WriteMetadata(FArchive & Ar)
```

AST · строки 188–196

```
190 Объявляет — const FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
191 Перебор — for (const auto& It : Stats.ShortNameToLongName)
193   Объявляет — const FStatMessage& StatMessage = It.Value;
194   Вызывает WriteMessage( Ar, StatMessage )
```

<a id="sym-1203150"></a>

## FStatsWriteStream::WriteCondensedMessages

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 198 · function

```
void FStatsWriteStream::WriteCondensedMessages(FArchive & Ar,int64 TargetFrame)
```

AST · строки 198–206

```
200 Объявляет — const FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
201 Объявляет — const TArray<FStatMessage>& Data = Stats.GetCondensedHistory( TargetFrame );
202 Перебор — for (const FStatMessage& It : Data)
204   Вызывает WriteMessage( Ar, It )
```

<a id="sym-1203151"></a>

## IStatsWriteFile::IStatsWriteFile

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 212 · function

```
IStatsWriteFile::IStatsWriteFile()
```

AST · строки 212–220

```
213 Инициализирует — : File( nullptr ) , AsyncTask( nullptr ) , FileSize( 0 ) , StartTime( FPlatformTime::Seconds() )
219 Вызывает CompressedData.Reserve( EStatsFileConstants::MAX_COMPRESSED_SIZE )
```

<a id="sym-1203152"></a>

## IStatsWriteFile::Start

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 224 · function

```
void IStatsWriteFile::Start(const FString & InFilename)
```

AST · строки 224–253

```
226 Объявляет — const FString PathName = *(FPaths::ProfilingDir() + TEXT( "UnrealStats/" ));
227 Объявляет — FString Filename = PathName + InFilename;
229 Если (FPaths::GetExtension(Filename).IsEmpty())
231   Обновляет Filename операцией += с TEXT(".uestats")
234 Объявляет — const FString Path = FPaths::GetPath( Filename );
235 Вызывает IFileManager::Get().MakeDirectory( *Path, true )
237 Объявляет — const FString TempFilename = Filename + STATSFILE_TEMPORARY_FILENAME_SUFFIX;
239 Вызывает UE_LOGF( LogStats, Log, "Opening stats file: %ls", *TempFilename )
241 Записывает в File значение IFileManager::Get().CreateFileWriter( *TempFilename )
242 Если (!File)
244   Вызывает UE_LOGF( LogStats, Error, "Could not open: %ls", *TempFilename )
246 Иначе
248   Записывает в ArchiveFilename значение Filename
249   Вызывает WriteHeader()
250   Вызывает SetDataDelegate( true )
251   Вызывает StatsPrimaryEnableAdd()
```

<a id="sym-1203153"></a>

## IStatsWriteFile::Stop

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 256 · function

```
void IStatsWriteFile::Stop()
```

AST · строки 256–279

```
258 Если (IsValid())
260   Вызывает StatsPrimaryEnableSubtract()
261   Вызывает SetDataDelegate( false )
262   Вызывает SendTask()
263   Вызывает SendTask()
264   Вызывает Finalize()
266   Вызывает File->Close()
267   Операция — delete File
268   Записывает в File значение nullptr
270   Объявляет — const FString TempFilename = ArchiveFilename + STATSFILE_TEMPORARY_FILENAME_SUFFIX;
271   Если (!IFileManager::Get().Move( *ArchiveFilename, *TempFilename ))
273     Вызывает UE_LOGF( LogStats, Warning, "Could not rename stats file: %ls to final name %ls", *TempFilename, *ArchiveFilename )
276   Вызывает UE_LOGF( LogStats, Log, "Wrote stats file: %ls", *ArchiveFilename )
277   Записывает в FCommandStatsFile::Get().LastFileSaved значение ArchiveFilename
```

<a id="sym-1203154"></a>

## IStatsWriteFile::GetFileMetaDesc

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 281 · function

```
FText IStatsWriteFile::GetFileMetaDesc() const
```

AST · строки 281–287

```
283 Объявляет — const FTimespan Duration = FTimespan( 0, 0, (int32)(FPlatformTime::Seconds() - StartTime) );
285 Объявляет — const FText FileMetaDesc = FText::Format( LOCTEXT( "FileMetaDesc_Fmt", "STATS FILE: Duration: {0}, Filesize: {1}" ), FText::AsTimespan( Duration ), FText::AsMemory( (SIZE_T)FileSize ) );
286 Возвращает FileMetaDesc
```

<a id="sym-1203155"></a>

## IStatsWriteFile::WriteHeader

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 291 · function

```
void IStatsWriteFile::WriteHeader()
```

AST · строки 291–308

```
293 Объявляет — FMemoryWriter MemoryWriter( OutData, false, true );
294 Объявляет — FArchive& Ar = File ? *File : MemoryWriter;
296 Объявляет — uint32 Magic = EStatMagicWithHeader::MAGIC;
298 Операция — Ar << Magic
301 Записывает в Header.Version значение EStatMagicWithHeader::VERSION_LATEST
302 Записывает в Header.PlatformName значение FPlatformProperties::PlatformName()
303 Операция — Ar << Header
306 Вызывает WriteMetadata( Ar )
307 Вызывает Ar.Flush()
```

<a id="sym-1203156"></a>

## IStatsWriteFile::Finalize

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 310 · function

```
void IStatsWriteFile::Finalize()
```

AST · строки 310–353

```
312 Объявляет — FArchive& Ar = *File;
315 Вызывает FCompressedStatsData::WriteEndOfCompressedData( Ar )
320 Записывает в Header.FrameTableOffset значение Ar.Tell()
322 Операция — Ar << FramesInfo
324 Объявляет — const FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
327 Перебор — for (const auto& It : Stats.ShortNameToLongName)
329   Объявляет — const FStatMessage& StatMessage = It.Value;
330   Вызывает FNamesSent.Add( StatMessage.NameAndInfo.GetRawName().GetComparisonIndex() )
334 Объявляет — TSet<FNameEntryId> FNamesToSent = FNamesSent;
335 Вызывает FNamesSent.Empty( FNamesSent.Num() )
338 Записывает в Header.FNameTableOffset значение Ar.Tell()
339 Записывает в Header.NumFNames значение FNamesToSent.Num()
340 Перебор — for (FNameEntryId Id : FNamesToSent)
342   Вызывает WriteFName( Ar, FStatNameAndInfo( FName( Id, Id, 0 ), false ) )
346 Записывает в Header.MetadataMessagesOffset значение Ar.Tell()
347 Записывает в Header.NumMetadataMessages значение Stats.ShortNameToLongName.Num()
348 Вызывает WriteMetadata( Ar )
351 Вызывает Ar.Seek( sizeof( uint32 ) )
352 Операция — Ar << Header
```

<a id="sym-1203157"></a>

## IStatsWriteFile::WaitTask

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 355 · function

```
void IStatsWriteFile::WaitTask()
```

AST · строки 355–364

```
357 Если (AsyncTask)
359   Вызывает SCOPE_CYCLE_COUNTER( STAT_StreamFileWaitForWrite )
360   Вызывает AsyncTask->EnsureCompletion()
361   Операция — delete AsyncTask
362   Записывает в AsyncTask значение nullptr
```

<a id="sym-1203158"></a>

## IStatsWriteFile::SendTask

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 366 · function

```
void IStatsWriteFile::SendTask()
```

AST · строки 366–377

```
368 Вызывает WaitTask()
370 Если (OutData.Num())
372   Записывает в AsyncTask значение new FAsyncTask<FAsyncStatsWrite>( this )
373   Вызывает check( !OutData.Num() )
375   Вызывает AsyncTask->StartBackgroundTask()
```

<a id="sym-1203159"></a>

## FStatsWriteFile::SetDataDelegate

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 384 · function

```
void FStatsWriteFile::SetDataDelegate(bool bSet)
```

AST · строки 384–395

```
386 Объявляет — FStatsThreadState const& Stats = FStatsThreadState::GetLocalState();
387 Если (bSet)
389   Записывает в DataDelegateHandle значение Stats.NewFrameDelegate.AddRaw( this, &FStatsWriteFile::WriteFrame )
391 Иначе
393   Вызывает Stats.NewFrameDelegate.Remove( DataDelegateHandle )
```

<a id="sym-1203160"></a>

## FStatsWriteFile::WriteFrame

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 397 · function

```
void FStatsWriteFile::WriteFrame(int64 TargetFrame)
```

AST · строки 397–418

```
401 Вызывает SCOPE_CYCLE_COUNTER( STAT_StreamFile )
403 Объявляет — FMemoryWriter Ar( OutData, false, true );
405 Вызывает WriteCondensedMessages( Ar, TargetFrame )
408 Вызывает WaitTask()
410 Объявляет — const FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
411 Перебор — for (const auto& It : Stats.Threads)
413   Объявляет — const int64 Cycles = Stats.GetFastThreadFrameTime( TargetFrame, It.Key );
414   Вызывает ThreadCycles.Add( It.Key, Cycles )
417 Вызывает SendTask()
```

<a id="sym-1203161"></a>

## FStatsWriteFile::FinalizeSavingData

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 420 · function

```
void FStatsWriteFile::FinalizeSavingData(int64 FrameFileOffset)
```

AST · строки 420–424

```
423 Вызывает FramesInfo.Add( FStatsFrameInfo( FrameFileOffset, ThreadCycles ) )
```

<a id="sym-1203162"></a>

## FRawStatsWriteFile::SetDataDelegate

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 430 · function

```
void FRawStatsWriteFile::SetDataDelegate(bool bSet)
```

AST · строки 430–447

```
432 Объявляет — FStatsThreadState const& Stats = FStatsThreadState::GetLocalState();
433 Если (bSet)
435   Записывает в DataDelegateHandle значение Stats.NewRawStatPacket.AddRaw( this, &FRawStatsWriteFile::WriteRawStatPacket )
436   Если (!bWrittenOffsetToData)
438     Объявляет — const int64 FrameFileOffset = File->Tell();
439     Вызывает FramesInfo.Add( FStatsFrameInfo( FrameFileOffset ) )
440     Записывает в bWrittenOffsetToData значение true
443 Иначе
445   Вызывает Stats.NewRawStatPacket.Remove( DataDelegateHandle )
```

<a id="sym-1203163"></a>

## FRawStatsWriteFile::WriteRawStatPacket

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 449 · function

```
void FRawStatsWriteFile::WriteRawStatPacket(const FStatPacket * StatPacket)
```

AST · строки 449–456

```
451 Объявляет — FMemoryWriter Ar( OutData, false, true );
454 Вызывает WriteStatPacket( Ar, (FStatPacket&)*StatPacket )
455 Вызывает SendTask()
```

<a id="sym-1203164"></a>

## FRawStatsWriteFile::WriteStatPacket

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 458 · function

```
void FRawStatsWriteFile::WriteStatPacket(FArchive & Ar,FStatPacket & StatPacket)
```

AST · строки 458–473

```
460 Операция — Ar << StatPacket.Frame
461 Операция — Ar << StatPacket.ThreadId
462 Объявляет — int32 MyThreadType = (int32)StatPacket.ThreadType;
463 Операция — Ar << MyThreadType
465 Операция — Ar << StatPacket.bBrokenCallstacks
467 Объявляет — int32 NumMessages = StatPacket.StatMessages.Num();
468 Операция — Ar << NumMessages
469 Перебор — for (const FStatMessage& Message : StatPacket.StatMessages)
471   Вызывает WriteMessage( Ar, Message )
```

<a id="sym-1203165"></a>

## FAsyncStatsFile::FAsyncStatsFile

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 479 · function

```
FAsyncStatsFile::FAsyncStatsFile(FStatsReadFile * InOwner)
```

AST · строки 479–481

```
480 Инициализирует — : Owner( InOwner )
481 Пустое тело функции.
```

<a id="sym-1203166"></a>

## FAsyncStatsFile::DoWork

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 483 · function

```
void FAsyncStatsFile::DoWork()
```

Передаёт управление Owner->ReadAndProcessSynchronously без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 483–486

```
485 Вызывает Owner->ReadAndProcessSynchronously()
```

<a id="sym-1203167"></a>

## FAsyncStatsFile::Abandon

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 488 · function

```
void FAsyncStatsFile::Abandon()
```

Передаёт управление Owner->RequestStop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 488–491

```
490 Вызывает Owner->RequestStop()
```

<a id="sym-1203168"></a>

## FStatsReadFile::ReadAndProcessSynchronously

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 499 · function

```
void FStatsReadFile::ReadAndProcessSynchronously()
```

AST · строки 499–517

```
502 Вызывает ReadStats()
505 Вызывает PreProcessStats()
506 Вызывает ProcessStats()
507 Вызывает PostProcessStats()
509 Если (IsProcessingStopped())
511   Вызывает SetProcessingStage( EStatsProcessingStage::SPS_Invalid )
513 Иначе
515   Вызывает SetProcessingStage( EStatsProcessingStage::SPS_Finished )
```

<a id="sym-1203169"></a>

## FStatsReadFile::ReadAndProcessAsynchronously

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 519 · function

```
void FStatsReadFile::ReadAndProcessAsynchronously()
```

AST · строки 519–523

```
521 Записывает в AsyncWork значение new FAsyncTask<FAsyncStatsFile>( this )
522 Вызывает AsyncWork->StartBackgroundTask()
```

<a id="sym-1203170"></a>

## FStatsReadFile::SetHistoryFrames

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 525 · function

```
void FStatsReadFile::SetHistoryFrames(int32 InHistoryFrames)
```

Выполняет присваивание State.HistoryFrames из InHistoryFrames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 525–528

```
527 Записывает в State.HistoryFrames значение InHistoryFrames
```

<a id="sym-1203171"></a>

## FStatsReadFile::FStatsReadFile

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 530 · function

```
FStatsReadFile::FStatsReadFile(const TCHAR * InFilename,bool bInRawStatsFile)
```

AST · строки 530–540

```
531 Инициализирует — : Header( Stream.Header ) , Reader( nullptr ) , AsyncWork( nullptr ) , LastUpdateTime( 0.0 ) , Filename( InFilename ) , NumFrames( 0 ) , bRawStatsFile( bInRawStatsFile )
538 Пустое тело функции.
```

<a id="sym-1203172"></a>

## FStatsReadFile::PrepareLoading

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 542 · function

```
bool FStatsReadFile::PrepareLoading()
```

AST с фрагментами · строки 542–656

```
544 Объявляет — const double StartTime = FPlatformTime::Seconds();
546 Вызывает SetProcessingStage( EStatsProcessingStage::SPS_Started )
549 Объявляет — bool bResult = true;
551 Операция — ON_SCOPE_EXIT { if (!bResult) { SetProcessingStage( EStatsProcessingStage::SPS_Invalid ); } }
559 Объявляет — const int64 Size = IFileManager::Get().FileSize( *Filename );
560 Если (Size < 4)
562   Вызывает UE_LOGF( LogStats, Error, "Could not open: %ls", *Filename )
563   Записывает в bResult значение false
564   Возвращает false
567 Записывает в Reader значение IFileManager::Get().CreateFileReader( *Filename )
568 Если (!Reader)
570   Вызывает UE_LOGF( LogStats, Error, "Could not open: %ls", *Filename )
571   Записывает в bResult значение false
572   Возвращает false
575 Если (!Stream.ReadHeader( *Reader ))
577   Вызывает UE_LOGF( LogStats, Error, "Could not read, header is invalid: %ls", *Filename )
578   Записывает в bResult значение false
579   Возвращает false
583 Объявляет — const bool bValidStatType = Stream.Header.bRawStatsFile == bRawStatsFile;
584 Если (!bValidStatType)
586   Вызывает UE_LOGF( LogStats, Error, "Could not read, invalid stats type: %ls", *Filename )
587   Записывает в bResult значение false
588   Возвращает false
591 Объявляет — const bool bIsFinalized = Stream.Header.IsFinalized();
592 Если (!bIsFinalized)
594   Вызывает UE_LOGF( LogStats, Error, "Could not read, file is not finalized: %ls", *Filename )
595   Записывает в bResult значение false
596   Возвращает false
599 Если (Stream.Header.Version < EStatMagicWithHeader::VERSION_6)
601   Вызывает UE_LOGF( LogStats, Error, "Could not read, invalid version: %ls, expected %u, was %u", *Filename, (uint32)EStatMagicWithHeader::VERSION_6, Stream.Header.Version )
602   Записывает в bResult значение false
603   Возвращает false
606 Объявляет — const bool bHasCompressedData = Stream.Header.HasCompressedData();
607 Если (!bHasCompressedData)
609   Вызывает UE_LOGF( LogStats, Error, "Could not read, required compressed data: %ls", *Filename )
610   Записывает в bResult значение false
611   Возвращает false
616 Объявляет — TArray64<FStatMessage> MetadataMessages;
617 Вызывает Stream.ReadFNamesAndMetadataMessages( *Reader, MetadataMessages )
618 Вызывает State.ProcessMetaDataOnly( MetadataMessages )
621 Перебор — for (const FStatMessage& Meta : MetadataMessages)
623   Объявляет — const FName EncName = Meta.NameAndInfo.GetEncodedName();
624   Объявляет — const FName RawName = Meta.NameAndInfo.GetRawName();
625   Объявляет — const FString Desc = FStatNameAndInfo::GetShortNameFrom( RawName ).GetPlainNameString();
626   Объявляет — const bool bContainsUObject = Desc.Contains( TEXT( "/" ) );
627   Если (bContainsUObject)
629     Вызывает UObjectRawNames.Add( RawName )
634 Вызывает Stream.ReadFramesOffsets( *Reader )
637 Если (Stream.FramesInfo.Num() > 0)
639   Объявляет — const int64 FrameOffset0 = Stream.FramesInfo[0].FrameFileOffset;
640   Вызывает Reader->Seek( FrameOffset0 )
642 Иначе
644   Вызывает Reader->Seek(Reader->TotalSize())
647 Объявляет — const double TotalTime = FPlatformTime::Seconds() - StartTime;
648 Вызывает UE_LOGF( LogStats, Log, "Prepare loading took %.2f sec(s)", TotalTime )
650 Если (!bRawStatsFile)
652   Записывает в NumFrames значение Stream.FramesInfo.Num()
655 Возвращает true
```

<a id="sym-1203173"></a>

## FStatsReadFile::~FStatsReadFile

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 658 · function

```
FStatsReadFile::~FStatsReadFile()
```

AST · строки 658–677

```
660 Вызывает RequestStop()
662 Вызывает FPlatformProcess::ConditionalSleep( [&]() { return !IsBusy(); }, 1.0f )
667 Если (AsyncWork)
669   Вызывает check( AsyncWork->IsDone() )
671   Операция — delete AsyncWork
672   Записывает в AsyncWork значение nullptr
675 Операция — delete Reader
676 Записывает в Reader значение nullptr
```

<a id="sym-1203174"></a>

## FStatsReadFile::~FStatsReadFile::__anonbb5512180102

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 663 · function

```
FStatsReadFile::~FStatsReadFile::__anonbb5512180102()
```

Лямбда AST · строки 663–665

```
662 Захват лямбды — [&]
664 Возвращает !IsBusy()
```

<a id="sym-1203175"></a>

## FStatsReadFile::ReadStats

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 679 · function

```
void FStatsReadFile::ReadStats()
```

AST · строки 679–714

```
681 Объявляет — const double StartTime = FPlatformTime::Seconds();
683 Если (bRawStatsFile)
685   Вызывает ReadRawStats()
687 Иначе
689   Вызывает ReadRegularStats()
692 Вызывает StageProgress.Set( 100 )
694 Если (!IsProcessingStopped())
696   Объявляет — const double TotalTime = FPlatformTime::Seconds() - StartTime;
697   Вызывает UE_LOGF( LogStats, Log, "Reading took %.2f sec(s)", TotalTime )
699   Если (bRawStatsFile)
701     Вызывает UpdateCombinedHistoryStats()
704 Иначе
706   Вызывает UE_LOGF( LogStats, Warning, "Reading stopped, abandoning" )
708   Если (bRawStatsFile)
711     Вызывает CombinedHistory.Empty()
```

<a id="sym-1203176"></a>

## FStatsReadFile::ReadRawStats

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 716 · function

```
void FStatsReadFile::ReadRawStats()
```

AST · строки 716–782

```
719 Объявляет — TArray<uint8> SrcArray;
720 Объявляет — TArray<uint8> DestArray;
728 Вызывает SetProcessingStage( EStatsProcessingStage::SPS_ReadStats )
730 Цикл с условием — while (Reader->Tell() < Reader->TotalSize())
733   Объявляет — FCompressedStatsData UncompressedData( SrcArray, DestArray );
734   Операция — *Reader << UncompressedData
735   Если (UncompressedData.HasReachedEndOfCompressedData())
737     Вызывает StageProgress.Set( 100 )
738     Выходит из ближайшего цикла или switch — break;
741   Объявляет — FMemoryReader MemoryReader( DestArray, true );
743   Объявляет — FStatPacket* StatPacket = new FStatPacket();
744   Вызывает Stream.ReadStatPacket( MemoryReader, *StatPacket )
746   Объявляет — const int32 StatPacketFrameNum = int32( StatPacket->Frame );
747   Объявляет — FStatPacketArray& Frame = CombinedHistory.FindOrAdd( StatPacketFrameNum );
750   Объявляет — FStatPacket** CombinedPacket = Frame.Packets.FindByPredicate( [&]( FStatPacket* Item ) -> bool { return Item->ThreadId == StatPacket->ThreadId; } );
755   Если (CombinedPacket)
757     Обновляет (*CombinedPacket)->StatMessages операцией += с StatPacket->StatMessages
758     Операция — delete StatPacket
760   Иначе
762     Вызывает Frame.Packets.Add( StatPacket )
763     Записывает в FileInfo.MaximumPacketSize значение FMath::Max<int32>( FileInfo.MaximumPacketSize, (int32)StatPacket->StatMessages.GetAllocatedSize() )
766   Вызывает UpdateReadStageProgress()
767   Если (IsProcessingStopped())
769     Выходит из ближайшего цикла или switch — break;
772   Операция — FileInfo.TotalPacketsNum++
776 Вызывает CombinedHistory.GenerateKeyArray( Frames )
777 Вызывает Frames.Sort()
779 Вызывает check( Frames[Frames.Num() - 1] == Frames.Num() )
781 Записывает в NumFrames значение Frames.Num()
```

<a id="sym-1203177"></a>

## FStatsReadFile::ReadRawStats::__anonbb5512180202

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 751 · function

```
bool FStatsReadFile::ReadRawStats::__anonbb5512180202( FStatPacket* Item )
```

Лямбда AST · строки 751–753

```
750 Захват лямбды — [&]
752 Возвращает Item->ThreadId == StatPacket->ThreadId
```

<a id="sym-1203178"></a>

## FStatsReadFile::ReadRegularStats

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 784 · function

```
void FStatsReadFile::ReadRegularStats()
```

AST · строки 784–847

```
786 Объявляет — TArray<FStatMessage> PendingMessages;
789 Объявляет — TArray<uint8> SrcArray;
790 Объявляет — TArray<uint8> DestArray;
792 Объявляет — const bool bHasCompressedData = Stream.Header.HasCompressedData();
793 Объявляет — const bool bIsFinalized = Stream.Header.IsFinalized();
796 Вызывает check( bHasCompressedData )
797 Вызывает check( bIsFinalized )
800 Вызывает SetProcessingStage( EStatsProcessingStage::SPS_ReadStats )
808 Перебор — for (const FStatsFrameInfo& It : Stream.FramesInfo)
810   Вызывает PendingMessages.Reset()
811   Вызывает Reader->Seek( It.FrameFileOffset )
814   Объявляет — FCompressedStatsData UncompressedData( SrcArray, DestArray );
815   Операция — *Reader << UncompressedData
818   Объявляет — FMemoryReader MemoryReader( DestArray, true );
819   Цикл с условием — while (MemoryReader.Tell() < MemoryReader.TotalSize())
822     Объявляет — FStatMessage Message( Stream.ReadMessage( MemoryReader, bIsFinalized ) );
823     Вызывает PendingMessages.Add( MoveTemp( Message ) )
827   Вызывает State.AddFrameFromCondensedMessages( PendingMessages )
830   Объявляет — const TArray<FStatMessage>& CondensedMessages = *State.CondensedStackHistory.FindChecked( State.CurrentGameFrame );
831   Вызывает ReadStatsFrame( CondensedMessages, State.CurrentGameFrame )
841   Вызывает UpdateReadStageProgress()
842   Если (IsProcessingStopped())
844     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1203179"></a>

## FStatsReadFile::PreProcessStats

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 849 · function

```
void FStatsReadFile::PreProcessStats()
```

AST · строки 849–855

```
851 Если (!IsProcessingStopped())
853   Вызывает SetProcessingStage( EStatsProcessingStage::SPS_PreProcessStats )
```

<a id="sym-1203180"></a>

## FStatsReadFile::ProcessStats

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 857 · function

```
void FStatsReadFile::ProcessStats()
```

AST · строки 857–984

```
859 Если (bRawStatsFile)
861   Если (!IsProcessingStopped())
863     Вызывает SetProcessingStage( EStatsProcessingStage::SPS_ProcessStats )
864     Объявляет — const double StartTime = FPlatformTime::Seconds();
866     Объявляет — int32 CurrentStatMessageIndex = 0;
869     Объявляет — TMap<FName, FStackState> StackStates;
872     Объявляет — const int32 FirstFrame = 0;
873     Объявляет — const int32 OnePercent = FMath::Max( int32( FileInfo.TotalStatMessagesNum / 200 ), 65536 );
874     Объявляет — int32 MessageIndexForStageProgressUpdate = 0;
876     Цикл — for (int32 FrameIndex = 0; FrameIndex < Frames.Num(); ++FrameIndex)
878       Объявляет — const int32 TargetFrame = Frames[FrameIndex];
879       Объявляет — const int32 Diff = TargetFrame - FirstFrame;
880       Объявляет — const FStatPacketArray& Frame = CombinedHistory.FindChecked( TargetFrame );
882       Цикл — for (int32 PacketIndex = 0; PacketIndex < Frame.Packets.Num(); PacketIndex++)
884         Объявляет — const FStatPacket& StatPacket = *Frame.Packets[PacketIndex];
885         Объявляет — const FName& ThreadFName = State.Threads.FindChecked( StatPacket.ThreadId );
887         Объявляет — FStackState* StackState = StackStates.Find( ThreadFName );
888         Если (!StackState)
890           Записывает в StackState значение &StackStates.Add( ThreadFName )
891           Вызывает StackState->Stack.Add( ThreadFName )
892           Записывает в StackState->Current значение ThreadFName
895         Объявляет — const FStatMessagesArray& Data = StatPacket.StatMessages;
896         Объявляет — const int32 NumStatMessages = Data.Num();
897         Цикл — for (int32 Index = 0; Index < NumStatMessages; Index++)
899           Операция — CurrentStatMessageIndex++
901           Объявляет — const FStatMessage& Message = Data[Index];
902           Объявляет — const EStatOperation::Type Op = Message.NameAndInfo.GetField<EStatOperation>();
903           Объявляет — const FName RawName = Message.NameAndInfo.GetRawName();
905           Если (Op == EStatOperation::CycleScopeStart)
907             Вызывает StackState->Stack.Add( RawName )
908             Записывает в StackState->Current значение RawName
909             Вызывает ProcessCycleScopeStartOperation( Message, *StackState )
912           Иначе
912             Если (Op == EStatOperation::CycleScopeEnd)
914               Если (StackState->Stack.Num() > 1)
916                 Объявляет — const FName ScopeStart = StackState->Stack.Pop();
917                 Объявляет — const FName ScopeEnd = Message.NameAndInfo.GetRawName();
919                 Вызывает check( ScopeStart == ScopeEnd )
921                 Записывает в StackState->Current значение StackState->Stack.Last()
925                 Записывает в StackState->bIsBrokenCallstack значение false
927                 Вызывает ProcessCycleScopeEndOperation( Message, *StackState )
929               Иначе
931                 Объявляет — const FName ShortName = Message.NameAndInfo.GetShortName();
933                 Вызывает UE_LOGF( LogStats, Warning, "Broken cycle scope end %ls/%ls, current %ls", *ThreadFName.ToString(), *ShortName.ToString(), *StackState->Current.ToString() )
940                 Записывает в StackState->bIsBrokenCallstack значение true
941                 Вызывает StackState->Stack.Empty()
942                 Вызывает StackState->Stack.Add( ThreadFName )
943                 Записывает в StackState->Current значение ThreadFName
948             Иначе
948               Если (Op == EStatOperation::SpecialMessageMarker)
950                 Вызывает ProcessSpecialMessageMarkerOperation( Message, *StackState )
953           Если (CurrentStatMessageIndex > MessageIndexForStageProgressUpdate)
955             Вызывает UpdateProcessStageProgress( CurrentStatMessageIndex, FrameIndex, PacketIndex )
956             Обновляет MessageIndexForStageProgressUpdate операцией += с OnePercent
957             Если (IsProcessingStopped())
959               Записывает в Index значение NumStatMessages + 1
960               Записывает в PacketIndex значение Frame.Packets.Num() + 1
961               Записывает в FrameIndex значение Frames.Num() + 1
968     Если (!IsProcessingStopped())
970       Вызывает StageProgress.Set( 100 )
972       Объявляет — const double TotalTime = FPlatformTime::Seconds() - StartTime;
973       Вызывает UE_LOGF( LogStats, Log, "Processing took %.2f sec(s)", TotalTime )
975     Иначе
977       Вызывает UE_LOGF( LogStats, Warning, "Processing stopped, abandoning" )
981     Вызывает CombinedHistory.Empty()
```

<a id="sym-1203181"></a>

## FStatsReadFile::PostProcessStats

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 986 · function

```
void FStatsReadFile::PostProcessStats()
```

AST · строки 986–992

```
988 Если (!IsProcessingStopped())
990   Вызывает SetProcessingStage( EStatsProcessingStage::SPS_PostProcessStats )
```

<a id="sym-1203182"></a>

## FStatsReadFile::UpdateReadStageProgress

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 994 · function

```
void FStatsReadFile::UpdateReadStageProgress()
```

AST · строки 994–1010

```
996 Объявляет — const double CurrentSeconds = FPlatformTime::Seconds();
997 Если (CurrentSeconds > LastUpdateTime + NumSecondsBetweenUpdates)
999   Объявляет — const int32 PercentagePos = int32( 100.0*double(Reader->Tell()) / double(Reader->TotalSize()) );
1000   Вызывает StageProgress.Set( PercentagePos )
1001   Вызывает UE_LOGF( LogStats, Verbose, "UpdateReadStageProgress: %3i%%", PercentagePos )
1002   Записывает в LastUpdateTime значение CurrentSeconds
1006 Если (bShouldStopProcessing == true)
1008   Вызывает SetProcessingStage( EStatsProcessingStage::SPS_Stopped )
```

<a id="sym-1203183"></a>

## FStatsReadFile::UpdateCombinedHistoryStats

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 1012 · function

```
void FStatsReadFile::UpdateCombinedHistoryStats()
```

AST · строки 1012–1043

```
1015 Перебор — for (const auto& It : CombinedHistory)
1017   Объявляет — const int32 FrameNum = It.Key;
1018   Объявляет — int32 FramePacketsSize = 0;
1019   Объявляет — int32 FrameStatMessages = 0;
1020   Объявляет — int32 FramePackets = It.Value.Packets.Num();
1021   Перебор — for (const auto& It2 : It.Value.Packets)
1023     Обновляет FramePacketsSize операцией += с (int32)It2->StatMessages.GetAllocatedSize()
1024     Обновляет FrameStatMessages операцией += с It2->StatMessages.Num()
1027   Вызывает UE_LOGF( LogStats, Verbose, "Frame: %4i/%2i Size: %5.1f MB / %10i", FrameNum, FramePackets, (float)FramePacketsSize / 1024.0f / 1024.0f, FrameStatMessages )
1033   Обновляет FileInfo.TotalStatMessagesNum операцией += с FrameStatMessages
1034   Обновляет FileInfo.TotalPacketsSize операцией += с FramePacketsSize
1037 Вызывает UE_LOGF( LogStats, Warning, "Total PacketSize: %6.1f MB, Max: %2f MB, PacketsNum: %i, StatMessagesNum: %i, Frames: %i", (float)FileInfo.TotalPacketsSize / 1024.0f / 1024.0f, (float)FileInfo.MaximumPacketSize / 1024.0f / 1024.0f, FileInfo.TotalPacketsNum, FileInfo.TotalStatMessagesNum, CombinedHistory.Num() )
```

<a id="sym-1203184"></a>

## FStatsReadFile::UpdateProcessStageProgress

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 1045 · function

```
void FStatsReadFile::UpdateProcessStageProgress(const int32 CurrentStatMessageIndex,const int32 FrameIndex,const int32 PacketIndex)
```

AST · строки 1045–1061

```
1047 Объявляет — const double CurrentSeconds = FPlatformTime::Seconds();
1048 Если (CurrentSeconds > LastUpdateTime + NumSecondsBetweenUpdates)
1050   Объявляет — const int32 PercentagePos = int32( 100.0*CurrentStatMessageIndex / FileInfo.TotalStatMessagesNum );
1051   Вызывает StageProgress.Set( PercentagePos )
1052   Вызывает UE_LOGF( LogStats, Verbose, "Processing %3i%% (%10i/%10i) stat messages [Frame: %3i, Packet: %2i]", PercentagePos, CurrentStatMessageIndex, FileInfo.TotalStatMessagesNum, FrameIndex, PacketIndex )
1053   Записывает в LastUpdateTime значение CurrentSeconds
1057 Если (bShouldStopProcessing == true)
1059   Вызывает SetProcessingStage( EStatsProcessingStage::SPS_Stopped )
```

<a id="sym-1203185"></a>

## FCommandStatsFile::Get

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 1067 · function

```
FCommandStatsFile & FCommandStatsFile::Get()
```

Границы Ctags · строки 1067–1071

```
1069 Объявляет — static FCommandStatsFile CommandStatsFile;
1070 Возвращает CommandStatsFile
```

<a id="sym-1203186"></a>

## FCommandStatsFile::Start

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 1074 · function

```
void FCommandStatsFile::Start(const FString & Filename)
```

AST · строки 1074–1081

```
1076 Вызывает Stop()
1077 Записывает в CurrentStatsFile значение new FStatsWriteFile()
1078 Вызывает CurrentStatsFile->Start( Filename )
1080 Вызывает StatFileActiveCounter.Increment()
```

<a id="sym-1203187"></a>

## FCommandStatsFile::StartRaw

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 1083 · function

```
void FCommandStatsFile::StartRaw(const FString & Filename)
```

AST · строки 1083–1090

```
1085 Вызывает Stop()
1086 Записывает в CurrentStatsFile значение new FRawStatsWriteFile()
1087 Вызывает CurrentStatsFile->Start( Filename )
1089 Вызывает StatFileActiveCounter.Increment()
```

<a id="sym-1203188"></a>

## FCommandStatsFile::Stop

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 1092 · function

```
void FCommandStatsFile::Stop()
```

AST · строки 1092–1102

```
1094 Если (CurrentStatsFile)
1096   Вызывает StatFileActiveCounter.Decrement()
1098   Вызывает CurrentStatsFile->Stop()
1099   Операция — delete CurrentStatsFile
1100   Записывает в CurrentStatsFile значение nullptr
```

<a id="sym-1203189"></a>

## FCommandStatsFile::TestLastSaved

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 1104 · function

```
void FCommandStatsFile::TestLastSaved()
```

AST · строки 1104–1163

```
1106 Объявляет — const FString& FilePath = FCommandStatsFile::Get().LastFileSaved;
1108 Операция — class FStatsTestReader : public FStatsReadFile { friend struct FStatsReader<FStatsTestReader>; typedef FStatsReadFile Super; public: const FStatsLoadedState& GetState() const { return State; } protected: /** Initialization constructor. */ FStatsTestReader( const TCHAR* InFilename ) : FStatsReadFile( InFilename, false ) { // Keep the whole history. SetHistoryFrames( MAX_int32 ); } }
1129 Объявляет — TUniquePtr<FStatsTestReader> Instance( FStatsReader<FStatsTestReader>::Create( *FilePath ) );
1131 Объявляет — extern void DumpHistoryFrame( FStatsThreadState const& StatsData, int64 TargetFrame, float InDumpCull = 0.0f, int32 MaxDepth = MAX_int32, TCHAR const* Filter = NULL );
1133 Если (Instance)
1135   Вызывает Instance->ReadAndProcessSynchronously()
1136   Объявляет — const FStatsLoadedState& Loaded = Instance->GetState();
1138   Если (Loaded.GetLatestValidFrame() < 0)
1140     Вызывает UE_LOGF( LogStats, Log, "Failed to stats file: %ls", *FilePath )
1141     Завершает вызов без значения
1143   Вызывает UE_LOGF( LogStats, Log, "Loaded stats file: %ls, %lld frame", *FilePath, 1 + Loaded.GetLatestValidFrame() - Loaded.GetOldestValidFrame() )
1145   Объявляет — int64 TestFrame = Loaded.GetOldestValidFrame();
1146   Вызывает UE_LOGF( LogStats, Log, "**************************** Test Frame %lld", TestFrame )
1147   Вызывает DumpHistoryFrame( Loaded, TestFrame )
1150   Объявляет — int64 TestFrame = (Loaded.GetLatestValidFrame() + Loaded.GetOldestValidFrame()) / 2;
1151   Если (Loaded.IsFrameValid( TestFrame ))
1153     Вызывает UE_LOGF( LogStats, Log, "**************************** Test Frame %lld", TestFrame )
1154     Вызывает DumpHistoryFrame( Loaded, TestFrame )
1158   Объявляет — int64 TestFrame = Loaded.GetLatestValidFrame();
1159   Вызывает UE_LOGF( LogStats, Log, "**************************** Test Frame %lld", TestFrame )
1160   Вызывает DumpHistoryFrame( Loaded, TestFrame )
```

<a id="sym-1203190"></a>

## FCommandStatsFile::TestLastSaved::FStatsTestReader::GetState

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 1114 · function

```
const FStatsLoadedState & FCommandStatsFile::TestLastSaved::FStatsTestReader::GetState() const
```

Границы Ctags · строки 1114–1117

```
1116 Возвращает State
```

<a id="sym-1203191"></a>

## FCommandStatsFile::TestLastSaved::FStatsTestReader::FStatsTestReader

Source/Runtime/Core/Private/Stats/StatsFile.cpp, строка 1121 · function

```
FCommandStatsFile::TestLastSaved::FStatsTestReader::FStatsTestReader(const TCHAR * InFilename)
```

AST · строки 1121–1126

```
1122 Инициализирует — : FStatsReadFile( InFilename, false )
1125 Вызывает SetHistoryFrames( MAX_int32 )
```

<a id="sym-1203192"></a>

## FStatsTreeElement::FStatsTreeElement

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 9 · function

```
FStatsTreeElement::FStatsTreeElement()
```

AST · строки 9–20

```
10 Инициализирует — : Name(NAME_None) , Path(FString()) , Invocations(0) , Cycles(0) , CyclesOfChildren(0) , RatioAgainstTotalInclusive(0.0) , RatioAgainstTotalExclusive(0.0) , RatioAgainstMaximumInclusive(0.0) , RatioAgainstMaximumExclusive(0.0)
19 Пустое тело функции.
```

<a id="sym-1203193"></a>

## FStatsTreeElement::GetFName

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 22 · function

```
FName FStatsTreeElement::GetFName() const
```

AST · строки 22–25

```
24 Возвращает Name
```

<a id="sym-1203194"></a>

## FStatsTreeElement::GetName

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 27 · function

```
FString FStatsTreeElement::GetName() const
```

Возвращает результат Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает Name.ToString()
```

<a id="sym-1203195"></a>

## FStatsTreeElement::GetPath

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 32 · function

```
FString FStatsTreeElement::GetPath() const
```

AST · строки 32–35

```
34 Возвращает Path
```

<a id="sym-1203196"></a>

## FStatsTreeElement::Num

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 37 · function

```
uint32 FStatsTreeElement::Num(bool bInclusive) const
```

AST · строки 37–52

```
39 Объявляет — uint32 Result = Invocations;
40 Если (bInclusive)
42   Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ChildIndex++)
44     Если (!Children[ChildIndex])
46       Переходит к следующей итерации — continue;
48     Обновляет Result операцией += с Children[ChildIndex]->Num(bInclusive)
51 Возвращает Result
```

<a id="sym-1203197"></a>

## FStatsTreeElement::TotalCycles

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 54 · function

```
uint32 FStatsTreeElement::TotalCycles(bool bInclusive) const
```

AST · строки 54–65

```
56 Если (bInclusive)
58   Возвращает Cycles
60 Если (CyclesOfChildren > Cycles)
62   Возвращает 0
64 Возвращает Cycles - CyclesOfChildren
```

<a id="sym-1203198"></a>

## FStatsTreeElement::MaxCycles

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 67 · function

```
uint32 FStatsTreeElement::MaxCycles(bool bInclusive) const
```

AST · строки 67–81

```
69 Объявляет — uint32 Result = TotalCycles(bInclusive);
71 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ChildIndex++)
73   Если (!Children[ChildIndex])
75     Переходит к следующей итерации — continue;
77   Записывает в Result значение FMath::Max<uint32>(Result, Children[ChildIndex]->MaxCycles(bInclusive))
80 Возвращает Result
```

<a id="sym-1203199"></a>

## FStatsTreeElement::TotalSeconds

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 83 · function

```
double FStatsTreeElement::TotalSeconds(bool bInclusive) const
```

AST · строки 83–86

```
85 Возвращает TotalCycles(bInclusive) * FPlatformTime::GetSecondsPerCycle()
```

<a id="sym-1203200"></a>

## FStatsTreeElement::AverageSeconds

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 88 · function

```
double FStatsTreeElement::AverageSeconds(bool bInclusive) const
```

AST · строки 88–92

```
90 Вызывает ensure(Invocations > 0)
91 Возвращает TotalSeconds(bInclusive) / double(Invocations)
```

<a id="sym-1203201"></a>

## FStatsTreeElement::Contribution

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 94 · function

```
double FStatsTreeElement::Contribution(bool bAgainstMaximum,bool bInclusive) const
```

AST · строки 94–101

```
96 Если (bInclusive)
98   Возвращает bAgainstMaximum ? RatioAgainstMaximumInclusive : RatioAgainstTotalInclusive
100 Возвращает bAgainstMaximum ? RatioAgainstMaximumExclusive : RatioAgainstTotalExclusive
```

<a id="sym-1203202"></a>

## FStatsTreeElement::GetChildren

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 103 · function

```
const TArray<TSharedPtr<FStatsTreeElement>> & FStatsTreeElement::GetChildren() const
```

Границы Ctags · строки 103–106

```
105 Возвращает Children
```

<a id="sym-1203203"></a>

## FStatsTreeElement::FindChild

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 108 · function

```
FStatsTreeElement * FStatsTreeElement::FindChild(const FString & InPath)
```

AST · строки 108–139

```
110 Если (InPath.IsEmpty())
112   Возвращает this
115 Объявляет — FString Left, Right;
116 Если (InPath.Split(TEXT("."), &Left, &Right))
118   Объявляет — FStatsTreeElement* Child = FindChild(Left);
119   Если (Child == nullptr)
121     Возвращает nullptr
123   Возвращает Child->FindChild(Right)
126 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ChildIndex++)
128   Если (!Children[ChildIndex])
130     Переходит к следующей итерации — continue;
132   Если (Children[ChildIndex]->GetName().Equals(InPath))
134     Возвращает Children[ChildIndex].Get()
138 Возвращает nullptr
```

<a id="sym-1203204"></a>

## FStatsTreeElement::UpdatePostMeasurement

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 141 · function

```
void FStatsTreeElement::UpdatePostMeasurement(double InCyclesPerTimerToRemove)
```

AST · строки 141–265

```
143 Операция — struct Local { static void RemoveCyclesForTimers(FStatsTreeElement* Element, double CyclesPerTimerToRemove) { if (!Element) { return; } if (Element->Cycles > 0) { uint32 InvocationsOfChildren = Element->Num(true) - Element->Num(false); uint32 TimingCostOfChildren = (uint32)FMath::RoundToDouble(double(InvocationsOfChildren) * CyclesPerTimerToRemove + 0.499); if (Element->Cycles < TimingCostOfChildren) { Element->Cycles = 0; } else { Element->Cycles -= TimingCostOfChildren; } } for (TSharedPtr<FStatsTreeElement>& Child : Element->Children) { FStatsTreeElement* ChildPtr = Child.Get(); if (ChildPtr) { RemoveCyclesForTimers(ChildPtr, CyclesPerTimerToRemove); } } } static void ComputeChildrenCycles(FStatsTreeElement* Element) { if (!Element) { return; } if (Element->Children.Num() > 0) { Element->CyclesOfChildren = 0; for (TSharedPtr<FStatsTreeElement>& Child : Element->Children) { FStatsTreeElement* ChildPtr = Child.Get(); if (ChildPtr) { Element->CyclesOfChildren += ChildPtr->Cycles; ComputeChildrenCycles(ChildPtr); } } } } static void UpdateRatios(FStatsTreeElement* Element, uint32 ParentCyclesInclusive, uint32 ParentCyclesExclusive, uint32 MaxCyclesInclusive, uint32 MaxCyclesExclusive) { if (!Element) { return; } Element->RatioAgainstTotalInclusive = 0.0; Element->RatioAgainstTotalExclusive = 0.0; Element->RatioAgainstMaximumInclusive = 0.0; Element->RatioAgainstMaximumExclusive = 0.0; if (ParentCyclesInclusive > 0) { Element->RatioAgainstTotalInclusive = double(Element->TotalCycles(true)) / double(ParentCyclesInclusive); } if (ParentCyclesExclusive > 0) { Element->RatioAgainstTotalExclusive = double(Element->TotalCycles(false)) / double(ParentCyclesExclusive); } if (MaxCyclesInclusive > 0) { Element->RatioAgainstMaximumInclusive = double(Element->TotalCycles(true)) / double(MaxCyclesInclusive);; } if (MaxCyclesExclusive > 0) { Element->RatioAgainstMaximumExclusive = double(Element->TotalCycles(true)) / double(MaxCyclesExclusive); } ParentCyclesInclusive = ParentCyclesExclusive = 0; for (TSharedPtr<FStatsTreeElement>& Child : Element->Children) { FStatsTreeElement* ChildPtr = Child.Get(); if (ChildPtr) { ParentCyclesInclusive += ChildPtr->TotalCycles(true); ParentCyclesExclusive += ChildPtr->TotalCycles(false); } } for (TSharedPtr<FStatsTreeElement>& Child : Element->Children) { FStatsTreeElement* ChildPtr = Child.Get(); if (ChildPtr) { UpdateRatios(ChildPtr, ParentCyclesInclusive, ParentCyclesExclusive, MaxCyclesInclusive, MaxCyclesExclusive); } } } }
251 Если (InCyclesPerTimerToRemove > UE_SMALL_NUMBER)
253   Вызывает Local::RemoveCyclesForTimers(this, InCyclesPerTimerToRemove)
257 Вызывает Local::ComputeChildrenCycles(this)
260 Объявляет — uint32 MaxCyclesInclusive = MaxCycles(true);
261 Объявляет — uint32 MaxCyclesExclusive = MaxCycles(false);
264 Вызывает Local::UpdateRatios(this, 0, 0, MaxCyclesInclusive, MaxCyclesExclusive)
```

<a id="sym-1203205"></a>

## FStatsTreeElement::UpdatePostMeasurement::Local::RemoveCyclesForTimers

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 145 · function

```
void FStatsTreeElement::UpdatePostMeasurement::Local::RemoveCyclesForTimers(FStatsTreeElement * Element,double CyclesPerTimerToRemove)
```

AST · строки 145–174

```
147 Если (!Element)
149   Завершает вызов без значения
152 Если (Element->Cycles > 0)
154   Объявляет — uint32 InvocationsOfChildren = Element->Num(true) - Element->Num(false);
155   Объявляет — uint32 TimingCostOfChildren = (uint32)FMath::RoundToDouble(double(InvocationsOfChildren) * CyclesPerTimerToRemove + 0.499);
156   Если (Element->Cycles < TimingCostOfChildren)
158     Записывает в Element->Cycles значение 0
160   Иначе
162     Обновляет Element->Cycles операцией -= с TimingCostOfChildren
166 Перебор — for (TSharedPtr<FStatsTreeElement>& Child : Element->Children)
168   Объявляет — FStatsTreeElement* ChildPtr = Child.Get();
169   Если (ChildPtr)
171     Вызывает RemoveCyclesForTimers(ChildPtr, CyclesPerTimerToRemove)
```

<a id="sym-1203206"></a>

## FStatsTreeElement::UpdatePostMeasurement::Local::ComputeChildrenCycles

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 176 · function

```
void FStatsTreeElement::UpdatePostMeasurement::Local::ComputeChildrenCycles(FStatsTreeElement * Element)
```

AST · строки 176–196

```
178 Если (!Element)
180   Завершает вызов без значения
183 Если (Element->Children.Num() > 0)
185   Записывает в Element->CyclesOfChildren значение 0
186   Перебор — for (TSharedPtr<FStatsTreeElement>& Child : Element->Children)
188     Объявляет — FStatsTreeElement* ChildPtr = Child.Get();
189     Если (ChildPtr)
191       Обновляет Element->CyclesOfChildren операцией += с ChildPtr->Cycles
192       Вызывает ComputeChildrenCycles(ChildPtr)
```

<a id="sym-1203207"></a>

## FStatsTreeElement::UpdatePostMeasurement::Local::UpdateRatios

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 198 · function

```
void FStatsTreeElement::UpdatePostMeasurement::Local::UpdateRatios(FStatsTreeElement * Element,uint32 ParentCyclesInclusive,uint32 ParentCyclesExclusive,uint32 MaxCyclesInclusive,uint32 MaxCyclesExclusive)
```

AST · строки 198–247

```
200 Если (!Element)
202   Завершает вызов без значения
205 Записывает в Element->RatioAgainstTotalInclusive значение 0.0
206 Записывает в Element->RatioAgainstTotalExclusive значение 0.0
207 Записывает в Element->RatioAgainstMaximumInclusive значение 0.0
208 Записывает в Element->RatioAgainstMaximumExclusive значение 0.0
210 Если (ParentCyclesInclusive > 0)
212   Записывает в Element->RatioAgainstTotalInclusive значение double(Element->TotalCycles(true)) / double(ParentCyclesInclusive)
214 Если (ParentCyclesExclusive > 0)
216   Записывает в Element->RatioAgainstTotalExclusive значение double(Element->TotalCycles(false)) / double(ParentCyclesExclusive)
218 Если (MaxCyclesInclusive > 0)
220   Записывает в Element->RatioAgainstMaximumInclusive значение double(Element->TotalCycles(true)) / double(MaxCyclesInclusive)
220   Операция — ;
222 Если (MaxCyclesExclusive > 0)
224   Записывает в Element->RatioAgainstMaximumExclusive значение double(Element->TotalCycles(true)) / double(MaxCyclesExclusive)
227 Записывает в ParentCyclesInclusive значение ParentCyclesExclusive = 0
229 Перебор — for (TSharedPtr<FStatsTreeElement>& Child : Element->Children)
231   Объявляет — FStatsTreeElement* ChildPtr = Child.Get();
232   Если (ChildPtr)
234     Обновляет ParentCyclesInclusive операцией += с ChildPtr->TotalCycles(true)
235     Обновляет ParentCyclesExclusive операцией += с ChildPtr->TotalCycles(false)
239 Перебор — for (TSharedPtr<FStatsTreeElement>& Child : Element->Children)
241   Объявляет — FStatsTreeElement* ChildPtr = Child.Get();
242   Если (ChildPtr)
244     Вызывает UpdateRatios(ChildPtr, ParentCyclesInclusive, ParentCyclesExclusive, MaxCyclesInclusive, MaxCyclesExclusive)
```

<a id="sym-1203208"></a>

## __anonbbb2a8370111::GetStatsHierarchicalLastMeasurement

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 271 · function

```
FStatsTreeElement & __anonbbb2a8370111::GetStatsHierarchicalLastMeasurement()
```

Границы Ctags · строки 271–275

```
273 Объявляет — static FStatsTreeElement LastMeasurement;
274 Возвращает LastMeasurement
```

<a id="sym-1203209"></a>

## FStatsHierarchical::BeginMeasurements

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 280 · function

```
void FStatsHierarchical::BeginMeasurements()
```

AST · строки 280–288

```
282 Ветка препроцессора — #if STATS
284   Записывает в bEnabled значение true
285   Вызывает Entries.Reset()
```

<a id="sym-1203210"></a>

## FStatsHierarchical::IsEnabled

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 290 · function

```
bool FStatsHierarchical::IsEnabled()
```

AST · строки 290–301

```
292 Ветка препроцессора — #if STATS
294   Возвращает bEnabled
296   Ветка препроцессора — #else
298     Возвращает false
```

<a id="sym-1203211"></a>

## FStatsHierarchical::EndMeasurements

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 303 · function

```
FStatsTreeElement FStatsHierarchical::EndMeasurements(FStatsTreeElement MeasurementsToMerge,bool bAddUntrackedElements)
```

AST · строки 303–463

```
305 Ветка препроцессора — #if STATS
307   Записывает в bEnabled значение false
309   Операция — struct FTreeElementInfo { FStatsTreeElement Element; uint32 BeginCycles; }
315   Объявляет — TMap<FString, FTreeElementInfo> Elements;
317   Операция — struct Local { static void InsertAllElementsToMap(TMap<FString, FTreeElementInfo>& InElements, const FStatsTreeElement* Element) { if (!Element) { return; } if (Element->GetFName() == GetUntrackedTimeName()) { return; } if (Element->GetFName() != NAME_None) { FTreeElementInfo Info; Info.Element.Name = Element->GetFName(); Info.Element.Path = Element->GetPath(); Info.Element.Invocations = Element->Num(); Info.Element.Cycles = Element->TotalCycles(); Info.BeginCycles = 0; InElements.Add(Info.Element.GetPath(), Info); } for (const TSharedPtr<FStatsTreeElement>& Child : Element->Children) { InsertAllElementsToMap(InElements, Child.Get()); } } }
348   Если (MeasurementsToMerge.Name == NAME_None && MeasurementsToMerge.Children.Num() > 0)
350     Вызывает Local::InsertAllElementsToMap(Elements, &MeasurementsToMerge)
353   Объявляет — TArray<FString> Paths;
354   Цикл — for (int32 EntryIndex = 0; EntryIndex < Entries.Num(); EntryIndex++)
356     Объявляет — const FHierarchicalStatEntry& Entry = Entries[EntryIndex];
357     Если (Entry.Label != nullptr)
359       Объявляет — FString Label = Entry.Label;
360       Вызывает Label.ReplaceCharInline(L'.', L'_')
361       Объявляет — FString Path;
362       Если (Paths.Num() > 0)
364         Записывает в Path значение FString::Printf(TEXT("%s.%s"), *Paths.Last(), *Label)
366       Иначе
368         Записывает в Path значение Label
371       Объявляет — FTreeElementInfo* ExistingInfo = Elements.Find(Path);
372       Если (ExistingInfo == nullptr)
374         Объявляет — FTreeElementInfo Info;
375         Записывает в Info.Element значение FStatsTreeElement()
376         Записывает в Info.Element.Name значение FName(*Label)
377         Записывает в Info.Element.Path значение Path
378         Записывает в Info.BeginCycles значение Entry.Cycles
379         Вызывает Elements.Add(Path, Info)
381       Иначе
383         Записывает в ExistingInfo->BeginCycles значение Entry.Cycles
386       Вызывает Paths.Add(Path)
388     Иначе
390       Вызывает ensure(Paths.Num() > 0)
391       Объявляет — FString LastPath = Paths.Pop();
393       Объявляет — FTreeElementInfo& Info = Elements.FindChecked(LastPath);
394       Объявляет — uint32 Cycles = Entry.Cycles - Info.BeginCycles;
395       Обновляет Info.Element.Cycles операцией += с Cycles
396       Операция — Info.Element.Invocations++
402   Вызывает ensure(Paths.Num() == 0)
404   Объявляет — FStatsTreeElement CurrentMeasurement;
406   Перебор — for (const TPair<FString, FTreeElementInfo>& Pair : Elements)
408     Объявляет — FString Left, Right;
409     Вызывает Pair.Key.Split(TEXT("."), &Left, &Right, ESearchCase::IgnoreCase, ESearchDir::FromEnd)
410     Объявляет — FStatsTreeElement* Parent = CurrentMeasurement.FindChild(Left);
411     Вызывает check(Parent)
412     Вызывает Parent->Children.Add(MakeShared<FStatsTreeElement>(Pair.Value.Element))
415   Записывает в CurrentMeasurement.Invocations значение 1
418   Вызывает Entries.Reset()
419   Записывает в bEnabled значение true
420   Объявляет — uint32 TimerStartCycles = STATS_HIERARCHICAL_TIMER_FUNC();
421   Цикл — for (int32 TimingIndex = 0; TimingIndex < 100000; TimingIndex++)
423     Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
425   Объявляет — uint32 TimerEndCycles = STATS_HIERARCHICAL_TIMER_FUNC();
426   Вызывает Entries.Reset()
427   Записывает в bEnabled значение false
429   Объявляет — uint32 TimerDelta = TimerEndCycles - TimerStartCycles;
431   Объявляет — double CyclesPerTimer = double(TimerDelta) / 100000.0;
432   Вызывает CurrentMeasurement.UpdatePostMeasurement(CyclesPerTimer)
434   Если (bAddUntrackedElements)
436     Перебор — for (const TPair<FString, FTreeElementInfo>& Pair : Elements)
438       Объявляет — FStatsTreeElement* Element = CurrentMeasurement.FindChild(Pair.Key);
439       Вызывает check(Element)
441       Если (Element->Children.Num() == 0)
443         Переходит к следующей итерации — continue;
446       Если (Element->CyclesOfChildren < Element->Cycles && (Element->Cycles - Element->CyclesOfChildren) > CyclesPerTimer)
448         Объявляет — FStatsTreeElement UntrackedElement;
449         Записывает в UntrackedElement.Name значение GetUntrackedTimeName()
450         Записывает в UntrackedElement.Path значение FString::Printf(TEXT("%s.%s"), *Element->GetPath(), *UntrackedElement.GetName())
451         Записывает в UntrackedElement.Invocations значение 1
452         Записывает в UntrackedElement.Cycles значение Element->Cycles - Element->CyclesOfChildren
453         Вызывает Element->Children.Add(MakeShared<FStatsTreeElement>(UntrackedElement))
457     Вызывает CurrentMeasurement.UpdatePostMeasurement()
460   Записывает в GetStatsHierarchicalLastMeasurement() значение CurrentMeasurement
462 Возвращает GetLastMeasurements()
```

<a id="sym-1203212"></a>

## FStatsHierarchical::EndMeasurements::Local::InsertAllElementsToMap

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 319 · function

```
void FStatsHierarchical::EndMeasurements::Local::InsertAllElementsToMap(TMap<FString,FTreeElementInfo> & InElements,const FStatsTreeElement * Element)
```

AST · строки 319–345

```
321 Если (!Element)
323   Завершает вызов без значения
325 Если (Element->GetFName() == GetUntrackedTimeName())
327   Завершает вызов без значения
330 Если (Element->GetFName() != NAME_None)
332   Объявляет — FTreeElementInfo Info;
333   Записывает в Info.Element.Name значение Element->GetFName()
334   Записывает в Info.Element.Path значение Element->GetPath()
335   Записывает в Info.Element.Invocations значение Element->Num()
336   Записывает в Info.Element.Cycles значение Element->TotalCycles()
337   Записывает в Info.BeginCycles значение 0
338   Вызывает InElements.Add(Info.Element.GetPath(), Info)
341 Перебор — for (const TSharedPtr<FStatsTreeElement>& Child : Element->Children)
343   Вызывает InsertAllElementsToMap(InElements, Child.Get())
```

<a id="sym-1203213"></a>

## FStatsHierarchical::GetLastMeasurements

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 465 · function

```
FStatsTreeElement FStatsHierarchical::GetLastMeasurements()
```

AST · строки 465–474

```
467 Ветка препроцессора — #if STATS
469   Вызывает ensure(!bEnabled)
473 Возвращает GetStatsHierarchicalLastMeasurement()
```

<a id="sym-1203214"></a>

## FStatsHierarchical::DumpMeasurements

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 476 · function

```
void FStatsHierarchical::DumpMeasurements(FMessageLog & Log,bool bSortByDuration)
```

AST · строки 476–522

```
478 Ветка препроцессора — #if STATS
479   Если (bEnabled)
481     Завершает вызов без значения
484   Операция — struct Local { static void DumpEntry(const FStatsTreeElement* Element, FMessageLog& InLog, bool bInSortByDuration = true, FString Prefix = TEXT("+")) { if (!Element) { return; } if (Element->GetFName() != NAME_None) { double TotalMS= Element->TotalSeconds() * 1000.0; double AverageMS = Element->AverageSeconds() * 1000.0; FText Message; if (Element->Num() > 1) { Message = FText::FromString(FString::Printf(TEXT("%s %s %.03fms (%d runs, %.03fms avg)"), *Prefix, *Element->GetName(), (float)TotalMS, (int32)Element->Num(), (float)AverageMS)); } else { Message = FText::FromString(FString::Printf(TEXT("%s %s %.03fms (1 run)"), *Prefix, *Element->GetName(), (float)TotalMS)); } InLog.Info(Message); Prefix = Prefix + TEXT("---"); } const TArray<TSharedPtr<FStatsTreeElement>>& Children = Element->GetChildren(); for (const TSharedPtr<FStatsTreeElement>& Child : Children) { DumpEntry(Child.Get(), InLog, bInSortByDuration, Prefix); } } }
518   Вызывает Log.Info(FText::FromString(TEXT("----------------------------------------------")))
519   Вызывает Local::DumpEntry(&(GetStatsHierarchicalLastMeasurement()), Log, bSortByDuration)
```

<a id="sym-1203215"></a>

## FStatsHierarchical::DumpMeasurements::Local::DumpEntry

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 486 · function

```
void FStatsHierarchical::DumpMeasurements::Local::DumpEntry(const FStatsTreeElement * Element,FMessageLog & InLog,bool bInSortByDuration=true,FString Prefix=TEXT ("+"))
```

AST · строки 486–515

```
488 Если (!Element)
490   Завершает вызов без значения
492 Если (Element->GetFName() != NAME_None)
494   Объявляет — double TotalMS= Element->TotalSeconds() * 1000.0;
495   Объявляет — double AverageMS = Element->AverageSeconds() * 1000.0;
496   Объявляет — FText Message;
497   Если (Element->Num() > 1)
499     Записывает в Message значение FText::FromString(FString::Printf(TEXT("%s %s %.03fms (%d runs, %.03fms avg)"), *Prefix, *Element->GetName(), (float)TotalMS, (int32)Element->Num(), (float)AverageMS))
501   Иначе
503     Записывает в Message значение FText::FromString(FString::Printf(TEXT("%s %s %.03fms (1 run)"), *Prefix, *Element->GetName(), (float)TotalMS))
506   Вызывает InLog.Info(Message)
507   Записывает в Prefix значение Prefix + TEXT("---")
510 Объявляет — const TArray<TSharedPtr<FStatsTreeElement>>& Children = Element->GetChildren();
511 Перебор — for (const TSharedPtr<FStatsTreeElement>& Child : Children)
513   Вызывает DumpEntry(Child.Get(), InLog, bInSortByDuration, Prefix)
```

<a id="sym-1203216"></a>

## FStatsHierarchical::GetUntrackedTimeName

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 524 · function

```
FName FStatsHierarchical::GetUntrackedTimeName()
```

Возвращает результат TEXT с аргументами "__UNTRACKED__". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–527

```
526 Возвращает TEXT("__UNTRACKED__")
```

<a id="sym-1203217"></a>

## FStatsHierarchical::BeginMeasurement

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 529 · function

```
void FStatsHierarchical::BeginMeasurement(const ANSICHAR * Label)
```

AST · строки 529–548

```
531 Ветка препроцессора — #if STATS
533   Если (!bEnabled)
535     Завершает вызов без значения
537   Если (Entries.Num() == 0)
539     Вызывает Entries.Reserve(1024 * 1024)
541   Иначе
541     Если (Entries.Num() == Entries.Max())
543       Вызывает Entries.Reserve(Entries.Max() * 2)
545   Вызывает Entries.Add(FHierarchicalStatEntry(Label, STATS_HIERARCHICAL_TIMER_FUNC()))
```

<a id="sym-1203218"></a>

## FStatsHierarchical::EndMeasurement

Source/Runtime/Core/Private/Stats/StatsHierarchical.cpp, строка 550 · function

```
void FStatsHierarchical::EndMeasurement()
```

AST · строки 550–561

```
552 Ветка препроцессора — #if STATS
554   Если (!bEnabled)
556     Завершает вызов без значения
558   Вызывает Entries.Add(FHierarchicalStatEntry(nullptr, STATS_HIERARCHICAL_TIMER_FUNC()))
```

<a id="sym-1203219"></a>

## FConditionalScopeLogTime::FConditionalScopeLogTime

Source/Runtime/Core/Private/Stats/StatsMisc.cpp, строка 8 · function

```
FConditionalScopeLogTime::FConditionalScopeLogTime(bool bCondition,const WIDECHAR * InName,FTotalTimeAndCount * InCumulative,EScopeLogTimeUnits InUnits)
```

AST · строки 8–13

```
9 Инициализирует — : StartTime( bCondition ? FPlatformTime::Seconds() : 0.0 ) , Name( InName ) , Cumulative( InCumulative ) , Units( bCondition ? InUnits : ScopeLog_DontLog )
13 Пустое тело функции.
```

<a id="sym-1203220"></a>

## FConditionalScopeLogTime::FConditionalScopeLogTime

Source/Runtime/Core/Private/Stats/StatsMisc.cpp, строка 15 · function

```
FConditionalScopeLogTime::FConditionalScopeLogTime(bool bCondition,const ANSICHAR * InName,FTotalTimeAndCount * InCumulative,EScopeLogTimeUnits InUnits)
```

AST · строки 15–20

```
16 Инициализирует — : StartTime( bCondition ? FPlatformTime::Seconds() : 0.0 ) , Name( InName ) , Cumulative( InCumulative ) , Units( bCondition ? InUnits : ScopeLog_DontLog )
20 Пустое тело функции.
```

<a id="sym-1203221"></a>

## FConditionalScopeLogTime::~FConditionalScopeLogTime

Source/Runtime/Core/Private/Stats/StatsMisc.cpp, строка 22 · function

```
FConditionalScopeLogTime::~FConditionalScopeLogTime()
```

AST · строки 22–41

```
24 Если (Units != ScopeLog_DontLog)
26   Объявляет — const double ScopedTime = FPlatformTime::Seconds() - StartTime;
27   Объявляет — const FString DisplayUnitsString = GetDisplayUnitsString();
28   Если ( Cumulative )
30     Обновляет Cumulative->Key операцией += с ScopedTime
31     Операция — Cumulative->Value++
33     Объявляет — const double Average = Cumulative->Key / (double)Cumulative->Value;
34     Вызывает UE_LOGF( LogStats, Log, "%32ls - %6.3f %ls - Total %6.2f s / %5u / %6.3f %ls", *Name, GetDisplayScopedTime(ScopedTime), *DisplayUnitsString, Cumulative->Key, Cumulative->Value, GetDisplayScopedTime(Average), *DisplayUnitsString )
36   Иначе
38     Вызывает UE_LOGF( LogStats, Log, "%32ls - %6.3f %ls", *Name, GetDisplayScopedTime(ScopedTime), *DisplayUnitsString )
```

<a id="sym-1203222"></a>

## FConditionalScopeLogTime::GetDisplayScopedTime

Source/Runtime/Core/Private/Stats/StatsMisc.cpp, строка 43 · function

```
double FConditionalScopeLogTime::GetDisplayScopedTime(double InScopedTime) const
```

AST · строки 43–51

```
45 Если (Units == ScopeLog_Seconds)
47   Возвращает InScopedTime
50 Возвращает InScopedTime * 1000.0f
```

<a id="sym-1203223"></a>

## FConditionalScopeLogTime::GetDisplayUnitsString

Source/Runtime/Core/Private/Stats/StatsMisc.cpp, строка 53 · function

```
FString FConditionalScopeLogTime::GetDisplayUnitsString() const
```

AST · строки 53–61

```
55 Если (Units == ScopeLog_Seconds)
57   Возвращает TEXT("s")
60 Возвращает TEXT("ms")
```

<a id="sym-1203224"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Stats/StatsSystem.cpp, строка 19 · prototype

```
DEFINE_STAT(STAT_FrameTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
Declared in GlobalStats.inl
```

<a id="sym-1203225"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Stats/StatsSystem.cpp, строка 20 · prototype

```
DEFINE_STAT(STAT_NamedMarker)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1203226"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Stats/StatsSystem.cpp, строка 21 · prototype

```
DEFINE_STAT(STAT_SecondsPerCycle)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1203227"></a>

## UE::Stats::Private::OnInit

Source/Runtime/Core/Private/Stats/StatsSystem.cpp, строка 36 · function

```
void UE::Stats::Private::OnInit()
```

AST · строки 36–41

```
38 Ветка препроцессора — #if UE_STATS_ALLOW_PER_THREAD_IGNORELIST
39   Вызывает InitializeIgnoreList()
```

<a id="sym-1203228"></a>

## UE::Stats::FStats::Init

Source/Runtime/Core/Private/Stats/StatsSystem.cpp, строка 44 · function

```
void UE::Stats::FStats::Init()
```

AST · строки 44–56

```
46 Ветка препроцессора — #if UE_STATS_ALLOW_PER_THREAD_IGNORELIST
47   Если (GConfig != nullptr && GConfig->IsReadyForUse())
49     Вызывает InitializeIgnoreList()
51   Иначе
53     Вызывает FCoreDelegates::OnInit.AddStatic(&Private::OnInit)
```

<a id="sym-1203229"></a>

## UE::Stats::FStats::AdvanceFrame

Source/Runtime/Core/Private/Stats/StatsSystem.cpp, строка 58 · function

```
void UE::Stats::FStats::AdvanceFrame(bool bDiscardCallstack,const FOnAdvanceRenderingThreadStats & AdvanceRenderingThreadStatsDelegate)
```

AST · строки 58–100

```
60 Ветка препроцессора — #if STATS
61   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStats::AdvanceFrame)
62   Вызывает LLM_SCOPE(ELLMTag::Stats)
63   Вызывает check(IsInGameThread())
64   Объявляет — static int32 PrimaryDisableChangeTagStartFrame = -1;
65   Объявляет — int64 Frame = ++GameThreadStatsFrame;
67   Если (bDiscardCallstack)
69     Вызывает FThreadStats::FrameDataIsIncomplete()
71   Если (PrimaryDisableChangeTagStartFrame == -1)
73     Записывает в PrimaryDisableChangeTagStartFrame значение FThreadStats::PrimaryDisableChangeTag()
75   Если (!FThreadStats::IsCollectingData() || PrimaryDisableChangeTagStartFrame != FThreadStats::PrimaryDisableChangeTag())
77     Записывает в Frame значение -Frame
81   Вызывает SET_FLOAT_STAT(STAT_SecondsPerCycle, FPlatformTime::GetSecondsPerCycle())
83   Вызывает FThreadStats::AddMessage(FStatConstants::AdvanceFrame.GetEncodedName(), EStatOperation::AdvanceFrameEventGameThread, Frame)
85   Если (AdvanceRenderingThreadStatsDelegate.IsBound())
87     Вызывает AdvanceRenderingThreadStatsDelegate.Execute(bDiscardCallstack, Frame, PrimaryDisableChangeTagStartFrame)
89   Иначе
92     Вызывает FThreadStats::AddMessage(FStatConstants::AdvanceFrame.GetEncodedName(), EStatOperation::AdvanceFrameEventRenderThread, Frame)
93     Вызывает FThreadStats::AddMessage(FStatConstants::AdvanceFrame.GetEncodedName(), EStatOperation::AdvanceFrameEventEndOfPipe, Frame)
96   Вызывает FThreadStats::ExplicitFlush(bDiscardCallstack)
97   Вызывает FThreadStats::WaitForStats()
98   Записывает в PrimaryDisableChangeTagStartFrame значение FThreadStats::PrimaryDisableChangeTag()
```

<a id="sym-1203230"></a>

## UE::Stats::FStats::TickCommandletStats

Source/Runtime/Core/Private/Stats/StatsSystem.cpp, строка 102 · function

```
void UE::Stats::FStats::TickCommandletStats()
```

AST · строки 102–114

```
104 Если (EnabledForCommandlet())
109   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
110   Вызывает FTSTicker::GetCoreTicker().Tick(1 / 60.0f)
112   Вызывает FStats::AdvanceFrame(false)
```

<a id="sym-1203231"></a>

## UE::Stats::FStats::EnabledForCommandlet

Source/Runtime/Core/Private/Stats/StatsSystem.cpp, строка 116 · function

```
bool UE::Stats::FStats::EnabledForCommandlet()
```

AST · строки 116–120

```
118 Объявляет — static bool bHasStatsForCommandletsToken = HasLoadTimeStatsForCommandletToken() || HasLoadTimeFileForCommandletToken();
119 Возвращает bHasStatsForCommandletsToken
```

<a id="sym-1203232"></a>

## UE::Stats::FStats::HasLoadTimeStatsForCommandletToken

Source/Runtime/Core/Private/Stats/StatsSystem.cpp, строка 122 · function

```
bool UE::Stats::FStats::HasLoadTimeStatsForCommandletToken()
```

AST · строки 122–126

```
124 Объявляет — static bool bHasLoadTimeStatsForCommandletToken = FParse::Param(FCommandLine::Get(), TEXT("LoadTimeStatsForCommandlet"));
125 Возвращает bHasLoadTimeStatsForCommandletToken
```

<a id="sym-1203233"></a>

## UE::Stats::FStats::HasLoadTimeFileForCommandletToken

Source/Runtime/Core/Private/Stats/StatsSystem.cpp, строка 128 · function

```
bool UE::Stats::FStats::HasLoadTimeFileForCommandletToken()
```

AST · строки 128–132

```
130 Объявляет — static bool bHasLoadTimeFileForCommandletToken = FParse::Param(FCommandLine::Get(), TEXT("LoadTimeFileForCommandlet"));
131 Возвращает bHasLoadTimeFileForCommandletToken
```

<a id="sym-1203234"></a>

## FStats2Globals::Get

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 40 · function

```
void FStats2Globals::Get()
```

AST · строки 40–46

```
42 Ветка препроцессора — #if STATS
43   Вызывает FStartupMessages::Get()
44   Вызывает IStatGroupEnableManager::Get()
```

<a id="sym-1203235"></a>

## DebugLeakTest

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 68 · function

```
void DebugLeakTest()
```

AST с фрагментами · строки 68–173

```
70 Если (CVarEnableLeakTest.GetValueOnGameThread() == 1)
72   Если (GFrameCounter == 60)
74     Вызывает UE::Stats::DirectStatsCommand(TEXT("stat namedmarker Frame-060"), true)
77   Если (GFrameCounter == 120)
79     Вызывает UE::Stats::DirectStatsCommand(TEXT("stat namedmarker Frame-120"), true)
83   Если (GFrameCounter == 240)
85     Вызывает UE::Stats::DirectStatsCommand(TEXT("stat namedmarker Frame-240"), true)
88   Если (GFrameCounter == 300)
90     Вызывает RequestEngineExit(TEXT("DebugLeakTest hit frame 300"))
94   Объявляет — static TArray<uint8> Array;
95   Объявляет — static int32 Initial = 1;
97   Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("LeakTest::Realloc"), Stat_LeakTest_Realloc, STATGROUP_Quick)
98   Вызывает Array.AddZeroed(Initial)
99   Обновляет Initial операцией += с 100
102   Если (GFrameCounter == 300)
104     Вызывает UE_LOG(LogTemp, Warning, TEXT("Stat_ReallocTest: %" SIZE_T_FMT " / %i"), Array.GetAllocatedSize(), Initial)
109   Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("LeakTest::NewInt8"), Stat_LeakTest_NewInt8, STATGROUP_Quick)
110   Объявляет — int8* Leak = new int8[1000 * 1000];
114   Если (GFrameCounter < 250)
117     Операция — struct FAllocTask { static void Alloc() { DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FAllocTask::Alloc"), Stat_FAllocTask_Alloc, STATGROUP_Quick); int8* IntAlloc = new int8[112233]; int8* LeakTask = new int8[100000]; delete[] IntAlloc; } //-V773 }
129     Цикл — for (int32 Index = 0; Index < 40; ++Index)
131       Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(FSimpleDelegateGraphTask::FDelegate::CreateStatic(FAllocTask::Alloc), TStatId())
134     Операция — class FAllocPool : public FNonAbandonableTask { public: void DoWork() { DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FAllocPool::DoWork"), Stat_FAllocPool_DoWork, STATGROUP_Quick); int8* IntAlloc = new int8[223311]; int8* LeakTask = new int8[100000]; delete[] IntAlloc; } //-V773 TStatId GetStatId() const { return TStatId(); } }
152     Цикл — for (int32 Index = 0; Index < 40; ++Index)
154       Вызывает (new FAutoDeleteAsyncTask<FAllocPool>())->StartBackgroundTask()
158   Цикл — for (int32 Index = 0; Index < 40; ++Index)
160     Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("DebugLeakTest::Alloc"), Stat_LeakTest_Alloc, STATGROUP_Quick)
162     Объявляет — int8* IntAlloc = new int8[331122];
163     Объявляет — int8* LeakTask = new int8[100000];
164     Операция — delete[] IntAlloc
167   Если (IsEngineExitRequested())
170     Вызывает UE::Stats::DirectStatsCommand(TEXT("stat stopfile"), true)
```

<a id="sym-1203236"></a>

## DebugLeakTest::FAllocTask::Alloc

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 119 · function

```
void DebugLeakTest::FAllocTask::Alloc()
```

AST · строки 119–126

```
121 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FAllocTask::Alloc"), Stat_FAllocTask_Alloc, STATGROUP_Quick)
123 Объявляет — int8* IntAlloc = new int8[112233];
124 Объявляет — int8* LeakTask = new int8[100000];
125 Операция — delete[] IntAlloc
```

<a id="sym-1203237"></a>

## DebugLeakTest::FAllocPool::DoWork

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 137 · function

```
void DebugLeakTest::FAllocPool::DoWork()
```

AST · строки 137–144

```
139 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FAllocPool::DoWork"), Stat_FAllocPool_DoWork, STATGROUP_Quick)
141 Объявляет — int8* IntAlloc = new int8[223311];
142 Объявляет — int8* LeakTask = new int8[100000];
143 Операция — delete[] IntAlloc
```

<a id="sym-1203238"></a>

## DebugLeakTest::FAllocPool::GetStatId

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 146 · function

```
TStatId DebugLeakTest::FAllocPool::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает TStatId()
```

<a id="sym-1203239"></a>

## FStartupMessages::AddThreadMetadata

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 236 · function

```
void FStartupMessages::AddThreadMetadata(const FName InThreadName,uint32 InThreadID)
```

AST с фрагментами · строки 236–242

```
239 Объявляет — const FString ThreadName = FStatsUtils::BuildUniqueThreadName(InThreadID);
241 Вызывает FStartupMessages::AddMetadata(InThreadName, *ThreadName, STAT_GROUP_TO_FStatGroup(STATGROUP_Threads)::GetGroupName(), STAT_GROUP_TO_FStatGroup(STATGROUP_Threads)::GetGroupCategory(), STAT_GROUP_TO_FStatGroup(STATGROUP_Threads)::GetDescription(), true, EStatDataType::ST_int64, true, false)
```

<a id="sym-1203240"></a>

## FStartupMessages::AddMetadata

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 245 · function

```
void FStartupMessages::AddMetadata(FName InStatName,const TCHAR * InStatDesc,const char * InGroupName,const char * InGroupCategory,const TCHAR * InGroupDesc,bool bShouldClearEveryFrame,EStatDataType::Type InStatType,bool bCycleStat,bool bSortByName,FPlatformMemory::EMemoryCounterRegion InMemoryRegion)
```

AST · строки 245–252

```
247 Вызывает LLM_SCOPE(ELLMTag::Stats)
248 Объявляет — UE::TScopeLock Lock(CriticalSection);
250 Вызывает DelayedMessages.Emplace(InGroupName, EStatDataType::ST_None, "Groups", InGroupCategory, InGroupDesc, false, false, bSortByName)
251 Вызывает DelayedMessages.Emplace(InStatName, InStatType, InGroupName, InGroupCategory, InStatDesc, bShouldClearEveryFrame, bCycleStat, bSortByName, InMemoryRegion)
```

<a id="sym-1203241"></a>

## FStartupMessages::Get

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 255 · function

```
FStartupMessages & FStartupMessages::Get()
```

Границы Ctags · строки 255–265

```
257 Объявляет — static FStartupMessages* Messages = NULL;
258 Если (!Messages)
260   Вызывает LLM_SCOPE(ELLMTag::Stats)
261   Вызывает check(IsInGameThread())
262   Записывает в Messages значение new FStartupMessages
264 Возвращает *Messages
```

<a id="sym-1203242"></a>

## FThreadSafeStaticStatBase::DoSetup

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 271 · function

```
const TStatIdData * FThreadSafeStaticStatBase::DoSetup(FName InStatName,const TCHAR * InStatDesc,const char * InGroupName,const char * InGroupCategory,const TCHAR * InGroupDesc,bool bDefaultEnable,bool bShouldClearEveryFrame,EStatDataType::Type InStatType,bool bCycleStat,bool bSortByName,FPlatformMemory::EMemoryCounterRegion InMemoryRegion) const
```

AST с фрагментами · строки 271–281

```
274 Вызывает FStartupMessages::Get().AddMetadata(InStatName, InStatDesc, InGroupName, InGroupCategory, InGroupDesc, bShouldClearEveryFrame, InStatType, bCycleStat, bSortByName, InMemoryRegion)
276 Объявляет — TStatIdData const* LocalHighPerformanceEnable(IStatGroupEnableManager::Get().GetHighPerformanceEnableForStat(InStatName, InGroupName, InGroupCategory, bDefaultEnable, bShouldClearEveryFrame, InStatType, InStatDesc, bCycleStat, bSortByName, InMemoryRegion).GetRawPointer());
277 Объявляет — TStatIdData const* OldHighPerformanceEnable = HighPerformanceEnable.Exchange(LocalHighPerformanceEnable);
278 Вызывает check(!OldHighPerformanceEnable || LocalHighPerformanceEnable == OldHighPerformanceEnable)
280 Возвращает LocalHighPerformanceEnable
```

<a id="sym-1203243"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 287 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStatGroupEnableManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1203244"></a>

## FStatGroupEnableManager::FGroupEnable::FGroupEnable

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 298 · function

```
FStatGroupEnableManager::FGroupEnable::FGroupEnable(bool InDefaultEnable)
```

AST · строки 298–302

```
299 Инициализирует — : DefaultEnable(InDefaultEnable) , CurrentEnable(InDefaultEnable)
301 Пустое тело функции.
```

<a id="sym-1203245"></a>

## FStatGroupEnableManager::EnableStat

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 328 · function

```
void FStatGroupEnableManager::EnableStat(FName StatName,TStatIdData * DisablePtr)
```

AST · строки 328–331

```
330 Записывает в DisablePtr->Name значение NameToMinimalName(StatName)
```

<a id="sym-1203246"></a>

## FStatGroupEnableManager::DisableStat

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 333 · function

```
void FStatGroupEnableManager::DisableStat(TStatIdData * DisablePtr)
```

AST · строки 333–336

```
335 Записывает в DisablePtr->Name значение TStatId::GetStatNone().Name.Load()
```

<a id="sym-1203247"></a>

## FStatGroupEnableManager::FStatGroupEnableManager

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 339 · function

```
FStatGroupEnableManager::FStatGroupEnableManager()
```

AST · строки 339–344

```
340 Инициализирует — : EnableForNewGroups(false) , UseEnableForNewGroups(false)
343 Вызывает check(IsInGameThread())
```

<a id="sym-1203248"></a>

## FStatGroupEnableManager::UpdateMemoryUsage

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 346 · function

```
void FStatGroupEnableManager::UpdateMemoryUsage()
```

AST · строки 346–351

```
349 Объявляет — const int32 MemoryUsage = MemoryCounter.GetValue();
350 Вызывает SET_MEMORY_STAT(STAT_StatDescMemory, MemoryUsage)
```

<a id="sym-1203249"></a>

## FStatGroupEnableManager::SetHighPerformanceEnableForGroup

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 353 · function

```
void FStatGroupEnableManager::SetHighPerformanceEnableForGroup(FName Group,bool Enable)
```

AST · строки 353–377

```
355 Объявляет — UE::TScopeLock ScopeLock(SynchronizationObject);
356 Вызывает FThreadStats::PrimaryDisableChangeTagLockAdd()
357 Объявляет — FGroupEnable* Found = HighPerformanceEnable.Find(Group);
358 Если (Found)
360   Записывает в Found->CurrentEnable значение Enable
361   Если (Enable)
363     Цикл — for (auto It = Found->NamesInThisGroup.CreateIterator(); It; ++It)
365       Вызывает EnableStat(It.Key(), It.Value())
368   Иначе
370     Цикл — for (auto It = Found->NamesInThisGroup.CreateIterator(); It; ++It)
372       Вызывает DisableStat(It.Value())
376 Вызывает FThreadStats::PrimaryDisableChangeTagLockSubtract()
```

<a id="sym-1203250"></a>

## FStatGroupEnableManager::SetHighPerformanceEnableForAllGroups

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 379 · function

```
void FStatGroupEnableManager::SetHighPerformanceEnableForAllGroups(bool Enable)
```

AST · строки 379–402

```
381 Объявляет — UE::TScopeLock ScopeLock(SynchronizationObject);
382 Вызывает FThreadStats::PrimaryDisableChangeTagLockAdd()
383 Цикл — for (auto It = HighPerformanceEnable.CreateIterator(); It; ++It)
385   Записывает в It.Value().CurrentEnable значение Enable
386   Если (Enable)
388     Цикл — for (auto ItInner = It.Value().NamesInThisGroup.CreateConstIterator(); ItInner; ++ItInner)
390       Вызывает EnableStat(ItInner.Key(), ItInner.Value())
393   Иначе
395     Цикл — for (auto ItInner = It.Value().NamesInThisGroup.CreateConstIterator(); ItInner; ++ItInner)
397       Вызывает DisableStat(ItInner.Value())
401 Вызывает FThreadStats::PrimaryDisableChangeTagLockSubtract()
```

<a id="sym-1203251"></a>

## FStatGroupEnableManager::ResetHighPerformanceEnableForAllGroups

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 403 · function

```
void FStatGroupEnableManager::ResetHighPerformanceEnableForAllGroups()
```

AST · строки 403–426

```
405 Объявляет — UE::TScopeLock ScopeLock(SynchronizationObject);
406 Вызывает FThreadStats::PrimaryDisableChangeTagLockAdd()
407 Цикл — for (auto It = HighPerformanceEnable.CreateIterator(); It; ++It)
409   Записывает в It.Value().CurrentEnable значение It.Value().DefaultEnable
410   Если (It.Value().DefaultEnable)
412     Цикл — for (auto ItInner = It.Value().NamesInThisGroup.CreateConstIterator(); ItInner; ++ItInner)
414       Вызывает EnableStat(ItInner.Key(), ItInner.Value())
417   Иначе
419     Цикл — for (auto ItInner = It.Value().NamesInThisGroup.CreateConstIterator(); ItInner; ++ItInner)
421       Вызывает DisableStat(ItInner.Value())
425 Вызывает FThreadStats::PrimaryDisableChangeTagLockSubtract()
```

<a id="sym-1203252"></a>

## FStatGroupEnableManager::GetHighPerformanceEnableForStat

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 428 · function

```
TStatId FStatGroupEnableManager::GetHighPerformanceEnableForStat(FName StatShortName,const char * InGroup,const char * InCategory,bool bDefaultEnable,bool bShouldClearEveryFrame,EStatDataType::Type InStatType,TCHAR const * InDescription,bool bCycleStat,bool bSortByName,FPlatformMemory::EMemoryCounterRegion MemoryRegion=FPlatformMemory::MCR_Invalid)
```

AST · строки 428–556

```
430 Вызывает LLM_SCOPE(ELLMTag::Stats)
432 Объявляет — FName Stat;
433 Объявляет — TStatIdData* Result;
434 Объявляет — FString StatDescription;
436 Объявляет — UE::TScopeLock ScopeLock(SynchronizationObject);
438 Объявляет — FStatNameAndInfo LongName(StatShortName, InGroup, InCategory, InDescription, InStatType, bShouldClearEveryFrame, bCycleStat, bSortByName, MemoryRegion);
440 Записывает в Stat значение LongName.GetEncodedName()
442 Объявляет — FName Group(InGroup);
443 Объявляет — FGroupEnable* Found = HighPerformanceEnable.Find(Group);
444 Если (Found)
446   Если (Found->DefaultEnable != bDefaultEnable)
448     Вызывает UE_LOGF(LogStatGroupEnableManager, Fatal, "Stat group %ls was was defined both on and off by default.", *Group.ToString())
450   Объявляет — TStatIdData** StatFound = Found->NamesInThisGroup.Find(Stat);
451   Объявляет — TStatIdData** StatFoundAlways = Found->AlwaysEnabledNamesInThisGroup.Find(Stat);
452   Если (StatFound)
454     Если (StatFoundAlways)
456       Вызывает UE_LOGF(LogStatGroupEnableManager, Fatal, "Stat %ls is both always enabled and not always enabled, so it was used for two different things.", *Stat.ToString())
458     Возвращает TStatId(*StatFound)
460   Иначе
460     Если (StatFoundAlways)
462       Возвращает TStatId(*StatFoundAlways)
465 Иначе
467   Записывает в Found значение &HighPerformanceEnable.Add(Group, FGroupEnable(bDefaultEnable || !bShouldClearEveryFrame))
470   Если (EnableForNewGroup.Contains(Group))
472     Записывает в Found->CurrentEnable значение EnableForNewGroup.FindChecked(Group)
473     Вызывает EnableForNewGroup.Remove(Group)
475   Иначе
475     Если (UseEnableForNewGroups)
477       Записывает в Found->CurrentEnable значение EnableForNewGroups
480 Если (StatIDs.Num() == 0 || StatIDs.Last().Num() == NUM_PER_BLOCK)
482   Объявляет — TArray<TStatIdData>& NewBlock = StatIDs.AddDefaulted_GetRef();
483   Вызывает NewBlock.Reserve(NUM_PER_BLOCK)
486 Если (Found->CurrentEnable)
488   Записывает в Result значение &StatIDs.Last().Emplace_GetRef(NameToMinimalName(Stat))
490 Иначе
492   Записывает в Result значение &StatIDs.Last().AddDefaulted_GetRef()
495 Записывает в StatDescription значение InDescription ? InDescription : StatShortName.GetPlainNameString()
497 Объявляет — const int32 StatDescLen = StatDescription.Len() + 1;
499 Объявляет — int32 MemoryAllocated = 0;
503 Объявляет — auto StatDescriptionWide = StringCast<WIDECHAR>(*StatDescription, StatDescLen);
504 Объявляет — int32 StatDescriptionWideLength = StatDescriptionWide.Length();
505 Объявляет — TUniquePtr<WIDECHAR[]> StatDescWide = MakeUnique<WIDECHAR[]>(StatDescriptionWideLength + 1);
506 Вызывает TCString<WIDECHAR>::Strncpy(StatDescWide.Get(), StatDescriptionWide.Get(), StatDescriptionWideLength + 1)
507 Записывает в Result->StatDescriptionWide значение MoveTemp(StatDescWide)
509 Обновляет MemoryAllocated операцией += с StatDescriptionWideLength * sizeof(WIDECHAR)
514 Объявляет — auto StatDescriptionAnsi = StringCast<ANSICHAR>(*StatDescription, StatDescLen);
515 Объявляет — int32 StatDescriptionAnsiLength = StatDescriptionAnsi.Length();
516 Объявляет — TUniquePtr<ANSICHAR[]> StatDescAnsi = MakeUnique<ANSICHAR[]>(StatDescriptionAnsiLength + 1);
517 Вызывает TCString<ANSICHAR>::Strncpy(StatDescAnsi.Get(), StatDescriptionAnsi.Get(), StatDescriptionAnsiLength + 1)
518 Записывает в Result->StatDescriptionAnsi значение MoveTemp(StatDescAnsi)
520 Обновляет MemoryAllocated операцией += с StatDescriptionAnsiLength * sizeof(ANSICHAR)
523 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this, MemoryAllocated)
527 Операция — ;
529 Если (bShouldClearEveryFrame)
531   Вызывает Found->NamesInThisGroup.Add(Stat, Result)
533 Иначе
535   Вызывает Found->AlwaysEnabledNamesInThisGroup.Add(Stat, Result)
539 Ветка препроцессора — #if STATSTRACE_ENABLED
540   Если (!bCycleStat && (InStatType == EStatDataType::ST_int64 || InStatType == EStatDataType::ST_double))
542     Если (!StatShortName.GetDisplayNameEntry()->IsWide())
544       Объявляет — ANSICHAR NameBuffer[1024];
545       Вызывает StatShortName.GetPlainANSIString(NameBuffer)
546       Вызывает FStatsTrace::DeclareStat(Stat, NameBuffer, *StatDescription, InGroup, InStatType == EStatDataType::ST_double, MemoryRegion != FPlatformMemory::MCR_Invalid, bShouldClearEveryFrame)
548     Иначе
550       Объявляет — FString StatShortNameString = StatShortName.GetPlainNameString();
551       Вызывает FStatsTrace::DeclareStat(Stat, TCHAR_TO_ANSI(*StatShortNameString), *StatDescription, InGroup, InStatType == EStatDataType::ST_double, MemoryRegion != FPlatformMemory::MCR_Invalid, bShouldClearEveryFrame)
555 Возвращает TStatId(Result)
```

<a id="sym-1203253"></a>

## FStatGroupEnableManager::ListGroup

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 558 · function

```
void FStatGroupEnableManager::ListGroup(FName Group)
```

AST · строки 558–565

```
560 Объявляет — FGroupEnable* Found = HighPerformanceEnable.Find(Group);
561 Если (Found)
563   Вызывает UE_LOGF(LogStatGroupEnableManager, Display, "  %d  default %d %ls", !!Found->CurrentEnable, !!Found->DefaultEnable, *Group.ToString())
```

<a id="sym-1203254"></a>

## FStatGroupEnableManager::ListGroups

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 567 · function

```
void FStatGroupEnableManager::ListGroups(bool bDetailed=false)
```

AST · строки 567–584

```
569 Цикл — for (auto It = HighPerformanceEnable.CreateConstIterator(); It; ++It)
571   Вызывает UE_LOGF(LogStatGroupEnableManager, Display, "  %d  default %d %ls", !!It.Value().CurrentEnable, !!It.Value().DefaultEnable, *(It.Key().ToString()))
572   Если (bDetailed)
574     Цикл — for (auto ItInner = It.Value().NamesInThisGroup.CreateConstIterator(); ItInner; ++ItInner)
576       Вызывает UE_LOGF(LogStatGroupEnableManager, Display, "      %d %ls", !ItInner.Value()->IsNone(), *ItInner.Key().ToString())
578     Цикл — for (auto ItInner = It.Value().AlwaysEnabledNamesInThisGroup.CreateConstIterator(); ItInner; ++ItInner)
580       Вызывает UE_LOGF(LogStatGroupEnableManager, Display, "      (always enabled) %ls", *ItInner.Key().ToString())
```

<a id="sym-1203255"></a>

## FStatGroupEnableManager::CheckGroup

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 586 · function

```
FName FStatGroupEnableManager::CheckGroup(TCHAR const * & Cmd,bool Enable)
```

AST · строки 586–604

```
588 Объявляет — FString MaybeGroup;
589 Вызывает FParse::Token(Cmd, MaybeGroup, false)
590 Записывает в MaybeGroup значение FString("STATGROUP_") + MaybeGroup
591 Объявляет — FName MaybeGroupFName(*MaybeGroup);
593 Объявляет — FGroupEnable* Found = HighPerformanceEnable.Find(MaybeGroupFName);
594 Если (!Found)
596   Вызывает EnableForNewGroup.Add(MaybeGroupFName, Enable)
597   Вызывает ListGroups()
598   Вызывает UE_LOGF(LogStatGroupEnableManager, Display, "Group Not Found %ls", *MaybeGroupFName.ToString())
599   Возвращает NAME_None
601 Вызывает SetHighPerformanceEnableForGroup(MaybeGroupFName, Enable)
602 Вызывает ListGroup(MaybeGroupFName)
603 Возвращает MaybeGroupFName
```

<a id="sym-1203256"></a>

## FStatGroupEnableManager::StatGroupEnableManagerCommand

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 606 · function

```
void FStatGroupEnableManager::StatGroupEnableManagerCommand(FString const & InCmd)
```

AST · строки 606–647

```
608 Объявляет — UE::TScopeLock ScopeLock(SynchronizationObject);
609 Объявляет — const TCHAR* Cmd = *InCmd;
610 Если (FParse::Command(&Cmd, TEXT("list")))
612   Вызывает ListGroups()
614 Иначе
614   Если (FParse::Command(&Cmd, TEXT("listall")))
616     Вызывает ListGroups(true)
618   Иначе
618     Если (FParse::Command(&Cmd, TEXT("enable")))
620       Вызывает CheckGroup(Cmd, true)
622     Иначе
622       Если (FParse::Command(&Cmd, TEXT("disable")))
624         Вызывает CheckGroup(Cmd, false)
626       Иначе
626         Если (FParse::Command(&Cmd, TEXT("none")))
628           Записывает в EnableForNewGroups значение false
629           Записывает в UseEnableForNewGroups значение true
630           Вызывает SetHighPerformanceEnableForAllGroups(false)
631           Вызывает ListGroups()
633         Иначе
633           Если (FParse::Command(&Cmd, TEXT("all")))
635             Записывает в EnableForNewGroups значение true
636             Записывает в UseEnableForNewGroups значение true
637             Вызывает SetHighPerformanceEnableForAllGroups(true)
638             Вызывает ListGroups()
640           Иначе
640             Если (FParse::Command(&Cmd, TEXT("default")))
642               Записывает в UseEnableForNewGroups значение false
643               Вызывает EnableForNewGroup.Empty()
644               Вызывает ResetHighPerformanceEnableForAllGroups()
645               Вызывает ListGroups()
```

<a id="sym-1203257"></a>

## IStatGroupEnableManager::Get

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 650 · function

```
IStatGroupEnableManager & IStatGroupEnableManager::Get()
```

Границы Ctags · строки 650–654

```
652 Объявляет — static FStatGroupEnableManager Singleton;
653 Возвращает Singleton
```

<a id="sym-1203258"></a>

## FStatNameAndInfo::ToLongName

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 662 · function

```
FName FStatNameAndInfo::ToLongName(FName InStatName,char const * InGroup,char const * InCategory,TCHAR const * InDescription,bool InSortByName)
```

AST · строки 662–691

```
664 Объявляет — TStringBuilder<256> LongName;
665 Если (InGroup)
667   Обновляет LongName операцией += с TEXT("//")
668   Обновляет LongName операцией += с InGroup
669   Обновляет LongName операцией += с TEXT("//")
671 Вызывает InStatName.AppendString(LongName)
672 Если (InDescription)
674   Обновляет LongName операцией += с TEXT("///")
675   Вызывает FStatsUtils::ToEscapedString(InDescription, LongName)
676   Обновляет LongName операцией += с TEXT("///")
678 Если (InCategory)
680   Обновляет LongName операцией += с TEXT("####")
681   Обновляет LongName операцией += с InCategory
682   Обновляет LongName операцией += с TEXT("####")
684 Если (InSortByName)
686   Обновляет LongName операцией += с TEXT("/#/#")
687   Обновляет LongName операцией += с TEXT("SortByName")
688   Обновляет LongName операцией += с TEXT("/#/#")
690 Возвращает FName(*LongName)
```

<a id="sym-1203259"></a>

## FStatNameAndInfo::GetShortNameFrom

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 693 · function

```
FName FStatNameAndInfo::GetShortNameFrom(FName InLongName)
```

AST · строки 693–726

```
695 Объявляет — TStringBuilder<256> Temp;
696 Операция — Temp << InLongName
697 Объявляет — FStringView Input(Temp);
699 Если (Input.StartsWith(TEXT("//"), ESearchCase::CaseSensitive))
701   Вызывает Input.RemovePrefix(2)
702   Объявляет — const int32 IndexEnd = UE::String::FindFirst(Input, TEXT("//"));
703   Если (IndexEnd == INDEX_NONE)
705     Вызывает checkStats(0)
706     Возвращает InLongName
708   Вызывает Input.RightChopInline(IndexEnd + 2)
710 Объявляет — const int32 DescIndexEnd = UE::String::FindFirst(Input, TEXT("///"), ESearchCase::CaseSensitive);
711 Если (DescIndexEnd != INDEX_NONE)
713   Вызывает Input.LeftInline(DescIndexEnd)
715 Объявляет — const int32 CategoryIndexEnd = UE::String::FindFirst(Input, TEXT("####"), ESearchCase::CaseSensitive);
716 Если (DescIndexEnd == INDEX_NONE && CategoryIndexEnd != INDEX_NONE)
718   Вызывает Input.LeftInline(CategoryIndexEnd)
720 Объявляет — const int32 SortByNameIndexEnd = UE::String::FindFirst(Input, TEXT("/#/#"), ESearchCase::CaseSensitive);
721 Если (DescIndexEnd == INDEX_NONE && CategoryIndexEnd == INDEX_NONE && SortByNameIndexEnd != INDEX_NONE)
723   Вызывает Input.LeftInline(SortByNameIndexEnd)
725 Возвращает FName(Input)
```

<a id="sym-1203260"></a>

## FStatNameAndInfo::GetGroupNameFrom

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 728 · function

```
FName FStatNameAndInfo::GetGroupNameFrom(FName InLongName)
```

AST · строки 728–749

```
730 Объявляет — TStringBuilder<256> Temp;
731 Операция — Temp << InLongName
732 Объявляет — FStringView Input(Temp);
734 Если (Input.StartsWith(TEXT("//"), ESearchCase::CaseSensitive))
736   Вызывает Input.RemovePrefix(2)
737   Если (Input.StartsWith(TEXT("Groups//")))
739     Вызывает Input.RemovePrefix(8)
741   Объявляет — const int32 IndexEnd = UE::String::FindFirst(Input, TEXT("//"));
742   Если (IndexEnd != INDEX_NONE)
744     Возвращает FName(Input.Left(IndexEnd))
746   Вызывает checkStats(0)
748 Возвращает FName()
```

<a id="sym-1203261"></a>

## FStatNameAndInfo::GetDescriptionFrom

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 751 · function

```
FString FStatNameAndInfo::GetDescriptionFrom(FName InLongName)
```

AST · строки 751–766

```
753 Объявляет — FString Input(InLongName.ToString());
755 Объявляет — const int32 IndexStart = Input.Find(TEXT("///"), ESearchCase::CaseSensitive);
756 Если (IndexStart != INDEX_NONE)
758   Вызывает Input.RightChopInline(IndexStart + 3, EAllowShrinking::No)
759   Объявляет — const int32 IndexEnd = Input.Find(TEXT("///"), ESearchCase::CaseSensitive);
760   Если (IndexEnd != INDEX_NONE)
762     Возвращает FStatsUtils::FromEscapedString(*Input.Left(IndexEnd))
765 Возвращает FString()
```

<a id="sym-1203262"></a>

## FStatNameAndInfo::GetGroupCategoryFrom

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 768 · function

```
FName FStatNameAndInfo::GetGroupCategoryFrom(FName InLongName)
```

AST · строки 768–784

```
770 Объявляет — FString Input(InLongName.ToString());
772 Объявляет — const int32 IndexStart = Input.Find(TEXT("####"), ESearchCase::CaseSensitive);
773 Если (IndexStart != INDEX_NONE)
775   Вызывает Input.RightChopInline(IndexStart + 4, EAllowShrinking::No)
776   Объявляет — const int32 IndexEnd = Input.Find(TEXT("####"), ESearchCase::CaseSensitive);
777   Если (IndexEnd != INDEX_NONE)
779     Возвращает FName(*Input.Left(IndexEnd))
781   Вызывает checkStats(0)
783 Возвращает NAME_None
```

<a id="sym-1203263"></a>

## FStatNameAndInfo::GetSortByNameFrom

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 786 · function

```
bool FStatNameAndInfo::GetSortByNameFrom(FName InLongName)
```

AST · строки 786–802

```
788 Объявляет — FString Input(InLongName.ToString());
790 Объявляет — const int32 IndexStart = Input.Find(TEXT("/#/#"), ESearchCase::CaseSensitive);
791 Если (IndexStart != INDEX_NONE)
793   Вызывает Input.RightChopInline(IndexStart + 4, EAllowShrinking::No)
794   Объявляет — const int32 IndexEnd = Input.Find(TEXT("/#/#"), ESearchCase::CaseSensitive);
795   Если (IndexEnd != INDEX_NONE)
797     Возвращает Input.Left(IndexEnd) == TEXT("SortByName")
799   Вызывает checkStats(0)
801 Возвращает false
```

<a id="sym-1203264"></a>

## FLastFrameBarrier::Reset

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 811 · prototype

```
void FLastFrameBarrier::Reset()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203266)

<a id="sym-1203265"></a>

## FLastFrameBarrier::Wait

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 812 · prototype

```
void FLastFrameBarrier::Wait()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203267)

<a id="sym-1203266"></a>

## FLastFrameBarrier::Reset

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 819 · function

```
void FLastFrameBarrier::Reset()
```

AST · строки 819–823

```
821 Записывает в Event значение {}
822 Записывает в Barrier значение {}
```

<a id="sym-1203267"></a>

## FLastFrameBarrier::Wait

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 825 · function

```
void FLastFrameBarrier::Wait()
```

AST · строки 825–843

```
827 Если (FPlatformProcess::SupportsMultithreading())
829   Вызывает Barrier.Wait()
830   Записывает в Barrier значение GStatsPipe.Launch(UE_SOURCE_LOCATION, [] {})
832 Иначе
834   Если (Event.GetReference())
836     Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(Event, ENamedThreads::GameThread_Local)
839   Записывает в Event значение TGraphTask<FNullGraphTask>::CreateTask(NULL, ENamedThreads::GameThread). ConstructAndDispatchWhenReady(TStatId{}, ENamedThreads::GameThread)
```

<a id="sym-1203268"></a>

## FLastFrameBarrier::Wait::__anondab0f6920202

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 830 · function

```
FLastFrameBarrier::Wait::__anondab0f6920202
```

Лямбда AST · строки 830–830

```
830 Захват лямбды — []
830 Пустое тело функции.
```

<a id="sym-1203269"></a>

## FStatsThread::Get

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 863 · function

```
FStatsThread & FStatsThread::Get()
```

Границы Ctags · строки 863–867

```
865 Объявляет — static FStatsThread Singleton;
866 Возвращает Singleton
```

<a id="sym-1203270"></a>

## FStatsThread::FStatsThread

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 870 · function

```
FStatsThread::FStatsThread()
```

AST · строки 870–874

```
871 Инициализирует — : State(FStatsThreadState::GetLocalState()) , bReadyToProcess(false)
873 Пустое тело функции.
```

<a id="sym-1203271"></a>

## FStatsThread::StatMessage

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 877 · function

```
void FStatsThread::StatMessage(FStatPacket * Packet)
```

AST · строки 877–891

```
879 Вызывает LLM_SCOPE(ELLMTag::Stats)
881 Если (CVarDumpStatPackets.GetValueOnAnyThread())
883   Вызывает UE_LOGF(LogStats, Log, "Packet from %x with %d messages", Packet->ThreadId, Packet->StatMessages.Num())
886 Записывает в bReadyToProcess значение Packet->ThreadType != EThreadType::Other
887 Вызывает IncomingData.Packets.Add(Packet)
888 Вызывает State.NumStatMessages.Add(Packet->StatMessages.Num())
890 Вызывает Process()
```

<a id="sym-1203272"></a>

## FStatsThread::Process

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 894 · function

```
void FStatsThread::Process()
```

AST · строки 894–965

```
896 Объявляет — static double LastTime = -1.0;
897 Объявляет — bool bShouldProcess = false;
899 Объявляет — const int32 MaxIncomingPackets = 16;
900 Если (FThreadStats::bIsRawStatsActive)
904   Объявляет — const int32 MaxIncomingMessages = 24 * 1024 * 1024 / sizeof(FStatMessage);
906   Объявляет — int32 IncomingDataMessages = 0;
907   Перебор — for (FStatPacket* Packet : IncomingData.Packets)
909     Обновляет IncomingDataMessages операцией += с Packet->StatMessages.Num()
912   Записывает в bShouldProcess значение IncomingDataMessages > MaxIncomingMessages || IncomingData.Packets.Num() > MaxIncomingPackets
914 Иначе
918   Записывает в bShouldProcess значение bReadyToProcess && (FPlatformTime::Seconds() - LastTime > 0.005f || IncomingData.Packets.Num() > MaxIncomingPackets || UE::Stats::FStats::EnabledForCommandlet())
921 Если (bShouldProcess)
923   Вызывает SCOPE_CYCLE_COUNTER(STAT_StatsNewTick)
925   Вызывает IStatGroupEnableManager::Get().UpdateMemoryUsage()
926   Вызывает State.UpdateStatMessagesMemoryUsage()
928   Записывает в bReadyToProcess значение false
929   Объявляет — FStatPacketArray NowData;
930   Вызывает Exchange(NowData.Packets, IncomingData.Packets)
931   Вызывает INC_DWORD_STAT_BY(STAT_StatFramePacketsRecv, NowData.Packets.Num())
933   Вызывает SCOPE_CYCLE_COUNTER(STAT_StatsNewParseMeta)
934   Объявляет — TArray64<FStatMessage> MetaMessages;
936   Объявляет — UE::TScopeLock Lock(FStartupMessages::Get().CriticalSection);
937   Вызывает Exchange(FStartupMessages::Get().DelayedMessages, MetaMessages)
939   Если (MetaMessages.Num())
941     Вызывает State.ProcessMetaDataOnly(MetaMessages)
945   Вызывает SCOPE_CYCLE_COUNTER(STAT_ScanForAdvance)
946   Вызывает State.ScanForAdvance(NowData)
949   Если (FThreadStats::bIsRawStatsActive)
952     Вызывает State.ProcessRawStats(NowData)
953     Вызывает State.ResetRegularStats()
955   Иначе
958     Вызывает SCOPE_CYCLE_COUNTER(STAT_StatsNewAddToHistory)
959     Вызывает State.ResetRawStats()
960     Вызывает State.AddToHistoryAndEmpty(NowData)
962   Вызывает check(!NowData.Packets.Num())
963   Записывает в LastTime значение FPlatformTime::Seconds()
```

<a id="sym-1203273"></a>

## FThreadStatsPool::FThreadStatsPool

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 972 · function

```
FThreadStatsPool::FThreadStatsPool()
```

AST · строки 972–974

```
973 Пустое тело функции.
```

<a id="sym-1203274"></a>

## FThreadStatsPool::Get

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 976 · function

```
FThreadStatsPool & FThreadStatsPool::Get()
```

Границы Ctags · строки 976–980

```
978 Объявляет — static FThreadStatsPool Singleton;
979 Возвращает Singleton
```

<a id="sym-1203275"></a>

## FThreadStatsPool::GetFromPool

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 982 · function

```
FThreadStats * FThreadStatsPool::GetFromPool()
```

AST · строки 982–992

```
984 Вызывает LLM_SCOPE(ELLMTag::Stats)
986 Если (void* Address = Pool.Pop())
988   Возвращает new (Address) FThreadStats
991 Возвращает new FThreadStats
```

<a id="sym-1203276"></a>

## FThreadStatsPool::ReturnToPool

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 994 · function

```
void FThreadStatsPool::ReturnToPool(FThreadStats * Instance)
```

AST · строки 994–999

```
996 Вызывает check(Instance)
997 Вызывает Instance->~FThreadStats()
998 Вызывает Pool.Push(Instance)
```

<a id="sym-1203277"></a>

## FThreadStats::FThreadStats

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 1014 · function

```
FThreadStats::FThreadStats(EThreadType::Type InThreadType)
```

AST · строки 1014–1028

```
1015 Инициализирует — : Packet(InThreadType) , CurrentGameFrame(UE::Stats::FStats::GameThreadStatsFrame.Load(EMemoryOrder::Relaxed))
1018 Если (Packet.ThreadType == EThreadType::Invalid)
1020   Вызывает Packet.SetThreadProperties()
1023 Если (Packet.ThreadType != EThreadType::EndOfPipe)
1025   Вызывает check(FPlatformTLS::IsValidTlsSlot(TlsSlot))
1026   Вызывает FPlatformTLS::SetTlsValue(TlsSlot, this)
```

<a id="sym-1203278"></a>

## FThreadStats::CheckEnable

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 1030 · function

```
void FThreadStats::CheckEnable()
```

AST · строки 1030–1044

```
1032 Объявляет — bool bNewPrimaryEnable = WillEverCollectData() && (!IsRunningCommandlet() || UE::Stats::FStats::EnabledForCommandlet()) && IsThreadingReady() && PrimaryEnableCounter.GetValue();
1038 Если (bPrimaryEnable != bNewPrimaryEnable)
1040   Вызывает PrimaryDisableChangeTagLockAdd()
1041   Записывает в bPrimaryEnable значение bNewPrimaryEnable
1042   Вызывает PrimaryDisableChangeTagLockSubtract()
```

<a id="sym-1203279"></a>

## FThreadStats::DetectAndUpdateCurrentGameFrame

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 1046 · function

```
bool FThreadStats::DetectAndUpdateCurrentGameFrame()
```

AST · строки 1046–1062

```
1048 Если (Packet.ThreadType == EThreadType::Other)
1050   Вызывает FPlatformMisc::MemoryBarrier()
1051   Объявляет — int32 Frame = UE::Stats::FStats::GameThreadStatsFrame;
1052   Объявляет — const bool bFrameHasChanged = Frame > CurrentGameFrame;
1053   Если (bFrameHasChanged)
1055     Записывает в CurrentGameFrame значение Frame
1056     Вызывает Packet.AssignFrame(CurrentGameFrame)
1057     Возвращает true
1061 Возвращает false
```

<a id="sym-1203280"></a>

## FThreadStats::Flush

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 1064 · function

```
void FThreadStats::Flush(bool bHasBrokenCallstacks,bool bForceFlush)
```

AST · строки 1064–1080

```
1066 Если (bPrimaryDisableForever)
1068   Вызывает Packet.StatMessages.Empty()
1069   Завершает вызов без значения
1072 Если (bIsRawStatsActive)
1074   Вызывает FlushRawStats(bHasBrokenCallstacks, bForceFlush)
1076 Иначе
1078   Вызывает FlushRegularStats(bHasBrokenCallstacks, bForceFlush)
```

<a id="sym-1203281"></a>

## FThreadStats::SendMessage_Async

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 1082 · function

```
void FThreadStats::SendMessage_Async(FStatPacket * ToSend)
```

AST · строки 1082–1092

```
1084 Если (FPlatformProcess::SupportsMultithreading())
1086   Вызывает GStatsPipe.Launch(UE_SOURCE_LOCATION, [ToSend] { FStatsThread::Get().StatMessage(ToSend); })
1088 Иначе
1090   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([ToSend] { FStatsThread::Get().StatMessage(ToSend); }, TStatId{}, nullptr, ENamedThreads::GameThread)
```

<a id="sym-1203282"></a>

## FThreadStats::SendMessage_Async::__anondab0f6920302

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 1086 · function

```
FThreadStats::SendMessage_Async::__anondab0f6920302
```

Лямбда AST · строки 1086–1086

```
1086 Захват лямбды — [ToSend]
1086 Вызывает FStatsThread::Get().StatMessage(ToSend)
```

<a id="sym-1203283"></a>

## FThreadStats::SendMessage_Async::__anondab0f6920402

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 1090 · function

```
FThreadStats::SendMessage_Async::__anondab0f6920402
```

Лямбда AST · строки 1090–1090

```
1090 Захват лямбды — [ToSend]
1090 Вызывает FStatsThread::Get().StatMessage(ToSend)
```

<a id="sym-1203284"></a>

## FThreadStats::FlushRegularStats

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 1094 · function

```
void FThreadStats::FlushRegularStats(bool bHasBrokenCallstacks,bool bForceFlush)
```

AST · строки 1094–1157

```
1096 Вызывает LLM_SCOPE(ELLMTag::Stats)
1098 Если (bReentranceGuard)
1100   Завершает вызов без значения
1102 Объявляет — TGuardValue<bool> Guard(bReentranceGuard, true);
1104 Операция — enum { PRESIZE_MAX_NUM_ENTRIES = 10, PRESIZE_MAX_SIZE = 256 * 1024, }
1115 Объявляет — const bool bFrameHasChanged = DetectAndUpdateCurrentGameFrame();
1116 Объявляет — const bool bSendStatPacket = bFrameHasChanged || bForceFlush || bSawExplicitFlush;
1117 Если (!bSendStatPacket)
1119   Завершает вызов без значения
1122 Если ((!ScopeCount || bForceFlush) && Packet.StatMessages.Num())
1124   Если (Packet.StatMessagesPresize.Num() >= PRESIZE_MAX_NUM_ENTRIES)
1126     Вызывает Packet.StatMessagesPresize.RemoveAt(0)
1128   Если (Packet.StatMessages.Num() < PRESIZE_MAX_SIZE)
1130     Вызывает Packet.StatMessagesPresize.Add(Packet.StatMessages.Num())
1132   Иначе
1134     Вызывает UE_LOGF(LogStats, Verbose, "StatMessage Packet has more than %i messages.  Ignoring for the presize history.", (int32)PRESIZE_MAX_SIZE)
1136   Объявляет — FStatPacket* ToSend = new FStatPacket(Packet);
1137   Вызывает Exchange(ToSend->StatMessages, Packet.StatMessages)
1138   Записывает в ToSend->bBrokenCallstacks значение bHasBrokenCallstacks
1140   Вызывает check(!Packet.StatMessages.Num())
1141   Если (Packet.StatMessagesPresize.Num() > 0)
1143     Объявляет — int32 MaxPresize = Packet.StatMessagesPresize[0];
1144     Цикл — for (int32 Index = 0; Index < Packet.StatMessagesPresize.Num(); ++Index)
1146       Если (MaxPresize < Packet.StatMessagesPresize[Index])
1148         Записывает в MaxPresize значение Packet.StatMessagesPresize[Index]
1151     Вызывает Packet.StatMessages.Empty(MaxPresize)
1154   Вызывает SendMessage_Async(ToSend)
1155   Вызывает UpdateExplicitFlush()
```

<a id="sym-1203285"></a>

## FThreadStats::FlushRawStats

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 1159 · function

```
void FThreadStats::FlushRawStats(bool bHasBrokenCallstacks,bool bForceFlush)
```

AST · строки 1159–1203

```
1161 Вызывает LLM_SCOPE(ELLMTag::Stats)
1163 Если (bReentranceGuard)
1165   Завершает вызов без значения
1167 Объявляет — TGuardValue<bool> Guard(bReentranceGuard, true);
1169 Операция — enum { /** Maximum number of messages in the stat packet. */ MAX_RAW_MESSAGES_IN_PACKET = 1024 * 1024 / sizeof(FStatMessage), }
1180 Объявляет — const bool bFrameHasChanged = DetectAndUpdateCurrentGameFrame();
1181 Объявляет — const int32 NumMessages = Packet.StatMessages.Num();
1182 Если (NumMessages > MAX_RAW_MESSAGES_IN_PACKET || bFrameHasChanged || bForceFlush || bSawExplicitFlush)
1184   Вызывает SCOPE_CYCLE_COUNTER(STAT_FlushRawStats)
1186   Объявляет — FStatPacket* ToSend = new FStatPacket(Packet);
1187   Вызывает Exchange(ToSend->StatMessages, Packet.StatMessages)
1188   Записывает в ToSend->bBrokenCallstacks значение bHasBrokenCallstacks
1190   Вызывает check(!Packet.StatMessages.Num())
1192   Вызывает SendMessage_Async(ToSend)
1193   Вызывает UpdateExplicitFlush()
1195   Объявляет — const float NumMessagesAsMB = float(NumMessages * sizeof(FStatMessage)) / 1024.0f / 1024.0f;
1196   Если (NumMessages > 524288)
1198     Вызывает UE_LOGF(LogStats, Warning, "FlushRawStats NumMessages: %i (%.2f MB), Thread: %u", NumMessages, NumMessagesAsMB, Packet.ThreadId)
1201   Вызывает UE_LOGF(LogStats, Verbose, "FlushRawStats NumMessages: %i (%.2f MB), Thread: %u", NumMessages, NumMessagesAsMB, Packet.ThreadId)
```

<a id="sym-1203286"></a>

## FThreadStats::CheckForCollectingStartupStats

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 1205 · function

```
void FThreadStats::CheckForCollectingStartupStats()
```

AST · строки 1205–1257

```
1207 Объявляет — FString CmdLine(FCommandLine::Get());
1208 Объявляет — FString StatCmds("-StatCmds=");
1209 Цикл с условием — while (1)
1211   Объявляет — FString Cmds;
1212   Если (!FParse::Value(*CmdLine, *StatCmds, Cmds, false))
1214     Выходит из ближайшего цикла или switch — break;
1216   Объявляет — TArray<FString> CmdsArray;
1217   Вызывает Cmds.ParseIntoArray(CmdsArray, TEXT(","), true)
1218   Цикл — for (int32 Index = 0; Index < CmdsArray.Num(); Index++)
1220     Вызывает CmdsArray[Index].TrimStartInline()
1221     Объявляет — FString StatCmd = FString("stat ") + CmdsArray[Index];
1222     Вызывает UE_LOGF(LogStatGroupEnableManager, Log, "Sending Stat Command '%ls'", *StatCmd)
1223     Вызывает UE::Stats::DirectStatsCommand(*StatCmd)
1225   Объявляет — int32 Index = CmdLine.Find(*StatCmds);
1226   Вызывает ensure(Index >= 0)
1227   Если (Index == INDEX_NONE)
1229     Выходит из ближайшего цикла или switch — break;
1231   Вызывает CmdLine.MidInline(Index + StatCmds.Len(), MAX_int32, EAllowShrinking::No)
1234 Если (FParse::Param(FCommandLine::Get(), TEXT("LoadTimeStats")))
1236   Вызывает UE::Stats::DirectStatsCommand(TEXT("stat group enable LinkerLoad"))
1237   Вызывает UE::Stats::DirectStatsCommand(TEXT("stat group enable AsyncLoad"))
1238   Вызывает UE::Stats::DirectStatsCommand(TEXT("stat group enable LoadTimeVerbose"))
1239   Вызывает UE::Stats::DirectStatsCommand(TEXT("stat dumpsum -start -ms=250 -num=240"), true)
1241 Иначе
1241   Если (FParse::Param(FCommandLine::Get(), TEXT("LoadTimeFile")) || UE::Stats::FStats::HasLoadTimeFileForCommandletToken())
1243     Вызывает UE::Stats::DirectStatsCommand(TEXT("stat group enable LinkerLoad"))
1244     Вызывает UE::Stats::DirectStatsCommand(TEXT("stat group enable AsyncLoad"))
1245     Вызывает UE::Stats::DirectStatsCommand(TEXT("stat group enable LoadTimeVerbose"))
1246     Вызывает UE::Stats::DirectStatsCommand(TEXT("stat startfile"), true)
1248   Иначе
1248     Если (UE::Stats::FStats::HasLoadTimeStatsForCommandletToken())
1250       Вызывает UE::Stats::DirectStatsCommand(TEXT("stat group enable LinkerLoad"))
1251       Вызывает UE::Stats::DirectStatsCommand(TEXT("stat group enable AsyncLoad"))
1252       Вызывает UE::Stats::DirectStatsCommand(TEXT("stat group enable LoadTimeVerbose"))
1253       Вызывает UE::Stats::DirectStatsCommand(TEXT("stat dumpsum -start"), true)
1256 Вызывает STAT_ADD_CUSTOMMESSAGE_NAME(STAT_NamedMarker, TEXT("CheckForCollectingStartupStats"))
```

<a id="sym-1203287"></a>

## FThreadStats::ExplicitFlush

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 1259 · function

```
void FThreadStats::ExplicitFlush(bool DiscardCallstack)
```

AST · строки 1259–1276

```
1261 Объявляет — FThreadStats* ThreadStats = GetThreadStats();
1263 Если (ThreadStats->bWaitForExplicitFlush)
1265   Операция — ThreadStats->ScopeCount--
1266   Записывает в ThreadStats->bWaitForExplicitFlush значение 0
1268 Объявляет — bool bHasBrokenCallstacks = false;
1269 Если (DiscardCallstack && ThreadStats->ScopeCount)
1271   Записывает в ThreadStats->ScopeCount значение 0
1272   Записывает в bHasBrokenCallstacks значение true
1274 Записывает в ThreadStats->bSawExplicitFlush значение true
1275 Вызывает ThreadStats->Flush(bHasBrokenCallstacks)
```

<a id="sym-1203288"></a>

## FThreadStats::StartThread

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 1278 · function

```
void FThreadStats::StartThread()
```

AST · строки 1278–1307

```
1280 Вызывает AutoRTFM::UnreachableIfClosed("TODO: Can remove if `FEngineLoop` is marked `AUTORTFM_DISABLE`!")
1282 Вызывает FThreadStats::FrameDataIsIncomplete()
1283 Вызывает check(IsInGameThread())
1284 Вызывает check(!IsThreadingReady())
1287 Вызывает FThreadStatsPool::Get()
1288 Вызывает FStatsThreadState::GetLocalState()
1289 Если (!FPlatformTLS::IsValidTlsSlot(TlsSlot))
1291   Записывает в TlsSlot значение FPlatformTLS::AllocTlsSlot()
1292   Вызывает check(FPlatformTLS::IsValidTlsSlot(TlsSlot))
1295 Вызывает check(IsThreadingReady())
1296 Вызывает CheckEnable()
1298 Если (FThreadStats::WillEverCollectData())
1300   Вызывает FThreadStats::ExplicitFlush()
1302 Вызывает FStartupMessages::Get().AddThreadMetadata(NAME_GameThread, FPlatformTLS::GetCurrentThreadId())
1304 Вызывает CheckForCollectingStartupStats()
1306 Вызывает UE_LOGF(LogStats, Log, "Stats thread started at %f", FPlatformTime::Seconds() - GStartTime)
```

<a id="sym-1203289"></a>

## FThreadStats::StopThread

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 1309 · function

```
void FThreadStats::StopThread()
```

AST · строки 1309–1339

```
1312 Если (IsThreadingReady())
1314   Если (UE::Stats::FStats::HasLoadTimeStatsForCommandletToken())
1317     Вызывает UE::Stats::DirectStatsCommand(TEXT("stat dumpsum -stop -ms=100"), true)
1321   Вызывает UE::Stats::DirectStatsCommand(TEXT("stat stopfile"), true)
1323   Вызывает FThreadStats::PrimaryDisableForever()
1325   Вызывает WaitForStats()
1329 Цикл с условием — while (GStatsPipe.HasWork())
1331   Вызывает FPlatformProcess::Yield()
1335 Перебор — for (FLastFrameBarrier& Barrier : LastFrameBarriers)
1337   Вызывает Barrier.Reset()
```

<a id="sym-1203290"></a>

## FThreadStats::WaitForStats

Source/Runtime/Core/Private/Stats/StatsSystemTypes.cpp, строка 1341 · function

```
void FThreadStats::WaitForStats()
```

AST · строки 1341–1363

```
1343 Если (FPlatformProcess::SkipWaitForStats())
1345   Завершает вызов без значения
1348 Вызывает check(IsInGameThread())
1349 Если (IsThreadingReady() && !bPrimaryDisableForever)
1352   Вызывает DECLARE_CYCLE_STAT(TEXT("WaitForStats"), STAT_WaitForStats, STATGROUP_Engine)
1353   Вызывает SCOPE_CYCLE_COUNTER(STAT_WaitForStats)
1354   Объявляет — int32 EventIndex = (CurrentEventIndex + MAX_STAT_LAG - 1) % MAX_STAT_LAG;
1355   Вызывает LastFrameBarriers[EventIndex].Wait()
1356   Операция — CurrentEventIndex++
1359   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1360     Вызывает DebugLeakTest()
```

<a id="sym-1203291"></a>

## FStatsTraceInternal::GetThreadState

Source/Runtime/Core/Private/Stats/StatsTrace.cpp, строка 57 · function

```
FThreadState * FStatsTraceInternal::GetThreadState()
```

AST · строки 57–57

```
57 Возвращает ThreadLocalThreadState
```

<a id="sym-1203292"></a>

## FStatsTraceInternal::InitThreadState

Source/Runtime/Core/Private/Stats/StatsTrace.cpp, строка 58 · prototype

```
FORCENOINLINE FThreadState * FStatsTraceInternal::InitThreadState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1203293"></a>

## FStatsTraceInternal::FlushThreadBuffer

Source/Runtime/Core/Private/Stats/StatsTrace.cpp, строка 59 · prototype

```
FORCENOINLINE void FStatsTraceInternal::FlushThreadBuffer(FThreadState * ThreadState)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 97](symbols-1204.md#sym-1203298)

<a id="sym-1203294"></a>

## FStatsTraceInternal::BeginEncodeOp

Source/Runtime/Core/Private/Stats/StatsTrace.cpp, строка 60 · prototype

```
void FStatsTraceInternal::BeginEncodeOp(const FName & Stat,EOpType Op,FStatsTraceInternal::FThreadState * & OutThreadState,uint8 * & OutBufferPtr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 136](symbols-1204.md#sym-1203301) · [строка 147](symbols-1204.md#sym-1203302) · [строка 158](symbols-1204.md#sym-1203303) · [строка 170](symbols-1204.md#sym-1203304)

<a id="sym-1203295"></a>

## FStatsTraceInternal::EndEncodeOp

Source/Runtime/Core/Private/Stats/StatsTrace.cpp, строка 61 · prototype

```
void FStatsTraceInternal::EndEncodeOp(FStatsTraceInternal::FThreadState * ThreadState,uint8 * BufferPtr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 137](symbols-1204.md#sym-1203301) · [строка 148](symbols-1204.md#sym-1203302) · [строка 160](symbols-1204.md#sym-1203303) · [строка 173](symbols-1204.md#sym-1203304)

<a id="sym-1203296"></a>

## FStatsTraceInternal::InitThreadState

Source/Runtime/Core/Private/Stats/StatsTrace.cpp, строка 69 · function

```
FStatsTraceInternal::FThreadState * FStatsTraceInternal::InitThreadState()
```

AST · строки 69–76

```
71 Вызывает LLM_SCOPE_BYNAME(TEXT("Trace/Stats"))
72 Записывает в ThreadLocalThreadState значение new FThreadState()
73 Записывает в ThreadLocalThreadState->LastCycle значение 0
74 Записывает в ThreadLocalThreadState->BufferSize значение 0
75 Возвращает ThreadLocalThreadState
```

<a id="sym-1203297"></a>

## FStatsTraceInternal::FlushThreadBuffer

Source/Runtime/Core/Private/Stats/StatsTrace.cpp, строка 78 · function

```
void FStatsTraceInternal::FlushThreadBuffer(FThreadState * ThreadState)
```

AST · строки 78–85

```
80 Операция — UE_TRACE_LOG(Stats, EventBatch2, StatsChannel) << EventBatch2.Data(ThreadState->Buffer, ThreadState->BufferSize)
83 Записывает в ThreadState->LastCycle значение 0
84 Записывает в ThreadState->BufferSize значение 0
```

<a id="sym-1203298"></a>

## FStatsTraceInternal::BeginEncodeOp

Source/Runtime/Core/Private/Stats/StatsTrace.cpp, строка 87 · function

```
void FStatsTraceInternal::BeginEncodeOp(const FName & Stat,EOpType Op,FThreadState * & OutThreadState,uint8 * & OutBufferPtr)
```

AST · строки 87–104

```
89 Объявляет — uint64 Cycle = FPlatformTime::Cycles64();
90 Записывает в OutThreadState значение GetThreadState()
91 Если (!OutThreadState)
93   Записывает в OutThreadState значение InitThreadState()
95 Если (OutThreadState->BufferSize >= FullBufferThreshold)
97   Вызывает FStatsTraceInternal::FlushThreadBuffer(OutThreadState)
99 Объявляет — uint64 CycleDiff = Cycle - OutThreadState->LastCycle;
100 Записывает в OutThreadState->LastCycle значение Cycle
101 Записывает в OutBufferPtr значение OutThreadState->Buffer + OutThreadState->BufferSize
102 Вызывает FTraceUtils::Encode7bit((uint64(Stat.GetComparisonIndex().ToUnstableInt()) << 3) | uint64(Op), OutBufferPtr)
103 Вызывает FTraceUtils::Encode7bit(CycleDiff, OutBufferPtr)
```

<a id="sym-1203299"></a>

## FStatsTraceInternal::EndEncodeOp

Source/Runtime/Core/Private/Stats/StatsTrace.cpp, строка 106 · function

```
void FStatsTraceInternal::EndEncodeOp(FThreadState * ThreadState,uint8 * BufferPtr)
```

AST · строки 106–109

```
108 Записывает в ThreadState->BufferSize значение uint16(BufferPtr - ThreadState->Buffer)
```

<a id="sym-1203300"></a>

## FStatsTrace::DeclareStat

Source/Runtime/Core/Private/Stats/StatsTrace.cpp, строка 111 · function

```
void FStatsTrace::DeclareStat(const FName & Stat,const ANSICHAR * Name,const TCHAR * Description,const ANSICHAR * Group,bool IsFloatingPoint,bool IsMemory,bool ShouldClearEveryFrame)
```

AST · строки 111–128

```
113 Если (!Stat.IsNone() && UE_TRACE_CHANNELEXPR_IS_ENABLED(StatsChannel))
115   Объявляет — uint32 NameLen = FCStringAnsi::Strlen(Name);
116   Объявляет — uint32 DescriptionLen = FCString::Strlen(Description);
117   Объявляет — uint32 GroupLen = FCStringAnsi::Strlen(Group);
119   Операция — UE_TRACE_LOG(Stats, Spec, StatsChannel, NameLen + DescriptionLen + GroupLen) << Spec.Id(Stat.GetComparisonIndex().ToUnstableInt()) << Spec.IsFloatingPoint(IsFloatingPoint) << Spec.IsMemory(IsMemory) << Spec.ShouldClearEveryFrame(ShouldClearEveryFrame) << Spec.Name(Name, NameLen) << Spec.Description(Description, DescriptionLen) << Spec.Group(Group, GroupLen)
```

<a id="sym-1203301"></a>

## FStatsTrace::Increment

Source/Runtime/Core/Private/Stats/StatsTrace.cpp, строка 130 · function

```
void FStatsTrace::Increment(const FName & Stat)
```

AST · строки 130–139

```
132 Если (!Stat.IsNone() && UE_TRACE_CHANNELEXPR_IS_ENABLED(StatsChannel))
134   Объявляет — FStatsTraceInternal::FThreadState* ThreadState;
135   Объявляет — uint8* BufferPtr;
136   Вызывает FStatsTraceInternal::BeginEncodeOp(Stat, FStatsTraceInternal::Increment, ThreadState, BufferPtr)
137   Вызывает FStatsTraceInternal::EndEncodeOp(ThreadState, BufferPtr)
```

<a id="sym-1203302"></a>

## FStatsTrace::Decrement

Source/Runtime/Core/Private/Stats/StatsTrace.cpp, строка 141 · function

```
void FStatsTrace::Decrement(const FName & Stat)
```

AST · строки 141–150

```
143 Если (!Stat.IsNone() && UE_TRACE_CHANNELEXPR_IS_ENABLED(StatsChannel))
145   Объявляет — FStatsTraceInternal::FThreadState* ThreadState;
146   Объявляет — uint8* BufferPtr;
147   Вызывает FStatsTraceInternal::BeginEncodeOp(Stat, FStatsTraceInternal::Decrement, ThreadState, BufferPtr)
148   Вызывает FStatsTraceInternal::EndEncodeOp(ThreadState, BufferPtr)
```

<a id="sym-1203303"></a>

## FStatsTrace::Add

Source/Runtime/Core/Private/Stats/StatsTrace.cpp, строка 152 · function

```
void FStatsTrace::Add(const FName & Stat,int64 Amount)
```

AST · строки 152–162

```
154 Если (!Stat.IsNone() && UE_TRACE_CHANNELEXPR_IS_ENABLED(StatsChannel))
156   Объявляет — FStatsTraceInternal::FThreadState* ThreadState;
157   Объявляет — uint8* BufferPtr;
158   Вызывает FStatsTraceInternal::BeginEncodeOp(Stat, FStatsTraceInternal::AddInteger, ThreadState, BufferPtr)
159   Вызывает FTraceUtils::EncodeZigZag(Amount, BufferPtr)
160   Вызывает FStatsTraceInternal::EndEncodeOp(ThreadState, BufferPtr)
```

<a id="sym-1203304"></a>

## FStatsTrace::Add

Source/Runtime/Core/Private/Stats/StatsTrace.cpp, строка 164 · function

```
void FStatsTrace::Add(const FName & Stat,double Amount)
```

AST · строки 164–175

```
166 Если (!Stat.IsNone() && UE_TRACE_CHANNELEXPR_IS_ENABLED(StatsChannel))
168   Объявляет — FStatsTraceInternal::FThreadState* ThreadState;
169   Объявляет — uint8* BufferPtr;
170   Вызывает FStatsTraceInternal::BeginEncodeOp(Stat, FStatsTraceInternal::AddFloat, ThreadState, BufferPtr)
171   Вызывает memcpy(BufferPtr, &Amount, sizeof(double))
172   Обновляет BufferPtr операцией += с sizeof(double)
173   Вызывает FStatsTraceInternal::EndEncodeOp(ThreadState, BufferPtr)
```

<a id="sym-1203305"></a>

## FStatsTrace::Set

Source/Runtime/Core/Private/Stats/StatsTrace.cpp, строка 177 · function

```
void FStatsTrace::Set(const FName & Stat,int64 Value)
```

AST · строки 177–187

```
179 Если (!Stat.IsNone() && UE_TRACE_CHANNELEXPR_IS_ENABLED(StatsChannel))
181   Объявляет — FStatsTraceInternal::FThreadState* ThreadState;
182   Объявляет — uint8* BufferPtr;
183   Вызывает FStatsTraceInternal::BeginEncodeOp(Stat, FStatsTraceInternal::SetInteger, ThreadState, BufferPtr)
184   Вызывает FTraceUtils::EncodeZigZag(Value, BufferPtr)
185   Вызывает FStatsTraceInternal::EndEncodeOp(ThreadState, BufferPtr)
```

<a id="sym-1203306"></a>

## FStatsTrace::Set

Source/Runtime/Core/Private/Stats/StatsTrace.cpp, строка 189 · function

```
void FStatsTrace::Set(const FName & Stat,double Value)
```

AST · строки 189–200

```
191 Если (!Stat.IsNone() && UE_TRACE_CHANNELEXPR_IS_ENABLED(StatsChannel))
193   Объявляет — FStatsTraceInternal::FThreadState* ThreadState;
194   Объявляет — uint8* BufferPtr;
195   Вызывает FStatsTraceInternal::BeginEncodeOp(Stat, FStatsTraceInternal::SetFloat, ThreadState, BufferPtr)
196   Вызывает memcpy(BufferPtr, &Value, sizeof(double))
197   Обновляет BufferPtr операцией += с sizeof(double)
198   Вызывает FStatsTraceInternal::EndEncodeOp(ThreadState, BufferPtr)
```

<a id="sym-1203307"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Stats/ThermalStats.cpp, строка 6 · prototype

```
DEFINE_STAT(STAT_DeviceTemperature)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1203308"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Stats/ThermalStats.cpp, строка 7 · prototype

```
DEFINE_STAT(STAT_ThermalState)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1203309"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Core/Private/Stats/ThermalStats.cpp, строка 9 · prototype

```
CSV_DEFINE_CATEGORY(Thermal,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1203310"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Stats/ThermalStats.cpp, строка 10 · prototype

```
CSV_DEFINE_STAT(Thermal,DeviceTemperature)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1203311"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Stats/ThermalStats.cpp, строка 11 · prototype

```
CSV_DEFINE_STAT(Thermal,ThermalState)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1203312"></a>

## UE::ThermalStats::GetAndPushStats

Source/Runtime/Core/Private/Stats/ThermalStats.cpp, строка 17 · function

```
void UE::ThermalStats::GetAndPushStats()
```

AST · строки 17–34

```
19 Объявляет — const float DeviceTemperature = FPlatformMisc::GetDeviceTemperature();
20 Объявляет — const EDeviceThermalState ThermalState = FPlatformMisc::GetDeviceThermalState();
24 Ветка препроцессора — #if CSV_PROFILER
25   Вызывает CSV_CUSTOM_STAT_DEFINED(DeviceTemperature, DeviceTemperature, ECsvCustomStatOp::Set)
26   Вызывает CSV_CUSTOM_STAT_DEFINED(ThermalState, static_cast<int32>(ThermalState), ECsvCustomStatOp::Set)
28 Ветка препроцессора — #if STATS
29   Объявляет — static const FName TemperatureStatName = GET_STATFNAME(STAT_DeviceTemperature);
30   Объявляет — static const FName ThermalStateStatName = GET_STATFNAME(STAT_ThermalState);
31   Вызывает SET_FLOAT_STAT_FName(TemperatureStatName, DeviceTemperature)
32   Вызывает SET_DWORD_STAT_FName(ThermalStateStatName, ThermalState)
```

<a id="sym-1203313"></a>

## TRACE_CPUPROFILER_EVENT_DECLARE

Source/Runtime/Core/Private/Stats/ThreadIdleStats.cpp, строка 8 · prototype

```
TRACE_CPUPROFILER_EVENT_DECLARE(ThreadIdleScopeTraceEventId)
```

[Одноимённые определения макроса](macros.md#macro-1875)

<a id="sym-1203314"></a>

## UE::Stats::FThreadIdleStats::FScopeIdle::FScopeIdle

Source/Runtime/Core/Private/Stats/ThreadIdleStats.cpp, строка 16 · function

```
UE::Stats::FThreadIdleStats::FScopeIdle::FScopeIdle(bool bInIgnore)
```

Границы Ctags · строки 16–28

```
23 Если (!bIgnore)
25   Объявляет — FThreadIdleStats& IdleStats = FThreadIdleStats::Get();
26   Записывает в IdleStats.bInIdleScope значение true
```

<a id="sym-1203315"></a>

## UE::String::BytesToHexImpl

Source/Runtime/Core/Private/String/BytesToHex.cpp, строка 15 · function

```
void UE::String::BytesToHexImpl(TConstArrayView<uint8> Bytes,CharType * OutHex)
```

AST · строки 15–25

```
17 Объявляет — const auto NibbleToHex = [](uint8 Value) -> CharType { return CharType(Value + (Value > 9 ? LetterA - 10 : '0')); };
18 Объявляет — const uint8* Data = Bytes.GetData();
20 Цикл — for (const uint8* DataEnd = Data + Bytes.Num(); Data != DataEnd; ++Data)
22   Записывает в *OutHex++ значение NibbleToHex(*Data >> 4)
23   Записывает в *OutHex++ значение NibbleToHex(*Data & 15)
```

<a id="sym-1203316"></a>

## UE::String::BytesToHexImpl::__anon88c4b2600102

Source/Runtime/Core/Private/String/BytesToHex.cpp, строка 17 · function

```
CharType UE::String::BytesToHexImpl::__anon88c4b2600102(uint8 Value)
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — []
17 Возвращает CharType(Value + (Value > 9 ? LetterA - 10 : '0'))
```

<a id="sym-1203317"></a>

## UE::String::BytesToHex

Source/Runtime/Core/Private/String/BytesToHex.cpp, строка 27 · function

```
void UE::String::BytesToHex(TConstArrayView<uint8> Bytes,ANSICHAR * OutHex)
```

AST · строки 27–30

```
29 Вызывает BytesToHexImpl<ANSICHAR, 'A'>(Bytes, OutHex)
```

<a id="sym-1203318"></a>

## UE::String::BytesToHex

Source/Runtime/Core/Private/String/BytesToHex.cpp, строка 32 · function

```
void UE::String::BytesToHex(TConstArrayView<uint8> Bytes,WIDECHAR * OutHex)
```

AST · строки 32–35

```
34 Вызывает BytesToHexImpl<WIDECHAR, 'A'>(Bytes, OutHex)
```

<a id="sym-1203319"></a>

## UE::String::BytesToHex

Source/Runtime/Core/Private/String/BytesToHex.cpp, строка 37 · function

```
void UE::String::BytesToHex(TConstArrayView<uint8> Bytes,UTF8CHAR * OutHex)
```

AST · строки 37–40

```
39 Вызывает BytesToHexImpl<UTF8CHAR, 'A'>(Bytes, OutHex)
```

<a id="sym-1203320"></a>

## UE::String::BytesToHexLower

Source/Runtime/Core/Private/String/BytesToHex.cpp, строка 42 · function

```
void UE::String::BytesToHexLower(TConstArrayView<uint8> Bytes,ANSICHAR * OutHex)
```

AST · строки 42–45

```
44 Вызывает BytesToHexImpl<ANSICHAR, 'a'>(Bytes, OutHex)
```

<a id="sym-1203321"></a>

## UE::String::BytesToHexLower

Source/Runtime/Core/Private/String/BytesToHex.cpp, строка 47 · function

```
void UE::String::BytesToHexLower(TConstArrayView<uint8> Bytes,WIDECHAR * OutHex)
```

AST · строки 47–50

```
49 Вызывает BytesToHexImpl<WIDECHAR, 'a'>(Bytes, OutHex)
```

<a id="sym-1203322"></a>

## UE::String::BytesToHexLower

Source/Runtime/Core/Private/String/BytesToHex.cpp, строка 52 · function

```
void UE::String::BytesToHexLower(TConstArrayView<uint8> Bytes,UTF8CHAR * OutHex)
```

AST · строки 52–55

```
54 Вызывает BytesToHexImpl<UTF8CHAR, 'a'>(Bytes, OutHex)
```

<a id="sym-1203323"></a>

## UE::String::BytesToHex

Source/Runtime/Core/Private/String/BytesToHex.cpp, строка 57 · function

```
void UE::String::BytesToHex(TConstArrayView<uint8> Bytes,FAnsiStringBuilderBase & Builder)
```

AST · строки 57–61

```
59 Объявляет — const int32 Offset = Builder.AddUninitialized(Bytes.Num() * 2);
60 Вызывает BytesToHexImpl<ANSICHAR, 'A'>(Bytes, GetData(Builder) + Offset)
```

<a id="sym-1203324"></a>

## UE::String::BytesToHex

Source/Runtime/Core/Private/String/BytesToHex.cpp, строка 63 · function

```
void UE::String::BytesToHex(TConstArrayView<uint8> Bytes,FWideStringBuilderBase & Builder)
```

AST · строки 63–67

```
65 Объявляет — const int32 Offset = Builder.AddUninitialized(Bytes.Num() * 2);
66 Вызывает BytesToHexImpl<WIDECHAR, 'A'>(Bytes, GetData(Builder) + Offset)
```

<a id="sym-1203325"></a>

## UE::String::BytesToHex

Source/Runtime/Core/Private/String/BytesToHex.cpp, строка 69 · function

```
void UE::String::BytesToHex(TConstArrayView<uint8> Bytes,FUtf8StringBuilderBase & Builder)
```

AST · строки 69–73

```
71 Объявляет — const int32 Offset = Builder.AddUninitialized(Bytes.Num() * 2);
72 Вызывает BytesToHexImpl<UTF8CHAR, 'A'>(Bytes, GetData(Builder) + Offset)
```

<a id="sym-1203326"></a>

## UE::String::BytesToHexLower

Source/Runtime/Core/Private/String/BytesToHex.cpp, строка 75 · function

```
void UE::String::BytesToHexLower(TConstArrayView<uint8> Bytes,FAnsiStringBuilderBase & Builder)
```

AST · строки 75–79

```
77 Объявляет — const int32 Offset = Builder.AddUninitialized(Bytes.Num() * 2);
78 Вызывает BytesToHexImpl<ANSICHAR, 'a'>(Bytes, GetData(Builder) + Offset)
```

<a id="sym-1203327"></a>

## UE::String::BytesToHexLower

Source/Runtime/Core/Private/String/BytesToHex.cpp, строка 81 · function

```
void UE::String::BytesToHexLower(TConstArrayView<uint8> Bytes,FWideStringBuilderBase & Builder)
```

AST · строки 81–85

```
83 Объявляет — const int32 Offset = Builder.AddUninitialized(Bytes.Num() * 2);
84 Вызывает BytesToHexImpl<WIDECHAR, 'a'>(Bytes, GetData(Builder) + Offset)
```

<a id="sym-1203328"></a>

## UE::String::BytesToHexLower

Source/Runtime/Core/Private/String/BytesToHex.cpp, строка 87 · function

```
void UE::String::BytesToHexLower(TConstArrayView<uint8> Bytes,FUtf8StringBuilderBase & Builder)
```

AST · строки 87–91

```
89 Объявляет — const int32 Offset = Builder.AddUninitialized(Bytes.Num() * 2);
90 Вызывает BytesToHexImpl<UTF8CHAR, 'a'>(Bytes, GetData(Builder) + Offset)
```

<a id="sym-1203329"></a>

## BytesToHex

Source/Runtime/Core/Private/String/BytesToHex.cpp, строка 97 · function

```
void BytesToHex(const uint8 * In,int32 Count,FString & Out)
```

AST · строки 97–106

```
99 Если (Count)
101   Объявляет — TArray<TCHAR>& OutArray = Out.GetCharArray();
102   Вызывает OutArray.AddUninitialized(2 * Count + /* add null terminator */ (OutArray.Num() == 0))
103   Вызывает UE::String::BytesToHex(MakeArrayView(In, Count), &OutArray.Last(2 * Count))
104   Записывает в OutArray.Last() значение '\0'
```

<a id="sym-1203330"></a>

## BytesToHexLower

Source/Runtime/Core/Private/String/BytesToHex.cpp, строка 108 · function

```
void BytesToHexLower(const uint8 * In,int32 Count,FString & Out)
```

AST · строки 108–117

```
110 Если (Count)
112   Объявляет — TArray<TCHAR>& OutArray = Out.GetCharArray();
113   Вызывает OutArray.AddUninitialized(2 * Count + /* add null terminator */ (OutArray.Num() == 0))
114   Вызывает UE::String::BytesToHexLower(MakeArrayView(In, Count), &OutArray.Last(2 * Count))
115   Записывает в OutArray.Last() значение '\0'
```

<a id="sym-1203331"></a>

## UE::String::Private::UpperCaseTo

Source/Runtime/Core/Private/String/CaseConversion.cpp, строка 14 · function

```
void UE::String::Private::UpperCaseTo(TStringView<CharType> Input,TStringBuilderBase<CharType> & Output)
```

AST · строки 14–22

```
16 Объявляет — const int32 Offset = Output.AddUninitialized(Input.Len());
17 Объявляет — CharType* OutputIterator = Output.GetData() + Offset;
18 Перебор — for (CharType Char : Input)
20   Записывает в *OutputIterator++ значение TChar<CharType>::ToUpper(Char)
```

<a id="sym-1203332"></a>

## UE::String::Private::LowerCaseTo

Source/Runtime/Core/Private/String/CaseConversion.cpp, строка 25 · function

```
void UE::String::Private::LowerCaseTo(TStringView<CharType> Input,TStringBuilderBase<CharType> & Output)
```

AST · строки 25–33

```
27 Объявляет — const int32 Offset = Output.AddUninitialized(Input.Len());
28 Объявляет — CharType* OutputIterator = Output.GetData() + Offset;
29 Перебор — for (CharType Char : Input)
31   Записывает в *OutputIterator++ значение TChar<CharType>::ToLower(Char)
```

<a id="sym-1203333"></a>

## UE::String::Private::PascalCaseTo

Source/Runtime/Core/Private/String/CaseConversion.cpp, строка 36 · function

```
void UE::String::Private::PascalCaseTo(FStringView Input,FStringBuilderBase & Output)
```

AST · строки 36–97

```
39 Объявляет — TStringBuilderWithBuffer<TCHAR, 64> CleanStringBuilder;
40 Вызывает CleanStringBuilder.AddUninitialized(Input.Len())
44 Объявляет — TCHAR* CleanStringIterator = CleanStringBuilder.GetData();
46 Объявляет — int32 NumValidChars = 0;
47 Объявляет — constexpr FAsciiSet CharsToRemove("\'\"");
48 Перебор — for (const TCHAR& Chr : Input)
50   Если (!CharsToRemove.Contains(Chr))
52     Записывает в *CleanStringIterator++ значение Chr
53     Операция — ++NumValidChars
57 Объявляет — const int32 NumCharsToRemove = Input.Len() - NumValidChars;
58 Вызывает CleanStringBuilder.RemoveSuffix(NumCharsToRemove)
61 Объявляет — const TSharedRef<IBreakIterator> BreakIterator = FBreakIterator::CreateCamelCaseBreakIterator();
63 Объявляет — const FStringView CleanStringView(CleanStringBuilder);
64 Вызывает BreakIterator->SetStringRef(CleanStringView)
66 Вызывает Output.Reserve(Output.Len() + CleanStringView.Len())
70 Объявляет — constexpr FAsciiSet CharsToRemove(" \t_-.");
71 Цикл — for (int32 PrevBreak = 0, NameBreak = BreakIterator->MoveToNext(); NameBreak != INDEX_NONE; NameBreak = BreakIterator->MoveToNext())
73   Объявляет — const TCHAR& Char = CleanStringView[PrevBreak];
74   Операция — PrevBreak++
77   Если (CharsToRemove.Contains(Char))
79     Переходит к следующей итерации — continue;
83   Вызывает Output.AppendChar(TChar<TCHAR>::ToUpper(Char))
85   Если (PrevBreak < CleanStringBuilder.Len())
87     Объявляет — FStringView Trimmed = MakeStringView(&CleanStringView[PrevBreak], NameBreak - PrevBreak);
88     Записывает в Trimmed значение FAsciiSet::TrimPrefixWith(Trimmed, CharsToRemove)
89     Записывает в Trimmed значение FAsciiSet::TrimSuffixWith(Trimmed, CharsToRemove)
91     Вызывает LowerCaseTo(Trimmed, Output)
94   Записывает в PrevBreak значение NameBreak
```

<a id="sym-1203334"></a>

## UE::String::UpperCaseTo

Source/Runtime/Core/Private/String/CaseConversion.cpp, строка 104 · function

```
void UE::String::UpperCaseTo(FAnsiStringView Input,FAnsiStringBuilderBase & Output)
```

Передаёт управление Private::UpperCaseTo с аргументами Input, Output. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает Private::UpperCaseTo(Input, Output)
```

<a id="sym-1203335"></a>

## UE::String::UpperCaseTo

Source/Runtime/Core/Private/String/CaseConversion.cpp, строка 109 · function

```
void UE::String::UpperCaseTo(FUtf8StringView Input,FUtf8StringBuilderBase & Output)
```

Передаёт управление Private::UpperCaseTo с аргументами Input, Output. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает Private::UpperCaseTo(Input, Output)
```

<a id="sym-1203336"></a>

## UE::String::UpperCaseTo

Source/Runtime/Core/Private/String/CaseConversion.cpp, строка 114 · function

```
void UE::String::UpperCaseTo(FWideStringView Input,FWideStringBuilderBase & Output)
```

Передаёт управление Private::UpperCaseTo с аргументами Input, Output. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает Private::UpperCaseTo(Input, Output)
```

<a id="sym-1203337"></a>

## UE::String::LowerCaseTo

Source/Runtime/Core/Private/String/CaseConversion.cpp, строка 119 · function

```
void UE::String::LowerCaseTo(FAnsiStringView Input,FAnsiStringBuilderBase & Output)
```

Передаёт управление Private::LowerCaseTo с аргументами Input, Output. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает Private::LowerCaseTo(Input, Output)
```

<a id="sym-1203338"></a>

## UE::String::LowerCaseTo

Source/Runtime/Core/Private/String/CaseConversion.cpp, строка 124 · function

```
void UE::String::LowerCaseTo(FUtf8StringView Input,FUtf8StringBuilderBase & Output)
```

Передаёт управление Private::LowerCaseTo с аргументами Input, Output. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает Private::LowerCaseTo(Input, Output)
```

<a id="sym-1203339"></a>

## UE::String::LowerCaseTo

Source/Runtime/Core/Private/String/CaseConversion.cpp, строка 129 · function

```
void UE::String::LowerCaseTo(FWideStringView Input,FWideStringBuilderBase & Output)
```

Передаёт управление Private::LowerCaseTo с аргументами Input, Output. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает Private::LowerCaseTo(Input, Output)
```

<a id="sym-1203340"></a>

## UE::String::PascalCaseTo

Source/Runtime/Core/Private/String/CaseConversion.cpp, строка 134 · function

```
void UE::String::PascalCaseTo(FStringView Input,FStringBuilderBase & Output)
```

Передаёт управление Private::PascalCaseTo с аргументами Input, Output. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает Private::PascalCaseTo(Input, Output)
```

<a id="sym-1203341"></a>

## UE::String::EscapeTo

Source/Runtime/Core/Private/String/Escape.cpp, строка 12 · function

```
void UE::String::EscapeTo(FStringView Input,FStringBuilderBase & Output)
```

AST · строки 12–56

```
14 Перебор — for (const TCHAR Char : Input)
16   Если (Char < 0x20)
18     Выбор ветви — switch (Char)
20       Ветка '\a'
20         Вызывает Output.Append(TEXT("\\a"))
20         Выходит из ближайшего цикла или switch — break;
21       Ветка '\b'
21         Вызывает Output.Append(TEXT("\\b"))
21         Выходит из ближайшего цикла или switch — break;
22       Ветка '\f'
22         Вызывает Output.Append(TEXT("\\f"))
22         Выходит из ближайшего цикла или switch — break;
23       Ветка '\n'
23         Вызывает Output.Append(TEXT("\\n"))
23         Выходит из ближайшего цикла или switch — break;
24       Ветка '\r'
24         Вызывает Output.Append(TEXT("\\r"))
24         Выходит из ближайшего цикла или switch — break;
25       Ветка '\t'
25         Вызывает Output.Append(TEXT("\\t"))
25         Выходит из ближайшего цикла или switch — break;
26       Ветка '\v'
26         Вызывает Output.Append(TEXT("\\v"))
26         Выходит из ближайшего цикла или switch — break;
27       Ветка default
28         Вызывает Output.Append(TEXT("\\x"))
29         Вызывает BytesToHexLower({uint8(Char)}, Output)
30         Выходит из ближайшего цикла или switch — break;
33   Иначе
33     Если (Char < 0x7f)
35       Выбор ветви — switch (Char)
37         Ветка '\"'
37           Вызывает Output.Append(TEXT("\\\""))
37           Выходит из ближайшего цикла или switch — break;
38         Ветка '\''
38           Вызывает Output.Append(TEXT("\\\'"))
38           Выходит из ближайшего цикла или switch — break;
39         Ветка '\\'
39           Вызывает Output.Append(TEXT("\\\\"))
39           Выходит из ближайшего цикла или switch — break;
40         Ветка default
41           Вызывает Output.AppendChar(Char)
42           Выходит из ближайшего цикла или switch — break;
45     Иначе
45       Если (Char < 0x80)
47         Вызывает Output.Append(TEXT("\\x"))
48         Вызывает BytesToHexLower({uint8(Char)}, Output)
50       Иначе
52         Вызывает Output.Append(TEXT("\\u"))
53         Вызывает BytesToHexLower({uint8(Char >> 8), uint8(Char)}, Output)
```

<a id="sym-1203342"></a>

## UE::String::QuoteEscapeTo

Source/Runtime/Core/Private/String/Escape.cpp, строка 58 · function

```
void UE::String::QuoteEscapeTo(FStringView Input,FStringBuilderBase & Output)
```

AST · строки 58–63

```
60 Вызывает Output.AppendChar(TEXT('\"'))
61 Вызывает EscapeTo(Input, Output)
62 Вызывает Output.AppendChar(TEXT('\"'))
```

<a id="sym-1203343"></a>

## UE::String::Private::FindFirst

Source/Runtime/Core/Private/String/Find.cpp, строка 23 · function

```
int32 UE::String::Private::FindFirst(TStringView<CharType> View,TStringView<CharType> Search,ESearchCase::Type SearchCase)
```

AST · строки 23–63

```
25 Если (Search.IsEmpty())
27   Возвращает 0
29 Объявляет — const int32 SearchLen = Search.Len();
30 Если (SearchLen == 1)
32   Возвращает String::FindFirstChar(View, Search[0], SearchCase)
34 Объявляет — const CharType* const SearchData = Search.GetData();
35 Объявляет — const CharType* const ViewBegin = View.GetData();
36 Объявляет — const int32 ViewLen = View.Len();
37 Если (ViewLen < SearchLen)
39   Возвращает INDEX_NONE
41 Объявляет — const CharType* const ViewEnd = ViewBegin + ViewLen - SearchLen;
42 Если (SearchCase == ESearchCase::CaseSensitive)
44   Цикл — for (const CharType* ViewIt = ViewBegin; ViewIt <= ViewEnd; ++ViewIt)
46     Если (TCString<CharType>::Strncmp(ViewIt, SearchData, SearchLen) == 0)
48       Возвращает int32(ViewIt - ViewBegin)
52 Иначе
54   Цикл — for (const CharType* ViewIt = ViewBegin; ViewIt <= ViewEnd; ++ViewIt)
56     Если (TCString<CharType>::Strnicmp(ViewIt, SearchData, SearchLen) == 0)
58       Возвращает int32(ViewIt - ViewBegin)
62 Возвращает INDEX_NONE
```

<a id="sym-1203344"></a>

## UE::String::Private::FindLast

Source/Runtime/Core/Private/String/Find.cpp, строка 66 · function

```
int32 UE::String::Private::FindLast(TStringView<CharType> View,TStringView<CharType> Search,ESearchCase::Type SearchCase)
```

AST · строки 66–106

```
68 Если (Search.IsEmpty())
70   Возвращает View.Len()
72 Объявляет — const int32 SearchLen = Search.Len();
73 Если (SearchLen == 1)
75   Возвращает String::FindLastChar(View, Search[0], SearchCase)
77 Объявляет — const CharType* const SearchData = Search.GetData();
78 Объявляет — const CharType* const ViewBegin = View.GetData();
79 Объявляет — const int32 ViewLen = View.Len();
80 Если (ViewLen < SearchLen)
82   Возвращает INDEX_NONE
84 Объявляет — const CharType* const ViewEnd = ViewBegin + ViewLen - SearchLen;
85 Если (SearchCase == ESearchCase::CaseSensitive)
87   Цикл — for (const CharType* ViewIt = ViewEnd; ViewIt >= ViewBegin; --ViewIt)
89     Если (TCString<CharType>::Strncmp(ViewIt, SearchData, SearchLen) == 0)
91       Возвращает int32(ViewIt - ViewBegin)
95 Иначе
97   Цикл — for (const CharType* ViewIt = ViewEnd; ViewIt >= ViewBegin; --ViewIt)
99     Если (TCString<CharType>::Strnicmp(ViewIt, SearchData, SearchLen) == 0)
101       Возвращает int32(ViewIt - ViewBegin)
105 Возвращает INDEX_NONE
```

<a id="sym-1203345"></a>

## UE::String::Private::FindFirstOfAny

Source/Runtime/Core/Private/String/Find.cpp, строка 109 · function

```
int32 UE::String::Private::FindFirstOfAny(TStringView<CharType> View,TConstArrayView<TStringView<CharType>> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

AST · строки 109–170

```
111 Выбор ветви — switch (Search.Num())
113   Ветка 0
114     Возвращает INDEX_NONE
115   Ветка 1
117     Объявляет — const int32 Index = String::FindFirst(View, Search[0], SearchCase);
118     Если (Index != INDEX_NONE && OutMatchIndex)
120       Записывает в *OutMatchIndex значение 0
122     Возвращает Index
124   Ветка default
125     Если (Algo::AllOf(Search, [](const TStringView<CharType>& Pattern) { return Pattern.Len() == 1; }))
127       Объявляет — TArray<CharType, TInlineAllocator<32>> SearchChars;
128       Вызывает SearchChars.Reserve(Search.Num())
129       Перебор — for (const TStringView<CharType>& Pattern : Search)
131         Вызывает SearchChars.Add(Pattern[0])
133       Возвращает String::FindFirstOfAnyChar(View, SearchChars, SearchCase, OutMatchIndex)
135     Выходит из ближайшего цикла или switch — break;
138 Объявляет — const CharType* const ViewBegin = View.GetData();
139 Объявляет — const int32 ViewLen = View.Len();
140 Если (ViewLen > 0)
142   Цикл — for (int32 ViewIndex = 0; ViewIndex != ViewLen; ++ViewIndex)
144     Объявляет — const TStringView<CharType> RemainingView(ViewBegin + ViewIndex, ViewLen - ViewIndex);
145     Объявляет — auto MatchPattern = [&RemainingView, SearchCase](const TStringView<CharType>& Pattern) { return RemainingView.StartsWith(Pattern, SearchCase); };
146     Если (const TStringView<CharType>* Match = Algo::FindByPredicate(Search, MatchPattern))
148       Если (OutMatchIndex)
150         Записывает в *OutMatchIndex значение UE_PTRDIFF_TO_INT32(Match - Search.GetData())
152       Возвращает ViewIndex
156 Иначе
159   Объявляет — auto MatchEmptyPattern = [](const TStringView<CharType>& Pattern) { return Pattern.IsEmpty(); };
160   Если (const TStringView<CharType>* Match = Algo::FindByPredicate(Search, MatchEmptyPattern))
162     Если (OutMatchIndex)
164       Записывает в *OutMatchIndex значение UE_PTRDIFF_TO_INT32(Match - Search.GetData())
164       Операция — ;
166     Возвращает 0
169 Возвращает INDEX_NONE
```

<a id="sym-1203346"></a>

## UE::String::Private::FindFirstOfAny::__anond868d8920102

Source/Runtime/Core/Private/String/Find.cpp, строка 125 · function

```
UE::String::Private::FindFirstOfAny::__anond868d8920102(const TStringView<CharType>& Pattern)
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — []
125 Возвращает Pattern.Len() == 1
```

<a id="sym-1203347"></a>

## UE::String::Private::FindFirstOfAny::__anond868d8920202

Source/Runtime/Core/Private/String/Find.cpp, строка 145 · function

```
UE::String::Private::FindFirstOfAny::__anond868d8920202(const TStringView<CharType>& Pattern)
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — [&RemainingView, SearchCase]
145 Возвращает RemainingView.StartsWith(Pattern, SearchCase)
```

<a id="sym-1203348"></a>

## UE::String::Private::FindFirstOfAny::__anond868d8920302

Source/Runtime/Core/Private/String/Find.cpp, строка 159 · function

```
UE::String::Private::FindFirstOfAny::__anond868d8920302(const TStringView<CharType>& Pattern)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Возвращает Pattern.IsEmpty()
```

<a id="sym-1203349"></a>

## UE::String::Private::FindLastOfAny

Source/Runtime/Core/Private/String/Find.cpp, строка 173 · function

```
int32 UE::String::Private::FindLastOfAny(TStringView<CharType> View,TConstArrayView<TStringView<CharType>> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

AST · строки 173–234

```
175 Выбор ветви — switch (Search.Num())
177   Ветка 0
178     Возвращает INDEX_NONE
179   Ветка 1
181     Объявляет — const int32 Index = String::FindLast(View, Search[0], SearchCase);
182     Если (Index != INDEX_NONE && OutMatchIndex)
184       Записывает в *OutMatchIndex значение 0
186     Возвращает Index
188   Ветка default
189     Если (Algo::AllOf(Search, [](const TStringView<CharType>& Pattern) { return Pattern.Len() == 1; }))
191       Объявляет — TArray<CharType, TInlineAllocator<32>> SearchChars;
192       Вызывает SearchChars.Reserve(Search.Num())
193       Перебор — for (const TStringView<CharType>& Pattern : Search)
195         Вызывает SearchChars.Add(Pattern[0])
197       Возвращает String::FindLastOfAnyChar(View, SearchChars, SearchCase, OutMatchIndex)
199     Выходит из ближайшего цикла или switch — break;
202 Объявляет — const CharType* const ViewBegin = View.GetData();
203 Объявляет — const int32 ViewLen = View.Len();
204 Если (ViewLen > 0)
206   Цикл — for (int32 ViewIndex = ViewLen; ViewIndex >= 0; --ViewIndex)
208     Объявляет — const TStringView<CharType> RemainingView(ViewBegin + ViewIndex, ViewLen - ViewIndex);
209     Объявляет — auto MatchPattern = [&RemainingView, SearchCase](const TStringView<CharType>& Pattern) { return RemainingView.StartsWith(Pattern, SearchCase); };
210     Если (const TStringView<CharType>* Match = Algo::FindByPredicate(Search, MatchPattern))
212       Если (OutMatchIndex)
214         Записывает в *OutMatchIndex значение UE_PTRDIFF_TO_INT32(Match - Search.GetData())
216       Возвращает ViewIndex
220 Иначе
223   Объявляет — auto MatchEmptyPattern = [](const TStringView<CharType>& Pattern) { return Pattern.IsEmpty(); };
224   Если (const TStringView<CharType>* Match = Algo::FindByPredicate(Search, MatchEmptyPattern))
226     Если (OutMatchIndex)
228       Записывает в *OutMatchIndex значение UE_PTRDIFF_TO_INT32(Match - Search.GetData())
228       Операция — ;
230     Возвращает 0
233 Возвращает INDEX_NONE
```

<a id="sym-1203350"></a>

## UE::String::Private::FindLastOfAny::__anond868d8920402

Source/Runtime/Core/Private/String/Find.cpp, строка 189 · function

```
UE::String::Private::FindLastOfAny::__anond868d8920402(const TStringView<CharType>& Pattern)
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — []
189 Возвращает Pattern.Len() == 1
```

<a id="sym-1203351"></a>

## UE::String::Private::FindLastOfAny::__anond868d8920502

Source/Runtime/Core/Private/String/Find.cpp, строка 209 · function

```
UE::String::Private::FindLastOfAny::__anond868d8920502(const TStringView<CharType>& Pattern)
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — [&RemainingView, SearchCase]
209 Возвращает RemainingView.StartsWith(Pattern, SearchCase)
```

<a id="sym-1203352"></a>

## UE::String::Private::FindLastOfAny::__anond868d8920602

Source/Runtime/Core/Private/String/Find.cpp, строка 223 · function

```
UE::String::Private::FindLastOfAny::__anond868d8920602(const TStringView<CharType>& Pattern)
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — []
223 Возвращает Pattern.IsEmpty()
```

<a id="sym-1203353"></a>

## UE::String::Private::FindFirstChar

Source/Runtime/Core/Private/String/Find.cpp, строка 237 · function

```
int32 UE::String::Private::FindFirstChar(TStringView<CharType> View,CharType Search,ESearchCase::Type SearchCase)
```

AST · строки 237–263

```
239 Объявляет — const CharType* const ViewBegin = View.GetData();
240 Объявляет — const CharType* const ViewEnd = ViewBegin + View.Len();
241 Если (SearchCase == ESearchCase::CaseSensitive)
243   Цикл — for (const CharType* ViewIt = ViewBegin; ViewIt < ViewEnd; ++ViewIt)
245     Если (*ViewIt == Search)
247       Возвращает int32(ViewIt - ViewBegin)
251 Иначе
253   Объявляет — const CharType SearchUpper = TChar<CharType>::ToUpper(Search);
254   Цикл — for (const CharType* ViewIt = ViewBegin; ViewIt < ViewEnd; ++ViewIt)
256     Если (TChar<CharType>::ToUpper(*ViewIt) == SearchUpper)
258       Возвращает int32(ViewIt - ViewBegin)
262 Возвращает INDEX_NONE
```

<a id="sym-1203354"></a>

## UE::String::Private::FindLastChar

Source/Runtime/Core/Private/String/Find.cpp, строка 266 · function

```
int32 UE::String::Private::FindLastChar(TStringView<CharType> View,CharType Search,ESearchCase::Type SearchCase)
```

AST · строки 266–296

```
268 Объявляет — const CharType* const ViewBegin = View.GetData();
269 Объявляет — const CharType* const ViewEnd = ViewBegin + View.Len();
270 Если (ViewEnd == ViewBegin)
272   Возвращает INDEX_NONE
274 Если (SearchCase == ESearchCase::CaseSensitive)
276   Цикл — for (const CharType* ViewIt = ViewEnd - 1; ViewIt >= ViewBegin; --ViewIt)
278     Если (*ViewIt == Search)
280       Возвращает int32(ViewIt - ViewBegin)
284 Иначе
286   Объявляет — const CharType SearchUpper = TChar<CharType>::ToUpper(Search);
287   Цикл — for (const CharType* ViewIt = ViewEnd - 1; ViewIt >= ViewBegin; --ViewIt)
289     Если (TChar<CharType>::ToUpper(*ViewIt) == SearchUpper)
291       Возвращает int32(ViewIt - ViewBegin)
295 Возвращает INDEX_NONE
```

<a id="sym-1203355"></a>

## UE::String::Private::FindFirstOfAnyChar

Source/Runtime/Core/Private/String/Find.cpp, строка 299 · function

```
int32 UE::String::Private::FindFirstOfAnyChar(TStringView<CharType> View,TConstArrayView<CharType> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

AST · строки 299–356

```
301 Выбор ветви — switch (Search.Num())
303   Ветка 0
304     Возвращает INDEX_NONE
305   Ветка 1
307     Объявляет — const int32 Index = String::FindFirstChar(View, Search[0], SearchCase);
308     Если (OutMatchIndex)
310       Записывает в *OutMatchIndex значение 0
312     Возвращает Index
314   Ветка default
315     Выходит из ближайшего цикла или switch — break;
318 Объявляет — const CharType* const ViewBegin = View.GetData();
319 Объявляет — const CharType* const ViewEnd = ViewBegin + View.Len();
320 Если (SearchCase == ESearchCase::CaseSensitive)
322   Цикл — for (const CharType* ViewIt = ViewBegin; ViewIt < ViewEnd; ++ViewIt)
324     Если (const CharType* Match = Algo::Find(Search, *ViewIt))
326       Если (OutMatchIndex)
328         Записывает в *OutMatchIndex значение UE_PTRDIFF_TO_INT32(Match - Search.GetData())
330       Возвращает int32(ViewIt - ViewBegin)
333   Возвращает INDEX_NONE
335 Иначе
337   Объявляет — TArray<CharType, TInlineAllocator<32>> SearchUpper;
338   Вызывает SearchUpper.Reserve(Search.Num())
339   Перебор — for (const CharType Pattern : Search)
341     Вызывает SearchUpper.Add(TChar<CharType>::ToUpper(Pattern))
343   Цикл — for (const CharType* ViewIt = ViewBegin; ViewIt < ViewEnd; ++ViewIt)
345     Если (const CharType* Match = Algo::Find(SearchUpper, TChar<CharType>::ToUpper(*ViewIt)))
347       Если (OutMatchIndex)
349         Записывает в *OutMatchIndex значение UE_PTRDIFF_TO_INT32(Match - SearchUpper.GetData())
351       Возвращает int32(ViewIt - ViewBegin)
354   Возвращает INDEX_NONE
```

<a id="sym-1203356"></a>

## UE::String::Private::FindLastOfAnyChar

Source/Runtime/Core/Private/String/Find.cpp, строка 359 · function

```
int32 UE::String::Private::FindLastOfAnyChar(TStringView<CharType> View,TConstArrayView<CharType> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

AST · строки 359–420

```
361 Выбор ветви — switch (Search.Num())
363   Ветка 0
364     Возвращает INDEX_NONE
365   Ветка 1
367     Объявляет — const int32 Index = String::FindLastChar(View, Search[0], SearchCase);
368     Если (OutMatchIndex)
370       Записывает в *OutMatchIndex значение 0
372     Возвращает Index
374   Ветка default
375     Выходит из ближайшего цикла или switch — break;
378 Объявляет — const CharType* const ViewBegin = View.GetData();
379 Объявляет — const CharType* const ViewEnd = ViewBegin + View.Len();
380 Если (ViewEnd == ViewBegin)
382   Возвращает INDEX_NONE
384 Если (SearchCase == ESearchCase::CaseSensitive)
386   Цикл — for (const CharType* ViewIt = ViewEnd - 1; ViewIt >= ViewBegin; --ViewIt)
388     Если (const CharType* Match = Algo::Find(Search, *ViewIt))
390       Если (OutMatchIndex)
392         Записывает в *OutMatchIndex значение UE_PTRDIFF_TO_INT32(Match - Search.GetData())
394       Возвращает int32(ViewIt - ViewBegin)
397   Возвращает INDEX_NONE
399 Иначе
401   Объявляет — TArray<CharType, TInlineAllocator<32>> SearchUpper;
402   Вызывает SearchUpper.Reserve(Search.Num())
403   Перебор — for (const CharType Pattern : Search)
405     Вызывает SearchUpper.Add(TChar<CharType>::ToUpper(Pattern))
407   Цикл — for (const CharType* ViewIt = ViewEnd - 1; ViewIt >= ViewBegin; --ViewIt)
409     Если (const CharType* Match = Algo::Find(SearchUpper, TChar<CharType>::ToUpper(*ViewIt)))
411       Если (OutMatchIndex)
413         Записывает в *OutMatchIndex значение UE_PTRDIFF_TO_INT32(Match - SearchUpper.GetData())
415       Возвращает int32(ViewIt - ViewBegin)
418   Возвращает INDEX_NONE
```

<a id="sym-1203357"></a>

## UE::String::FindFirst

Source/Runtime/Core/Private/String/Find.cpp, строка 427 · function

```
int32 UE::String::FindFirst(FUtf8StringView View,FUtf8StringView Search,ESearchCase::Type SearchCase)
```

Возвращает результат Private::FindFirst с аргументами View, Search, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает Private::FindFirst(View, Search, SearchCase)
```

<a id="sym-1203358"></a>

## UE::String::FindFirst

Source/Runtime/Core/Private/String/Find.cpp, строка 432 · function

```
int32 UE::String::FindFirst(FWideStringView View,FWideStringView Search,ESearchCase::Type SearchCase)
```

Возвращает результат Private::FindFirst с аргументами View, Search, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает Private::FindFirst(View, Search, SearchCase)
```

<a id="sym-1203359"></a>

## UE::String::FindLast

Source/Runtime/Core/Private/String/Find.cpp, строка 437 · function

```
int32 UE::String::FindLast(FUtf8StringView View,FUtf8StringView Search,ESearchCase::Type SearchCase)
```

Возвращает результат Private::FindLast с аргументами View, Search, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–440

```
439 Возвращает Private::FindLast(View, Search, SearchCase)
```

<a id="sym-1203360"></a>

## UE::String::FindLast

Source/Runtime/Core/Private/String/Find.cpp, строка 442 · function

```
int32 UE::String::FindLast(FWideStringView View,FWideStringView Search,ESearchCase::Type SearchCase)
```

Возвращает результат Private::FindLast с аргументами View, Search, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–445

```
444 Возвращает Private::FindLast(View, Search, SearchCase)
```

<a id="sym-1203361"></a>

## UE::String::FindFirstOfAny

Source/Runtime/Core/Private/String/Find.cpp, строка 447 · function

```
int32 UE::String::FindFirstOfAny(FAnsiStringView View,TConstArrayView<FAnsiStringView> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::FindFirstOfAny с аргументами View, Search, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает Private::FindFirstOfAny(View, Search, SearchCase, OutMatchIndex)
```

<a id="sym-1203362"></a>

## UE::String::FindFirstOfAny

Source/Runtime/Core/Private/String/Find.cpp, строка 452 · function

```
int32 UE::String::FindFirstOfAny(FUtf8StringView View,TConstArrayView<FUtf8StringView> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::FindFirstOfAny с аргументами View, Search, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает Private::FindFirstOfAny(View, Search, SearchCase, OutMatchIndex)
```

<a id="sym-1203363"></a>

## UE::String::FindFirstOfAny

Source/Runtime/Core/Private/String/Find.cpp, строка 457 · function

```
int32 UE::String::FindFirstOfAny(FWideStringView View,TConstArrayView<FWideStringView> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::FindFirstOfAny с аргументами View, Search, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–460

```
459 Возвращает Private::FindFirstOfAny(View, Search, SearchCase, OutMatchIndex)
```

<a id="sym-1203364"></a>

## UE::String::FindLastOfAny

Source/Runtime/Core/Private/String/Find.cpp, строка 462 · function

```
int32 UE::String::FindLastOfAny(FAnsiStringView View,TConstArrayView<FAnsiStringView> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::FindLastOfAny с аргументами View, Search, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–465

```
464 Возвращает Private::FindLastOfAny(View, Search, SearchCase, OutMatchIndex)
```

<a id="sym-1203365"></a>

## UE::String::FindLastOfAny

Source/Runtime/Core/Private/String/Find.cpp, строка 467 · function

```
int32 UE::String::FindLastOfAny(FUtf8StringView View,TConstArrayView<FUtf8StringView> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::FindLastOfAny с аргументами View, Search, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает Private::FindLastOfAny(View, Search, SearchCase, OutMatchIndex)
```

<a id="sym-1203366"></a>

## UE::String::FindLastOfAny

Source/Runtime/Core/Private/String/Find.cpp, строка 472 · function

```
int32 UE::String::FindLastOfAny(FWideStringView View,TConstArrayView<FWideStringView> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::FindLastOfAny с аргументами View, Search, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает Private::FindLastOfAny(View, Search, SearchCase, OutMatchIndex)
```

<a id="sym-1203367"></a>

## UE::String::FindFirstChar

Source/Runtime/Core/Private/String/Find.cpp, строка 477 · function

```
int32 UE::String::FindFirstChar(FUtf8StringView View,UTF8CHAR Search,ESearchCase::Type SearchCase)
```

Возвращает результат Private::FindFirstChar с аргументами View, Search, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает Private::FindFirstChar(View, Search, SearchCase)
```

<a id="sym-1203368"></a>

## UE::String::FindFirstChar

Source/Runtime/Core/Private/String/Find.cpp, строка 482 · function

```
int32 UE::String::FindFirstChar(FWideStringView View,WIDECHAR Search,ESearchCase::Type SearchCase)
```

Возвращает результат Private::FindFirstChar с аргументами View, Search, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает Private::FindFirstChar(View, Search, SearchCase)
```

<a id="sym-1203369"></a>

## UE::String::FindLastChar

Source/Runtime/Core/Private/String/Find.cpp, строка 487 · function

```
int32 UE::String::FindLastChar(FUtf8StringView View,UTF8CHAR Search,ESearchCase::Type SearchCase)
```

Возвращает результат Private::FindLastChar с аргументами View, Search, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–490

```
489 Возвращает Private::FindLastChar(View, Search, SearchCase)
```

<a id="sym-1203370"></a>

## UE::String::FindLastChar

Source/Runtime/Core/Private/String/Find.cpp, строка 492 · function

```
int32 UE::String::FindLastChar(FWideStringView View,WIDECHAR Search,ESearchCase::Type SearchCase)
```

Возвращает результат Private::FindLastChar с аргументами View, Search, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает Private::FindLastChar(View, Search, SearchCase)
```

<a id="sym-1203371"></a>

## UE::String::FindFirstOfAnyChar

Source/Runtime/Core/Private/String/Find.cpp, строка 497 · function

```
int32 UE::String::FindFirstOfAnyChar(FUtf8StringView View,std::initializer_list<UTF8CHAR> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

AST · строки 497–500

```
499 Возвращает Private::FindFirstOfAnyChar(View, MakeArrayView(Search), SearchCase, OutMatchIndex)
```

<a id="sym-1203372"></a>

## UE::String::FindFirstOfAnyChar

Source/Runtime/Core/Private/String/Find.cpp, строка 502 · function

```
int32 UE::String::FindFirstOfAnyChar(FUtf8StringView View,TConstArrayView<ANSICHAR> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

AST · строки 502–505

```
504 Возвращает Private::FindFirstOfAnyChar(View, MakeArrayView((const UTF8CHAR*)Search.GetData(), Search.Num()), SearchCase, OutMatchIndex)
```

<a id="sym-1203373"></a>

## UE::String::FindFirstOfAnyChar

Source/Runtime/Core/Private/String/Find.cpp, строка 507 · function

```
int32 UE::String::FindFirstOfAnyChar(FUtf8StringView View,TConstArrayView<UTF8CHAR> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::FindFirstOfAnyChar с аргументами View, Search, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает Private::FindFirstOfAnyChar(View, Search, SearchCase, OutMatchIndex)
```

<a id="sym-1203374"></a>

## UE::String::FindFirstOfAnyChar

Source/Runtime/Core/Private/String/Find.cpp, строка 512 · function

```
int32 UE::String::FindFirstOfAnyChar(FWideStringView View,TConstArrayView<WIDECHAR> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::FindFirstOfAnyChar с аргументами View, Search, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает Private::FindFirstOfAnyChar(View, Search, SearchCase, OutMatchIndex)
```

<a id="sym-1203375"></a>

## UE::String::FindLastOfAnyChar

Source/Runtime/Core/Private/String/Find.cpp, строка 517 · function

```
int32 UE::String::FindLastOfAnyChar(FUtf8StringView View,std::initializer_list<UTF8CHAR> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

AST · строки 517–520

```
519 Возвращает Private::FindLastOfAnyChar(View, MakeArrayView(Search), SearchCase, OutMatchIndex)
```

<a id="sym-1203376"></a>

## UE::String::FindLastOfAnyChar

Source/Runtime/Core/Private/String/Find.cpp, строка 522 · function

```
int32 UE::String::FindLastOfAnyChar(FUtf8StringView View,TConstArrayView<ANSICHAR> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

AST · строки 522–525

```
524 Возвращает Private::FindLastOfAnyChar(View, MakeArrayView((const UTF8CHAR*)Search.GetData(), Search.Num()), SearchCase, OutMatchIndex)
```

<a id="sym-1203377"></a>

## UE::String::FindLastOfAnyChar

Source/Runtime/Core/Private/String/Find.cpp, строка 527 · function

```
int32 UE::String::FindLastOfAnyChar(FUtf8StringView View,TConstArrayView<UTF8CHAR> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::FindLastOfAnyChar с аргументами View, Search, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает Private::FindLastOfAnyChar(View, Search, SearchCase, OutMatchIndex)
```

<a id="sym-1203378"></a>

## UE::String::FindLastOfAnyChar

Source/Runtime/Core/Private/String/Find.cpp, строка 532 · function

```
int32 UE::String::FindLastOfAnyChar(FWideStringView View,TConstArrayView<WIDECHAR> Search,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::FindLastOfAnyChar с аргументами View, Search, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–535

```
534 Возвращает Private::FindLastOfAnyChar(View, Search, SearchCase, OutMatchIndex)
```

<a id="sym-1203379"></a>

## UE::String::HexToBytesImpl

Source/Runtime/Core/Private/String/HexToBytes.cpp, строка 12 · function

```
int32 UE::String::HexToBytesImpl(TStringView<CharType> Hex,uint8 * const OutBytes)
```

AST · строки 12–28

```
14 Объявляет — const int32 HexCount = Hex.Len();
15 Объявляет — const CharType* HexPos = Hex.GetData();
16 Объявляет — const CharType* HexEnd = HexPos + HexCount;
17 Объявляет — uint8* OutPos = OutBytes;
18 Если (const bool bPadNibble = (HexCount % 2) == 1)
20   Записывает в *OutPos++ значение TCharToNibble(static_cast<TCHAR>(*HexPos++))
22 Цикл с условием — while (HexPos != HexEnd)
24   Объявляет — const uint8 HiNibble = uint8(TCharToNibble(static_cast<TCHAR>(*HexPos++)) << 4);
25   Записывает в *OutPos++ значение HiNibble | TCharToNibble(static_cast<TCHAR>(*HexPos++))
27 Возвращает static_cast<int32>(OutPos - OutBytes)
```

<a id="sym-1203380"></a>

## UE::String::HexToBytes

Source/Runtime/Core/Private/String/HexToBytes.cpp, строка 30 · function

```
int32 UE::String::HexToBytes(FWideStringView Hex,uint8 * OutBytes)
```

AST · строки 30–33

```
32 Возвращает HexToBytesImpl<WIDECHAR>(Hex, OutBytes)
```

<a id="sym-1203381"></a>

## UE::String::HexToBytes

Source/Runtime/Core/Private/String/HexToBytes.cpp, строка 35 · function

```
int32 UE::String::HexToBytes(FUtf8StringView Hex,uint8 * OutBytes)
```

AST · строки 35–38

```
37 Возвращает HexToBytesImpl<UTF8CHAR>(Hex, OutBytes)
```

<a id="sym-1203382"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 9 · function

```
void LexFromString(int8 & OutValue,const FStringView & InString)
```

AST · строки 9–13

```
11 Объявляет — TStringBuilder<64> Builder;
12 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203383"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 15 · function

```
void LexFromString(int16 & OutValue,const FStringView & InString)
```

AST · строки 15–19

```
17 Объявляет — TStringBuilder<64> Builder;
18 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203384"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 21 · function

```
void LexFromString(int32 & OutValue,const FStringView & InString)
```

AST · строки 21–25

```
23 Объявляет — TStringBuilder<64> Builder;
24 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203385"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 27 · function

```
void LexFromString(int64 & OutValue,const FStringView & InString)
```

AST · строки 27–31

```
29 Объявляет — TStringBuilder<64> Builder;
30 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203386"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 33 · function

```
void LexFromString(uint8 & OutValue,const FStringView & InString)
```

AST · строки 33–37

```
35 Объявляет — TStringBuilder<64> Builder;
36 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203387"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 39 · function

```
void LexFromString(uint16 & OutValue,const FStringView & InString)
```

AST · строки 39–43

```
41 Объявляет — TStringBuilder<64> Builder;
42 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203388"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 45 · function

```
void LexFromString(uint32 & OutValue,const FStringView & InString)
```

AST · строки 45–49

```
47 Объявляет — TStringBuilder<64> Builder;
48 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203389"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 51 · function

```
void LexFromString(uint64 & OutValue,const FStringView & InString)
```

AST · строки 51–55

```
53 Объявляет — TStringBuilder<64> Builder;
54 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203390"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 57 · function

```
void LexFromString(float & OutValue,const FStringView & InString)
```

AST · строки 57–61

```
59 Объявляет — TStringBuilder<64> Builder;
60 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203391"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 63 · function

```
void LexFromString(double & OutValue,const FStringView & InString)
```

AST · строки 63–67

```
65 Объявляет — TStringBuilder<64> Builder;
66 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203392"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 69 · function

```
void LexFromString(bool & OutValue,const FStringView & InString)
```

AST · строки 69–73

```
71 Объявляет — TStringBuilder<64> Builder;
72 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203393"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 75 · function

```
void LexFromString(int8 & OutValue,const FUtf8StringView & InString)
```

AST · строки 75–79

```
77 Объявляет — TUtf8StringBuilder<64> Builder;
78 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203394"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 81 · function

```
void LexFromString(int16 & OutValue,const FUtf8StringView & InString)
```

AST · строки 81–85

```
83 Объявляет — TUtf8StringBuilder<64> Builder;
84 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203395"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 87 · function

```
void LexFromString(int32 & OutValue,const FUtf8StringView & InString)
```

AST · строки 87–91

```
89 Объявляет — TUtf8StringBuilder<64> Builder;
90 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203396"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 93 · function

```
void LexFromString(int64 & OutValue,const FUtf8StringView & InString)
```

AST · строки 93–97

```
95 Объявляет — TUtf8StringBuilder<64> Builder;
96 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203397"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 99 · function

```
void LexFromString(uint8 & OutValue,const FUtf8StringView & InString)
```

AST · строки 99–103

```
101 Объявляет — TUtf8StringBuilder<64> Builder;
102 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203398"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 105 · function

```
void LexFromString(uint16 & OutValue,const FUtf8StringView & InString)
```

AST · строки 105–109

```
107 Объявляет — TUtf8StringBuilder<64> Builder;
108 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203399"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 111 · function

```
void LexFromString(uint32 & OutValue,const FUtf8StringView & InString)
```

AST · строки 111–115

```
113 Объявляет — TUtf8StringBuilder<64> Builder;
114 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203400"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 117 · function

```
void LexFromString(uint64 & OutValue,const FUtf8StringView & InString)
```

AST · строки 117–121

```
119 Объявляет — TUtf8StringBuilder<64> Builder;
120 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203401"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 123 · function

```
void LexFromString(float & OutValue,const FUtf8StringView & InString)
```

AST · строки 123–127

```
125 Объявляет — TUtf8StringBuilder<64> Builder;
126 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203402"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 129 · function

```
void LexFromString(double & OutValue,const FUtf8StringView & InString)
```

AST · строки 129–133

```
131 Объявляет — TUtf8StringBuilder<64> Builder;
132 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203403"></a>

## LexFromString

Source/Runtime/Core/Private/String/LexFromString.cpp, строка 135 · function

```
void LexFromString(bool & OutValue,const FUtf8StringView & InString)
```

AST · строки 135–139

```
137 Объявляет — TUtf8StringBuilder<64> Builder;
138 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1203404"></a>

## UE::String::FromHostLineEndings

Source/Runtime/Core/Private/String/LineEndings.cpp, строка 11 · function

```
FString UE::String::FromHostLineEndings(const FString & InString)
```

AST · строки 11–16

```
13 Объявляет — FString New = InString;
14 Вызывает FromHostLineEndingsInline(New)
15 Возвращает New
```

<a id="sym-1203405"></a>

## UE::String::FromHostLineEndings

Source/Runtime/Core/Private/String/LineEndings.cpp, строка 18 · function

```
FString UE::String::FromHostLineEndings(FString && InString)
```

AST · строки 18–22

```
20 Вызывает FromHostLineEndingsInline(InString)
21 Возвращает MoveTemp(InString)
```

<a id="sym-1203406"></a>

## UE::String::FromHostLineEndingsInline

Source/Runtime/Core/Private/String/LineEndings.cpp, строка 24 · function

```
void UE::String::FromHostLineEndingsInline(FString & InString)
```

AST · строки 24–28

```
26 Вызывает InString.ReplaceInline(TEXT("\r\n"), TEXT("\n"))
27 Вызывает InString.ReplaceInline(TEXT("\r"), TEXT("\n"))
```

<a id="sym-1203407"></a>

## UE::String::ToHostLineEndings

Source/Runtime/Core/Private/String/LineEndings.cpp, строка 30 · function

```
FString UE::String::ToHostLineEndings(const FString & InString)
```

AST · строки 30–35

```
32 Объявляет — FString New = InString;
33 Вызывает ToHostLineEndingsInline(New)
34 Возвращает New
```

<a id="sym-1203408"></a>

## UE::String::ToHostLineEndings

Source/Runtime/Core/Private/String/LineEndings.cpp, строка 37 · function

```
FString UE::String::ToHostLineEndings(FString && InString)
```

AST · строки 37–41

```
39 Вызывает ToHostLineEndingsInline(InString)
40 Возвращает MoveTemp(InString)
```

<a id="sym-1203409"></a>

## UE::String::ToHostLineEndingsInline

Source/Runtime/Core/Private/String/LineEndings.cpp, строка 43 · function

```
void UE::String::ToHostLineEndingsInline(FString & InString)
```

AST · строки 43–51

```
45 Вызывает FromHostLineEndingsInline(InString)
47 Если (TCString<TCHAR>::Strcmp(TEXT("\n"), LINE_TERMINATOR) != 0)
49   Вызывает InString.ReplaceInline(TEXT("\n"), LINE_TERMINATOR)
```

<a id="sym-1203410"></a>

## UE::String::Private::IsNumeric

Source/Runtime/Core/Private/String/Numeric.cpp, строка 10 · function

```
bool UE::String::Private::IsNumeric(TStringView<CharType> View)
```

AST · строки 10–46

```
12 Если (View.IsEmpty())
14   Возвращает false
17 Объявляет — const CharType* CurPtr = View.GetData();
18 Объявляет — const CharType* EndPtr = CurPtr + View.Len();
20 Если (*CurPtr == '-' || *CurPtr == '+')
22   Операция — ++CurPtr
25 Объявляет — bool bHasDot = false;
26 Цикл с условием — while (CurPtr < EndPtr)
28   Если (*CurPtr == '.')
30     Если (bHasDot)
32       Возвращает false
35     Записывает в bHasDot значение true
37   Иначе
37     Если (!TChar<CharType>::IsDigit(*CurPtr))
39       Возвращает false
42   Операция — ++CurPtr
45 Возвращает true
```

<a id="sym-1203411"></a>

## UE::String::Private::IsNumericOnlyDigits

Source/Runtime/Core/Private/String/Numeric.cpp, строка 49 · function

```
bool UE::String::Private::IsNumericOnlyDigits(TStringView<CharType> View)
```

AST · строки 49–70

```
51 Если (View.IsEmpty())
53   Возвращает false
56 Объявляет — const CharType* CurPtr = View.GetData();
57 Объявляет — const CharType* EndPtr = CurPtr + View.Len();
59 Цикл с условием — while (CurPtr < EndPtr)
61   Если (!TChar<CharType>::IsDigit(*CurPtr))
63     Возвращает false
66   Операция — ++CurPtr
69 Возвращает true
```

<a id="sym-1203412"></a>

## UE::String::IsNumeric

Source/Runtime/Core/Private/String/Numeric.cpp, строка 77 · function

```
bool UE::String::IsNumeric(FWideStringView View)
```

Возвращает результат Private::IsNumeric с аргументами View. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает Private::IsNumeric(View)
```

<a id="sym-1203413"></a>

## UE::String::IsNumeric

Source/Runtime/Core/Private/String/Numeric.cpp, строка 82 · function

```
bool UE::String::IsNumeric(FUtf8StringView View)
```

Возвращает результат Private::IsNumeric с аргументами View. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Private::IsNumeric(View)
```

<a id="sym-1203414"></a>

## UE::String::IsNumericOnlyDigits

Source/Runtime/Core/Private/String/Numeric.cpp, строка 87 · function

```
bool UE::String::IsNumericOnlyDigits(FWideStringView View)
```

Возвращает результат Private::IsNumericOnlyDigits с аргументами View. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает Private::IsNumericOnlyDigits(View)
```

<a id="sym-1203415"></a>

## UE::String::IsNumericOnlyDigits

Source/Runtime/Core/Private/String/Numeric.cpp, строка 92 · function

```
bool UE::String::IsNumericOnlyDigits(FUtf8StringView View)
```

Возвращает результат Private::IsNumericOnlyDigits с аргументами View. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает Private::IsNumericOnlyDigits(View)
```

<a id="sym-1203416"></a>

## UE::String::ParseLinesImpl

Source/Runtime/Core/Private/String/ParseLines.cpp, строка 11 · function

```
void UE::String::ParseLinesImpl(const TStringView<CharType> View,const TFunctionRef<void (TStringView<CharType>)> Visitor,const EParseLinesOptions Options)
```

AST · строки 11–52

```
16 Объявляет — const CharType* ViewIt = View.GetData();
17 Объявляет — const CharType* ViewEnd = ViewIt + View.Len();
18 Тело цикла — do
20   Объявляет — const CharType* LineStart = ViewIt;
21   Объявляет — const CharType* LineEnd = ViewEnd;
22   Цикл — for (; ViewIt != ViewEnd; ++ViewIt)
24     Объявляет — const CharType CurrentChar = *ViewIt;
25     Если (CurrentChar == CharType('\n'))
27       Записывает в LineEnd значение ViewIt++
28       Выходит из ближайшего цикла или switch — break;
30     Если (CurrentChar == CharType('\r'))
32       Записывает в LineEnd значение ViewIt++
33       Если (ViewIt != ViewEnd && *ViewIt == CharType('\n'))
35         Операция — ++ViewIt
37       Выходит из ближайшего цикла или switch — break;
41   Объявляет — TStringView<CharType> Line(LineStart, UE_PTRDIFF_TO_INT32(LineEnd - LineStart));
42   Если (EnumHasAnyFlags(Options, EParseLinesOptions::Trim))
44     Записывает в Line значение Line.TrimStartAndEnd()
46   Если (!EnumHasAnyFlags(Options, EParseLinesOptions::SkipEmpty) || !Line.IsEmpty())
48     Вызывает Visitor(Line)
18 Условие продолжения — (ViewIt != ViewEnd)
```

<a id="sym-1203417"></a>

## UE::String::ParseLines

Source/Runtime/Core/Private/String/ParseLines.cpp, строка 54 · function

```
void UE::String::ParseLines(FWideStringView View,TFunctionRef<void (FWideStringView)> Visitor,EParseLinesOptions Options)
```

Возвращает результат ParseLinesImpl с аргументами View, Visitor, Options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–60

```
59 Возвращает ParseLinesImpl(View, Visitor, Options)
```

<a id="sym-1203418"></a>

## UE::String::ParseLines

Source/Runtime/Core/Private/String/ParseLines.cpp, строка 62 · function

```
void UE::String::ParseLines(FUtf8StringView View,TFunctionRef<void (FUtf8StringView)> Visitor,EParseLinesOptions Options)
```

Возвращает результат ParseLinesImpl с аргументами View, Visitor, Options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–68

```
67 Возвращает ParseLinesImpl(View, Visitor, Options)
```

<a id="sym-1203419"></a>

## UE::String::Private::ParseTokensVisitToken

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 23 · function

```
void UE::String::Private::ParseTokensVisitToken(const TFunctionRef<void (TStringView<CharType>)> & Visitor,const EParseTokensOptions Options,TStringView<CharType> Token)
```

AST · строки 23–36

```
28 Если (EnumHasAnyFlags(Options, EParseTokensOptions::Trim))
30   Записывает в Token значение Token.TrimStartAndEnd()
32 Если (!EnumHasAnyFlags(Options, EParseTokensOptions::SkipEmpty) || !Token.IsEmpty())
34   Вызывает Visitor(Token)
```

<a id="sym-1203420"></a>

## UE::String::Private::ParseTokens1Delim1Char

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 40 · function

```
void UE::String::Private::ParseTokens1Delim1Char(const TStringView<CharType> View,const CharType Delimiter,const TFunctionRef<void (TStringView<CharType>)> Visitor,const EParseTokensOptions Options)
```

AST · строки 40–87

```
46 Объявляет — const CharType* ViewIt = View.GetData();
47 Объявляет — const CharType* const ViewEnd = ViewIt + View.Len();
48 Объявляет — const CharType* NextToken = ViewIt;
50 Если (EnumHasAnyFlags(Options, EParseTokensOptions::IgnoreCase))
52   Объявляет — const CharType LowerDelimiter = TChar<CharType>::ToLower(Delimiter);
53   Цикл — for (;;)
55     Если (ViewIt == ViewEnd)
57       Выходит из ближайшего цикла или switch — break;
59     Если (TChar<CharType>::ToLower(*ViewIt) != LowerDelimiter)
61       Операция — ++ViewIt
62       Переходит к следующей итерации — continue;
64     Вызывает ParseTokensVisitToken(Visitor, Options, TStringView<CharType>(NextToken, UE_PTRDIFF_TO_INT32(ViewIt - NextToken)))
65     Записывает в NextToken значение ++ViewIt
68 Иначе
70   Цикл — for (;;)
72     Если (ViewIt == ViewEnd)
74       Выходит из ближайшего цикла или switch — break;
76     Если (*ViewIt != Delimiter)
78       Операция — ++ViewIt
79       Переходит к следующей итерации — continue;
81     Вызывает ParseTokensVisitToken(Visitor, Options, TStringView<CharType>(NextToken, UE_PTRDIFF_TO_INT32(ViewIt - NextToken)))
82     Записывает в NextToken значение ++ViewIt
86 Вызывает ParseTokensVisitToken(Visitor, Options, TStringView<CharType>(NextToken, UE_PTRDIFF_TO_INT32(ViewIt - NextToken)))
```

<a id="sym-1203421"></a>

## UE::String::Private::ParseTokensNDelim1CharBasicLatin

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 91 · function

```
void UE::String::Private::ParseTokensNDelim1CharBasicLatin(const TStringView<CharType> View,const TConstArrayView<CharType> Delimiters,const TFunctionRef<void (TStringView<CharType>)> Visitor,const EParseTokensOptions Options)
```

AST · строки 91–135

```
97 Объявляет — TBitArray<> DelimiterMask(false, 128);
98 Если (EnumHasAnyFlags(Options, EParseTokensOptions::IgnoreCase))
100   Перебор — for (CharType Delimiter : Delimiters)
102     Записывает в DelimiterMask[TChar<CharType>::ToUnsigned(TChar<CharType>::ToLower(Delimiter))] значение true
103     Записывает в DelimiterMask[TChar<CharType>::ToUnsigned(TChar<CharType>::ToUpper(Delimiter))] значение true
106 Иначе
108   Перебор — for (CharType Delimiter : Delimiters)
110     Записывает в DelimiterMask[TChar<CharType>::ToUnsigned(Delimiter)] значение true
114 Объявляет — const CharType* ViewIt = View.GetData();
115 Объявляет — const CharType* const ViewEnd = ViewIt + View.Len();
116 Объявляет — const CharType* NextToken = ViewIt;
118 Цикл — for (;;)
120   Если (ViewIt == ViewEnd)
122     Выходит из ближайшего цикла или switch — break;
124   Объявляет — const uint32 CodePoint = *ViewIt;
125   Если (CodePoint >= 128 || !DelimiterMask[CodePoint])
127     Операция — ++ViewIt
128     Переходит к следующей итерации — continue;
130   Вызывает ParseTokensVisitToken(Visitor, Options, TStringView<CharType>(NextToken, UE_PTRDIFF_TO_INT32(ViewIt - NextToken)))
131   Записывает в NextToken значение ++ViewIt
134 Вызывает ParseTokensVisitToken(Visitor, Options, TStringView<CharType>(NextToken, UE_PTRDIFF_TO_INT32(ViewIt - NextToken)))
```

<a id="sym-1203422"></a>

## UE::String::Private::ParseTokensNDelim1Char

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 139 · function

```
void UE::String::Private::ParseTokensNDelim1Char(const TStringView<CharType> View,const TConstArrayView<CharType> Delimiters,TFunctionRef<void (TStringView<CharType>)> Visitor,const EParseTokensOptions Options)
```

AST · строки 139–192

```
145 Если (Algo::AllOf(Delimiters, [](CharType Delimiter) { return Delimiter < 128; }))
147   Возвращает ParseTokensNDelim1CharBasicLatin(View, Delimiters, MoveTemp(Visitor), Options)
150 Объявляет — const CharType* ViewIt = View.GetData();
151 Объявляет — const CharType* const ViewEnd = ViewIt + View.Len();
152 Объявляет — const CharType* NextToken = ViewIt;
154 Если (EnumHasAnyFlags(Options, EParseTokensOptions::IgnoreCase))
156   Объявляет — TArray<CharType, TInlineAllocator<16>> LowerDelimiters;
157   Вызывает Algo::Transform(Delimiters, LowerDelimiters, TChar<CharType>::ToLower)
158   Цикл — for (;;)
160     Если (ViewIt == ViewEnd)
162       Выходит из ближайшего цикла или switch — break;
164     Если (!Algo::Find(Delimiters, TChar<CharType>::ToLower(*ViewIt)))
166       Операция — ++ViewIt
167       Переходит к следующей итерации — continue;
169     Вызывает ParseTokensVisitToken(Visitor, Options, TStringView<CharType>(NextToken, UE_PTRDIFF_TO_INT32(ViewIt - NextToken)))
170     Записывает в NextToken значение ++ViewIt
173 Иначе
175   Цикл — for (;;)
177     Если (ViewIt == ViewEnd)
179       Выходит из ближайшего цикла или switch — break;
181     Если (!Algo::Find(Delimiters, *ViewIt))
183       Операция — ++ViewIt
184       Переходит к следующей итерации — continue;
186     Вызывает ParseTokensVisitToken(Visitor, Options, TStringView<CharType>(NextToken, UE_PTRDIFF_TO_INT32(ViewIt - NextToken)))
187     Записывает в NextToken значение ++ViewIt
191 Вызывает ParseTokensVisitToken(Visitor, Options, TStringView<CharType>(NextToken, UE_PTRDIFF_TO_INT32(ViewIt - NextToken)))
```

<a id="sym-1203423"></a>

## UE::String::Private::ParseTokensNDelim1Char::__anonff2c8ee00102

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 145 · function

```
UE::String::Private::ParseTokensNDelim1Char::__anonff2c8ee00102(CharType Delimiter)
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — []
145 Возвращает Delimiter < 128
```

<a id="sym-1203424"></a>

## UE::String::Private::ParseTokensNDelimNChar

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 196 · function

```
void UE::String::Private::ParseTokensNDelimNChar(const TStringView<CharType> View,const TConstArrayView<TStringView<CharType>> Delimiters,const TFunctionRef<void (TStringView<CharType>)> Visitor,const EParseTokensOptions Options)
```

AST · строки 196–227

```
206 Объявляет — const int32 ViewLen = View.Len();
207 Объявляет — int32 NextTokenIndex = 0;
209 Объявляет — const ESearchCase::Type SearchCase = EnumHasAnyFlags(Options, EParseTokensOptions::IgnoreCase) ? ESearchCase::IgnoreCase : ESearchCase::CaseSensitive;
210 Цикл — for (int32 ViewIndex = 0; ViewIndex != ViewLen;)
212   Объявляет — const TStringView<CharType> RemainingView(View.GetData() + ViewIndex, ViewLen - ViewIndex);
213   Объявляет — auto MatchDelimiter = [RemainingView, SearchCase](TStringView<CharType> Delimiter) { return RemainingView.StartsWith(Delimiter, SearchCase); };
214   Если (const TStringView<CharType>* Delimiter = Algo::FindByPredicate(Delimiters, MatchDelimiter))
216     Вызывает ParseTokensVisitToken(Visitor, Options, TStringView<CharType>(View.GetData() + NextTokenIndex, ViewIndex - NextTokenIndex))
217     Обновляет ViewIndex операцией += с Delimiter->Len()
218     Записывает в NextTokenIndex значение ViewIndex
220   Иначе
222     Операция — ++ViewIndex
226 Вызывает ParseTokensVisitToken(Visitor, Options, TStringView<CharType>(View.GetData() + NextTokenIndex, ViewLen - NextTokenIndex))
```

<a id="sym-1203425"></a>

## UE::String::Private::ParseTokensNDelimNChar::__anonff2c8ee00202

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 213 · function

```
UE::String::Private::ParseTokensNDelimNChar::__anonff2c8ee00202(TStringView<CharType> Delimiter)
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — [RemainingView, SearchCase]
213 Возвращает RemainingView.StartsWith(Delimiter, SearchCase)
```

<a id="sym-1203426"></a>

## UE::String::Private::ParseTokensMultiple

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 230 · function

```
void UE::String::Private::ParseTokensMultiple(const TStringView<CharType> View,const TConstArrayView<TStringView<CharType>> Delimiters,TFunctionRef<void (TStringView<CharType>)> Visitor,const EParseTokensOptions Options)
```

AST · строки 230–263

```
236 Вызывает check(Algo::NoneOf(Delimiters, &TStringView<CharType>::IsEmpty))
237 Выбор ветви — switch (Delimiters.Num())
239   Ветка 0
240     Возвращает ParseTokensVisitToken(Visitor, Options, View)
241   Ветка 1
242     Если (Delimiters[0].Len() == 1)
244       Возвращает ParseTokens1Delim1Char(View, Delimiters[0][0], MoveTemp(Visitor), Options)
246     Возвращает ParseTokensNDelimNChar(View, Delimiters, MoveTemp(Visitor), Options)
247   Ветка default
248     Если (Algo::AllOf(Delimiters, [](const TStringView<CharType>& Delimiter) { return Delimiter.Len() == 1; }))
250       Объявляет — TArray<CharType, TInlineAllocator<32>> DelimiterChars;
251       Вызывает DelimiterChars.Reserve(Delimiters.Num())
252       Перебор — for (const TStringView<CharType>& Delimiter : Delimiters)
254         Вызывает DelimiterChars.Add(Delimiter[0])
256       Возвращает ParseTokensNDelim1Char<CharType>(View, DelimiterChars, MoveTemp(Visitor), Options)
258     Иначе
260       Возвращает ParseTokensNDelimNChar(View, Delimiters, MoveTemp(Visitor), Options)
```

<a id="sym-1203427"></a>

## UE::String::Private::ParseTokensMultiple::__anonff2c8ee00302

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 248 · function

```
UE::String::Private::ParseTokensMultiple::__anonff2c8ee00302(const TStringView<CharType>& Delimiter)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — []
248 Возвращает Delimiter.Len() == 1
```

<a id="sym-1203428"></a>

## UE::String::Private::ParseTokensMultiple

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 266 · function

```
void UE::String::Private::ParseTokensMultiple(const TStringView<CharType> View,const TConstArrayView<CharType> Delimiters,TFunctionRef<void (TStringView<CharType>)> Visitor,const EParseTokensOptions Options)
```

AST · строки 266–281

```
272 Выбор ветви — switch (Delimiters.Num())
274   Ветка 0
275     Возвращает ParseTokensVisitToken(Visitor, Options, View)
276   Ветка 1
277     Возвращает ParseTokens1Delim1Char(View, Delimiters[0], MoveTemp(Visitor), Options)
278   Ветка default
279     Возвращает ParseTokensNDelim1Char(View, Delimiters, MoveTemp(Visitor), Options)
```

<a id="sym-1203429"></a>

## UE::String::Private::ParseTokens

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 284 · function

```
void UE::String::Private::ParseTokens(const TStringView<CharType> View,const TStringView<CharType> Delimiter,TFunctionRef<void (TStringView<CharType>)> Visitor,const EParseTokensOptions Options)
```

AST · строки 284–295

```
290 Если (Delimiter.Len() == 1)
292   Возвращает ParseTokens1Delim1Char(View, Delimiter[0], MoveTemp(Visitor), Options)
294 Возвращает ParseTokensNDelimNChar(View, MakeArrayView(&Delimiter, 1), MoveTemp(Visitor), Options)
```

<a id="sym-1203430"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 302 · function

```
void UE::String::ParseTokens(const FAnsiStringView View,const ANSICHAR Delimiter,TFunctionRef<void (FAnsiStringView)> Visitor,const EParseTokensOptions Options)
```

AST · строки 302–305

```
304 Вызывает Private::ParseTokens1Delim1Char(View, Delimiter, MoveTemp(Visitor), Options)
```

<a id="sym-1203431"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 307 · function

```
void UE::String::ParseTokens(const FWideStringView View,const WIDECHAR Delimiter,TFunctionRef<void (FWideStringView)> Visitor,const EParseTokensOptions Options)
```

AST · строки 307–310

```
309 Вызывает Private::ParseTokens1Delim1Char(View, Delimiter, MoveTemp(Visitor), Options)
```

<a id="sym-1203432"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 312 · function

```
void UE::String::ParseTokens(const FUtf8StringView View,const UTF8CHAR Delimiter,TFunctionRef<void (FUtf8StringView)> Visitor,const EParseTokensOptions Options)
```

AST · строки 312–315

```
314 Вызывает Private::ParseTokens1Delim1Char(View, Delimiter, MoveTemp(Visitor), Options)
```

<a id="sym-1203433"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 317 · function

```
void UE::String::ParseTokens(const FAnsiStringView View,const FAnsiStringView Delimiter,TFunctionRef<void (FAnsiStringView)> Visitor,const EParseTokensOptions Options)
```

AST · строки 317–320

```
319 Вызывает Private::ParseTokens(View, Delimiter, MoveTemp(Visitor), Options)
```

<a id="sym-1203434"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 322 · function

```
void UE::String::ParseTokens(const FWideStringView View,const FWideStringView Delimiter,TFunctionRef<void (FWideStringView)> Visitor,const EParseTokensOptions Options)
```

AST · строки 322–325

```
324 Вызывает Private::ParseTokens(View, Delimiter, MoveTemp(Visitor), Options)
```

<a id="sym-1203435"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 327 · function

```
void UE::String::ParseTokens(const FUtf8StringView View,const FUtf8StringView Delimiter,TFunctionRef<void (FUtf8StringView)> Visitor,const EParseTokensOptions Options)
```

AST · строки 327–330

```
329 Вызывает Private::ParseTokens(View, Delimiter, MoveTemp(Visitor), Options)
```

<a id="sym-1203436"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 332 · function

```
void UE::String::ParseTokensMultiple(const FAnsiStringView View,const TConstArrayView<ANSICHAR> Delimiters,TFunctionRef<void (FAnsiStringView)> Visitor,const EParseTokensOptions Options)
```

AST · строки 332–335

```
334 Вызывает Private::ParseTokensMultiple(View, Delimiters, MoveTemp(Visitor), Options)
```

<a id="sym-1203437"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 337 · function

```
void UE::String::ParseTokensMultiple(const FWideStringView View,const TConstArrayView<WIDECHAR> Delimiters,TFunctionRef<void (FWideStringView)> Visitor,const EParseTokensOptions Options)
```

AST · строки 337–340

```
339 Вызывает Private::ParseTokensMultiple(View, Delimiters, MoveTemp(Visitor), Options)
```

<a id="sym-1203438"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 342 · function

```
void UE::String::ParseTokensMultiple(const FUtf8StringView View,const TConstArrayView<UTF8CHAR> Delimiters,TFunctionRef<void (FUtf8StringView)> Visitor,const EParseTokensOptions Options)
```

AST · строки 342–345

```
344 Вызывает Private::ParseTokensMultiple(View, Delimiters, MoveTemp(Visitor), Options)
```

<a id="sym-1203439"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 347 · function

```
void UE::String::ParseTokensMultiple(const FAnsiStringView View,const TConstArrayView<FAnsiStringView> Delimiters,TFunctionRef<void (FAnsiStringView)> Visitor,const EParseTokensOptions Options)
```

AST · строки 347–350

```
349 Вызывает Private::ParseTokensMultiple(View, Delimiters, MoveTemp(Visitor), Options)
```

<a id="sym-1203440"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 352 · function

```
void UE::String::ParseTokensMultiple(const FWideStringView View,const TConstArrayView<FWideStringView> Delimiters,TFunctionRef<void (FWideStringView)> Visitor,const EParseTokensOptions Options)
```

AST · строки 352–355

```
354 Вызывает Private::ParseTokensMultiple(View, Delimiters, MoveTemp(Visitor), Options)
```

<a id="sym-1203441"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Private/String/ParseTokens.cpp, строка 357 · function

```
void UE::String::ParseTokensMultiple(const FUtf8StringView View,const TConstArrayView<FUtf8StringView> Delimiters,TFunctionRef<void (FUtf8StringView)> Visitor,const EParseTokensOptions Options)
```

AST · строки 357–360

```
359 Вызывает Private::ParseTokensMultiple(View, Delimiters, MoveTemp(Visitor), Options)
```

<a id="sym-1203442"></a>

## UE::String::Private::SplitOnIndex

Source/Runtime/Core/Private/String/Split.cpp, строка 12 · function

```
bool UE::String::Private::SplitOnIndex(TStringView<CharType> View,int32 Index,int32 Size,TStringView<CharType> & OutLeft,TStringView<CharType> & OutRight)
```

AST · строки 12–21

```
14 Если (Index == INDEX_NONE)
16   Возвращает false
18 Записывает в OutLeft значение View.Left(Index)
19 Записывает в OutRight значение View.RightChop(Index + Size)
20 Возвращает true
```

<a id="sym-1203443"></a>

## UE::String::Private::SplitFirst

Source/Runtime/Core/Private/String/Split.cpp, строка 24 · function

```
bool UE::String::Private::SplitFirst(TStringView<CharType> View,TStringView<CharType> Search,TStringView<CharType> & OutLeft,TStringView<CharType> & OutRight,ESearchCase::Type SearchCase)
```

AST · строки 24–27

```
26 Возвращает SplitOnIndex(View, String::FindFirst(View, Search, SearchCase), Search.Len(), OutLeft, OutRight)
```

<a id="sym-1203444"></a>

## UE::String::Private::SplitLast

Source/Runtime/Core/Private/String/Split.cpp, строка 30 · function

```
bool UE::String::Private::SplitLast(TStringView<CharType> View,TStringView<CharType> Search,TStringView<CharType> & OutLeft,TStringView<CharType> & OutRight,ESearchCase::Type SearchCase)
```

AST · строки 30–33

```
32 Возвращает SplitOnIndex(View, String::FindLast(View, Search, SearchCase), Search.Len(), OutLeft, OutRight)
```

<a id="sym-1203445"></a>

## UE::String::Private::SplitFirstOfAny

Source/Runtime/Core/Private/String/Split.cpp, строка 36 · function

```
bool UE::String::Private::SplitFirstOfAny(TStringView<CharType> View,TConstArrayView<TStringView<CharType>> Search,TStringView<CharType> & OutLeft,TStringView<CharType> & OutRight,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

AST · строки 36–46

```
38 Объявляет — int32 MatchIndex = INDEX_NONE;
39 Объявляет — int32 ViewIndex = String::FindFirstOfAny(View, Search, SearchCase, &MatchIndex);
40 Объявляет — int32 MatchSize = MatchIndex != INDEX_NONE ? Search[MatchIndex].Len() : 0;
41 Если (MatchIndex != INDEX_NONE && OutMatchIndex)
43   Записывает в *OutMatchIndex значение MatchIndex
45 Возвращает SplitOnIndex(View, ViewIndex, MatchSize, OutLeft, OutRight)
```

<a id="sym-1203446"></a>

## UE::String::Private::SplitLastOfAny

Source/Runtime/Core/Private/String/Split.cpp, строка 49 · function

```
bool UE::String::Private::SplitLastOfAny(TStringView<CharType> View,TConstArrayView<TStringView<CharType>> Search,TStringView<CharType> & OutLeft,TStringView<CharType> & OutRight,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

AST · строки 49–59

```
51 Объявляет — int32 MatchIndex = INDEX_NONE;
52 Объявляет — int32 ViewIndex = String::FindLastOfAny(View, Search, SearchCase, &MatchIndex);
53 Объявляет — int32 MatchSize = MatchIndex != INDEX_NONE ? Search[MatchIndex].Len() : 0;
54 Если (MatchIndex != INDEX_NONE && OutMatchIndex)
56   Записывает в *OutMatchIndex значение MatchIndex
58 Возвращает SplitOnIndex(View, ViewIndex, MatchSize, OutLeft, OutRight)
```

<a id="sym-1203447"></a>

## UE::String::Private::SplitFirstChar

Source/Runtime/Core/Private/String/Split.cpp, строка 62 · function

```
bool UE::String::Private::SplitFirstChar(TStringView<CharType> View,CharType Search,TStringView<CharType> & OutLeft,TStringView<CharType> & OutRight,ESearchCase::Type SearchCase)
```

AST · строки 62–65

```
64 Возвращает SplitOnIndex(View, String::FindFirstChar(View, Search, SearchCase), 1, OutLeft, OutRight)
```

<a id="sym-1203448"></a>

## UE::String::Private::SplitLastChar

Source/Runtime/Core/Private/String/Split.cpp, строка 68 · function

```
bool UE::String::Private::SplitLastChar(TStringView<CharType> View,CharType Search,TStringView<CharType> & OutLeft,TStringView<CharType> & OutRight,ESearchCase::Type SearchCase)
```

AST · строки 68–71

```
70 Возвращает SplitOnIndex(View, String::FindLastChar(View, Search, SearchCase), 1, OutLeft, OutRight)
```

<a id="sym-1203449"></a>

## UE::String::Private::SplitFirstOfAnyChar

Source/Runtime/Core/Private/String/Split.cpp, строка 74 · function

```
bool UE::String::Private::SplitFirstOfAnyChar(TStringView<CharType> View,TConstArrayView<CharType> Search,TStringView<CharType> & OutLeft,TStringView<CharType> & OutRight,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

AST · строки 74–77

```
76 Возвращает SplitOnIndex(View, String::FindFirstOfAnyChar(View, Search, SearchCase, OutMatchIndex), 1, OutLeft, OutRight)
```

<a id="sym-1203450"></a>

## UE::String::Private::SplitLastOfAnyChar

Source/Runtime/Core/Private/String/Split.cpp, строка 80 · function

```
bool UE::String::Private::SplitLastOfAnyChar(TStringView<CharType> View,TConstArrayView<CharType> Search,TStringView<CharType> & OutLeft,TStringView<CharType> & OutRight,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

AST · строки 80–83

```
82 Возвращает SplitOnIndex(View, String::FindLastOfAnyChar(View, Search, SearchCase, OutMatchIndex), 1, OutLeft, OutRight)
```

<a id="sym-1203451"></a>

## UE::String::SplitFirst

Source/Runtime/Core/Private/String/Split.cpp, строка 90 · function

```
bool UE::String::SplitFirst(FAnsiStringView View,FAnsiStringView Search,FAnsiStringView & OutLeft,FAnsiStringView & OutRight,ESearchCase::Type SearchCase)
```

Возвращает результат Private::SplitFirst с аргументами View, Search, OutLeft, OutRight, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает Private::SplitFirst(View, Search, OutLeft, OutRight, SearchCase)
```

<a id="sym-1203452"></a>

## UE::String::SplitFirst

Source/Runtime/Core/Private/String/Split.cpp, строка 95 · function

```
bool UE::String::SplitFirst(FUtf8StringView View,FUtf8StringView Search,FUtf8StringView & OutLeft,FUtf8StringView & OutRight,ESearchCase::Type SearchCase)
```

Возвращает результат Private::SplitFirst с аргументами View, Search, OutLeft, OutRight, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает Private::SplitFirst(View, Search, OutLeft, OutRight, SearchCase)
```

<a id="sym-1203453"></a>

## UE::String::SplitFirst

Source/Runtime/Core/Private/String/Split.cpp, строка 100 · function

```
bool UE::String::SplitFirst(FWideStringView View,FWideStringView Search,FWideStringView & OutLeft,FWideStringView & OutRight,ESearchCase::Type SearchCase)
```

Возвращает результат Private::SplitFirst с аргументами View, Search, OutLeft, OutRight, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает Private::SplitFirst(View, Search, OutLeft, OutRight, SearchCase)
```

<a id="sym-1203454"></a>

## UE::String::SplitLast

Source/Runtime/Core/Private/String/Split.cpp, строка 105 · function

```
bool UE::String::SplitLast(FAnsiStringView View,FAnsiStringView Search,FAnsiStringView & OutLeft,FAnsiStringView & OutRight,ESearchCase::Type SearchCase)
```

Возвращает результат Private::SplitLast с аргументами View, Search, OutLeft, OutRight, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает Private::SplitLast(View, Search, OutLeft, OutRight, SearchCase)
```

<a id="sym-1203455"></a>

## UE::String::SplitLast

Source/Runtime/Core/Private/String/Split.cpp, строка 110 · function

```
bool UE::String::SplitLast(FUtf8StringView View,FUtf8StringView Search,FUtf8StringView & OutLeft,FUtf8StringView & OutRight,ESearchCase::Type SearchCase)
```

Возвращает результат Private::SplitLast с аргументами View, Search, OutLeft, OutRight, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает Private::SplitLast(View, Search, OutLeft, OutRight, SearchCase)
```

<a id="sym-1203456"></a>

## UE::String::SplitLast

Source/Runtime/Core/Private/String/Split.cpp, строка 115 · function

```
bool UE::String::SplitLast(FWideStringView View,FWideStringView Search,FWideStringView & OutLeft,FWideStringView & OutRight,ESearchCase::Type SearchCase)
```

Возвращает результат Private::SplitLast с аргументами View, Search, OutLeft, OutRight, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает Private::SplitLast(View, Search, OutLeft, OutRight, SearchCase)
```

<a id="sym-1203457"></a>

## UE::String::SplitFirstOfAny

Source/Runtime/Core/Private/String/Split.cpp, строка 120 · function

```
bool UE::String::SplitFirstOfAny(FAnsiStringView View,TConstArrayView<FAnsiStringView> Search,FAnsiStringView & OutLeft,FAnsiStringView & OutRight,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::SplitFirstOfAny с аргументами View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает Private::SplitFirstOfAny(View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex)
```

<a id="sym-1203458"></a>

## UE::String::SplitFirstOfAny

Source/Runtime/Core/Private/String/Split.cpp, строка 125 · function

```
bool UE::String::SplitFirstOfAny(FUtf8StringView View,TConstArrayView<FUtf8StringView> Search,FUtf8StringView & OutLeft,FUtf8StringView & OutRight,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::SplitFirstOfAny с аргументами View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает Private::SplitFirstOfAny(View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex)
```

<a id="sym-1203459"></a>

## UE::String::SplitFirstOfAny

Source/Runtime/Core/Private/String/Split.cpp, строка 130 · function

```
bool UE::String::SplitFirstOfAny(FWideStringView View,TConstArrayView<FWideStringView> Search,FWideStringView & OutLeft,FWideStringView & OutRight,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::SplitFirstOfAny с аргументами View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает Private::SplitFirstOfAny(View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex)
```

<a id="sym-1203460"></a>

## UE::String::SplitLastOfAny

Source/Runtime/Core/Private/String/Split.cpp, строка 135 · function

```
bool UE::String::SplitLastOfAny(FAnsiStringView View,TConstArrayView<FAnsiStringView> Search,FAnsiStringView & OutLeft,FAnsiStringView & OutRight,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::SplitLastOfAny с аргументами View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает Private::SplitLastOfAny(View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex)
```

<a id="sym-1203461"></a>

## UE::String::SplitLastOfAny

Source/Runtime/Core/Private/String/Split.cpp, строка 140 · function

```
bool UE::String::SplitLastOfAny(FUtf8StringView View,TConstArrayView<FUtf8StringView> Search,FUtf8StringView & OutLeft,FUtf8StringView & OutRight,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::SplitLastOfAny с аргументами View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает Private::SplitLastOfAny(View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex)
```

<a id="sym-1203462"></a>

## UE::String::SplitLastOfAny

Source/Runtime/Core/Private/String/Split.cpp, строка 145 · function

```
bool UE::String::SplitLastOfAny(FWideStringView View,TConstArrayView<FWideStringView> Search,FWideStringView & OutLeft,FWideStringView & OutRight,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::SplitLastOfAny с аргументами View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает Private::SplitLastOfAny(View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex)
```

<a id="sym-1203463"></a>

## UE::String::SplitFirstChar

Source/Runtime/Core/Private/String/Split.cpp, строка 150 · function

```
bool UE::String::SplitFirstChar(FAnsiStringView View,ANSICHAR Search,FAnsiStringView & OutLeft,FAnsiStringView & OutRight,ESearchCase::Type SearchCase)
```

Возвращает результат Private::SplitFirstChar с аргументами View, Search, OutLeft, OutRight, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает Private::SplitFirstChar(View, Search, OutLeft, OutRight, SearchCase)
```

<a id="sym-1203464"></a>

## UE::String::SplitFirstChar

Source/Runtime/Core/Private/String/Split.cpp, строка 155 · function

```
bool UE::String::SplitFirstChar(FUtf8StringView View,UTF8CHAR Search,FUtf8StringView & OutLeft,FUtf8StringView & OutRight,ESearchCase::Type SearchCase)
```

Возвращает результат Private::SplitFirstChar с аргументами View, Search, OutLeft, OutRight, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает Private::SplitFirstChar(View, Search, OutLeft, OutRight, SearchCase)
```

<a id="sym-1203465"></a>

## UE::String::SplitFirstChar

Source/Runtime/Core/Private/String/Split.cpp, строка 160 · function

```
bool UE::String::SplitFirstChar(FWideStringView View,WIDECHAR Search,FWideStringView & OutLeft,FWideStringView & OutRight,ESearchCase::Type SearchCase)
```

Возвращает результат Private::SplitFirstChar с аргументами View, Search, OutLeft, OutRight, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает Private::SplitFirstChar(View, Search, OutLeft, OutRight, SearchCase)
```

<a id="sym-1203466"></a>

## UE::String::SplitLastChar

Source/Runtime/Core/Private/String/Split.cpp, строка 165 · function

```
bool UE::String::SplitLastChar(FAnsiStringView View,ANSICHAR Search,FAnsiStringView & OutLeft,FAnsiStringView & OutRight,ESearchCase::Type SearchCase)
```

Возвращает результат Private::SplitLastChar с аргументами View, Search, OutLeft, OutRight, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает Private::SplitLastChar(View, Search, OutLeft, OutRight, SearchCase)
```

<a id="sym-1203467"></a>

## UE::String::SplitLastChar

Source/Runtime/Core/Private/String/Split.cpp, строка 170 · function

```
bool UE::String::SplitLastChar(FUtf8StringView View,UTF8CHAR Search,FUtf8StringView & OutLeft,FUtf8StringView & OutRight,ESearchCase::Type SearchCase)
```

Возвращает результат Private::SplitLastChar с аргументами View, Search, OutLeft, OutRight, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает Private::SplitLastChar(View, Search, OutLeft, OutRight, SearchCase)
```

<a id="sym-1203468"></a>

## UE::String::SplitLastChar

Source/Runtime/Core/Private/String/Split.cpp, строка 175 · function

```
bool UE::String::SplitLastChar(FWideStringView View,WIDECHAR Search,FWideStringView & OutLeft,FWideStringView & OutRight,ESearchCase::Type SearchCase)
```

Возвращает результат Private::SplitLastChar с аргументами View, Search, OutLeft, OutRight, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает Private::SplitLastChar(View, Search, OutLeft, OutRight, SearchCase)
```

<a id="sym-1203469"></a>

## UE::String::SplitFirstOfAnyChar

Source/Runtime/Core/Private/String/Split.cpp, строка 180 · function

```
bool UE::String::SplitFirstOfAnyChar(FAnsiStringView View,TConstArrayView<ANSICHAR> Search,FAnsiStringView & OutLeft,FAnsiStringView & OutRight,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::SplitFirstOfAnyChar с аргументами View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает Private::SplitFirstOfAnyChar(View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex)
```

<a id="sym-1203470"></a>

## UE::String::SplitFirstOfAnyChar

Source/Runtime/Core/Private/String/Split.cpp, строка 185 · function

```
bool UE::String::SplitFirstOfAnyChar(FUtf8StringView View,TConstArrayView<UTF8CHAR> Search,FUtf8StringView & OutLeft,FUtf8StringView & OutRight,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::SplitFirstOfAnyChar с аргументами View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает Private::SplitFirstOfAnyChar(View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex)
```

<a id="sym-1203471"></a>

## UE::String::SplitFirstOfAnyChar

Source/Runtime/Core/Private/String/Split.cpp, строка 190 · function

```
bool UE::String::SplitFirstOfAnyChar(FWideStringView View,TConstArrayView<WIDECHAR> Search,FWideStringView & OutLeft,FWideStringView & OutRight,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::SplitFirstOfAnyChar с аргументами View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает Private::SplitFirstOfAnyChar(View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex)
```

<a id="sym-1203472"></a>

## UE::String::SplitLastOfAnyChar

Source/Runtime/Core/Private/String/Split.cpp, строка 195 · function

```
bool UE::String::SplitLastOfAnyChar(FAnsiStringView View,TConstArrayView<ANSICHAR> Search,FAnsiStringView & OutLeft,FAnsiStringView & OutRight,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::SplitLastOfAnyChar с аргументами View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает Private::SplitLastOfAnyChar(View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex)
```

<a id="sym-1203473"></a>

## UE::String::SplitLastOfAnyChar

Source/Runtime/Core/Private/String/Split.cpp, строка 200 · function

```
bool UE::String::SplitLastOfAnyChar(FUtf8StringView View,TConstArrayView<UTF8CHAR> Search,FUtf8StringView & OutLeft,FUtf8StringView & OutRight,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::SplitLastOfAnyChar с аргументами View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает Private::SplitLastOfAnyChar(View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex)
```

<a id="sym-1203474"></a>

## UE::String::SplitLastOfAnyChar

Source/Runtime/Core/Private/String/Split.cpp, строка 205 · function

```
bool UE::String::SplitLastOfAnyChar(FWideStringView View,TConstArrayView<WIDECHAR> Search,FWideStringView & OutLeft,FWideStringView & OutRight,ESearchCase::Type SearchCase,int32 * OutMatchIndex)
```

Возвращает результат Private::SplitLastOfAnyChar с аргументами View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает Private::SplitLastOfAnyChar(View, Search, OutLeft, OutRight, SearchCase, OutMatchIndex)
```

<a id="sym-1203475"></a>

## UE::Tasks::FPipe::PushIntoPipe

Source/Runtime/Core/Private/Tasks/Pipe.cpp, строка 10 · function

```
Private::FTaskBase * UE::Tasks::FPipe::PushIntoPipe(Private::FTaskBase & Task)
```

AST · строки 10–31

```
12 Вызывает Task.AddRef()
13 Объявляет — Private::FTaskBase* LastTask_Local = LastTask.exchange(&Task, std::memory_order_acq_rel);
15 Вызывает checkf(LastTask_Local != &Task, TEXT("Dependency cycle: adding itself as a prerequisite (or use after destruction)"))
17 Если (LastTask_Local == nullptr)
19   Возвращает nullptr
22 Если (!LastTask_Local->AddSubsequent(Task))
26   Вызывает LastTask_Local->Release()
27   Возвращает nullptr
30 Возвращает LastTask_Local
```

<a id="sym-1203476"></a>

## UE::Tasks::FPipe::ClearTask

Source/Runtime/Core/Private/Tasks/Pipe.cpp, строка 33 · function

```
void UE::Tasks::FPipe::ClearTask(Private::FTaskBase & Task)
```

AST · строки 33–56

```
35 Объявляет — Private::FTaskBase* Task_Local = &Task;
41 Если (LastTask.compare_exchange_strong(Task_Local, nullptr, std::memory_order_acq_rel, std::memory_order_acquire))
43   Вызывает Task.Release()
49 Объявляет — TSharedRef<UE::FEventCount> LocalEmptyEvent = EmptyEventRef;
50 Если (TaskCount.fetch_sub(1, std::memory_order_release) == 1)
54   Вызывает LocalEmptyEvent->Notify()
```

<a id="sym-1203477"></a>

## UE::Tasks::FPipe::WaitUntilEmpty

Source/Runtime/Core/Private/Tasks/Pipe.cpp, строка 58 · function

```
bool UE::Tasks::FPipe::WaitUntilEmpty(FTimespan InTimeout)
```

AST · строки 58–94

```
60 Если (TaskCount.load(std::memory_order_acquire) == 0)
62   Возвращает true
65 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPipe::WaitUntilEmpty)
67 Объявляет — UE::FTimeout Timeout(InTimeout);
68 Цикл с условием — while (true)
70   Если (TaskCount.load(std::memory_order_acquire) == 0)
72     Возвращает true
75   Если (Timeout.IsExpired())
77     Возвращает false
80   Объявляет — UE::FEventCountToken Token = EmptyEventRef->PrepareWait();
82   Если (TaskCount.load(std::memory_order_acquire) == 0)
84     Возвращает true
87   Если (!EmptyEventRef->WaitFor(Token, Timeout.WillNeverExpire() ? UE::FMonotonicTimeSpan::Infinity() : UE::FMonotonicTimeSpan::FromSeconds(Timeout.GetRemainingSeconds())))
89     Выходит из ближайшего цикла или switch — break;
93 Возвращает false
```

<a id="sym-1203478"></a>

## UE::Tasks::FPipeCallStack::Push

Source/Runtime/Core/Private/Tasks/Pipe.cpp, строка 100 · function

```
void UE::Tasks::FPipeCallStack::Push(const FPipe & Pipe)
```

Передаёт управление CallStack.Add с аргументами &Pipe. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает CallStack.Add(&Pipe)
```

<a id="sym-1203479"></a>

## UE::Tasks::FPipeCallStack::Pop

Source/Runtime/Core/Private/Tasks/Pipe.cpp, строка 105 · function

```
void UE::Tasks::FPipeCallStack::Pop(const FPipe & Pipe)
```

AST · строки 105–109

```
107 Вызывает check(CallStack.Last() == &Pipe)
108 Вызывает CallStack.Pop(EAllowShrinking::No)
```

<a id="sym-1203480"></a>

## UE::Tasks::FPipeCallStack::IsOnTop

Source/Runtime/Core/Private/Tasks/Pipe.cpp, строка 114 · function

```
bool UE::Tasks::FPipeCallStack::IsOnTop(const FPipe & Pipe)
```

AST · строки 114–117

```
116 Возвращает CallStack.Num() != 0 && CallStack.Last() == &Pipe
```

<a id="sym-1203481"></a>

## UE::Tasks::FPipe::ExecutionStarted

Source/Runtime/Core/Private/Tasks/Pipe.cpp, строка 125 · function

```
void UE::Tasks::FPipe::ExecutionStarted()
```

Передаёт управление FPipeCallStack::Push с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает FPipeCallStack::Push(*this)
```

<a id="sym-1203482"></a>

## UE::Tasks::FPipe::ExecutionFinished

Source/Runtime/Core/Private/Tasks/Pipe.cpp, строка 130 · function

```
void UE::Tasks::FPipe::ExecutionFinished()
```

Передаёт управление FPipeCallStack::Pop с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает FPipeCallStack::Pop(*this)
```

<a id="sym-1203483"></a>

## UE::Tasks::FPipe::IsInContext

Source/Runtime/Core/Private/Tasks/Pipe.cpp, строка 135 · function

```
bool UE::Tasks::FPipe::IsInContext() const
```

Возвращает результат FPipeCallStack::IsOnTop с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает FPipeCallStack::IsOnTop(*this)
```

<a id="sym-1203484"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::~FPimpl

Source/Runtime/Core/Private/Tasks/TaskConcurrencyLimiter.cpp, строка 15 · function

```
UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::~FPimpl()
```

AST · строки 15–21

```
17 Если (FEvent* Event = CompletionEvent.exchange(nullptr, std::memory_order_relaxed))
19   Вызывает FPlatformProcess::ReturnSynchEventToPool(Event)
```

<a id="sym-1203485"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::AddWorkItem

Source/Runtime/Core/Private/Tasks/TaskConcurrencyLimiter.cpp, строка 23 · function

```
void UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::AddWorkItem(FLimiterTask * Task)
```

AST · строки 23–34

```
25 Вызывает NumWorkItems.fetch_add(1, std::memory_order_acquire)
27 Вызывает WorkQueue.Push(Task)
29 Объявляет — uint32 ConcurrencySlot;
30 Если (ConcurrencySlots.Alloc(ConcurrencySlot))
32   Вызывает ProcessQueueFromPush(ConcurrencySlot)
```

<a id="sym-1203486"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::Wait

Source/Runtime/Core/Private/Tasks/TaskConcurrencyLimiter.cpp, строка 36 · function

```
bool UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::Wait(FTimespan Timeout)
```

AST · строки 36–101

```
38 Если (NumWorkItems.load(std::memory_order_relaxed) == 0)
40   Возвращает true
43 Объявляет — FEvent* LocalCompletionEvent = CompletionEvent.load(std::memory_order_acquire);
44 Если (LocalCompletionEvent == nullptr)
46   Объявляет — FEvent* NewEvent = FPlatformProcess::GetSynchEventFromPool(true);
47   Если (!CompletionEvent.compare_exchange_strong(LocalCompletionEvent, NewEvent, std::memory_order_acq_rel, std::memory_order_acquire))
49     Вызывает FPlatformProcess::ReturnSynchEventToPool(NewEvent)
51   Иначе
53     Записывает в LocalCompletionEvent значение NewEvent
57 Если (NumWorkItems.load(std::memory_order_acquire) == 0)
59   Возвращает true
70 Объявляет — bool bDidSomething;
71 Тело цикла — do
73   Записывает в bDidSomething значение false
74   Цикл — for (int32 SlotIndex = 0; SlotIndex < ScheduledTasks.Num(); ++SlotIndex)
79     Если (FLimiterTask* LimiterTask = ScheduledTasks[SlotIndex].Task.exchange(nullptr, std::memory_order_acquire))
81       Записывает в bDidSomething значение true
85       Если (!LimiterTask->Task.TryExecute())
87         Вызывает LimiterTask->Task.TryExpedite()
89       Вызывает LimiterTask->Release()
71 Условие продолжения — (bDidSomething || NumWorkItems.load(std::memory_order_acquire) != 0)
100 Возвращает LocalCompletionEvent->Wait(Timeout)
```

<a id="sym-1203487"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::ProcessQueue

Source/Runtime/Core/Private/Tasks/TaskConcurrencyLimiter.cpp, строка 103 · function

```
void UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::ProcessQueue(uint32 ConcurrencySlot,bool bSkipFirstWakeUp)
```

AST · строки 103–133

```
105 Объявляет — bool bWakeUpWorker = !bSkipFirstWakeUp;
106 Тело цикла — do
108   Если (FLimiterTask* LimiterTask = WorkQueue.Pop())
110     Объявляет — LowLevelTasks::FTask& Task = LimiterTask->Task;
114     Вызывает Task.SetUserData((void*)(UPTRINT)ConcurrencySlot)
119     Вызывает LimiterTask->AddRef()
120     Вызывает ScheduledTasks[ConcurrencySlot].Task.store(LimiterTask, std::memory_order_release)
121     Вызывает LowLevelTasks::TryLaunch(Task, bWakeUpWorker ? LowLevelTasks::EQueuePreference::GlobalQueuePreference : LowLevelTasks::EQueuePreference::LocalQueuePreference, bWakeUpWorker)
123   Иначе
125     Вызывает ConcurrencySlots.Release(ConcurrencySlot)
126     Выходит из ближайшего цикла или switch — break;
130   Записывает в bWakeUpWorker значение true
106 Условие продолжения — (ConcurrencySlots.Alloc(ConcurrencySlot))
```

<a id="sym-1203488"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::ProcessQueueFromWorker

Source/Runtime/Core/Private/Tasks/TaskConcurrencyLimiter.cpp, строка 135 · function

```
void UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::ProcessQueueFromWorker(uint32 ConcurrencySlot)
```

AST · строки 135–141

```
140 Вызывает ProcessQueue(ConcurrencySlot, IsInWorkerThread())
```

<a id="sym-1203489"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::ProcessQueueFromPush

Source/Runtime/Core/Private/Tasks/TaskConcurrencyLimiter.cpp, строка 143 · function

```
void UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::ProcessQueueFromPush(uint32 ConcurrencySlot)
```

AST · строки 143–149

```
146 Объявляет — static constexpr bool bSkipFirstWakeUp = false;
148 Вызывает ProcessQueue(ConcurrencySlot, bSkipFirstWakeUp)
```

<a id="sym-1203490"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::CompleteWorkItem

Source/Runtime/Core/Private/Tasks/TaskConcurrencyLimiter.cpp, строка 151 · function

```
void UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::CompleteWorkItem(uint32 ConcurrencySlot)
```

AST · строки 151–162

```
153 Если (NumWorkItems.fetch_sub(1, std::memory_order_release) == 1)
155   Если (FEvent* LocalCompletionEvent = CompletionEvent.load(std::memory_order_acquire))
157     Вызывает LocalCompletionEvent->Trigger()
161 Вызывает ProcessQueueFromWorker(ConcurrencySlot)
```

<a id="sym-1203491"></a>

## UE::Tasks::Private::TranslatePriority

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 21 · prototype

```
ENamedThreads::Type UE::Tasks::Private::TranslatePriority(EExtendedTaskPriority Priority)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203521)

Комментарий исходника

```
Specific translate functions, defined below
```

<a id="sym-1203492"></a>

## UE::Tasks::Private::TranslatePriority

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 22 · prototype

```
ENamedThreads::Type UE::Tasks::Private::TranslatePriority(ETaskPriority Priority)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203520)

<a id="sym-1203493"></a>

## UE::Tasks::Private::FTaskBase::Schedule

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 27 · function

```
void UE::Tasks::Private::FTaskBase::Schedule(bool & bWakeUpWorker)
```

AST · строки 27–45

```
29 Вызывает TaskTrace::Scheduled(GetTraceId())
31 Если (IsNamedThreadTask())
33   Вызывает FTaskGraphInterface::Get().QueueTask(static_cast<FBaseGraphTask*>(this), true, TranslatePriority(ExtendedPriority))
34   Завершает вызов без значения
39 Вызывает StateChangeEvent.NotifyWeak()
42 Обновляет bWakeUpWorker операцией |= с LowLevelTasks::FScheduler::Get().TryLaunch(LowLevelTask, bWakeUpWorker ? LowLevelTasks::EQueuePreference::GlobalQueuePreference : LowLevelTasks::EQueuePreference::LocalQueuePreference, bWakeUpWorker)
```

<a id="sym-1203494"></a>

## UE::Tasks::Private::IsThreadRetractingTask

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 49 · function

```
bool UE::Tasks::Private::IsThreadRetractingTask()
```

Результат определяет оператор != для левого операнда TaskRetractionRecursion и правого операнда 0.

AST · строки 49–52

```
51 Возвращает TaskRetractionRecursion != 0
```

<a id="sym-1203495"></a>

## UE::Tasks::Private::FThreadLocalRetractionScope::FThreadLocalRetractionScope

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 56 · function

```
UE::Tasks::Private::FThreadLocalRetractionScope::FThreadLocalRetractionScope()
```

AST · строки 56–60

```
58 Вызывает checkSlow(TaskRetractionRecursion != TNumericLimits<decltype(TaskRetractionRecursion)>::Max() - 1)
59 Операция — ++TaskRetractionRecursion
```

<a id="sym-1203496"></a>

## UE::Tasks::Private::FThreadLocalRetractionScope::~FThreadLocalRetractionScope

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 62 · function

```
UE::Tasks::Private::FThreadLocalRetractionScope::~FThreadLocalRetractionScope()
```

AST · строки 62–66

```
64 Вызывает checkSlow(TaskRetractionRecursion != 0)
65 Операция — --TaskRetractionRecursion
```

<a id="sym-1203497"></a>

## UE::Tasks::Private::FTaskBase::TryRetractAndExecute

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 69 · function

```
bool UE::Tasks::Private::FTaskBase::TryRetractAndExecute(FTimeout Timeout,uint32 RecursionDepth)
```

AST · строки 69–195

```
71 Если (IsCompleted() || Timeout.IsExpired())
73   Возвращает IsCompleted()
76 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTaskBase::TryRetractAndExecute)
78 Если (!IsAwaitable())
80   Вызывает UE_LOGF(LogTemp, Fatal, "Deadlock detected! A task can't be waited here, e.g. because it's being executed by the current thread")
81   Возвращает false
84 Если (IsNamedThreadTask())
86   Если (ExtendedPriority >= EExtendedTaskPriority::GameThreadNormalPri && ExtendedPriority <= EExtendedTaskPriority::GameThreadHiPriLocalQueue && IsInGameThread())
92   Иначе
92     Если (ExtendedPriority >= EExtendedTaskPriority::RenderThreadNormalPri && ExtendedPriority <= EExtendedTaskPriority::RenderThreadHiPriLocalQueue && IsInRenderingThread())
98     Иначе
98       Если (ExtendedPriority >= EExtendedTaskPriority::RHIThreadNormalPri && ExtendedPriority <= EExtendedTaskPriority::RHIThreadHiPriLocalQueue && IsInRHIThread())
104       Иначе
106         Возвращает false
111 Если (RecursionDepth == 200)
113   Возвращает false
115 Операция — ++RecursionDepth
118 Объявляет — auto IsLockedByPrerequisites = [this] { uint32 LocalNumLocks = NumLocks.load(std::memory_order_relaxed); // the order doesn't matter as this "happens before" task execution return LocalNumLocks != 0 && LocalNumLocks < ExecutionFlag; };
124 Если (IsLockedByPrerequisites())
130   Перебор — for (FTaskBase* Prerequisite : Prerequisites.PopAll())
133     Вызывает Prerequisite->TryRetractAndExecute(Timeout, RecursionDepth)
134     Вызывает Prerequisite->Release()
143 Если (ExtendedPriority == EExtendedTaskPriority::TaskEvent || ExtendedPriority == EExtendedTaskPriority::Inline)
146   Возвращает true
149 Если (Timeout.IsExpired())
151   Возвращает IsCompleted()
155 Объявляет — FThreadLocalRetractionScope ThreadLocalRetractionScope;
159 Если (!TryExecuteTask())
161   Возвращает false
167 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SuccessfulTaskRetraction)
174 Объявляет — bool bSucceeded = true;
177 Перебор — for (FTaskBase* Prerequisite : Prerequisites.PopAll())
179   Если (!Prerequisite->TryRetractAndExecute(Timeout, RecursionDepth))
181     Записывает в bSucceeded значение false
183   Вызывает Prerequisite->Release()
186 Если (!bSucceeded)
188   Возвращает false
194 Возвращает true
```

<a id="sym-1203498"></a>

## UE::Tasks::Private::FTaskBase::TryRetractAndExecute::__anon5954836e0102

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 119 · function

```
UE::Tasks::Private::FTaskBase::TryRetractAndExecute::__anon5954836e0102
```

Лямбда AST · строки 119–122

```
118 Захват лямбды — [this]
120 Объявляет — uint32 LocalNumLocks = NumLocks.load(std::memory_order_relaxed);
121 Возвращает LocalNumLocks != 0 && LocalNumLocks < ExecutionFlag
```

<a id="sym-1203499"></a>

## UE::Tasks::Private::FTaskBase::Wait

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 197 · function

```
bool UE::Tasks::Private::FTaskBase::Wait(FTimeout Timeout)
```

AST · строки 197–208

```
199 Если (IsCompleted() || Timeout.IsExpired())
201   Возвращает IsCompleted()
204 Объявляет — TaskTrace::FWaitingScope WaitingScope(GetTraceId());
205 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Tasks::Wait)
207 Возвращает WaitImpl(Timeout)
```

<a id="sym-1203500"></a>

## UE::Tasks::Private::ShouldForceWaitWithNamedThreadsSupport

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 210 · prototype

```
bool UE::Tasks::Private::ShouldForceWaitWithNamedThreadsSupport(EExtendedTaskPriority Priority)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203523)

<a id="sym-1203501"></a>

## UE::Tasks::Private::FTaskBase::Wait

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 211 · function

```
void UE::Tasks::Private::FTaskBase::Wait()
```

AST · строки 211–221

```
213 Если (GTaskGraphAlwaysWaitWithNamedThreadSupport || ShouldForceWaitWithNamedThreadsSupport(ExtendedPriority))
215   Вызывает WaitWithNamedThreadsSupport()
217 Иначе
219   Вызывает WaitImpl(FTimeout::Never())
```

<a id="sym-1203502"></a>

## UE::Tasks::Private::FTaskBase::WaitWithNamedThreadsSupport

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 223 · function

```
void UE::Tasks::Private::FTaskBase::WaitWithNamedThreadsSupport()
```

AST · строки 223–244

```
225 Если (IsCompleted())
227   Завершает вызов без значения
230 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTaskBase::WaitWithNamedThreadsSupport)
231 Объявляет — TaskTrace::FWaitingScope WaitingScope(GetTraceId());
233 Вызывает TryRetractAndExecute(FTimeout::Never())
235 Если (IsCompleted())
237   Завершает вызов без значения
240 Если (!TryWaitOnNamedThread(*this))
242   Вызывает WaitImpl(FTimeout::Never())
```

<a id="sym-1203503"></a>

## UE::Tasks::Private::FTaskBase::WaitImpl

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 246 · function

```
bool UE::Tasks::Private::FTaskBase::WaitImpl(FTimeout Timeout)
```

AST · строки 246–284

```
248 Цикл с условием — while (true)
251   Вызывает TryRetractAndExecute(Timeout)
254   Объявляет — const uint32 MaxSpinCount = 40;
255   Цикл — for (uint32 SpinCount = 0; SpinCount != MaxSpinCount && !IsCompleted() && !Timeout.IsExpired(); ++SpinCount)
257     Вызывает FPlatformProcess::Yield()
260   Если (IsCompleted() || Timeout.IsExpired())
262     Возвращает IsCompleted()
265   Объявляет — auto Token = StateChangeEvent.PrepareWait();
269   Если (IsCompleted())
271     Возвращает true
275   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTaskBase::WaitImpl_StateChangeEvent_WaitFor)
278   Вызывает TRACE_CPUPROFILER_EVENT_FLUSH()
279   Вызывает StateChangeEvent.WaitFor(Token, Timeout.WillNeverExpire() ? UE::FMonotonicTimeSpan::Infinity() : UE::FMonotonicTimeSpan::FromSeconds(Timeout.GetRemainingSeconds()))
```

<a id="sym-1203504"></a>

## UE::Tasks::Private::FTaskBase::TryPushIntoPipe

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 286 · function

```
FTaskBase * UE::Tasks::Private::FTaskBase::TryPushIntoPipe()
```

AST · строки 286–289

```
288 Возвращает GetPipe()->PushIntoPipe(*this)
```

<a id="sym-1203505"></a>

## UE::Tasks::Private::FTaskBase::StartPipeExecution

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 291 · function

```
void UE::Tasks::Private::FTaskBase::StartPipeExecution()
```

AST · строки 291–294

```
293 Вызывает GetPipe()->ExecutionStarted()
```

<a id="sym-1203506"></a>

## UE::Tasks::Private::FTaskBase::FinishPipeExecution

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 296 · function

```
void UE::Tasks::Private::FTaskBase::FinishPipeExecution()
```

AST · строки 296–299

```
298 Вызывает GetPipe()->ExecutionFinished()
```

<a id="sym-1203507"></a>

## UE::Tasks::Private::FTaskBase::ClearPipe

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 301 · function

```
void UE::Tasks::Private::FTaskBase::ClearPipe()
```

AST · строки 301–304

```
303 Вызывает GetPipe()->ClearTask(*this)
```

<a id="sym-1203508"></a>

## UE::Tasks::Private::FTaskBase::Close

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 318 · function

```
void UE::Tasks::Private::FTaskBase::Close()
```

AST · строки 318–391

```
320 Вызывает TASKGRAPH_VERBOSE_EVENT_SCOPE(FTaskBase::Close)
321 Вызывает checkSlow(!IsCompleted())
323 Операция — ++CloseOverflow.Depth
328 Объявляет — bool bWakeUpWorker = ExtendedPriority == EExtendedTaskPriority::TaskEvent;
330 Объявляет — auto LocalSubsequents = Subsequents.Close();
332 Если (LIKELY(CloseOverflow.Depth <= MaxCloseRecursionDepth))
334   Перебор — for (FTaskBase* Subsequent : LocalSubsequents)
338     Вызывает Subsequent->TryUnlock(bWakeUpWorker)
341 Иначе
343   Перебор — for (FTaskBase* Subsequent : LocalSubsequents)
346     Вызывает CloseOverflow.Pending.Add(Subsequent)
352 Если (GetPipe() != nullptr)
354   Вызывает ClearPipe()
358 Вызывает ReleasePrerequisites()
360 Вызывает TaskTrace::Completed(GetTraceId())
363 Вызывает StateChangeEvent.NotifyWeak()
366 Если (--CloseOverflow.Depth == 0 && CloseOverflow.Pending.Num() > 0)
369   Записывает в bWakeUpWorker значение true
371   Объявляет — TArray<FTaskBase*> Pending;
374   Операция — ++CloseOverflow.Depth
375   Цикл с условием — while (CloseOverflow.Pending.Num())
378     Вызывает Swap(Pending, CloseOverflow.Pending)
380     Перебор — for (FTaskBase* Task : Pending)
383       Вызывает Task->TryUnlock(bWakeUpWorker)
386     Вызывает Pending.Reset()
388   Вызывает CloseOverflow.Pending.Empty()
389   Операция — --CloseOverflow.Depth
```

<a id="sym-1203509"></a>

## UE::Tasks::Private::GetCurrentTask

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 395 · function

```
FTaskBase * UE::Tasks::Private::GetCurrentTask()
```

AST · строки 395–398

```
397 Возвращает CurrentTask
```

<a id="sym-1203510"></a>

## UE::Tasks::Private::ExchangeCurrentTask

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 400 · function

```
FTaskBase * UE::Tasks::Private::ExchangeCurrentTask(FTaskBase * Task)
```

AST · строки 400–405

```
402 Объявляет — FTaskBase* PrevTask = CurrentTask;
403 Записывает в CurrentTask значение Task
404 Возвращает PrevTask
```

<a id="sym-1203511"></a>

## UE::Tasks::Private::TryWaitOnNamedThread

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 407 · function

```
bool UE::Tasks::Private::TryWaitOnNamedThread(FTaskBase & Task)
```

AST · строки 407–431

```
410 Объявляет — FTaskGraphInterface& TaskGraph = FTaskGraphInterface::Get();
411 Объявляет — ENamedThreads::Type CurrentThread = TaskGraph.GetCurrentThreadIfKnown();
412 Если (CurrentThread <= ENamedThreads::ActualRenderingThread /* is a named thread? */ && !TaskGraph.IsThreadProcessingTasks(CurrentThread))
415   Объявляет — ETaskPriority Dummy;
416   Объявляет — EExtendedTaskPriority ExtendedPriority;
417   Вызывает TranslatePriority(CurrentThread, Dummy, ExtendedPriority)
419   Объявляет — auto TaskBody = [CurrentThread, &TaskGraph] { TaskGraph.RequestReturn(CurrentThread); };
420   Операция — using FReturnFromNamedThreadTask = TExecutableTask<decltype(TaskBody)>;
421   Объявляет — FReturnFromNamedThreadTask ReturnTask { TEXT("ReturnFromNamedThreadTask"), MoveTemp(TaskBody), ETaskPriority::High, ExtendedPriority, ETaskFlags::None };
422   Вызывает ReturnTask.AddPrerequisites(Task)
423   Вызывает ReturnTask.TryLaunch(sizeof(ReturnTask))
425   Вызывает TaskGraph.ProcessThreadUntilRequestReturn(CurrentThread)
426   Вызывает check(Task.IsCompleted())
427   Возвращает true
430 Возвращает false
```

<a id="sym-1203512"></a>

## UE::Tasks::Private::TryWaitOnNamedThread::__anon5954836e0202

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 419 · function

```
UE::Tasks::Private::TryWaitOnNamedThread::__anon5954836e0202
```

Лямбда AST · строки 419–419

```
419 Захват лямбды — [CurrentThread, &TaskGraph]
419 Вызывает TaskGraph.RequestReturn(CurrentThread)
```

<a id="sym-1203513"></a>

## UE::Tasks::ToString

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 434 · function

```
const TCHAR * UE::Tasks::ToString(EExtendedTaskPriority ExtendedPriority)
```

AST · строки 434–463

```
436 Если (ExtendedPriority < EExtendedTaskPriority::None || ExtendedPriority >= EExtendedTaskPriority::Count)
438   Возвращает nullptr
441 Объявляет — const TCHAR* ExtendedTaskPriorityToStr[] = { TEXT("None"), TEXT("Inline"), TEXT("TaskEvent"), TEXT("GameThreadNormalPri"), TEXT("GameThreadHiPri"), TEXT("GameThreadNormalPriLocalQueue"), TEXT("GameThreadHiPriLocalQueue"), TEXT("RenderThreadNormalPri"), TEXT("RenderThreadHiPri"), TEXT("RenderThreadNormalPriLocalQueue"), TEXT("RenderThreadHiPriLocalQueue"), TEXT("RHIThreadNormalPri"), TEXT("RHIThreadHiPri"), TEXT("RHIThreadNormalPriLocalQueue"), TEXT("RHIThreadHiPriLocalQueue") };
462 Возвращает ExtendedTaskPriorityToStr[(int32)ExtendedPriority]
```

<a id="sym-1203514"></a>

## UE::Tasks::ToExtendedTaskPriority

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 465 · function

```
bool UE::Tasks::ToExtendedTaskPriority(const TCHAR * ExtendedPriorityStr,EExtendedTaskPriority & OutExtendedPriority)
```

AST · строки 465–496

```
467 Операция — #define CONVERT_EXTENDED_TASK_PRIORITY(ExtendedTaskPriority)\ if (FCString::Stricmp(ExtendedPriorityStr, ToString(EExtendedTaskPriority::ExtendedTaskPriority)) == 0)\ {\ OutExtendedPriority = EExtendedTaskPriority::ExtendedTaskPriority;\ return true;\ }
474 Вызывает CONVERT_EXTENDED_TASK_PRIORITY(None)
475 Вызывает CONVERT_EXTENDED_TASK_PRIORITY(Inline)
476 Вызывает CONVERT_EXTENDED_TASK_PRIORITY(TaskEvent)
478 Вызывает CONVERT_EXTENDED_TASK_PRIORITY(GameThreadNormalPri)
479 Вызывает CONVERT_EXTENDED_TASK_PRIORITY(GameThreadHiPri)
480 Вызывает CONVERT_EXTENDED_TASK_PRIORITY(GameThreadNormalPriLocalQueue)
481 Вызывает CONVERT_EXTENDED_TASK_PRIORITY(GameThreadHiPriLocalQueue)
483 Вызывает CONVERT_EXTENDED_TASK_PRIORITY(RenderThreadNormalPri)
484 Вызывает CONVERT_EXTENDED_TASK_PRIORITY(RenderThreadHiPri)
485 Вызывает CONVERT_EXTENDED_TASK_PRIORITY(RenderThreadNormalPriLocalQueue)
486 Вызывает CONVERT_EXTENDED_TASK_PRIORITY(RenderThreadHiPriLocalQueue)
488 Вызывает CONVERT_EXTENDED_TASK_PRIORITY(RHIThreadNormalPri)
489 Вызывает CONVERT_EXTENDED_TASK_PRIORITY(RHIThreadHiPri)
490 Вызывает CONVERT_EXTENDED_TASK_PRIORITY(RHIThreadNormalPriLocalQueue)
491 Вызывает CONVERT_EXTENDED_TASK_PRIORITY(RHIThreadHiPriLocalQueue)
493 Операция — #undef CONVERT_EXTENDED_TASK_PRIORITY
495 Возвращает false
```

<a id="sym-1203515"></a>

## UE::Tasks::FTaskPriorityCVar::FTaskPriorityCVar

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 498 · function

```
UE::Tasks::FTaskPriorityCVar::FTaskPriorityCVar(const TCHAR * Name,const TCHAR * Help,ETaskPriority DefaultPriority,EExtendedTaskPriority DefaultExtendedPriority)
```

AST · строки 498–505

```
499 Инициализирует — : RawSetting(ConfigStringFromPriorities(DefaultPriority, DefaultExtendedPriority)) , FullHelpText(CreateFullHelpText(Name, Help)) , Variable(Name, RawSetting, *FullHelpText, FConsoleVariableDelegate::CreateRaw(this, &FTaskPriorityCVar::OnSettingChanged), ECVF_Default) , Priority(DefaultPriority) , ExtendedPriority(DefaultExtendedPriority)
504 Пустое тело функции.
```

<a id="sym-1203516"></a>

## UE::Tasks::FTaskPriorityCVar::CreateFullHelpText

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 507 · function

```
FString UE::Tasks::FTaskPriorityCVar::CreateFullHelpText(const TCHAR * Name,const TCHAR * OriginalHelp)
```

AST с фрагментами · строки 507–532

```
509 Объявляет — TStringBuilder<1024> TaskPriorities;
510 Цикл — for (int i = 0; i != (int)ETaskPriority::Count; ++i)
512   Вызывает TaskPriorities.Append(ToString((ETaskPriority)i))
513   Вызывает TaskPriorities.Append(TEXT(", "))
515 Вызывает TaskPriorities.RemoveSuffix(2)
517 Объявляет — TStringBuilder<1024> ExtendedTaskPriorities;
518 Цикл — for (int i = 0; i != (int)EExtendedTaskPriority::Count; ++i)
520   Вызывает ExtendedTaskPriorities.Append(ToString((EExtendedTaskPriority)i))
521   Вызывает ExtendedTaskPriorities.Append(TEXT(", "))
523 Вызывает ExtendedTaskPriorities.RemoveSuffix(2)
525 Возвращает FString::Printf( TEXT("%s\n") TEXT("Arguments are task priority and extended task priority (optional) separated by a space: [TaskPriority] [ExtendedTaskPriority]\n") TEXT("where TaskPriority is in [%s]\n") TEXT("and ExtendedTaskPriority is in [%s].\n") TEXT("Example: \"%s %s %s\" or \"%s\"") , OriginalHelp, *TaskPriorities, *ExtendedTaskPriorities, Name, ToString((ETaskPriority)0), ToString((EExtendedTaskPriority)0), ToString((ETaskPriority)0))
```

<a id="sym-1203517"></a>

## UE::Tasks::FTaskPriorityCVar::ConfigStringFromPriorities

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 534 · function

```
FString UE::Tasks::FTaskPriorityCVar::ConfigStringFromPriorities(ETaskPriority InPriority,EExtendedTaskPriority InExtendedPriority)
```

AST · строки 534–537

```
536 Возвращает FString{ ToString(InPriority) } + TEXT(" ") + ToString(InExtendedPriority)
```

<a id="sym-1203518"></a>

## UE::Tasks::FTaskPriorityCVar::OnSettingChanged

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 539 · function

```
void UE::Tasks::FTaskPriorityCVar::OnSettingChanged(IConsoleVariable * InVariable)
```

AST · строки 539–553

```
541 Объявляет — FString PriorityStr, ExtendedPriorityStr;
542 Объявляет — static FString Delimiter{ " " };
543 Если (RawSetting.Split(Delimiter, &PriorityStr, &ExtendedPriorityStr))
545   Вызывает verify(ToTaskPriority(*PriorityStr, Priority))
546   Вызывает verify(ToExtendedTaskPriority(*ExtendedPriorityStr, ExtendedPriority))
548 Иначе
550   Вызывает verify(ToTaskPriority(*RawSetting, Priority))
551   Записывает в ExtendedPriority значение EExtendedTaskPriority::None
```

<a id="sym-1203519"></a>

## UE::Tasks::Private::TranslatePriority

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 558 · function

```
void UE::Tasks::Private::TranslatePriority(ENamedThreads::Type ThreadType,ETaskPriority & OutPriority,EExtendedTaskPriority & OutExtendedPriority)
```

AST · строки 558–590

```
560 Объявляет — using namespace UE::Tasks;
562 Объявляет — ENamedThreads::Type ThreadIndex = ENamedThreads::GetThreadIndex(ThreadType);
563 Если (ThreadIndex != ENamedThreads::AnyThread)
565   Вызывает check(ThreadIndex == ENamedThreads::GameThread || ThreadIndex == ENamedThreads::ActualRenderingThread || ThreadIndex == ENamedThreads::RHIThread)
566   Объявляет — EExtendedTaskPriority ConversionMap[] = { EExtendedTaskPriority::RHIThreadNormalPri, EExtendedTaskPriority::GameThreadNormalPri, EExtendedTaskPriority::RenderThreadNormalPri };
572   Записывает в OutExtendedPriority значение ConversionMap[ThreadIndex - ENamedThreads::RHIThread]
573   Записывает в OutExtendedPriority значение (EExtendedTaskPriority)((int32)OutExtendedPriority + (ENamedThreads::GetTaskPriority(ThreadType) != ENamedThreads::NormalTaskPriority ? 1 : 0))
574   Записывает в OutExtendedPriority значение (EExtendedTaskPriority)((int32)OutExtendedPriority + (ENamedThreads::GetQueueIndex(ThreadType) != ENamedThreads::MainQueue ? 2 : 0))
575   Записывает в OutPriority значение ETaskPriority::Count
577 Иначе
579   Записывает в OutExtendedPriority значение EExtendedTaskPriority::None
580   Объявляет — uint32 ThreadPriority = GetThreadPriorityIndex(ThreadType);
581   Вызывает check(ThreadPriority < uint32(ENamedThreads::NumThreadPriorities))
582   Объявляет — ETaskPriority ConversionMap[int(ENamedThreads::NumThreadPriorities)] = { ETaskPriority::Normal, ETaskPriority::High, ETaskPriority::BackgroundNormal };
583   Записывает в OutPriority значение ConversionMap[ThreadPriority]
586 Если (OutPriority == ETaskPriority::BackgroundNormal && GetTaskPriority(ThreadType))
588   Записывает в OutPriority значение ETaskPriority::BackgroundHigh
```

<a id="sym-1203520"></a>

## UE::Tasks::Private::TranslatePriority

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 592 · function

```
ENamedThreads::Type UE::Tasks::Private::TranslatePriority(ETaskPriority Priority)
```

AST · строки 592–606

```
594 Вызывает checkSlow(Priority < ETaskPriority::Count)
596 Объявляет — ENamedThreads::Type ConversionMap[] = { ENamedThreads::AnyHiPriThreadNormalTask, ENamedThreads::AnyNormalThreadNormalTask, ENamedThreads::AnyBackgroundHiPriTask, ENamedThreads::AnyBackgroundThreadNormalTask, ENamedThreads::AnyBackgroundThreadNormalTask // same as above };
605 Возвращает ConversionMap[(int32)Priority]
```

<a id="sym-1203521"></a>

## UE::Tasks::Private::TranslatePriority

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 609 · function

```
ENamedThreads::Type UE::Tasks::Private::TranslatePriority(EExtendedTaskPriority Priority)
```

AST · строки 609–645

```
612 Выбор ветви — switch (Priority)
614   Ветка EExtendedTaskPriority::GameThreadNormalPri
615     Возвращает ENamedThreads::GameThread
616   Ветка EExtendedTaskPriority::GameThreadHiPri
617     Возвращает (ENamedThreads::Type)(ENamedThreads::GameThread | ENamedThreads::HighTaskPriority)
618   Ветка EExtendedTaskPriority::GameThreadNormalPriLocalQueue
619     Возвращает (ENamedThreads::Type)(ENamedThreads::GameThread | ENamedThreads::LocalQueue)
620   Ветка EExtendedTaskPriority::GameThreadHiPriLocalQueue
621     Возвращает (ENamedThreads::Type)(ENamedThreads::GameThread | ENamedThreads::HighTaskPriority | ENamedThreads::LocalQueue)
623   Ветка EExtendedTaskPriority::RenderThreadNormalPri
624     Возвращает ENamedThreads::GetRenderThread()
625   Ветка EExtendedTaskPriority::RenderThreadHiPri
626     Возвращает (ENamedThreads::Type)(ENamedThreads::GetRenderThread() | ENamedThreads::HighTaskPriority)
627   Ветка EExtendedTaskPriority::RenderThreadNormalPriLocalQueue
628     Возвращает (ENamedThreads::Type)(ENamedThreads::GetRenderThread() | ENamedThreads::LocalQueue)
629   Ветка EExtendedTaskPriority::RenderThreadHiPriLocalQueue
630     Возвращает (ENamedThreads::Type)(ENamedThreads::GetRenderThread() | ENamedThreads::HighTaskPriority | ENamedThreads::LocalQueue)
632   Ветка EExtendedTaskPriority::RHIThreadNormalPri
633     Возвращает ENamedThreads::RHIThread
634   Ветка EExtendedTaskPriority::RHIThreadHiPri
635     Возвращает (ENamedThreads::Type)(ENamedThreads::RHIThread | ENamedThreads::HighTaskPriority)
636   Ветка EExtendedTaskPriority::RHIThreadNormalPriLocalQueue
637     Возвращает (ENamedThreads::Type)(ENamedThreads::RHIThread | ENamedThreads::LocalQueue)
638   Ветка EExtendedTaskPriority::RHIThreadHiPriLocalQueue
639     Возвращает (ENamedThreads::Type)(ENamedThreads::RHIThread | ENamedThreads::HighTaskPriority | ENamedThreads::LocalQueue)
641   Ветка default
642     Вызывает checkf(Priority >= EExtendedTaskPriority::GameThreadNormalPri && Priority < EExtendedTaskPriority::Count, TEXT("only named threads can call this method: %d"), int32{EnumToUnderlyingType(Priority)})
643     Возвращает ENamedThreads::AnyThread
```

<a id="sym-1203522"></a>

## UE::Tasks::Private::TranslatePriority

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 647 · function

```
ENamedThreads::Type UE::Tasks::Private::TranslatePriority(ETaskPriority Priority,EExtendedTaskPriority ExtendedPriority)
```

AST · строки 647–653

```
649 Вызывает checkSlow(Priority <= ETaskPriority::Count)
650 Вызывает checkSlow(ExtendedPriority <= EExtendedTaskPriority::Count)
652 Возвращает ExtendedPriority < EExtendedTaskPriority::GameThreadNormalPri || ExtendedPriority == EExtendedTaskPriority::Count ? TranslatePriority(Priority) : TranslatePriority(ExtendedPriority)
```

<a id="sym-1203523"></a>

## UE::Tasks::Private::ShouldForceWaitWithNamedThreadsSupport

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 655 · function

```
bool UE::Tasks::Private::ShouldForceWaitWithNamedThreadsSupport(EExtendedTaskPriority ExtendedPriority)
```

AST · строки 655–671

```
659 Объявляет — const bool bIsNamedThreadTask = ExtendedPriority >= EExtendedTaskPriority::GameThreadNormalPri;
660 Если (bIsNamedThreadTask)
662   Объявляет — FTaskGraphInterface& TaskGraph = FTaskGraphInterface::Get();
663   Объявляет — ENamedThreads::Type CurrentThreadIndex = ENamedThreads::GetThreadIndex(TaskGraph.GetCurrentThreadIfKnown());
664   Если (CurrentThreadIndex <= ENamedThreads::ActualRenderingThread)
666     Объявляет — ENamedThreads::Type TaskThreadIndex = ENamedThreads::GetThreadIndex(TranslatePriority(ExtendedPriority));
667     Возвращает TaskThreadIndex == CurrentThreadIndex
670 Возвращает false
```

<a id="sym-1203524"></a>

## UE::Tasks::FCancellationTokenScope::SetToken

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 676 · function

```
void UE::Tasks::FCancellationTokenScope::SetToken(FCancellationToken * CancellationToken)
```

AST · строки 676–687

```
678 Если (CancellationToken)
680   Если (Private::CancellationToken != CancellationToken)
682     Вызывает check(Private::CancellationToken == nullptr)
683     Записывает в Private::CancellationToken значение CancellationToken
684     Записывает в bHasActiveScope значение true
```

<a id="sym-1203525"></a>

## UE::Tasks::FCancellationTokenScope::FCancellationTokenScope

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 689 · function

```
UE::Tasks::FCancellationTokenScope::FCancellationTokenScope(FCancellationToken & CancellationToken)
```

Передаёт управление SetToken с аргументами &CancellationToken. Сам вызов записан как отдельная инструкция.

AST · строки 689–692

```
691 Вызывает SetToken(&CancellationToken)
```

<a id="sym-1203526"></a>

## UE::Tasks::FCancellationTokenScope::FCancellationTokenScope

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 694 · function

```
UE::Tasks::FCancellationTokenScope::FCancellationTokenScope(FCancellationToken * CancellationToken)
```

Передаёт управление SetToken с аргументами CancellationToken. Сам вызов записан как отдельная инструкция.

AST · строки 694–697

```
696 Вызывает SetToken(CancellationToken)
```

<a id="sym-1203527"></a>

## UE::Tasks::FCancellationTokenScope::~FCancellationTokenScope

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 699 · function

```
UE::Tasks::FCancellationTokenScope::~FCancellationTokenScope()
```

AST · строки 699–705

```
701 Если (bHasActiveScope)
703   Записывает в Private::CancellationToken значение nullptr
```

<a id="sym-1203528"></a>

## UE::Tasks::FCancellationTokenScope::GetCurrentCancellationToken

Source/Runtime/Core/Private/Tasks/TaskPrivate.cpp, строка 707 · function

```
FCancellationToken * UE::Tasks::FCancellationTokenScope::GetCurrentCancellationToken()
```

AST · строки 707–710

```
709 Возвращает Private::CancellationToken
```

<a id="sym-1203529"></a>

## UE::Tests::as_volatile

Source/Runtime/Core/Private/Templates/ForwardLike.cpp, строка 11 · function

```
std::add_volatile_t<T> & UE::Tests::as_volatile(T & t)
```

Границы Ctags · строки 11–14

```
13 Возвращает t
```

<a id="sym-1203530"></a>

## UE::Tests::forward_like

Source/Runtime/Core/Private/Templates/ForwardLike.cpp, строка 17 · function

```
auto && UE::Tests::forward_like(U && x)
```

Границы Ctags · строки 17–73

```
21 Объявляет — constexpr bool is_adding_const = std::is_const_v<std::remove_reference_t<T>>;
22 Объявляет — constexpr bool is_adding_volatile = std::is_volatile_v<std::remove_reference_t<T>>;
23 Если (std::is_lvalue_reference_v<T&&>)
25   Если (is_adding_const)
27     Если (is_adding_volatile)
29       Возвращает as_volatile(std::as_const(x))
31     Иначе
33       Возвращает std::as_const(x)
36   Иначе
38     Если (is_adding_volatile)
40       Возвращает as_volatile(static_cast<U&>(x))
42     Иначе
44       Возвращает static_cast<U&>(x)
48 Иначе
50   Если (is_adding_const)
52     Если (is_adding_volatile)
54       Возвращает std::move(as_volatile(std::as_const(x)))
56     Иначе
58       Возвращает std::move(std::as_const(x))
61   Иначе
63     Если (is_adding_volatile)
65       Возвращает std::move(as_volatile(x))
67     Иначе
69       Возвращает std::move(x)
```

<a id="sym-1203531"></a>

## UE::Core::Private::Function::CheckCallable

Source/Runtime/Core/Private/Templates/Function.cpp, строка 7 · function

```
FORCENOINLINE void UE::Core::Private::Function::CheckCallable(void * Callable)
```

AST · строки 7–10

```
9 Вызывает checkf(Callable, TEXT("Attempting to call an unbound TFunction!"))
```

<a id="sym-1203532"></a>

## FTuplesTest::RunTest

Source/Runtime/Core/Private/Templates/TuplesTest.cpp, строка 301 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTuplesTest,"System.Core.Tuples.Smoke",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FTuplesTest::RunTest(const FString & Parameters)
```

AST · строки 301–341

```
306 Объявляет — auto TestTupleValuesImpl = [](auto&& TupleRef, const auto& Addresses) { VisitTupleElements( [](const auto& Element, const void* Address) { check(&Forward<decltype(Element)>(Element) == Address); }, Forward<decltype(TupleRef)>(TupleRef), Addresses ); };
318 Объявляет — auto TestTupleValues = [&](auto&& TupleRef, const auto& Addresses) { using TupleRefType = decltype(TupleRef); // Test as an lvalue tuple and as an rvalue tuple TestTupleValuesImpl(TupleRef, Addresses); TestTupleValuesImpl(Forward<decltype(TupleRef)>(TupleRef), Addresses); };
327 Объявляет — int Int = 5;
328 Объявляет — float Float = 3.14f;
329 Объявляет — char Char = 'x';
330 Объявляет — int Array[] = { 1, 2, 3 };
331 Объявляет — auto Addresses = MakeTuple(&Int, &Float, &Char, &Array[0]);
332 Вызывает TestTupleValues(TTuple<const int&, const float&, const char&, const int(&)[3]>(Int, Float, Char, Array), Addresses)
333 Вызывает TestTupleValues(TTuple<int&&, float&&, char&&, const int(&&)[3]>(MoveTemp(Int), MoveTemp(Float), MoveTemp(Char), MoveTemp(Array)), Addresses)
336 Объявляет — auto AddressesPair = MakeTuple(&Float, &Array[0]);
337 Вызывает TestTupleValues(TTuple<const float&, const int(&)[3]>(Float, Array), AddressesPair)
338 Вызывает TestTupleValues(TTuple<float&&, const int(&&)[3]>( MoveTemp(Float), MoveTemp(Array)), AddressesPair)
340 Возвращает true
```

<a id="sym-1203533"></a>

## FTuplesTest::RunTest::__anon6ca804a60102

Source/Runtime/Core/Private/Templates/TuplesTest.cpp, строка 307 · function

```
FTuplesTest::RunTest::__anon6ca804a60102(auto&& TupleRef, const auto& Addresses)
```

Лямбда AST · строки 307–316

```
306 Захват лямбды — []
308 Вызывает VisitTupleElements( [](const auto& Element, const void* Address) { check(&Forward<decltype(Element)>(Element) == Address); }, Forward<decltype(TupleRef)>(TupleRef), Addresses )
```

<a id="sym-1203534"></a>

## FTuplesTest::RunTest::__anon6ca804a60102::__anon6ca804a60202

Source/Runtime/Core/Private/Templates/TuplesTest.cpp, строка 310 · function

```
FTuplesTest::RunTest::__anon6ca804a60102::__anon6ca804a60202(const auto& Element, const void* Address)
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — []
311 Вызывает check(&Forward<decltype(Element)>(Element) == Address)
```

<a id="sym-1203535"></a>

## FTuplesTest::RunTest::__anon6ca804a60302

Source/Runtime/Core/Private/Templates/TuplesTest.cpp, строка 319 · function

```
FTuplesTest::RunTest::__anon6ca804a60302(auto&& TupleRef, const auto& Addresses)
```

Лямбда AST · строки 319–325

```
318 Захват лямбды — [&]
320 Операция — using TupleRefType = decltype(TupleRef);
323 Вызывает TestTupleValuesImpl(TupleRef, Addresses)
324 Вызывает TestTupleValuesImpl(Forward<decltype(TupleRef)>(TupleRef), Addresses)
```

<a id="sym-1203536"></a>

## FCheckScopeOutputDeviceError::FCheckScopeOutputDeviceError

Source/Runtime/Core/Private/Tests/CheckScope.cpp, строка 11 · function

```
FCheckScopeOutputDeviceError::FCheckScopeOutputDeviceError(FOutputDeviceError * Error,const ANSICHAR * Msg)
```

AST · строки 11–16

```
12 Инициализирует — : DeviceError(Error) , ExpectedMsg(Msg) , Count(0)
15 Пустое тело функции.
```

<a id="sym-1203537"></a>

## FCheckScopeOutputDeviceError::HandleError

Source/Runtime/Core/Private/Tests/CheckScope.cpp, строка 18 · function

```
void FCheckScopeOutputDeviceError::HandleError()
```

AST · строки 18–24

```
20 Если (DeviceError)
22   Вызывает DeviceError->HandleError()
```

<a id="sym-1203538"></a>

## FCheckScopeOutputDeviceError::Serialize

Source/Runtime/Core/Private/Tests/CheckScope.cpp, строка 26 · function

```
void FCheckScopeOutputDeviceError::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 26–41

```
28 Если (ExpectedMsg)
30   Объявляет — auto Str = StringCast<TCHAR>(ExpectedMsg);
31   Объявляет — auto Found = FPlatformString::Strstr(V, Str.Get());
32   Если (Found)
34     Операция — ++Count
37 Иначе
39   Операция — ++Count
```

<a id="sym-1203539"></a>

## FCheckScopeOutputDeviceError::SetDeviceError

Source/Runtime/Core/Private/Tests/CheckScope.cpp, строка 43 · function

```
void FCheckScopeOutputDeviceError::SetDeviceError(FOutputDeviceError * Error)
```

Выполняет присваивание DeviceError из Error. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в DeviceError значение Error
```

<a id="sym-1203540"></a>

## FCheckScopeOutputDeviceError::GetDeviceError

Source/Runtime/Core/Private/Tests/CheckScope.cpp, строка 48 · function

```
FOutputDeviceError * FCheckScopeOutputDeviceError::GetDeviceError() const
```

AST · строки 48–51

```
50 Возвращает DeviceError
```

<a id="sym-1203541"></a>

## FCheckScopeOutputDeviceError::GetCount

Source/Runtime/Core/Private/Tests/CheckScope.cpp, строка 53 · function

```
int FCheckScopeOutputDeviceError::GetCount()
```

AST · строки 53–53

```
53 Возвращает Count
```

<a id="sym-1203542"></a>

## FCheckScope::FCheckScope

Source/Runtime/Core/Private/Tests/CheckScope.cpp, строка 61 · function

```
FCheckScope::FCheckScope(const ANSICHAR * Msg)
```

AST · строки 61–75

```
62 Инициализирует — : DeviceError(new FCheckScopeOutputDeviceError(GError, Msg)) #if !UE_BUILD_SHIPPING , bIgnoreDebugger(GIgnoreDebugger) #else , bIgnoreDebugger(false) #endif , bCriticalError(GIsCriticalError)
70 Ветка препроцессора — #if !UE_BUILD_SHIPPING
71   Записывает в GIgnoreDebugger значение true
73 Записывает в GError значение DeviceError
74 Записывает в GIsCriticalError значение true
```

<a id="sym-1203543"></a>

## FCheckScope::FCheckScope

Source/Runtime/Core/Private/Tests/CheckScope.cpp, строка 77 · function

```
FCheckScope::FCheckScope()
```

AST · строки 77–80

```
78 Инициализирует — : FCheckScope(nullptr)
79 Пустое тело функции.
```

<a id="sym-1203544"></a>

## FCheckScope::~FCheckScope

Source/Runtime/Core/Private/Tests/CheckScope.cpp, строка 82 · function

```
FCheckScope::~FCheckScope()
```

AST · строки 82–90

```
84 Ветка препроцессора — #if !UE_BUILD_SHIPPING
85   Записывает в GIgnoreDebugger значение bIgnoreDebugger
87 Записывает в GError значение DeviceError->GetDeviceError()
88 Записывает в GIsCriticalError значение bCriticalError
89 Операция — delete DeviceError
```

<a id="sym-1203545"></a>

## FCheckScope::GetCount

Source/Runtime/Core/Private/Tests/CheckScope.cpp, строка 93 · function

```
int FCheckScope::GetCount()
```

Возвращает результат DeviceError->GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает DeviceError->GetCount()
```

<a id="sym-1203546"></a>

## __anon65da75f90102

Source/Runtime/Core/Private/Tests/EnsureScope.cpp, строка 7 · function

```
__anon65da75f90102(const FEnsureHandlerArgs&)
```

Лямбда AST · строки 7–7

```
7 Захват лямбды — []
7 Возвращает true
```

<a id="sym-1203547"></a>

## FEnsureScope::FEnsureScope

Source/Runtime/Core/Private/Tests/EnsureScope.cpp, строка 6 · function

```
FEnsureScope::FEnsureScope()
```

AST · строки 6–9

```
7 Инициализирует — : FEnsureScope([](const FEnsureHandlerArgs&) { return true; })
8 Пустое тело функции.
```

<a id="sym-1203548"></a>

## __anon65da75f90202

Source/Runtime/Core/Private/Tests/EnsureScope.cpp, строка 14 · function

```
__anon65da75f90202(const FEnsureHandlerArgs& Args)
```

Лямбда AST · строки 14–16

```
13 Захват лямбды — [ExpectedMsg]
15 Возвращает FPlatformString::Stricmp(ExpectedMsg, Args.Message) == 0
```

<a id="sym-1203549"></a>

## FEnsureScope::FEnsureScope

Source/Runtime/Core/Private/Tests/EnsureScope.cpp, строка 12 · function

```
FEnsureScope::FEnsureScope(const ANSICHAR * ExpectedMsg)
```

AST · строки 12–18

```
13 Инициализирует — : FEnsureScope([ExpectedMsg](const FEnsureHandlerArgs& Args) { return FPlatformString::Stricmp(ExpectedMsg, Args.Message) == 0; })
17 Пустое тело функции.
```

<a id="sym-1203550"></a>

## FEnsureScope::FEnsureScope

Source/Runtime/Core/Private/Tests/EnsureScope.cpp, строка 20 · function

```
FEnsureScope::FEnsureScope(TFunction<bool (const FEnsureHandlerArgs & Args)> EnsureFunc)
```

AST · строки 20–34

```
21 Инициализирует — : Count(0)
23 Ветка препроцессора — #if DO_ENSURE
24   Записывает в OldHandler значение SetEnsureHandler([this, EnsureFunc](const FEnsureHandlerArgs& Args) -> bool { bool Handled = EnsureFunc(Args); if (Handled) { ++Count; } return Handled; })
```

<a id="sym-1203551"></a>

## FEnsureScope::FEnsureScope::__anon65da75f90302

Source/Runtime/Core/Private/Tests/EnsureScope.cpp, строка 25 · function

```
bool FEnsureScope::FEnsureScope::__anon65da75f90302(const FEnsureHandlerArgs& Args)
```

Лямбда AST · строки 25–32

```
24 Захват лямбды — [this, EnsureFunc]
26 Объявляет — bool Handled = EnsureFunc(Args);
27 Если (Handled)
29   Операция — ++Count
31 Возвращает Handled
```

<a id="sym-1203552"></a>

## FEnsureScope::~FEnsureScope

Source/Runtime/Core/Private/Tests/EnsureScope.cpp, строка 36 · function

```
FEnsureScope::~FEnsureScope()
```

AST · строки 36–41

```
38 Ветка препроцессора — #if DO_ENSURE
39   Вызывает SetEnsureHandler(OldHandler)
```

<a id="sym-1203553"></a>

## FFileManagerReaderTest::RunTest

Source/Runtime/Core/Private/Tests/HAL/FileManagerTest.cpp, строка 11 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFileManagerReaderTest,"System.Core.HAL.FileManager.Reader",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FFileManagerReaderTest::RunTest(const FString & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 11–14

```
13 Возвращает true
```

<a id="sym-1203554"></a>

## TestA::~TestA

Source/Runtime/Core/Private/Tests/HAL/PlatformTest.cpp, строка 16 · function

```
TestA::~TestA()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1203555"></a>

## TestA::TestAA

Source/Runtime/Core/Private/Tests/HAL/PlatformTest.cpp, строка 17 · function

```
void TestA::TestAA()
```

AST · строки 17–20

```
19 Записывает в Space[0] значение 1
```

<a id="sym-1203556"></a>

## TestB::~TestB

Source/Runtime/Core/Private/Tests/HAL/PlatformTest.cpp, строка 27 · function

```
TestB::~TestB()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1203557"></a>

## TestB::TestBB

Source/Runtime/Core/Private/Tests/HAL/PlatformTest.cpp, строка 28 · function

```
void TestB::TestBB()
```

AST · строки 28–31

```
30 Записывает в Space[5] значение 1
```

<a id="sym-1203558"></a>

## FPlatformVerificationTest::RunTest

Source/Runtime/Core/Private/Tests/HAL/PlatformTest.cpp, строка 43 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPlatformVerificationTest,"System.Core.HAL.Platform Verification",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::SmokeFilter)bool FPlatformVerificationTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 43–85

```
45 Объявляет — PTRINT Offset1 = VTABLE_OFFSET(TestC, TestB);
46 Объявляет — PTRINT Offset2 = VTABLE_OFFSET(TestC, TestA);
47 Вызывает check(Offset1 == 64 + sizeof(void*))
48 Вызывает check(Offset2 == 0)
49 Объявляет — int32 Test = 0x12345678;
50 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
51   Вызывает check(*(uint8*)&Test == 0x78)
52   Ветка препроцессора — #else
53     Вызывает check(*(uint8*)&Test == 0x12)
56 Вызывает FPlatformMath::AutoTest()
58 Ветка препроцессора — #if WITH_EDITORONLY_DATA
59   Вызывает check(FPlatformProperties::HasEditorOnlyData())
60   Ветка препроцессора — #else
61     Вызывает check(!FPlatformProperties::HasEditorOnlyData())
64 Вызывает check(FPlatformProperties::HasEditorOnlyData() != FPlatformProperties::RequiresCookedData())
66 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
67   Вызывает check(FPlatformProperties::IsLittleEndian())
68   Ветка препроцессора — #else
69     Вызывает check(!FPlatformProperties::IsLittleEndian())
71 Вызывает check(FPlatformProperties::PlatformName())
73 Вызывает check(FString(FPlatformProperties::PlatformName()).Len() > 0)
75 Операция — static_assert(alignof(int32) == 4, "Align of int32 is not 4.");
77 Вызывает MS_ALIGN(16)
77 Объявляет — struct FTestAlign { uint8 Test; } GCC_ALIGN(16);
82 Операция — static_assert(alignof(FTestAlign) == 16, "Align of FTestAlign is not 16.");
84 Возвращает true
```

<a id="sym-1203559"></a>

## UE_CBFIELD_TYPE_ACCESSOR_NO_DEFAULT

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 51 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR_NO_DEFAULT(Object,IsObject,AsObjectView,FCbObjectView)
```

[Одноимённые определения макроса](macros.md#macro-1906)

<a id="sym-1203560"></a>

## UE_CBFIELD_TYPE_ACCESSOR_NO_DEFAULT

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 52 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR_NO_DEFAULT(UniformObject,IsObject,AsObjectView,FCbObjectView)
```

[Одноимённые определения макроса](macros.md#macro-1906)

<a id="sym-1203561"></a>

## UE_CBFIELD_TYPE_ACCESSOR_NO_DEFAULT

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 53 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR_NO_DEFAULT(Array,IsArray,AsArrayView,FCbArrayView)
```

[Одноимённые определения макроса](macros.md#macro-1906)

<a id="sym-1203562"></a>

## UE_CBFIELD_TYPE_ACCESSOR_NO_DEFAULT

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 54 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR_NO_DEFAULT(UniformArray,IsArray,AsArrayView,FCbArrayView)
```

[Одноимённые определения макроса](macros.md#macro-1906)

<a id="sym-1203563"></a>

## UE_CBFIELD_TYPE_ACCESSOR

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 55 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR(Binary,IsBinary,AsBinaryView,FMemoryView)
```

[Одноимённые определения макроса](macros.md#macro-1904)

<a id="sym-1203564"></a>

## UE_CBFIELD_TYPE_ACCESSOR

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 56 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR(String,IsString,AsString,FUtf8StringView)
```

[Одноимённые определения макроса](macros.md#macro-1904)

<a id="sym-1203565"></a>

## UE_CBFIELD_TYPE_ACCESSOR

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 57 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR(IntegerPositive,IsInteger,AsUInt64,uint64)
```

[Одноимённые определения макроса](macros.md#macro-1904)

<a id="sym-1203566"></a>

## UE_CBFIELD_TYPE_ACCESSOR

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 58 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR(IntegerNegative,IsInteger,AsInt64,int64)
```

[Одноимённые определения макроса](macros.md#macro-1904)

<a id="sym-1203567"></a>

## UE_CBFIELD_TYPE_ACCESSOR

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 59 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR(Float32,IsFloat,AsFloat,float)
```

[Одноимённые определения макроса](macros.md#macro-1904)

<a id="sym-1203568"></a>

## UE_CBFIELD_TYPE_ACCESSOR

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 60 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR(Float64,IsFloat,AsDouble,double)
```

[Одноимённые определения макроса](macros.md#macro-1904)

<a id="sym-1203569"></a>

## UE_CBFIELD_TYPE_ACCESSOR

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 61 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR(BoolFalse,IsBool,AsBool,bool)
```

[Одноимённые определения макроса](macros.md#macro-1904)

<a id="sym-1203570"></a>

## UE_CBFIELD_TYPE_ACCESSOR

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 62 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR(BoolTrue,IsBool,AsBool,bool)
```

[Одноимённые определения макроса](macros.md#macro-1904)

<a id="sym-1203571"></a>

## UE_CBFIELD_TYPE_ACCESSOR_EX

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 63 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR_EX(ObjectAttachment,IsObjectAttachment,AsObjectAttachment,FIoHash,const FIoHash &)
```

[Одноимённые определения макроса](macros.md#macro-1905)

<a id="sym-1203572"></a>

## UE_CBFIELD_TYPE_ACCESSOR_EX

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 64 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR_EX(BinaryAttachment,IsBinaryAttachment,AsBinaryAttachment,FIoHash,const FIoHash &)
```

[Одноимённые определения макроса](macros.md#macro-1905)

<a id="sym-1203573"></a>

## UE_CBFIELD_TYPE_ACCESSOR_EX

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 65 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR_EX(Hash,IsHash,AsHash,FIoHash,const FIoHash &)
```

[Одноимённые определения макроса](macros.md#macro-1905)

<a id="sym-1203574"></a>

## UE_CBFIELD_TYPE_ACCESSOR_EX

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 66 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR_EX(Uuid,IsUuid,AsUuid,FGuid,const FGuid &)
```

[Одноимённые определения макроса](macros.md#macro-1905)

<a id="sym-1203575"></a>

## UE_CBFIELD_TYPE_ACCESSOR

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 67 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR(DateTime,IsDateTime,AsDateTimeTicks,int64)
```

[Одноимённые определения макроса](macros.md#macro-1904)

<a id="sym-1203576"></a>

## UE_CBFIELD_TYPE_ACCESSOR

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 68 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR(TimeSpan,IsTimeSpan,AsTimeSpanTicks,int64)
```

[Одноимённые определения макроса](macros.md#macro-1904)

<a id="sym-1203577"></a>

## UE_CBFIELD_TYPE_ACCESSOR_EX

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 69 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR_EX(ObjectId,IsObjectId,AsObjectId,FCbObjectId,const FCbObjectId &)
```

[Одноимённые определения макроса](macros.md#macro-1905)

<a id="sym-1203578"></a>

## UE_CBFIELD_TYPE_ACCESSOR

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 70 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR(CustomById,IsCustomById,AsCustomById,FCbCustomById)
```

[Одноимённые определения макроса](macros.md#macro-1904)

<a id="sym-1203579"></a>

## UE_CBFIELD_TYPE_ACCESSOR

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 71 · prototype

```
UE_CBFIELD_TYPE_ACCESSOR(CustomByName,IsCustomByName,AsCustomByName,FCbCustomByName)
```

[Одноимённые определения макроса](macros.md#macro-1904)

<a id="sym-1203580"></a>

## FCbFieldObjectAccessors::AsType

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 76 · function

```
auto FCbFieldObjectAccessors::AsType(FCbField & Field,const FCbObject &)
```

Возвращает результат Field.AsObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает Field.AsObject()
```

<a id="sym-1203581"></a>

## FCbFieldArrayAccessors::AsType

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 82 · function

```
auto FCbFieldArrayAccessors::AsType(FCbField & Field,const FCbArray &)
```

Возвращает результат Field.AsArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает Field.AsArray()
```

<a id="sym-1203582"></a>

## FCbAttachmentAccessors::FIoHash

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 88 · prototype

```
FCbAttachmentAccessors::FIoHash(FCbFieldView::* AsType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1203583"></a>

## FCbFieldTestBase::TestEqual

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 99 · function

```
bool FCbFieldTestBase::TestEqual(const FString & What,const FCbArrayView & Actual,const FCbArrayView & Expected)
```

AST · строки 99–102

```
101 Возвращает TestTrue(What, Actual.Equals(Expected))
```

<a id="sym-1203584"></a>

## FCbFieldTestBase::TestEqual

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 104 · function

```
bool FCbFieldTestBase::TestEqual(const FString & What,const FCbArray & Actual,const FCbArray & Expected)
```

AST · строки 104–107

```
106 Возвращает TestTrue(What, Actual.Equals(Expected))
```

<a id="sym-1203585"></a>

## FCbFieldTestBase::TestEqual

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 109 · function

```
bool FCbFieldTestBase::TestEqual(const FString & What,const FCbObjectView & Actual,const FCbObjectView & Expected)
```

AST · строки 109–112

```
111 Возвращает TestTrue(What, Actual.Equals(Expected))
```

<a id="sym-1203586"></a>

## FCbFieldTestBase::TestEqual

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 114 · function

```
bool FCbFieldTestBase::TestEqual(const FString & What,const FCbObject & Actual,const FCbObject & Expected)
```

AST · строки 114–117

```
116 Возвращает TestTrue(What, Actual.Equals(Expected))
```

<a id="sym-1203587"></a>

## FCbFieldTestBase::TestEqual

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 119 · function

```
bool FCbFieldTestBase::TestEqual(const FString & What,const FCbCustomById & Actual,const FCbCustomById & Expected)
```

Возвращает результат TestTrue с аргументами What, Actual.Id == Expected.Id && Actual.Data == Expected.Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает TestTrue(What, Actual.Id == Expected.Id && Actual.Data == Expected.Data)
```

<a id="sym-1203588"></a>

## FCbFieldTestBase::TestEqual

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 124 · function

```
bool FCbFieldTestBase::TestEqual(const FString & What,const FCbCustomByName & Actual,const FCbCustomByName & Expected)
```

AST · строки 124–127

```
126 Возвращает TestTrue(What, Actual.Name.Equals(Expected.Name, ESearchCase::CaseSensitive) && Actual.Data == Expected.Data)
```

<a id="sym-1203589"></a>

## FCbFieldTestBase::TestEqualBytes

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 129 · function

```
bool FCbFieldTestBase::TestEqualBytes(const TCHAR * What,FMemoryView Actual,TArrayView<const uint8> Expected)
```

AST · строки 129–132

```
131 Возвращает TestTrue(What, Actual.EqualBytes(MakeMemoryView(Expected)))
```

<a id="sym-1203590"></a>

## FCbFieldTestBase::TestFieldNoClone

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 135 · function

```
void FCbFieldTestBase::TestFieldNoClone(const TCHAR * What,FieldArgType & Field,T ExpectedValue=T (),T DefaultValue=T (),ECbFieldError ExpectedError=ECbFieldError::None,const AccessorsType & Accessors=AccessorsType ())
```

AST · строки 135–147

```
137 Вызывает TestEqual(FString::Printf(TEXT("FCbFieldView::Is[Type](%s)"), What), Invoke(Accessors.IsType, Field), ExpectedError != ECbFieldError::TypeError)
138 Если (ExpectedError == ECbFieldError::None && !Field.IsBool())
140   Вызывает TestFalse(FString::Printf(TEXT("FCbFieldView::AsBool(%s) == false"), What), Field.AsBool())
141   Вызывает TestTrue(FString::Printf(TEXT("FCbFieldView::AsBool(%s) -> HasError()"), What), Field.HasError())
142   Вызывает TestEqual(FString::Printf(TEXT("FCbFieldView::AsBool(%s) -> GetError() == TypeError"), What), Field.GetError(), ECbFieldError::TypeError)
144 Вызывает TestEqual(FString::Printf(TEXT("FCbFieldView::As[Type](%s) -> Equal"), What), Invoke(Accessors.AsType, Field, DefaultValue), ExpectedValue)
145 Вызывает TestEqual(FString::Printf(TEXT("FCbFieldView::As[Type](%s) -> HasError()"), What), Field.HasError(), ExpectedError != ECbFieldError::None)
146 Вызывает TestEqual(FString::Printf(TEXT("FCbFieldView::As[Type](%s) -> GetError()"), What), Field.GetError(), ExpectedError)
```

<a id="sym-1203591"></a>

## FCbFieldTestBase::TestFieldBytesNoClone

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 150 · function

```
void FCbFieldTestBase::TestFieldBytesNoClone(const TCHAR * What,TArrayView<const uint8> Value,T ExpectedValue=T (),T DefaultValue=T (),ECbFieldError ExpectedError=ECbFieldError::None,const AccessorsType & Accessors=AccessorsType ())
```

AST · строки 150–154

```
152 Объявляет — FCbFieldView Field(Value.GetData(), FieldType);
153 Вызывает TestFieldNoClone<FieldType>(What, Field, ExpectedValue, DefaultValue, ExpectedError, Accessors)
```

<a id="sym-1203592"></a>

## FCbFieldTestBase::TestField

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 157 · function

```
void FCbFieldTestBase::TestField(const TCHAR * What,FCbFieldView & Field,T ExpectedValue=T (),T DefaultValue=T (),ECbFieldError ExpectedError=ECbFieldError::None,const AccessorsType & Accessors=AccessorsType ())
```

AST · строки 157–163

```
159 Вызывает TestFieldNoClone<FieldType>(What, Field, ExpectedValue, DefaultValue, ExpectedError, Accessors)
160 Объявляет — FCbField FieldClone = FCbField::Clone(Field);
161 Вызывает TestFieldNoClone<FieldType>(*FString::Printf(TEXT("%s, Clone"), What), FieldClone, ExpectedValue, DefaultValue, ExpectedError, Accessors)
162 Вызывает TestTrue(FString::Printf(TEXT("FCbFieldView::Equals(%s)"), What), Field.Equals(FieldClone))
```

<a id="sym-1203593"></a>

## FCbFieldTestBase::TestFieldBytes

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 166 · function

```
void FCbFieldTestBase::TestFieldBytes(const TCHAR * What,TArrayView<const uint8> Value,T ExpectedValue=T (),T DefaultValue=T (),ECbFieldError ExpectedError=ECbFieldError::None,const AccessorsType & Accessors=AccessorsType ())
```

AST · строки 166–174

```
168 Объявляет — FCbFieldView Field(Value.GetData(), FieldType);
169 Вызывает TestEqual(FString::Printf(TEXT("FCbFieldView::GetSize(%s)"), What), Field.GetSize(), uint64(Value.Num()) + uint64(FCbFieldType::HasFieldType(FieldType) ? 0 : 1))
170 Вызывает TestTrue(FString::Printf(TEXT("FCbFieldView::HasValue(%s)"), What), Field.HasValue())
171 Вызывает TestFalse(FString::Printf(TEXT("FCbFieldView::HasError(%s) == false"), What), Field.HasError())
172 Вызывает TestEqual(FString::Printf(TEXT("FCbFieldView::GetError(%s) == None"), What), Field.GetError(), ECbFieldError::None)
173 Вызывает TestField<FieldType>(What, Field, ExpectedValue, DefaultValue, ExpectedError, Accessors)
```

<a id="sym-1203594"></a>

## FCbFieldTestBase::TestFieldError

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 177 · function

```
void FCbFieldTestBase::TestFieldError(const TCHAR * What,FieldArgType & Field,ECbFieldError ExpectedError,T ExpectedValue=T (),const AccessorsType & Accessors=AccessorsType ())
```

AST · строки 177–180

```
179 Вызывает TestFieldNoClone<FieldType>(What, Field, ExpectedValue, ExpectedValue, ExpectedError, Accessors)
```

<a id="sym-1203595"></a>

## FCbFieldTestBase::TestFieldBytesError

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 183 · function

```
void FCbFieldTestBase::TestFieldBytesError(const TCHAR * What,TArrayView<const uint8> Value,ECbFieldError ExpectedError,T ExpectedValue=T (),const AccessorsType & Accessors=AccessorsType ())
```

AST · строки 183–187

```
185 Объявляет — FCbFieldView Field(Value.GetData(), FieldType);
186 Вызывает TestFieldError<FieldType>(What, Field, ExpectedError, ExpectedValue, Accessors)
```

<a id="sym-1203596"></a>

## FCbFieldNoneTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 193 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldNoneTest,FCbFieldTestBase,"System.Core.Serialization.CbField.None",CompactBinaryTestFlags)bool FCbFieldNoneTest::RunTest(const FString & Parameters)
```

AST · строки 193–292

```
197 Объявляет — constexpr FCbFieldView DefaultField;
198 Операция — static_assert(!DefaultField.HasName(), "Error in HasName()");
199 Операция — static_assert(!DefaultField.HasValue(), "Error in HasValue()");
200 Операция — static_assert(!DefaultField.HasError(), "Error in HasError()");
201 Операция — static_assert(DefaultField.GetError() == ECbFieldError::None, "Error in GetError()");
202 Вызывает TestEqual(TEXT("FCbFieldView()::GetSize() == 1"), DefaultField.GetSize(), uint64(1))
203 Вызывает TestEqual(TEXT("FCbFieldView()::GetName().Len() == 0"), DefaultField.GetName().Len(), 0)
204 Вызывает TestFalse(TEXT("!FCbFieldView()::HasName()"), DefaultField.HasName())
205 Вызывает TestFalse(TEXT("!FCbFieldView()::HasValue()"), DefaultField.HasValue())
206 Вызывает TestFalse(TEXT("!FCbFieldView()::HasError()"), DefaultField.HasError())
207 Вызывает TestEqual(TEXT("FCbFieldView()::GetError() == None"), DefaultField.GetError(), ECbFieldError::None)
208 Вызывает TestEqual(TEXT("FCbFieldView()::GetHash()"), DefaultField.GetHash(), FIoHash::HashBuffer(MakeMemoryView<uint8>({uint8(ECbFieldType::None)})))
209 Объявляет — FMemoryView View;
210 Вызывает TestFalse(TEXT("FCbFieldView()::TryGetView()"), DefaultField.TryGetView(View))
215 Объявляет — FCbFieldView NoneField(nullptr, ECbFieldType::None);
216 Вызывает TestEqual(TEXT("FCbFieldView(None)::GetSize() == 1"), NoneField.GetSize(), uint64(1))
217 Вызывает TestEqual(TEXT("FCbFieldView(None)::GetName().Len() == 0"), NoneField.GetName().Len(), 0)
218 Вызывает TestFalse(TEXT("!FCbFieldView(None)::HasName()"), NoneField.HasName())
219 Вызывает TestFalse(TEXT("!FCbFieldView(None)::HasValue()"), NoneField.HasValue())
220 Вызывает TestFalse(TEXT("!FCbFieldView(None)::HasError()"), NoneField.HasError())
221 Вызывает TestEqual(TEXT("FCbFieldView(None)::GetError() == None"), NoneField.GetError(), ECbFieldError::None)
222 Вызывает TestEqual(TEXT("FCbFieldView(None)::GetHash()"), NoneField.GetHash(), FCbFieldView().GetHash())
223 Объявляет — FMemoryView View;
224 Вызывает TestFalse(TEXT("FCbFieldView(None)::TryGetView()"), NoneField.TryGetView(View))
229 Объявляет — constexpr ECbFieldType FieldType = ECbFieldType::None | ECbFieldType::HasFieldName;
230 Объявляет — constexpr const ANSICHAR NoneBytes[] = { ANSICHAR(FieldType), 4, 'N', 'a', 'm', 'e' };
231 Объявляет — FCbFieldView NoneField(NoneBytes);
232 Вызывает TestEqual(TEXT("FCbFieldView(None|Type|Name)::GetSize()"), NoneField.GetSize(), uint64(sizeof(NoneBytes)))
233 Вызывает TestEqual(TEXT("FCbFieldView(None|Type|Name)::GetName()"), NoneField.GetName(), UTF8TEXTVIEW("Name"))
234 Вызывает TestTrue(TEXT("FCbFieldView(None|Type|Name)::HasName()"), NoneField.HasName())
235 Вызывает TestFalse(TEXT("!FCbFieldView(None|Type|Name)::HasValue()"), NoneField.HasValue())
236 Вызывает TestEqual(TEXT("FCbFieldView(None|Type|Name)::GetHash()"), NoneField.GetHash(), FIoHash::HashBuffer(MakeMemoryView(NoneBytes)))
237 Объявляет — FMemoryView View;
238 Вызывает TestTrue(TEXT("FCbFieldView(None|Type|Name)::TryGetView()"), NoneField.TryGetView(View) && View == MakeMemoryView(NoneBytes))
240 Объявляет — uint8 CopyBytes[sizeof(NoneBytes)];
241 Вызывает NoneField.CopyTo(MakeMemoryView(CopyBytes))
242 Вызывает TestTrue(TEXT("FCbFieldView(None|Type|Name)::CopyTo()"), MakeMemoryView(NoneBytes).EqualBytes(MakeMemoryView(CopyBytes)))
247 Объявляет — constexpr ECbFieldType FieldType = ECbFieldType::None;
248 Объявляет — constexpr const ANSICHAR NoneBytes[] = { ANSICHAR(FieldType) };
249 Объявляет — FCbFieldView NoneField(NoneBytes);
250 Вызывает TestEqual(TEXT("FCbFieldView(None|Type)::GetSize()"), NoneField.GetSize(), uint64(sizeof(NoneBytes)))
251 Вызывает TestEqual(TEXT("FCbFieldView(None|Type)::GetName()"), NoneField.GetName().Len(), 0)
252 Вызывает TestFalse(TEXT("FCbFieldView(None|Type)::HasName()"), NoneField.HasName())
253 Вызывает TestFalse(TEXT("!FCbFieldView(None|Type)::HasValue()"), NoneField.HasValue())
254 Вызывает TestEqual(TEXT("FCbFieldView(None|Type)::GetHash()"), NoneField.GetHash(), FCbFieldView().GetHash())
255 Объявляет — FMemoryView View;
256 Вызывает TestTrue(TEXT("FCbFieldView(None|Type)::TryGetView()"), NoneField.TryGetView(View) && View == MakeMemoryView(NoneBytes))
261 Объявляет — constexpr ECbFieldType FieldType = ECbFieldType::None | ECbFieldType::HasFieldName;
262 Объявляет — constexpr const ANSICHAR NoneBytes[] = { ANSICHAR(FieldType), 4, 'N', 'a', 'm', 'e' };
263 Объявляет — FCbFieldView NoneField(NoneBytes + 1, FieldType);
264 Вызывает TestEqual(TEXT("FCbFieldView(None|Name)::GetSize()"), NoneField.GetSize(), uint64(sizeof(NoneBytes)))
265 Вызывает TestEqual(TEXT("FCbFieldView(None|Name)::GetName()"), NoneField.GetName(), UTF8TEXTVIEW("Name"))
266 Вызывает TestTrue(TEXT("FCbFieldView(None|Name)::HasName()"), NoneField.HasName())
267 Вызывает TestFalse(TEXT("!FCbFieldView(None|Name)::HasValue()"), NoneField.HasValue())
268 Вызывает TestEqual(TEXT("FCbFieldView(None|Name)::GetHash()"), NoneField.GetHash(), FIoHash::HashBuffer(MakeMemoryView(NoneBytes)))
269 Объявляет — FMemoryView View;
270 Вызывает TestFalse(TEXT("FCbFieldView(None|Name)::TryGetView()"), NoneField.TryGetView(View))
272 Объявляет — uint8 CopyBytes[sizeof(NoneBytes)];
273 Вызывает NoneField.CopyTo(MakeMemoryView(CopyBytes))
274 Вызывает TestTrue(TEXT("FCbFieldView(None|Name)::CopyTo()"), MakeMemoryView(NoneBytes).EqualBytes(MakeMemoryView(CopyBytes)))
279 Объявляет — constexpr ECbFieldType FieldType = ECbFieldType::None | ECbFieldType::HasFieldName;
280 Объявляет — constexpr const uint8 NoneBytes[] = { uint8(FieldType), 0 };
281 Объявляет — FCbFieldView NoneField(NoneBytes + 1, FieldType);
282 Вызывает TestEqual(TEXT("FCbFieldView(None|EmptyName)::GetSize()"), NoneField.GetSize(), uint64(sizeof(NoneBytes)))
283 Вызывает TestEqual(TEXT("FCbFieldView(None|EmptyName)::GetName()"), NoneField.GetName(), UTF8TEXTVIEW(""))
284 Вызывает TestTrue(TEXT("FCbFieldView(None|EmptyName)::HasName()"), NoneField.HasName())
285 Вызывает TestFalse(TEXT("!FCbFieldView(None|EmptyName)::HasValue()"), NoneField.HasValue())
286 Вызывает TestEqual(TEXT("FCbFieldView(None|EmptyName)::GetHash()"), NoneField.GetHash(), FIoHash::HashBuffer(MakeMemoryView(NoneBytes)))
287 Объявляет — FMemoryView View;
288 Вызывает TestFalse(TEXT("FCbFieldView(None|EmptyName)::TryGetView()"), NoneField.TryGetView(View))
291 Возвращает true
```

<a id="sym-1203597"></a>

## FCbFieldNullTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 295 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldNullTest,FCbFieldTestBase,"System.Core.Serialization.CbField.Null",CompactBinaryTestFlags)bool FCbFieldNullTest::RunTest(const FString & Parameters)
```

AST · строки 295–315

```
299 Объявляет — FCbFieldView NullField(nullptr, ECbFieldType::Null);
300 Вызывает TestEqual(TEXT("FCbFieldView(Null)::GetSize() == 1"), NullField.GetSize(), uint64(1))
301 Вызывает TestTrue(TEXT("FCbFieldView(Null)::IsNull()"), NullField.IsNull())
302 Вызывает TestTrue(TEXT("FCbFieldView(Null)::HasValue()"), NullField.HasValue())
303 Вызывает TestFalse(TEXT("!FCbFieldView(Null)::HasError()"), NullField.HasError())
304 Вызывает TestEqual(TEXT("FCbFieldView(Null)::GetError() == None"), NullField.GetError(), ECbFieldError::None)
305 Вызывает TestEqual(TEXT("FCbFieldView(Null)::GetHash()"), NullField.GetHash(), FIoHash::HashBuffer(MakeMemoryView<uint8>({uint8(ECbFieldType::Null)})))
310 Объявляет — FCbFieldView Field;
311 Вызывает TestFalse(TEXT("FCbFieldView(None)::IsNull()"), Field.IsNull())
314 Возвращает true
```

<a id="sym-1203598"></a>

## FCbFieldObjectTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 318 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldObjectTest,FCbFieldTestBase,"System.Core.Serialization.CbField.Object",CompactBinaryTestFlags)bool FCbFieldObjectTest::RunTest(const FString & Parameters)
```

AST · строки 318–534

```
320 Операция — static_assert(!std::is_constructible<FCbFieldView, const FCbObjectView&>::value, "Invalid constructor for FCbFieldView");
321 Операция — static_assert(!std::is_assignable<FCbFieldView, const FCbObjectView&>::value, "Invalid assignment for FCbFieldView");
322 Операция — static_assert(!std::is_convertible<FCbFieldView, FCbObjectView>::value, "Invalid conversion to FCbObjectView");
323 Операция — static_assert(!std::is_assignable<FCbObjectView, const FCbFieldView&>::value, "Invalid assignment for FCbObjectView");
325 Объявляет — auto TestIntObject = [this](const FCbObjectView& Object, int32 ExpectedNum, uint64 ExpectedValueSize) { TestEqual(TEXT("FCbFieldView(Object)::AsObjectView().GetSize()"), Object.GetSize(), ExpectedValueSize + sizeof(ECbFieldType)); int32 ActualNum = 0; for (FCbFieldViewIterator It = Object.CreateViewIterator(); It; ++It) { ++ActualNum; TestNotEqual(TEXT("FCbFieldView(Object) Iterator Name"), It->GetName().Len(), 0); TestEqual(TEXT("FCbFieldView(Object) Iterator"), It->AsInt32(), ActualNum); } TestEqual(TEXT("FCbFieldView(Object)::AsObjectView().CreateViewIterator() -> Count"), ActualNum, ExpectedNum); ActualNum = 0; for (FCbFieldView Field : Object) { ++ActualNum; TestNotEqual(TEXT("FCbFieldView(Object) Iterator Name"), Field.GetName().Len(), 0); TestEqual(TEXT("FCbFieldView(Object) Range"), Field.AsInt32(), ActualNum); } TestEqual(TEXT("FCbFieldView(Object)::AsObjectView() Range -> Count"), ActualNum, ExpectedNum); ActualNum = 0; for (FCbFieldView Field : Object.AsFieldView()) { ++ActualNum; TestNotEqual(TEXT("FCbFieldView(ObjectField) Iterator Name"), Field.GetName().Len(), 0); TestEqual(TEXT("FCbFieldView(ObjectField) Range"), Field.AsInt32(), ActualNum); } TestEqual(TEXT("FCbFieldView(ObjectField)::AsObjectView() Range -> Count"), ActualNum, ExpectedNum); };
358 Вызывает TestFieldBytes<ECbFieldType::Object>(TEXT("Object, Empty"), {0})
362 Объявляет — FCbObjectView Object;
363 Вызывает TestIntObject(Object, 0, 1)
366 Вызывает TestFalse(TEXT("FCbObjectView()::Find(Missing)"), Object.FindView(UTF8TEXTVIEW("Field")).HasValue())
367 Вызывает TestFalse(TEXT("FCbObjectView()::FindViewIgnoreCase(Missing)"), Object.FindViewIgnoreCase(UTF8TEXTVIEW("Field")).HasValue())
368 Вызывает TestFalse(TEXT("FCbObjectView()::operator[](Missing)"), Object[UTF8TEXTVIEW("Field")].HasValue())
371 Объявляет — FCbFieldViewIterator It = Object.CreateViewIterator();
372 Вызывает TestFalse(TEXT("FCbObjectView()::CreateViewIterator() At End"), bool(It))
373 Вызывает TestTrue(TEXT("FCbObjectView()::CreateViewIterator() At End"), !It)
374 Цикл — for (int Count = 16; Count > 0; --Count)
376   Операция — ++It
377   Операция — (void)It->AsInt32()
379 Вызывает TestFalse(TEXT("FCbObjectView()::CreateViewIterator() At End"), bool(It))
380 Вызывает TestTrue(TEXT("FCbObjectView()::CreateViewIterator() At End"), !It)
385 Объявляет — constexpr uint8 IntType = uint8(ECbFieldType::HasFieldName | ECbFieldType::IntegerPositive);
386 Объявляет — const uint8 Value[] = { 12, IntType, 1, 'A', 1, IntType, 1, 'B', 2, IntType, 1, 'C', 3 };
387 Объявляет — FCbFieldView Field(Value, ECbFieldType::Object);
388 Вызывает TestField<ECbFieldType::Object>(TEXT("Object, NotEmpty"), Field, FCbObjectView(Value, ECbFieldType::Object))
389 Объявляет — FCbObject Object = FCbObject::Clone(Field.AsObjectView());
390 Вызывает TestIntObject(Object, 3, sizeof(Value))
391 Вызывает TestIntObject(Field.AsObjectView(), 3, sizeof(Value))
392 Вызывает TestTrue(TEXT("FCbObjectView::Equals()"), Object.Equals(Field.AsObjectView()))
393 Вызывает TestEqual(TEXT("FCbObjectView::Find()"), Object.FindView(ANSITEXTVIEW("B")).AsInt32(), 2)
394 Вызывает TestEqual(TEXT("FCbObjectView::Find()"), Object.FindView(ANSITEXTVIEW("b")).AsInt32(4), 4)
395 Вызывает TestEqual(TEXT("FCbObjectView::FindViewIgnoreCase()"), Object.FindViewIgnoreCase(ANSITEXTVIEW("B")).AsInt32(), 2)
396 Вызывает TestEqual(TEXT("FCbObjectView::FindViewIgnoreCase()"), Object.FindViewIgnoreCase(ANSITEXTVIEW("b")).AsInt32(), 2)
397 Вызывает TestEqual(TEXT("FCbObjectView::operator[]"), Object[ANSITEXTVIEW("B")].AsInt32(), 2)
398 Вызывает TestEqual(TEXT("FCbObjectView::operator[]"), Object[ANSITEXTVIEW("b")].AsInt32(4), 4)
403 Объявляет — constexpr uint8 IntType = uint8(ECbFieldType::HasFieldName | ECbFieldType::IntegerPositive);
404 Объявляет — const uint8 Value[] = { 10, IntType, 1, 'A', 1, 1, 'B', 2, 1, 'C', 3 };
405 Объявляет — FCbFieldView Field(Value, ECbFieldType::UniformObject);
406 Вызывает TestField<ECbFieldType::UniformObject>(TEXT("UniformObject, NotEmpty"), Field, FCbObjectView(Value, ECbFieldType::UniformObject))
407 Объявляет — FCbObject Object = FCbObject::Clone(Field.AsObjectView());
408 Вызывает TestIntObject(Object, 3, sizeof(Value))
409 Вызывает TestIntObject(Field.AsObjectView(), 3, sizeof(Value))
410 Вызывает TestTrue(TEXT("FCbObjectView(Uniform)::Equals()"), Object.Equals(Field.AsObjectView()))
411 Вызывает TestEqual(TEXT("FCbObjectView(Uniform)::Find()"), Object.FindView(ANSITEXTVIEW("B")).AsInt32(), 2)
412 Вызывает TestEqual(TEXT("FCbObjectView(Uniform)::Find()"), Object.Find(ANSITEXTVIEW("B")).AsInt32(), 2)
413 Вызывает TestEqual(TEXT("FCbObjectView(Uniform)::Find()"), Object.FindView(ANSITEXTVIEW("b")).AsInt32(4), 4)
414 Вызывает TestEqual(TEXT("FCbObjectView(Uniform)::Find()"), Object.Find(ANSITEXTVIEW("b")).AsInt32(4), 4)
415 Вызывает TestEqual(TEXT("FCbObjectView(Uniform)::FindViewIgnoreCase()"), Object.FindViewIgnoreCase(ANSITEXTVIEW("B")).AsInt32(), 2)
416 Вызывает TestEqual(TEXT("FCbObjectView(Uniform)::FindViewIgnoreCase()"), Object.FindIgnoreCase(ANSITEXTVIEW("B")).AsInt32(), 2)
417 Вызывает TestEqual(TEXT("FCbObjectView(Uniform)::FindViewIgnoreCase()"), Object.FindViewIgnoreCase(ANSITEXTVIEW("b")).AsInt32(), 2)
418 Вызывает TestEqual(TEXT("FCbObjectView(Uniform)::FindViewIgnoreCase()"), Object.FindIgnoreCase(ANSITEXTVIEW("b")).AsInt32(), 2)
419 Вызывает TestEqual(TEXT("FCbObjectView(Uniform)::operator[]"), Object[ANSITEXTVIEW("B")].AsInt32(), 2)
420 Вызывает TestEqual(TEXT("FCbObjectView(Uniform)::operator[]"), Object[ANSITEXTVIEW("b")].AsInt32(4), 4)
422 Вызывает TestTrue(TEXT("FCbObject::AsField()"), Object.GetOuterBuffer() == Object.AsField().AsObject().GetOuterBuffer())
425 Объявляет — const uint8 NamedValue[] = { 1, 'O', 10, IntType, 1, 'A', 1, 1, 'B', 2, 1, 'C', 3 };
426 Объявляет — FCbFieldView NamedField(NamedValue, ECbFieldType::UniformObject | ECbFieldType::HasFieldName);
427 Вызывает TestTrue(TEXT("FCbObjectView::Equals()"), Field.AsObjectView().Equals(NamedField.AsObjectView()))
428 Вызывает TestTrue(TEXT("FCbObjectView::AsFieldView().Equals()"), Field.Equals(Field.AsObjectView().AsFieldView()))
429 Вызывает TestTrue(TEXT("FCbObjectView::AsFieldView().Equals()"), NamedField.RemoveName().Equals(NamedField.AsObjectView().AsFieldView()))
432 Объявляет — uint8 CopyBytes[sizeof(Value) + 1];
433 Вызывает Field.AsObjectView().CopyTo(MakeMemoryView(CopyBytes))
434 Вызывает TestTrue(TEXT("FCbObjectView(NoType)::CopyTo()"), MakeMemoryView(Value).EqualBytes(MakeMemoryView(CopyBytes) + 1))
435 Вызывает NamedField.AsObjectView().CopyTo(MakeMemoryView(CopyBytes))
436 Вызывает TestTrue(TEXT("FCbObjectView(NoType, Name)::CopyTo()"), MakeMemoryView(Value).EqualBytes(MakeMemoryView(CopyBytes) + 1))
439 Объявляет — FMemoryView View;
440 Вызывает TestTrue(TEXT("FCbObjectView(Clone)::TryGetView()"), Object.TryGetView(View) && View == Object.GetOuterBuffer().GetView())
441 Вызывает TestFalse(TEXT("FCbObjectView(NoType)::TryGetView()"), Field.AsObjectView().TryGetView(View))
442 Вызывает TestFalse(TEXT("FCbObjectView(Name)::TryGetView()"), NamedField.AsObjectView().TryGetView(View))
445 Вызывает TestTrue(TEXT("FCbObjectView(Clone)::GetBuffer()"), Object.GetBuffer().ToShared().GetView() == Object.GetOuterBuffer().GetView())
446 Вызывает TestTrue(TEXT("FCbObjectView(NoType)::GetBuffer()"), FCbField::MakeView(Field).AsObject().GetBuffer().ToShared().GetView().EqualBytes(Object.GetOuterBuffer().GetView()))
447 Вызывает TestTrue(TEXT("FCbObjectView(Name)::GetBuffer()"), FCbField::MakeView(NamedField).AsObject().GetBuffer().ToShared().GetView().EqualBytes(Object.GetOuterBuffer().GetView()))
452 Объявляет — FCbFieldView FieldView;
453 Вызывает TestFieldError<ECbFieldType::Object>(TEXT("Object, None, View"), FieldView, ECbFieldError::TypeError)
454 Объявляет — FCbField Field;
455 Вызывает TestFieldError<ECbFieldType::Object, FCbObject, FCbFieldObjectAccessors>(TEXT("Object, None"), Field, ECbFieldError::TypeError)
460 Объявляет — const uint8 ObjectType = uint8(ECbFieldType::Object | ECbFieldType::HasFieldName);
461 Объявляет — const uint8 Buffer[] = { ObjectType, 3, 'K', 'e', 'y', 4, uint8(ECbFieldType::HasFieldName | ECbFieldType::IntegerPositive), 1, 'F', 8 };
462 Объявляет — const FCbObjectView Object(Buffer);
463 Вызывает TestEqual(TEXT("FCbObjectView(ObjectWithName)::GetSize()"), Object.GetSize(), uint64(6))
464 Объявляет — const FCbObject ObjectClone = FCbObject::Clone(Object);
465 Вызывает TestEqual(TEXT("FCbObject(ObjectWithName)::GetSize()"), ObjectClone.GetSize(), uint64(6))
466 Вызывает TestTrue(TEXT("FCbObjectView::Equals()"), Object.Equals(ObjectClone))
467 Вызывает TestEqual(TEXT("FCbObjectView::GetHash()"), ObjectClone.GetHash(), Object.GetHash())
468 Цикл — for (FCbFieldIterator It = ObjectClone.CreateIterator(); It; ++It)
470   Объявляет — FCbField Field = *It;
471   Вызывает TestEqual(TEXT("FCbObject::CreateIterator().GetName()"), Field.GetName(), UTF8TEXTVIEW("F"))
472   Вызывает TestEqual(TEXT("FCbObject::CreateIterator().AsInt32()"), Field.AsInt32(), 8)
473   Вызывает TestTrue(TEXT("FCbObject::CreateIterator().IsOwned()"), Field.IsOwned())
475 Цикл — for (FCbFieldIterator It = ObjectClone.CreateIterator(), End; It != End; ++It)
478 Перебор — for (FCbField Field : ObjectClone)
483 Объявляет — uint8 CopyBytes[6];
484 Вызывает Object.CopyTo(MakeMemoryView(CopyBytes))
485 Вызывает TestTrue(TEXT("FCbObjectView(Name)::CopyTo()"), ObjectClone.GetOuterBuffer().GetView().EqualBytes(MakeMemoryView(CopyBytes)))
486 Вызывает ObjectClone.CopyTo(MakeMemoryView(CopyBytes))
487 Вызывает TestTrue(TEXT("FCbObjectView()::CopyTo()"), ObjectClone.GetOuterBuffer().GetView().EqualBytes(MakeMemoryView(CopyBytes)))
490 Вызывает TestTrue(TEXT("FCbField(ObjectWithName)::GetBuffer()"), FCbField(FSharedBuffer::MakeView(MakeMemoryView(Buffer))).GetBuffer().ToShared().GetView().EqualBytes(MakeMemoryView(Buffer)))
491 Вызывает TestTrue(TEXT("FCbField(ObjectWithNameNoType)::GetBuffer()"), FCbField(FCbFieldView(Buffer + 1, ECbFieldType(ObjectType)), FSharedBuffer::MakeView(MakeMemoryView(Buffer))).GetBuffer().ToShared().GetView().EqualBytes(MakeMemoryView(Buffer)))
495 Вызывает TestFalse(TEXT("FCbObject()[Missing]"), ObjectClone[ANSITEXTVIEW("M")].HasValue())
496 Вызывает TestFalse(TEXT("FCbField(Object)[Missing]"), ObjectClone.AsField()[ANSITEXTVIEW("M")].HasValue())
501 Объявляет — uint32 Count = 0;
502 Объявляет — FCbObjectView Object;
503 Перебор — for (FCbFieldView Field : FCbFieldViewIterator::MakeSingle(Object.AsFieldView()))
505   Вызывает TestTrue(TEXT("FCbObjectView::AsFieldView() as Iterator"), Field.IsObject())
506   Операция — ++Count
508 Вызывает TestEqual(TEXT("FCbObjectView::AsFieldView() as Iterator Count"), Count, 1u)
513 Объявляет — uint32 Count = 0;
514 Объявляет — FCbObject Object;
515 Вызывает Object.MakeOwned()
516 Перебор — for (FCbField Field : FCbFieldIterator::MakeSingle(Object.AsField()))
518   Вызывает TestTrue(TEXT("FCbObject::AsFieldView() as Iterator"), Field.IsObject())
519   Операция — ++Count
521 Вызывает TestEqual(TEXT("FCbObject::AsFieldView() as Iterator Count"), Count, 1u)
526 Объявляет — const uint8 Buffer[] = { uint8(ECbFieldType::Object), 0 };
527 Объявляет — const FCbObject Object = FCbObject::Clone(Buffer);
528 Перебор — for (FCbField& Field : Object)
533 Возвращает true
```

<a id="sym-1203599"></a>

## FCbFieldObjectTest::RunTest::__anon04e410a60102

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 326 · function

```
FCbFieldObjectTest::RunTest::__anon04e410a60102(const FCbObjectView& Object, int32 ExpectedNum, uint64 ExpectedValueSize)
```

Лямбда AST · строки 326–355

```
325 Захват лямбды — [this]
327 Вызывает TestEqual(TEXT("FCbFieldView(Object)::AsObjectView().GetSize()"), Object.GetSize(), ExpectedValueSize + sizeof(ECbFieldType))
329 Объявляет — int32 ActualNum = 0;
330 Цикл — for (FCbFieldViewIterator It = Object.CreateViewIterator(); It; ++It)
332   Операция — ++ActualNum
333   Вызывает TestNotEqual(TEXT("FCbFieldView(Object) Iterator Name"), It->GetName().Len(), 0)
334   Вызывает TestEqual(TEXT("FCbFieldView(Object) Iterator"), It->AsInt32(), ActualNum)
336 Вызывает TestEqual(TEXT("FCbFieldView(Object)::AsObjectView().CreateViewIterator() -> Count"), ActualNum, ExpectedNum)
338 Записывает в ActualNum значение 0
339 Перебор — for (FCbFieldView Field : Object)
341   Операция — ++ActualNum
342   Вызывает TestNotEqual(TEXT("FCbFieldView(Object) Iterator Name"), Field.GetName().Len(), 0)
343   Вызывает TestEqual(TEXT("FCbFieldView(Object) Range"), Field.AsInt32(), ActualNum)
345 Вызывает TestEqual(TEXT("FCbFieldView(Object)::AsObjectView() Range -> Count"), ActualNum, ExpectedNum)
347 Записывает в ActualNum значение 0
348 Перебор — for (FCbFieldView Field : Object.AsFieldView())
350   Операция — ++ActualNum
351   Вызывает TestNotEqual(TEXT("FCbFieldView(ObjectField) Iterator Name"), Field.GetName().Len(), 0)
352   Вызывает TestEqual(TEXT("FCbFieldView(ObjectField) Range"), Field.AsInt32(), ActualNum)
354 Вызывает TestEqual(TEXT("FCbFieldView(ObjectField)::AsObjectView() Range -> Count"), ActualNum, ExpectedNum)
```

<a id="sym-1203600"></a>

## FCbFieldArrayTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 537 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldArrayTest,FCbFieldTestBase,"System.Core.Serialization.CbField.Array",CompactBinaryTestFlags)bool FCbFieldArrayTest::RunTest(const FString & Parameters)
```

AST · строки 537–725

```
539 Операция — static_assert(!std::is_constructible<FCbFieldView, const FCbArrayView&>::value, "Invalid constructor for FCbFieldView");
540 Операция — static_assert(!std::is_assignable<FCbFieldView, const FCbArrayView&>::value, "Invalid assignment for FCbFieldView");
541 Операция — static_assert(!std::is_convertible<FCbFieldView, FCbArrayView>::value, "Invalid conversion to FCbArrayView");
542 Операция — static_assert(!std::is_assignable<FCbArrayView, const FCbFieldView&>::value, "Invalid assignment for FCbArrayView");
544 Объявляет — auto TestIntArray = [this](FCbArrayView Array, int32 ExpectedNum, uint64 ExpectedValueSize) { TestEqual(TEXT("FCbFieldView(Array)::AsArrayView().GetSize()"), Array.GetSize(), ExpectedValueSize + sizeof(ECbFieldType)); TestEqual(TEXT("FCbFieldView(Array)::AsArrayView().Num()"), Array.Num(), uint64(ExpectedNum)); int32 ActualNum = 0; for (FCbFieldViewIterator It = Array.CreateViewIterator(); It; ++It) { ++ActualNum; TestEqual(TEXT("FCbFieldView(Array) Iterator"), It->AsInt32(), ActualNum); } TestEqual(TEXT("FCbFieldView(Array)::AsArrayView().CreateViewIterator() -> Count"), ActualNum, ExpectedNum); ActualNum = 0; for (FCbFieldView Field : Array) { ++ActualNum; TestEqual(TEXT("FCbFieldView(Array) Range"), Field.AsInt32(), ActualNum); } TestEqual(TEXT("FCbFieldView(Array)::AsArrayView() Range -> Count"), ActualNum, ExpectedNum); ActualNum = 0; for (FCbFieldView Field : Array.AsFieldView()) { ++ActualNum; TestEqual(TEXT("FCbFieldView(ArrayField) Range"), Field.AsInt32(), ActualNum); } TestEqual(TEXT("FCbFieldView(ArrayField)::AsArrayView() Range -> Count"), ActualNum, ExpectedNum); };
575 Вызывает TestFieldBytes<ECbFieldType::Array>(TEXT("Array, Empty"), {1, 0})
579 Объявляет — FCbArrayView Array;
580 Вызывает TestIntArray(Array, 0, 2)
583 Объявляет — FCbFieldViewIterator It = Array.CreateViewIterator();
584 Вызывает TestFalse(TEXT("FCbArrayView()::CreateViewIterator() At End"), bool(It))
585 Вызывает TestTrue(TEXT("FCbArrayView()::CreateViewIterator() At End"), !It)
586 Цикл — for (int Count = 16; Count > 0; --Count)
588   Операция — ++It
589   Операция — (void)It->AsInt32()
591 Вызывает TestFalse(TEXT("FCbArrayView()::CreateViewIterator() At End"), bool(It))
592 Вызывает TestTrue(TEXT("FCbArrayView()::CreateViewIterator() At End"), !It)
597 Объявляет — constexpr uint8 IntType = uint8(ECbFieldType::IntegerPositive);
598 Объявляет — const uint8 Value[] = { 7, 3, IntType, 1, IntType, 2, IntType, 3 };
599 Объявляет — FCbFieldView Field(Value, ECbFieldType::Array);
600 Вызывает TestField<ECbFieldType::Array>(TEXT("Array, NotEmpty"), Field, FCbArrayView(Value, ECbFieldType::Array))
601 Объявляет — FCbArray Array = FCbArray::Clone(Field.AsArrayView());
602 Вызывает TestIntArray(Array, 3, sizeof(Value))
603 Вызывает TestIntArray(Field.AsArrayView(), 3, sizeof(Value))
604 Вызывает TestTrue(TEXT("FCbArrayView::Equals()"), Array.Equals(Field.AsArrayView()))
609 Объявляет — constexpr uint8 IntType = uint8(ECbFieldType::IntegerPositive);
610 Объявляет — const uint8 Value[] = { 5, 3, IntType, 1, 2, 3 };
611 Объявляет — FCbFieldView Field(Value, ECbFieldType::UniformArray);
612 Вызывает TestField<ECbFieldType::UniformArray>(TEXT("UniformArray"), Field, FCbArrayView(Value, ECbFieldType::UniformArray))
613 Объявляет — FCbArray Array = FCbArray::Clone(Field.AsArrayView());
614 Вызывает TestIntArray(Array, 3, sizeof(Value))
615 Вызывает TestIntArray(Field.AsArrayView(), 3, sizeof(Value))
616 Вызывает TestTrue(TEXT("FCbArrayView(Uniform)::Equals()"), Array.Equals(Field.AsArrayView()))
618 Вызывает TestTrue(TEXT("FCbArray::AsField()"), Array.GetOuterBuffer() == Array.AsField().AsArray().GetOuterBuffer())
621 Объявляет — const uint8 NamedValue[] = { 1, 'A', 5, 3, IntType, 1, 2, 3 };
622 Объявляет — FCbFieldView NamedField(NamedValue, ECbFieldType::UniformArray | ECbFieldType::HasFieldName);
623 Вызывает TestTrue(TEXT("FCbArrayView::Equals()"), Field.AsArrayView().Equals(NamedField.AsArrayView()))
624 Вызывает TestTrue(TEXT("FCbArrayView::AsFieldView().Equals()"), Field.Equals(Field.AsArrayView().AsFieldView()))
625 Вызывает TestTrue(TEXT("FCbArrayView::AsFieldView().Equals()"), NamedField.RemoveName().Equals(NamedField.AsArrayView().AsFieldView()))
628 Объявляет — uint8 CopyBytes[sizeof(Value) + 1];
629 Вызывает Field.AsArrayView().CopyTo(MakeMemoryView(CopyBytes))
630 Вызывает TestTrue(TEXT("FCbArrayView(NoType)::CopyTo()"), MakeMemoryView(Value).EqualBytes(MakeMemoryView(CopyBytes) + 1))
631 Вызывает NamedField.AsArrayView().CopyTo(MakeMemoryView(CopyBytes))
632 Вызывает TestTrue(TEXT("FCbArrayView(NoType, Name)::CopyTo()"), MakeMemoryView(Value).EqualBytes(MakeMemoryView(CopyBytes) + 1))
635 Объявляет — FMemoryView View;
636 Вызывает TestTrue(TEXT("FCbArrayView(Clone)::TryGetView()"), Array.TryGetView(View) && View == Array.GetOuterBuffer().GetView())
637 Вызывает TestFalse(TEXT("FCbArrayView(NoType)::TryGetView()"), Field.AsArrayView().TryGetView(View))
638 Вызывает TestFalse(TEXT("FCbArrayView(Name)::TryGetView()"), NamedField.AsArrayView().TryGetView(View))
641 Вызывает TestTrue(TEXT("FCbArrayView(Clone)::GetBuffer()"), Array.GetBuffer().ToShared().GetView() == Array.GetOuterBuffer().GetView())
642 Вызывает TestTrue(TEXT("FCbArrayView(NoType)::GetBuffer()"), FCbField::MakeView(Field).AsArray().GetBuffer().ToShared().GetView().EqualBytes(Array.GetOuterBuffer().GetView()))
643 Вызывает TestTrue(TEXT("FCbArrayView(Name)::GetBuffer()"), FCbField::MakeView(NamedField).AsArray().GetBuffer().ToShared().GetView().EqualBytes(Array.GetOuterBuffer().GetView()))
648 Объявляет — FCbFieldView FieldView;
649 Вызывает TestFieldError<ECbFieldType::Array>(TEXT("Array, None, View"), FieldView, ECbFieldError::TypeError)
650 Объявляет — FCbField Field;
651 Вызывает TestFieldError<ECbFieldType::Array, FCbArray, FCbFieldArrayAccessors>(TEXT("Array, None"), Field, ECbFieldError::TypeError)
656 Объявляет — const uint8 ArrayType = uint8(ECbFieldType::Array | ECbFieldType::HasFieldName);
657 Объявляет — const uint8 Buffer[] = { ArrayType, 3, 'K', 'e', 'y', 3, 1, uint8(ECbFieldType::IntegerPositive), 8 };
658 Объявляет — const FCbArrayView Array(Buffer);
659 Вызывает TestEqual(TEXT("FCbArrayView(ArrayWithName)::GetSize()"), Array.GetSize(), uint64(5))
660 Объявляет — const FCbArray ArrayClone = FCbArray::Clone(Array);
661 Вызывает TestEqual(TEXT("FCbArray(ArrayWithName)::GetSize()"), ArrayClone.GetSize(), uint64(5))
662 Вызывает TestTrue(TEXT("FCbArrayView::Equals()"), Array.Equals(ArrayClone))
663 Вызывает TestEqual(TEXT("FCbArrayView::GetHash()"), ArrayClone.GetHash(), Array.GetHash())
664 Цикл — for (FCbFieldIterator It = ArrayClone.CreateIterator(); It; ++It)
666   Объявляет — FCbField Field = *It;
667   Вызывает TestEqual(TEXT("FCbArray::CreateIterator().AsInt32()"), Field.AsInt32(), 8)
668   Вызывает TestTrue(TEXT("FCbArray::CreateIterator().IsOwned()"), Field.IsOwned())
670 Цикл — for (FCbFieldIterator It = ArrayClone.CreateIterator(), End; It != End; ++It)
673 Перебор — for (FCbField Field : ArrayClone)
678 Объявляет — uint8 CopyBytes[5];
679 Вызывает Array.CopyTo(MakeMemoryView(CopyBytes))
680 Вызывает TestTrue(TEXT("FCbArrayView(Name)::CopyTo()"), ArrayClone.GetOuterBuffer().GetView().EqualBytes(MakeMemoryView(CopyBytes)))
681 Вызывает ArrayClone.CopyTo(MakeMemoryView(CopyBytes))
682 Вызывает TestTrue(TEXT("FCbArrayView()::CopyTo()"), ArrayClone.GetOuterBuffer().GetView().EqualBytes(MakeMemoryView(CopyBytes)))
685 Вызывает TestTrue(TEXT("FCbField(ArrayWithName)::GetBuffer()"), FCbField(FSharedBuffer::MakeView(MakeMemoryView(Buffer))).GetBuffer().ToShared().GetView().EqualBytes(MakeMemoryView(Buffer)))
686 Вызывает TestTrue(TEXT("FCbField(ArrayWithNameNoType)::GetBuffer()"), FCbField(FCbFieldView(Buffer + 1, ECbFieldType(ArrayType)), FSharedBuffer::MakeView(MakeMemoryView(Buffer))).GetBuffer().ToShared().GetView().EqualBytes(MakeMemoryView(Buffer)))
692 Объявляет — uint32 Count = 0;
693 Объявляет — FCbArrayView Array;
694 Перебор — for (FCbFieldView Field : FCbFieldViewIterator::MakeSingle(Array.AsFieldView()))
696   Вызывает TestTrue(TEXT("FCbArrayView::AsFieldView() as Iterator"), Field.IsArray())
697   Операция — ++Count
699 Вызывает TestEqual(TEXT("FCbArrayView::AsFieldView() as Iterator Count"), Count, 1u)
704 Объявляет — uint32 Count = 0;
705 Объявляет — FCbArray Array;
706 Вызывает Array.MakeOwned()
707 Перебор — for (FCbField Field : FCbFieldIterator::MakeSingle(Array.AsField()))
709   Вызывает TestTrue(TEXT("FCbArray::AsFieldView() as Iterator"), Field.IsArray())
710   Операция — ++Count
712 Вызывает TestEqual(TEXT("FCbArray::AsFieldView() as Iterator Count"), Count, 1u)
717 Объявляет — const uint8 Buffer[] = { uint8(ECbFieldType::Array), 1, 0 };
718 Объявляет — const FCbArray Array = FCbArray::Clone(Buffer);
719 Перебор — for (FCbField& Field : Array)
724 Возвращает true
```

<a id="sym-1203601"></a>

## FCbFieldArrayTest::RunTest::__anon04e410a60202

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 545 · function

```
FCbFieldArrayTest::RunTest::__anon04e410a60202(FCbArrayView Array, int32 ExpectedNum, uint64 ExpectedValueSize)
```

Лямбда AST · строки 545–572

```
544 Захват лямбды — [this]
546 Вызывает TestEqual(TEXT("FCbFieldView(Array)::AsArrayView().GetSize()"), Array.GetSize(), ExpectedValueSize + sizeof(ECbFieldType))
547 Вызывает TestEqual(TEXT("FCbFieldView(Array)::AsArrayView().Num()"), Array.Num(), uint64(ExpectedNum))
549 Объявляет — int32 ActualNum = 0;
550 Цикл — for (FCbFieldViewIterator It = Array.CreateViewIterator(); It; ++It)
552   Операция — ++ActualNum
553   Вызывает TestEqual(TEXT("FCbFieldView(Array) Iterator"), It->AsInt32(), ActualNum)
555 Вызывает TestEqual(TEXT("FCbFieldView(Array)::AsArrayView().CreateViewIterator() -> Count"), ActualNum, ExpectedNum)
557 Записывает в ActualNum значение 0
558 Перебор — for (FCbFieldView Field : Array)
560   Операция — ++ActualNum
561   Вызывает TestEqual(TEXT("FCbFieldView(Array) Range"), Field.AsInt32(), ActualNum)
563 Вызывает TestEqual(TEXT("FCbFieldView(Array)::AsArrayView() Range -> Count"), ActualNum, ExpectedNum)
565 Записывает в ActualNum значение 0
566 Перебор — for (FCbFieldView Field : Array.AsFieldView())
568   Операция — ++ActualNum
569   Вызывает TestEqual(TEXT("FCbFieldView(ArrayField) Range"), Field.AsInt32(), ActualNum)
571 Вызывает TestEqual(TEXT("FCbFieldView(ArrayField)::AsArrayView() Range -> Count"), ActualNum, ExpectedNum)
```

<a id="sym-1203602"></a>

## FCbFieldBinaryTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 728 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldBinaryTest,FCbFieldTestBase,"System.Core.Serialization.CbField.Binary",CompactBinaryTestFlags)bool FCbFieldBinaryTest::RunTest(const FString & Parameters)
```

AST · строки 728–764

```
730 Операция — struct FCbBinaryAccessors { TUniqueFunction<bool (const FCbFieldView&)> IsType = [](const FCbFieldView& Field) { return Field.IsInteger(); }; TUniqueFunction<FSharedBuffer (FCbFieldView& Field, const FSharedBuffer& Default)> AsType = [](FCbFieldView& Field, const FSharedBuffer& Default) -> FSharedBuffer { return static_cast<FCbField&>(Field).AsBinary(Default); }; }
738 Вызывает TestFieldBytes<ECbFieldType::Binary>(TEXT("Binary, Empty"), {0})
742 Объявляет — const uint8 Value[] = { 3, 4, 5, 6 };
743 Объявляет — FCbFieldView FieldView(Value, ECbFieldType::Binary);
744 Вызывает TestFieldNoClone<ECbFieldType::Binary>(TEXT("Binary, Value, View"), FieldView, MakeMemoryView(Value + 1, 3))
746 Объявляет — FCbField Field = FCbField::Clone(FieldView);
747 Операция — (void)Field.AsBinary()
748 Вызывает TestFalse(TEXT("Binary, Value, AsBinary -> GetOuterBuffer()"), Field.GetOuterBuffer().IsNull())
749 Операция — (void)MoveTemp(Field).AsBinary()
750 Вызывает TestTrue(TEXT("Binary, Value, AsBinary -> GetOuterBuffer()"), Field.GetOuterBuffer().IsNull())
755 Объявляет — FCbFieldView FieldView;
756 Объявляет — const uint8 Default[] = { 1, 2, 3 };
757 Вызывает TestFieldError<ECbFieldType::Binary>(TEXT("Binary, None, View"), FieldView, ECbFieldError::TypeError, MakeMemoryView(Default))
759 Объявляет — FCbField Field = FCbField::Clone(FieldView);
760 Вызывает TestFieldError<ECbFieldType::Binary, FSharedBuffer>(TEXT("Binary, None"), Field, ECbFieldError::TypeError, FSharedBuffer::MakeView(MakeMemoryView(Default)), FCbBinaryAccessors())
763 Возвращает true
```

<a id="sym-1203603"></a>

## FCbFieldBinaryTest::RunTest::FCbBinaryAccessors::__anon04e410a60302

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 732 · function

```
FCbFieldBinaryTest::RunTest::FCbBinaryAccessors::__anon04e410a60302(const FCbFieldView& Field)
```

Лямбда AST · строки 732–732

```
732 Захват лямбды — []
732 Возвращает Field.IsInteger()
```

<a id="sym-1203604"></a>

## FCbFieldBinaryTest::RunTest::FCbBinaryAccessors::__anon04e410a60402

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 734 · function

```
FSharedBuffer FCbFieldBinaryTest::RunTest::FCbBinaryAccessors::__anon04e410a60402(FCbFieldView& Field, const FSharedBuffer& Default)
```

Лямбда AST · строки 734–734

```
734 Захват лямбды — []
734 Возвращает static_cast<FCbField&>(Field).AsBinary(Default)
```

<a id="sym-1203605"></a>

## FCbFieldStringTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 767 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldStringTest,FCbFieldTestBase,"System.Core.Serialization.CbField.String",CompactBinaryTestFlags)bool FCbFieldStringTest::RunTest(const FString & Parameters)
```

AST · строки 767–792

```
770 Вызывает TestFieldBytes<ECbFieldType::String>(TEXT("String, Empty"), {0})
774 Объявляет — const uint8 Value[] = { 3, 'A', 'B', 'C' };
775 Вызывает TestFieldBytes<ECbFieldType::String>(TEXT("String, Value"), Value, FUtf8StringView(reinterpret_cast<const UTF8CHAR*>(Value) + 1, 3))
780 Объявляет — uint8 Value[9];
781 Вызывает WriteVarUInt(uint64(1) << 31, Value)
782 Вызывает TestFieldBytesError<ECbFieldType::String>(TEXT("String, OutOfRangeSize"), Value, ECbFieldError::RangeError, UTF8TEXTVIEW("ABC"))
787 Объявляет — FCbFieldView Field;
788 Вызывает TestFieldError<ECbFieldType::String>(TEXT("String, None"), Field, ECbFieldError::TypeError, UTF8TEXTVIEW("ABC"))
791 Возвращает true
```

<a id="sym-1203606"></a>

## FCbFieldIntegerTestBase::TCbIntegerAccessors::T

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 830 · prototype

```
FCbFieldIntegerTestBase::TCbIntegerAccessors::T(FCbFieldView::* AsType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1203607"></a>

## FCbFieldIntegerTestBase::TestIntegerField

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 833 · function

```
void FCbFieldIntegerTestBase::TestIntegerField(ECbFieldType FieldType,EIntType ExpectedMask,uint64 Magnitude)
```

AST · строки 833–857

```
835 Объявляет — uint8 Value[9];
836 Объявляет — const bool Negative = bool(uint8(FieldType) & 1);
837 Вызывает WriteVarUInt(Magnitude - Negative, Value)
838 Объявляет — constexpr uint64 DefaultValue = 8;
839 Объявляет — const uint64 ExpectedValue = Negative ? uint64(-int64(Magnitude)) : Magnitude;
840 Объявляет — FCbFieldView Field(Value, FieldType);
841 Вызывает TestField<ECbFieldType::IntegerNegative>(TEXT("Int8"), Field, int8(EnumHasAnyFlags(ExpectedMask, EIntType::Int8) ? ExpectedValue : DefaultValue), int8(DefaultValue), EnumHasAnyFlags(ExpectedMask, EIntType::Int8) ? ECbFieldError::None : ECbFieldError::RangeError, TCbIntegerAccessors<int8, &FCbFieldView::AsInt8>())
843 Вызывает TestField<ECbFieldType::IntegerNegative>(TEXT("Int16"), Field, int16(EnumHasAnyFlags(ExpectedMask, EIntType::Int16) ? ExpectedValue : DefaultValue), int16(DefaultValue), EnumHasAnyFlags(ExpectedMask, EIntType::Int16) ? ECbFieldError::None : ECbFieldError::RangeError, TCbIntegerAccessors<int16, &FCbFieldView::AsInt16>())
845 Вызывает TestField<ECbFieldType::IntegerNegative>(TEXT("Int32"), Field, int32(EnumHasAnyFlags(ExpectedMask, EIntType::Int32) ? ExpectedValue : DefaultValue), int32(DefaultValue), EnumHasAnyFlags(ExpectedMask, EIntType::Int32) ? ECbFieldError::None : ECbFieldError::RangeError, TCbIntegerAccessors<int32, &FCbFieldView::AsInt32>())
847 Вызывает TestField<ECbFieldType::IntegerNegative>(TEXT("Int64"), Field, int64(EnumHasAnyFlags(ExpectedMask, EIntType::Int64) ? ExpectedValue : DefaultValue), int64(DefaultValue), EnumHasAnyFlags(ExpectedMask, EIntType::Int64) ? ECbFieldError::None : ECbFieldError::RangeError, TCbIntegerAccessors<int64, &FCbFieldView::AsInt64>())
849 Вызывает TestField<ECbFieldType::IntegerPositive>(TEXT("UInt8"), Field, uint8(EnumHasAnyFlags(ExpectedMask, EIntType::UInt8) ? ExpectedValue : DefaultValue), uint8(DefaultValue), EnumHasAnyFlags(ExpectedMask, EIntType::UInt8) ? ECbFieldError::None : ECbFieldError::RangeError, TCbIntegerAccessors<uint8, &FCbFieldView::AsUInt8>())
851 Вызывает TestField<ECbFieldType::IntegerPositive>(TEXT("UInt16"), Field, uint16(EnumHasAnyFlags(ExpectedMask, EIntType::UInt16) ? ExpectedValue : DefaultValue), uint16(DefaultValue), EnumHasAnyFlags(ExpectedMask, EIntType::UInt16) ? ECbFieldError::None : ECbFieldError::RangeError, TCbIntegerAccessors<uint16, &FCbFieldView::AsUInt16>())
853 Вызывает TestField<ECbFieldType::IntegerPositive>(TEXT("UInt32"), Field, uint32(EnumHasAnyFlags(ExpectedMask, EIntType::UInt32) ? ExpectedValue : DefaultValue), uint32(DefaultValue), EnumHasAnyFlags(ExpectedMask, EIntType::UInt32) ? ECbFieldError::None : ECbFieldError::RangeError, TCbIntegerAccessors<uint32, &FCbFieldView::AsUInt32>())
855 Вызывает TestField<ECbFieldType::IntegerPositive>(TEXT("UInt64"), Field, uint64(EnumHasAnyFlags(ExpectedMask, EIntType::UInt64) ? ExpectedValue : DefaultValue), uint64(DefaultValue), EnumHasAnyFlags(ExpectedMask, EIntType::UInt64) ? ECbFieldError::None : ECbFieldError::RangeError, TCbIntegerAccessors<uint64, &FCbFieldView::AsUInt64>())
```

<a id="sym-1203608"></a>

## FCbFieldIntegerTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 861 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldIntegerTest,FCbFieldIntegerTestBase,"System.Core.Serialization.CbField.Integer",CompactBinaryTestFlags)bool FCbFieldIntegerTest::RunTest(const FString & Parameters)
```

AST · строки 861–901

```
864 Вызывает TestIntegerField(ECbFieldType::IntegerPositive, EIntType::Pos7, 0x00)
865 Вызывает TestIntegerField(ECbFieldType::IntegerPositive, EIntType::Pos7, 0x7f)
866 Вызывает TestIntegerField(ECbFieldType::IntegerPositive, EIntType::Pos8, 0x80)
867 Вызывает TestIntegerField(ECbFieldType::IntegerPositive, EIntType::Pos8, 0xff)
868 Вызывает TestIntegerField(ECbFieldType::IntegerPositive, EIntType::Pos15, 0x0100)
869 Вызывает TestIntegerField(ECbFieldType::IntegerPositive, EIntType::Pos15, 0x7fff)
870 Вызывает TestIntegerField(ECbFieldType::IntegerPositive, EIntType::Pos16, 0x8000)
871 Вызывает TestIntegerField(ECbFieldType::IntegerPositive, EIntType::Pos16, 0xffff)
872 Вызывает TestIntegerField(ECbFieldType::IntegerPositive, EIntType::Pos31, 0x0001'0000)
873 Вызывает TestIntegerField(ECbFieldType::IntegerPositive, EIntType::Pos31, 0x7fff'ffff)
874 Вызывает TestIntegerField(ECbFieldType::IntegerPositive, EIntType::Pos32, 0x8000'0000)
875 Вызывает TestIntegerField(ECbFieldType::IntegerPositive, EIntType::Pos32, 0xffff'ffff)
876 Вызывает TestIntegerField(ECbFieldType::IntegerPositive, EIntType::Pos63, 0x0000'0001'0000'0000)
877 Вызывает TestIntegerField(ECbFieldType::IntegerPositive, EIntType::Pos63, 0x7fff'ffff'ffff'ffff)
878 Вызывает TestIntegerField(ECbFieldType::IntegerPositive, EIntType::Pos64, 0x8000'0000'0000'0000)
879 Вызывает TestIntegerField(ECbFieldType::IntegerPositive, EIntType::Pos64, 0xffff'ffff'ffff'ffff)
882 Вызывает TestIntegerField(ECbFieldType::IntegerNegative, EIntType::Neg7, 0x01)
883 Вызывает TestIntegerField(ECbFieldType::IntegerNegative, EIntType::Neg7, 0x80)
884 Вызывает TestIntegerField(ECbFieldType::IntegerNegative, EIntType::Neg15, 0x81)
885 Вызывает TestIntegerField(ECbFieldType::IntegerNegative, EIntType::Neg15, 0x8000)
886 Вызывает TestIntegerField(ECbFieldType::IntegerNegative, EIntType::Neg31, 0x8001)
887 Вызывает TestIntegerField(ECbFieldType::IntegerNegative, EIntType::Neg31, 0x8000'0000)
888 Вызывает TestIntegerField(ECbFieldType::IntegerNegative, EIntType::Neg63, 0x8000'0001)
889 Вызывает TestIntegerField(ECbFieldType::IntegerNegative, EIntType::Neg63, 0x8000'0000'0000'0000)
890 Вызывает TestIntegerField(ECbFieldType::IntegerNegative, EIntType::None, 0x8000'0000'0000'0001)
891 Вызывает TestIntegerField(ECbFieldType::IntegerNegative, EIntType::None, 0xffff'ffff'ffff'ffff)
895 Объявляет — FCbFieldView Field;
896 Вызывает TestFieldError<ECbFieldType::IntegerPositive>(TEXT("Integer+, None"), Field, ECbFieldError::TypeError, uint64(8))
897 Вызывает TestFieldError<ECbFieldType::IntegerNegative>(TEXT("Integer-, None"), Field, ECbFieldError::TypeError, int64(8))
900 Возвращает true
```

<a id="sym-1203609"></a>

## FCbFieldFloatTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 904 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldFloatTest,FCbFieldTestBase,"System.Core.Serialization.CbField.Float",CompactBinaryTestFlags)bool FCbFieldFloatTest::RunTest(const FString & Parameters)
```

AST · строки 904–1013

```
908 Объявляет — const uint8 Value[] = { 0xc0, 0x12, 0x34, 0x56 };
909 Вызывает TestFieldBytes<ECbFieldType::Float32>(TEXT("Float32"), Value, -2.28444433f)
911 Объявляет — FCbFieldView Field(Value, ECbFieldType::Float32);
912 Вызывает TestField<ECbFieldType::Float64>(TEXT("Float32, AsDouble"), Field, -2.28444433)
917 Объявляет — const uint8 Value[] = { 0xc1, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef };
918 Вызывает TestFieldBytes<ECbFieldType::Float64>(TEXT("Float64"), Value, -631475.76888888876)
920 Объявляет — FCbFieldView Field(Value, ECbFieldType::Float64);
921 Вызывает TestFieldError<ECbFieldType::Float32>(TEXT("Float64, AsFloat"), Field, ECbFieldError::RangeError, 8.0f)
926 Объявляет — uint8 Value[9];
927 Вызывает WriteVarUInt((uint64(1) << 24) - 1, Value)
928 Объявляет — FCbFieldView Field(Value, ECbFieldType::IntegerPositive);
929 Вызывает TestField<ECbFieldType::Float32>(TEXT("Integer+, MaxBinary32, AsFloat"), Field, 16'777'215.0f)
930 Вызывает TestField<ECbFieldType::Float64>(TEXT("Integer+, MaxBinary32, AsDouble"), Field, 16'777'215.0)
935 Объявляет — uint8 Value[9];
936 Вызывает WriteVarUInt(uint64(1) << 24, Value)
937 Объявляет — FCbFieldView Field(Value, ECbFieldType::IntegerPositive);
938 Вызывает TestFieldError<ECbFieldType::Float32>(TEXT("Integer+, MaxBinary32+1, AsFloat"), Field, ECbFieldError::RangeError, 8.0f)
939 Вызывает TestField<ECbFieldType::Float64>(TEXT("Integer+, MaxBinary32+1, AsDouble"), Field, 16'777'216.0)
944 Объявляет — uint8 Value[9];
945 Вызывает WriteVarUInt((uint64(1) << 53) - 1, Value)
946 Объявляет — FCbFieldView Field(Value, ECbFieldType::IntegerPositive);
947 Вызывает TestFieldError<ECbFieldType::Float32>(TEXT("Integer+, MaxBinary64, AsFloat"), Field, ECbFieldError::RangeError, 8.0f)
948 Вызывает TestField<ECbFieldType::Float64>(TEXT("Integer+, MaxBinary64, AsDouble"), Field, 9'007'199'254'740'991.0)
953 Объявляет — uint8 Value[9];
954 Вызывает WriteVarUInt(uint64(1) << 53, Value)
955 Объявляет — FCbFieldView Field(Value, ECbFieldType::IntegerPositive);
956 Вызывает TestFieldError<ECbFieldType::Float32>(TEXT("Integer+, MaxBinary64+1, AsFloat"), Field, ECbFieldError::RangeError, 8.0f)
957 Вызывает TestFieldError<ECbFieldType::Float64>(TEXT("Integer+, MaxBinary64+1, AsDouble"), Field, ECbFieldError::RangeError, 8.0)
962 Объявляет — uint8 Value[9];
963 Вызывает WriteVarUInt(uint64(-1), Value)
964 Объявляет — FCbFieldView Field(Value, ECbFieldType::IntegerPositive);
965 Вызывает TestFieldError<ECbFieldType::Float32>(TEXT("Integer+, MaxUInt64, AsFloat"), Field, ECbFieldError::RangeError, 8.0f)
966 Вызывает TestFieldError<ECbFieldType::Float64>(TEXT("Integer+, MaxUInt64, AsDouble"), Field, ECbFieldError::RangeError, 8.0)
971 Объявляет — uint8 Value[9];
972 Вызывает WriteVarUInt((uint64(1) << 24) - 2, Value)
973 Объявляет — FCbFieldView Field(Value, ECbFieldType::IntegerNegative);
974 Вызывает TestField<ECbFieldType::Float32>(TEXT("Integer-, MaxBinary32, AsFloat"), Field, -16'777'215.0f)
975 Вызывает TestField<ECbFieldType::Float64>(TEXT("Integer-, MaxBinary32, AsDouble"), Field, -16'777'215.0)
980 Объявляет — uint8 Value[9];
981 Вызывает WriteVarUInt((uint64(1) << 24) - 1, Value)
982 Объявляет — FCbFieldView Field(Value, ECbFieldType::IntegerNegative);
983 Вызывает TestFieldError<ECbFieldType::Float32>(TEXT("Integer-, MaxBinary32+1, AsFloat"), Field, ECbFieldError::RangeError, 8.0f)
984 Вызывает TestField<ECbFieldType::Float64>(TEXT("Integer-, MaxBinary32+1, AsDouble"), Field, -16'777'216.0)
989 Объявляет — uint8 Value[9];
990 Вызывает WriteVarUInt((uint64(1) << 53) - 2, Value)
991 Объявляет — FCbFieldView Field(Value, ECbFieldType::IntegerNegative);
992 Вызывает TestFieldError<ECbFieldType::Float32>(TEXT("Integer-, MaxBinary64, AsFloat"), Field, ECbFieldError::RangeError, 8.0f)
993 Вызывает TestField<ECbFieldType::Float64>(TEXT("Integer-, MaxBinary64, AsDouble"), Field, -9'007'199'254'740'991.0)
998 Объявляет — uint8 Value[9];
999 Вызывает WriteVarUInt((uint64(1) << 53) - 1, Value)
1000 Объявляет — FCbFieldView Field(Value, ECbFieldType::IntegerNegative);
1001 Вызывает TestFieldError<ECbFieldType::Float32>(TEXT("Integer-, MaxBinary64+1, AsFloat"), Field, ECbFieldError::RangeError, 8.0f)
1002 Вызывает TestFieldError<ECbFieldType::Float64>(TEXT("Integer-, MaxBinary64+1, AsDouble"), Field, ECbFieldError::RangeError, 8.0)
1007 Объявляет — FCbFieldView Field;
1008 Вызывает TestFieldError<ECbFieldType::Float32>(TEXT("None, AsFloat"), Field, ECbFieldError::TypeError, 8.0f)
1009 Вызывает TestFieldError<ECbFieldType::Float64>(TEXT("None, AsDouble"), Field, ECbFieldError::TypeError, 8.0)
1012 Возвращает true
```

<a id="sym-1203610"></a>

## FCbFieldBoolTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1016 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldBoolTest,FCbFieldTestBase,"System.Core.Serialization.CbField.Bool",CompactBinaryTestFlags)bool FCbFieldBoolTest::RunTest(const FString & Parameters)
```

AST · строки 1016–1032

```
1019 Вызывает TestFieldBytes<ECbFieldType::BoolFalse>(TEXT("Bool, False"), {}, false, true)
1022 Вызывает TestFieldBytes<ECbFieldType::BoolTrue>(TEXT("Bool, True"), {}, true, false)
1026 Объявляет — FCbFieldView DefaultField;
1027 Вызывает TestFieldError<ECbFieldType::BoolFalse>(TEXT("Bool, False, None"), DefaultField, ECbFieldError::TypeError, false)
1028 Вызывает TestFieldError<ECbFieldType::BoolTrue>(TEXT("Bool, True, None"), DefaultField, ECbFieldError::TypeError, true)
1031 Возвращает true
```

<a id="sym-1203611"></a>

## FCbFieldObjectAttachmentTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1035 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldObjectAttachmentTest,FCbFieldTestBase,"System.Core.Serialization.CbField.ObjectAttachment",CompactBinaryTestFlags)bool FCbFieldObjectAttachmentTest::RunTest(const FString & Parameters)
```

AST · строки 1035–1059

```
1037 Объявляет — const FIoHash::ByteArray ZeroBytes{};
1038 Объявляет — const FIoHash::ByteArray SequentialBytes{1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20};
1041 Вызывает TestFieldBytes<ECbFieldType::ObjectAttachment>(TEXT("ObjectAttachment, Zero"), ZeroBytes)
1044 Вызывает TestFieldBytes<ECbFieldType::ObjectAttachment>(TEXT("ObjectAttachment, NonZero"), SequentialBytes, FIoHash(SequentialBytes))
1048 Объявляет — FCbFieldView Field(SequentialBytes, ECbFieldType::ObjectAttachment);
1049 Вызывает TestField<ECbFieldType::ObjectAttachment>(TEXT("ObjectAttachment, NonZero, AsAttachment"), Field, FIoHash(SequentialBytes), FIoHash(), ECbFieldError::None, FCbAttachmentAccessors())
1054 Объявляет — FCbFieldView DefaultField;
1055 Вызывает TestFieldError<ECbFieldType::ObjectAttachment>(TEXT("ObjectAttachment, None"), DefaultField, ECbFieldError::TypeError, FIoHash(SequentialBytes))
1058 Возвращает true
```

<a id="sym-1203612"></a>

## FCbFieldBinaryAttachmentTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1062 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldBinaryAttachmentTest,FCbFieldTestBase,"System.Core.Serialization.CbField.BinaryAttachment",CompactBinaryTestFlags)bool FCbFieldBinaryAttachmentTest::RunTest(const FString & Parameters)
```

AST · строки 1062–1086

```
1064 Объявляет — const FIoHash::ByteArray ZeroBytes{};
1065 Объявляет — const FIoHash::ByteArray SequentialBytes{1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20};
1068 Вызывает TestFieldBytes<ECbFieldType::BinaryAttachment>(TEXT("BinaryAttachment, Zero"), ZeroBytes)
1071 Вызывает TestFieldBytes<ECbFieldType::BinaryAttachment>(TEXT("BinaryAttachment, NonZero"), SequentialBytes, FIoHash(SequentialBytes))
1075 Объявляет — FCbFieldView Field(SequentialBytes, ECbFieldType::BinaryAttachment);
1076 Вызывает TestField<ECbFieldType::BinaryAttachment>(TEXT("BinaryAttachment, NonZero, AsAttachment"), Field, FIoHash(SequentialBytes), FIoHash(), ECbFieldError::None, FCbAttachmentAccessors())
1081 Объявляет — FCbFieldView DefaultField;
1082 Вызывает TestFieldError<ECbFieldType::BinaryAttachment>(TEXT("BinaryAttachment, None"), DefaultField, ECbFieldError::TypeError, FIoHash(SequentialBytes))
1085 Возвращает true
```

<a id="sym-1203613"></a>

## FCbFieldHashTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1089 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldHashTest,FCbFieldTestBase,"System.Core.Serialization.CbField.Hash",CompactBinaryTestFlags)bool FCbFieldHashTest::RunTest(const FString & Parameters)
```

AST · строки 1089–1119

```
1091 Объявляет — const FIoHash::ByteArray ZeroBytes{};
1092 Объявляет — const FIoHash::ByteArray SequentialBytes{1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20};
1095 Вызывает TestFieldBytes<ECbFieldType::Hash>(TEXT("Hash, Zero"), ZeroBytes)
1098 Вызывает TestFieldBytes<ECbFieldType::Hash>(TEXT("Hash, NonZero"), SequentialBytes, FIoHash(SequentialBytes))
1102 Объявляет — FCbFieldView DefaultField;
1103 Вызывает TestFieldError<ECbFieldType::Hash>(TEXT("Hash, None"), DefaultField, ECbFieldError::TypeError, FIoHash(SequentialBytes))
1108 Объявляет — FCbFieldView Field(SequentialBytes, ECbFieldType::ObjectAttachment);
1109 Вызывает TestField<ECbFieldType::Hash>(TEXT("ObjectAttachment, NonZero, AsHash"), Field, FIoHash(SequentialBytes))
1114 Объявляет — FCbFieldView Field(SequentialBytes, ECbFieldType::BinaryAttachment);
1115 Вызывает TestField<ECbFieldType::Hash>(TEXT("BinaryAttachment, NonZero, AsHash"), Field, FIoHash(SequentialBytes))
1118 Возвращает true
```

<a id="sym-1203614"></a>

## FCbFieldUuidTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1122 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldUuidTest,FCbFieldTestBase,"System.Core.Serialization.CbField.Uuid",CompactBinaryTestFlags)bool FCbFieldUuidTest::RunTest(const FString & Parameters)
```

AST · строки 1122–1141

```
1124 Объявляет — const uint8 ZeroBytes[]{0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0};
1125 Объявляет — const uint8 SequentialBytes[]{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15};
1126 Объявляет — const FGuid SequentialGuid(TEXT("00010203-0405-0607-0809-0a0b0c0d0e0f"));
1129 Вызывает TestFieldBytes<ECbFieldType::Uuid>(TEXT("Uuid, Zero"), ZeroBytes, FGuid(), SequentialGuid)
1132 Вызывает TestFieldBytes<ECbFieldType::Uuid>(TEXT("Uuid, NonZero"), SequentialBytes, SequentialGuid, FGuid())
1136 Объявляет — FCbFieldView DefaultField;
1137 Вызывает TestFieldError<ECbFieldType::Uuid>(TEXT("Uuid, None"), DefaultField, ECbFieldError::TypeError, FGuid::NewGuid())
1140 Возвращает true
```

<a id="sym-1203615"></a>

## FCbFieldDateTimeTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1144 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldDateTimeTest,FCbFieldTestBase,"System.Core.Serialization.CbField.DateTime",CompactBinaryTestFlags)bool FCbFieldDateTimeTest::RunTest(const FString & Parameters)
```

AST · строки 1144–1168

```
1147 Вызывает TestFieldBytes<ECbFieldType::DateTime>(TEXT("DateTime, Zero"), {0, 0, 0, 0, 0, 0, 0, 0})
1150 Вызывает TestFieldBytes<ECbFieldType::DateTime>(TEXT("DateTime, NonZero"), {0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80}, int64(0x1020'3040'5060'7080))
1154 Объявляет — const uint8 Value[] = {0, 0, 0, 0, 0, 0, 0, 0};
1155 Объявляет — FCbFieldView Field(Value, ECbFieldType::DateTime);
1156 Вызывает TestEqual(TEXT("FCbFieldView()::AsDateTime()"), Field.AsDateTime(), FDateTime(0))
1161 Объявляет — FCbFieldView DefaultField;
1162 Вызывает TestFieldError<ECbFieldType::DateTime>(TEXT("DateTime, None"), DefaultField, ECbFieldError::TypeError)
1163 Объявляет — const FDateTime DefaultValue(0x1020'3040'5060'7080);
1164 Вызывает TestEqual(TEXT("FCbFieldView()::AsDateTime()"), DefaultField.AsDateTime(DefaultValue), DefaultValue)
1167 Возвращает true
```

<a id="sym-1203616"></a>

## FCbFieldTimeSpanTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1171 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldTimeSpanTest,FCbFieldTestBase,"System.Core.Serialization.CbField.TimeSpan",CompactBinaryTestFlags)bool FCbFieldTimeSpanTest::RunTest(const FString & Parameters)
```

AST · строки 1171–1195

```
1174 Вызывает TestFieldBytes<ECbFieldType::TimeSpan>(TEXT("TimeSpan, Zero"), {0, 0, 0, 0, 0, 0, 0, 0})
1177 Вызывает TestFieldBytes<ECbFieldType::TimeSpan>(TEXT("TimeSpan, NonZero"), {0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80}, int64(0x1020'3040'5060'7080))
1181 Объявляет — const uint8 Value[] = {0, 0, 0, 0, 0, 0, 0, 0};
1182 Объявляет — FCbFieldView Field(Value, ECbFieldType::TimeSpan);
1183 Вызывает TestEqual(TEXT("FCbFieldView()::AsTimeSpan()"), Field.AsTimeSpan(), FTimespan(0))
1188 Объявляет — FCbFieldView DefaultField;
1189 Вызывает TestFieldError<ECbFieldType::TimeSpan>(TEXT("TimeSpan, None"), DefaultField, ECbFieldError::TypeError)
1190 Объявляет — const FTimespan DefaultValue(0x1020'3040'5060'7080);
1191 Вызывает TestEqual(TEXT("FCbFieldView()::AsTimeSpan()"), DefaultField.AsTimeSpan(DefaultValue), DefaultValue)
1194 Возвращает true
```

<a id="sym-1203617"></a>

## FCbFieldObjectIdTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1198 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldObjectIdTest,FCbFieldTestBase,"System.Core.Serialization.CbField.ObjectId",CompactBinaryTestFlags)bool FCbFieldObjectIdTest::RunTest(const FString & Parameters)
```

AST · строки 1198–1223

```
1201 Вызывает TestFieldBytes<ECbFieldType::ObjectId>(TEXT("ObjectId, Zero"), {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0})
1204 Вызывает TestFieldBytes<ECbFieldType::ObjectId>(TEXT("ObjectId, NonZero"), {0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90, 0xA0, 0xB0, 0xC0}, FCbObjectId(MakeMemoryView<uint8>({0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90, 0xA0, 0xB0, 0xC0})))
1209 Объявляет — const uint8 Value[] = {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0};
1210 Объявляет — FCbFieldView Field(Value, ECbFieldType::ObjectId);
1211 Вызывает TestEqual(TEXT("FCbFieldView(ObjectId, Zero)::AsObjectId()"), Field.AsObjectId(), FCbObjectId())
1216 Объявляет — FCbFieldView DefaultField;
1217 Вызывает TestFieldError<ECbFieldType::ObjectId>(TEXT("ObjectId, None"), DefaultField, ECbFieldError::TypeError)
1218 Объявляет — const FCbObjectId DefaultValue(MakeMemoryView<uint8>({0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90, 0xA0, 0xB0, 0xC0}));
1219 Вызывает TestEqual(TEXT("FCbFieldView(None)::AsObjectId()"), DefaultField.AsObjectId(DefaultValue), DefaultValue)
1222 Возвращает true
```

<a id="sym-1203618"></a>

## FCbFieldCustomByIdTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1226 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldCustomByIdTest,FCbFieldTestBase,"System.Core.Serialization.CbField.CustomById",CompactBinaryTestFlags)bool FCbFieldCustomByIdTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 1226–1281

```
1228 Операция — struct FCustomByIdAccessor { explicit FCustomByIdAccessor(uint64 Id) : AsType([Id](FCbFieldView& Field, FMemoryView Default) { return Field.AsCustom(Id, Default); }) { } bool (FCbFieldView::*IsType)() const = &FCbFieldView::IsCustomById; TUniqueFunction<FMemoryView (FCbFieldView& Field, FMemoryView Default)> AsType; }
1241 Объявляет — const uint8 Value[] = {1, 0};
1242 Вызывает TestFieldBytes<ECbFieldType::CustomById>(TEXT("CustomById, MinId, Empty"), Value, FCbCustomById{0})
1243 Вызывает TestFieldBytes<ECbFieldType::CustomById>(TEXT("CustomById, MinId, Empty, View"), Value, FMemoryView(), MakeMemoryView<uint8>({1, 2, 3}), ECbFieldError::None, FCustomByIdAccessor(0))
1244 Вызывает TestFieldBytesError<ECbFieldType::CustomById>(TEXT("CustomById, MinId, Empty, InvalidId"), Value, ECbFieldError::RangeError, MakeMemoryView<uint8>({1, 2, 3}), FCustomByIdAccessor(MAX_uint64))
1249 Объявляет — const uint8 Value[] = {5, 0, 1, 2, 3, 4};
1250 Вызывает TestFieldBytesNoClone<ECbFieldType::CustomById>(TEXT("CustomById, MinId, Value"), Value, FCbCustomById{0, MakeMemoryView(Value).Right(4)})
1251 Вызывает TestFieldBytesNoClone<ECbFieldType::CustomById>(TEXT("CustomById, MinId, Value, View"), Value, MakeMemoryView(Value).Right(4), FMemoryView(), ECbFieldError::None, FCustomByIdAccessor(0))
1252 Вызывает TestFieldBytesError<ECbFieldType::CustomById>(TEXT("CustomById, MinId, Value, InvalidId"), Value, ECbFieldError::RangeError, MakeMemoryView<uint8>({1, 2, 3}), FCustomByIdAccessor(MAX_uint64))
1257 Объявляет — const uint8 Value[] = {9, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff};
1258 Вызывает TestFieldBytes<ECbFieldType::CustomById>(TEXT("CustomById, MaxId, Empty"), Value, FCbCustomById{MAX_uint64})
1259 Вызывает TestFieldBytes<ECbFieldType::CustomById>(TEXT("CustomById, MaxId, Empty, View"), Value, FMemoryView(), MakeMemoryView<uint8>({1, 2, 3}), ECbFieldError::None, FCustomByIdAccessor(MAX_uint64))
1260 Вызывает TestFieldBytesError<ECbFieldType::CustomById>(TEXT("CustomById, MaxId, Empty, InvalidId"), Value, ECbFieldError::RangeError, MakeMemoryView<uint8>({1, 2, 3}), FCustomByIdAccessor(0))
1265 Объявляет — const uint8 Value[] = {13, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 1, 2, 3, 4};
1266 Вызывает TestFieldBytesNoClone<ECbFieldType::CustomById>(TEXT("CustomById, MaxId, Value"), Value, FCbCustomById{MAX_uint64, MakeMemoryView(Value).Right(4)})
1267 Вызывает TestFieldBytesNoClone<ECbFieldType::CustomById>(TEXT("CustomById, MaxId, Value, View"), Value, MakeMemoryView(Value).Right(4), FMemoryView(), ECbFieldError::None, FCustomByIdAccessor(MAX_uint64))
1268 Вызывает TestFieldBytesError<ECbFieldType::CustomById>(TEXT("CustomById, MaxId, Value, InvalidId"), Value, ECbFieldError::RangeError, MakeMemoryView<uint8>({1, 2, 3}), FCustomByIdAccessor(0))
1273 Объявляет — FCbFieldView DefaultField;
1274 Вызывает TestFieldError<ECbFieldType::CustomById>(TEXT("CustomById, None"), DefaultField, ECbFieldError::TypeError, FCbCustomById{4, MakeMemoryView<uint8>({1, 2, 3})})
1275 Вызывает TestFieldError<ECbFieldType::CustomById>(TEXT("CustomById, None, View"), DefaultField, ECbFieldError::TypeError, MakeMemoryView<uint8>({1, 2, 3}), FCustomByIdAccessor(0))
1276 Объявляет — const uint8 DefaultValue[] = {1, 2, 3};
1277 Вызывает TestEqual(TEXT("FCbFieldView()::AsCustom(Id)"), DefaultField.AsCustom(0, MakeMemoryView(DefaultValue)), MakeMemoryView(DefaultValue))
1280 Возвращает true
```

<a id="sym-1203619"></a>

## FCbFieldCustomByIdTest::RunTest::FCustomByIdAccessor::__anon04e410a60502

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1231 · function

```
FCbFieldCustomByIdTest::RunTest::FCustomByIdAccessor::__anon04e410a60502(FCbFieldView& Field, FMemoryView Default)
```

Лямбда AST · строки 1231–1231

```
1231 Захват лямбды — [Id]
1231 Возвращает Field.AsCustom(Id, Default)
```

<a id="sym-1203620"></a>

## FCbFieldCustomByIdTest::RunTest::FCustomByIdAccessor::FCustomByIdAccessor

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1230 · function

```
FCbFieldCustomByIdTest::RunTest::FCustomByIdAccessor::FCustomByIdAccessor(uint64 Id)
```

AST · строки 1230–1233

```
1231 Инициализирует — : AsType([Id](FCbFieldView& Field, FMemoryView Default) { return Field.AsCustom(Id, Default); })
1232 Пустое тело функции.
```

<a id="sym-1203621"></a>

## FCbFieldCustomByNameTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1284 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldCustomByNameTest,FCbFieldTestBase,"System.Core.Serialization.CbField.CustomByName",CompactBinaryTestFlags)bool FCbFieldCustomByNameTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 1284–1323

```
1286 Операция — struct FCustomByNameAccessor { explicit FCustomByNameAccessor(FUtf8StringView Name) : AsType([Name = FString(Name)](FCbFieldView& Field, FMemoryView Default) { return Field.AsCustom(FTCHARToUTF8(Name), Default); }) { } bool (FCbFieldView::*IsType)() const = &FCbFieldView::IsCustomByName; TUniqueFunction<FMemoryView (FCbFieldView& Field, FMemoryView Default)> AsType; }
1299 Объявляет — const uint8 Value[] = {4, 3, 'A', 'B', 'C'};
1300 Вызывает TestFieldBytes<ECbFieldType::CustomByName>(TEXT("CustomByName, MinId, Empty"), Value, FCbCustomByName{UTF8TEXTVIEW("ABC")})
1301 Вызывает TestFieldBytes<ECbFieldType::CustomByName>(TEXT("CustomByName, MinId, Empty, View"), Value, FMemoryView(), MakeMemoryView<uint8>({1, 2, 3}), ECbFieldError::None, FCustomByNameAccessor(UTF8TEXTVIEW("ABC")))
1302 Вызывает TestFieldBytesError<ECbFieldType::CustomByName>(TEXT("CustomByName, MinId, Empty, InvalidCase"), Value, ECbFieldError::RangeError, MakeMemoryView<uint8>({1, 2, 3}), FCustomByNameAccessor(UTF8TEXTVIEW("abc")))
1307 Объявляет — const uint8 Value[] = {8, 3, 'A', 'B', 'C', 1, 2, 3, 4};
1308 Вызывает TestFieldBytesNoClone<ECbFieldType::CustomByName>(TEXT("CustomByName, MinId, Value"), Value, FCbCustomByName{UTF8TEXTVIEW("ABC"), MakeMemoryView(Value).Right(4)})
1309 Вызывает TestFieldBytesNoClone<ECbFieldType::CustomByName>(TEXT("CustomByName, MinId, Value, View"), Value, MakeMemoryView(Value).Right(4), FMemoryView(), ECbFieldError::None, FCustomByNameAccessor(UTF8TEXTVIEW("ABC")))
1310 Вызывает TestFieldBytesError<ECbFieldType::CustomByName>(TEXT("CustomByName, MinId, Value, InvalidCase"), Value, ECbFieldError::RangeError, MakeMemoryView<uint8>({1, 2, 3}), FCustomByNameAccessor(UTF8TEXTVIEW("abc")))
1315 Объявляет — FCbFieldView DefaultField;
1316 Вызывает TestFieldError<ECbFieldType::CustomByName>(TEXT("CustomByName, None"), DefaultField, ECbFieldError::TypeError, FCbCustomByName{UTF8TEXTVIEW("ABC"), MakeMemoryView<uint8>({1, 2, 3})})
1317 Вызывает TestFieldError<ECbFieldType::CustomByName>(TEXT("CustomByName, None, View"), DefaultField, ECbFieldError::TypeError, MakeMemoryView<uint8>({1, 2, 3}), FCustomByNameAccessor(UTF8TEXTVIEW("ABC")))
1318 Объявляет — const uint8 DefaultValue[] = {1, 2, 3};
1319 Вызывает TestEqual(TEXT("FCbFieldView()::AsCustom(Name)"), DefaultField.AsCustom(UTF8TEXTVIEW("ABC"), MakeMemoryView(DefaultValue)), MakeMemoryView(DefaultValue))
1322 Возвращает true
```

<a id="sym-1203622"></a>

## FCbFieldCustomByNameTest::RunTest::FCustomByNameAccessor::__anon04e410a60602

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1289 · function

```
FCbFieldCustomByNameTest::RunTest::FCustomByNameAccessor::__anon04e410a60602(FCbFieldView& Field, FMemoryView Default)
```

Лямбда AST · строки 1289–1289

```
1289 Захват лямбды — [Name = FString(Name)]
1289 Возвращает Field.AsCustom(FTCHARToUTF8(Name), Default)
```

<a id="sym-1203623"></a>

## FCbFieldCustomByNameTest::RunTest::FCustomByNameAccessor::FCustomByNameAccessor

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1288 · function

```
FCbFieldCustomByNameTest::RunTest::FCustomByNameAccessor::FCustomByNameAccessor(FUtf8StringView Name)
```

AST · строки 1288–1291

```
1289 Инициализирует — : AsType([Name = FString(Name)](FCbFieldView& Field, FMemoryView Default) { return Field.AsCustom(FTCHARToUTF8(Name), Default); })
1290 Пустое тело функции.
```

<a id="sym-1203624"></a>

## FCbFieldIterateAttachmentsTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1326 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldIterateAttachmentsTest,FCbFieldTestBase,"System.Core.Serialization.CbField.IterateAttachments",CompactBinaryTestFlags)bool FCbFieldIterateAttachmentsTest::RunTest(const FString & Parameters)
```

AST · строки 1326–1497

```
1328 Объявляет — const auto MakeTestHash = [](uint32 Index) { return FIoHash::HashBuffer(&Index, sizeof(Index)); };
1330 Объявляет — FCbFieldIterator Fields;
1332 Объявляет — FCbWriter Writer;
1334 Вызывает Writer.SetName("IgnoredTypeInRoot").AddHash(MakeTestHash(100))
1335 Вызывает Writer.AddObjectAttachment(MakeTestHash(0))
1336 Вызывает Writer.AddBinaryAttachment(MakeTestHash(1))
1337 Вызывает Writer.SetName("ObjAttachmentInRoot").AddObjectAttachment(MakeTestHash(2))
1338 Вызывает Writer.SetName("BinAttachmentInRoot").AddBinaryAttachment(MakeTestHash(3))
1341 Вызывает Writer.BeginArray()
1343 Операция — Writer << 1
1344 Операция — Writer << 2
1346 Вызывает Writer.EndArray()
1348 Вызывает Writer.BeginArray()
1350 Вызывает Writer.AddBinaryAttachment(MakeTestHash(4))
1351 Вызывает Writer.AddBinaryAttachment(MakeTestHash(5))
1353 Вызывает Writer.EndArray()
1355 Вызывает Writer.BeginArray()
1357 Вызывает Writer.BeginArray()
1358 Вызывает Writer.AddBinaryAttachment(MakeTestHash(6))
1359 Вызывает Writer.AddBinaryAttachment(MakeTestHash(7))
1360 Вызывает Writer.EndArray()
1361 Вызывает Writer.BeginArray()
1362 Вызывает Writer.AddBinaryAttachment(MakeTestHash(8))
1363 Вызывает Writer.AddBinaryAttachment(MakeTestHash(9))
1364 Вызывает Writer.EndArray()
1366 Вызывает Writer.EndArray()
1368 Вызывает Writer.BeginArray()
1370 Вызывает Writer.BeginArray()
1371 Операция — Writer << 0
1372 Операция — Writer << false
1373 Вызывает Writer.EndArray()
1374 Вызывает Writer.BeginArray()
1375 Вызывает Writer.AddObjectAttachment(MakeTestHash(10))
1376 Операция — Writer << false
1377 Вызывает Writer.EndArray()
1379 Вызывает Writer.EndArray()
1381 Вызывает Writer.BeginArray()
1383 Вызывает Writer.BeginObject()
1384 Вызывает Writer.SetName("ObjAttachmentInUniObjInUniObj1").AddObjectAttachment(MakeTestHash(11))
1385 Вызывает Writer.SetName("ObjAttachmentInUniObjInUniObj2").AddObjectAttachment(MakeTestHash(12))
1386 Вызывает Writer.EndObject()
1387 Вызывает Writer.BeginObject()
1388 Вызывает Writer.SetName("ObjAttachmentInUniObjInUniObj3").AddObjectAttachment(MakeTestHash(13))
1389 Вызывает Writer.SetName("ObjAttachmentInUniObjInUniObj4").AddObjectAttachment(MakeTestHash(14))
1390 Вызывает Writer.EndObject()
1392 Вызывает Writer.EndArray()
1394 Вызывает Writer.BeginArray()
1396 Вызывает Writer.BeginObject()
1397 Операция — Writer << "Int" << 0
1398 Операция — Writer << "Bool" << false
1399 Вызывает Writer.EndObject()
1400 Вызывает Writer.BeginObject()
1401 Вызывает Writer.SetName("ObjAttachmentInNonUniObjInUniObj").AddObjectAttachment(MakeTestHash(15))
1402 Операция — Writer << "Bool" << false
1403 Вызывает Writer.EndObject()
1405 Вызывает Writer.EndArray()
1408 Вызывает Writer.BeginObject()
1410 Операция — Writer << "Int1" << 1
1411 Операция — Writer << "Int2" << 2
1413 Вызывает Writer.EndObject()
1415 Вызывает Writer.BeginObject()
1417 Вызывает Writer.SetName("BinAttachmentInUniObj1").AddBinaryAttachment(MakeTestHash(16))
1418 Вызывает Writer.SetName("BinAttachmentInUniObj2").AddBinaryAttachment(MakeTestHash(17))
1420 Вызывает Writer.EndObject()
1422 Вызывает Writer.BeginObject()
1424 Вызывает Writer.SetName("Array1")
1425 Вызывает Writer.BeginArray()
1426 Вызывает Writer.AddBinaryAttachment(MakeTestHash(18))
1427 Вызывает Writer.AddBinaryAttachment(MakeTestHash(19))
1428 Вызывает Writer.EndArray()
1429 Вызывает Writer.SetName("Array2")
1430 Вызывает Writer.BeginArray()
1431 Вызывает Writer.AddBinaryAttachment(MakeTestHash(20))
1432 Вызывает Writer.AddBinaryAttachment(MakeTestHash(21))
1433 Вызывает Writer.EndArray()
1435 Вызывает Writer.EndObject()
1437 Вызывает Writer.BeginObject()
1439 Вызывает Writer.SetName("Array1")
1440 Вызывает Writer.BeginArray()
1441 Операция — Writer << 0
1442 Операция — Writer << false
1443 Вызывает Writer.EndArray()
1444 Вызывает Writer.SetName("Array2")
1445 Вызывает Writer.BeginArray()
1446 Вызывает Writer.AddObjectAttachment(MakeTestHash(22))
1447 Операция — Writer << false
1448 Вызывает Writer.EndArray()
1450 Вызывает Writer.EndObject()
1452 Вызывает Writer.BeginObject()
1454 Вызывает Writer.SetName("Object1")
1455 Вызывает Writer.BeginObject()
1456 Вызывает Writer.SetName("ObjAttachmentInUniObjInUniObj1").AddObjectAttachment(MakeTestHash(23))
1457 Вызывает Writer.SetName("ObjAttachmentInUniObjInUniObj2").AddObjectAttachment(MakeTestHash(24))
1458 Вызывает Writer.EndObject()
1459 Вызывает Writer.SetName("Object2")
1460 Вызывает Writer.BeginObject()
1461 Вызывает Writer.SetName("ObjAttachmentInUniObjInUniObj3").AddObjectAttachment(MakeTestHash(25))
1462 Вызывает Writer.SetName("ObjAttachmentInUniObjInUniObj4").AddObjectAttachment(MakeTestHash(26))
1463 Вызывает Writer.EndObject()
1465 Вызывает Writer.EndObject()
1467 Вызывает Writer.BeginObject()
1469 Вызывает Writer.SetName("Object1")
1470 Вызывает Writer.BeginObject()
1471 Операция — Writer << "Int" << 0
1472 Операция — Writer << "Bool" << false
1473 Вызывает Writer.EndObject()
1474 Вызывает Writer.SetName("Object2")
1475 Вызывает Writer.BeginObject()
1476 Вызывает Writer.SetName("ObjAttachmentInNonUniObjInUniObj").AddObjectAttachment(MakeTestHash(27))
1477 Операция — Writer << "Bool" << false
1478 Вызывает Writer.EndObject()
1480 Вызывает Writer.EndObject()
1482 Записывает в Fields значение Writer.Save()
1485 Вызывает TestEqual(TEXT("FCbFieldView::IterateAttachments Validate"), ValidateCompactBinaryRange(Fields.GetOuterBuffer(), ECbValidateMode::All), ECbValidateError::None)
1487 Объявляет — uint32 AttachmentIndex = 0;
1488 Вызывает Fields.IterateRangeAttachments([this, &AttachmentIndex, &MakeTestHash](FCbFieldView Field) { TestTrue(FString::Printf(TEXT("FCbFieldView::IterateAttachments(%u)::IsAttachment"), AttachmentIndex), Field.IsAttachment()); TestEqual(FString::Printf(TEXT("FCbFieldView::IterateAttachments(%u)"), AttachmentIndex), Field.AsAttachment(), MakeTestHash(AttachmentIndex)); ++AttachmentIndex; })
1494 Вызывает TestEqual(TEXT("FCbFieldView::IterateAttachments"), AttachmentIndex, 28)
1496 Возвращает true
```

<a id="sym-1203625"></a>

## FCbFieldIterateAttachmentsTest::RunTest::__anon04e410a60702

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1328 · function

```
FCbFieldIterateAttachmentsTest::RunTest::__anon04e410a60702(uint32 Index)
```

Лямбда AST · строки 1328–1328

```
1328 Захват лямбды — []
1328 Возвращает FIoHash::HashBuffer(&Index, sizeof(Index))
```

<a id="sym-1203626"></a>

## FCbFieldIterateAttachmentsTest::RunTest::__anon04e410a60802

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1489 · function

```
FCbFieldIterateAttachmentsTest::RunTest::__anon04e410a60802(FCbFieldView Field)
```

Лямбда AST · строки 1489–1493

```
1488 Захват лямбды — [this, &AttachmentIndex, &MakeTestHash]
1490 Вызывает TestTrue(FString::Printf(TEXT("FCbFieldView::IterateAttachments(%u)::IsAttachment"), AttachmentIndex), Field.IsAttachment())
1491 Вызывает TestEqual(FString::Printf(TEXT("FCbFieldView::IterateAttachments(%u)"), AttachmentIndex), Field.AsAttachment(), MakeTestHash(AttachmentIndex))
1492 Операция — ++AttachmentIndex
```

<a id="sym-1203627"></a>

## FCbFieldBufferTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1502 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCbFieldBufferTest,FCbFieldTestBase,"System.Core.Serialization.CbFieldBuffer",CompactBinaryTestFlags)bool FCbFieldBufferTest::RunTest(const FString & Parameters)
```

AST · строки 1502–1627

```
1504 Операция — static_assert(std::is_constructible<FCbField>::value, "Missing constructor for FCbField");
1505 Операция — static_assert(std::is_constructible<FCbField, const FCbField&>::value, "Missing constructor for FCbField");
1506 Операция — static_assert(std::is_constructible<FCbField, FCbField&&>::value, "Missing constructor for FCbField");
1508 Операция — static_assert(std::is_constructible<FCbField, const FSharedBuffer&>::value, "Missing constructor for FCbField");
1509 Операция — static_assert(std::is_constructible<FCbField, FSharedBuffer&&>::value, "Missing constructor for FCbField");
1511 Операция — static_assert(std::is_constructible<FCbField, const FCbFieldView&, const FSharedBuffer&>::value, "Missing constructor for FCbField");
1512 Операция — static_assert(std::is_constructible<FCbField, const FCbFieldView&, const FCbFieldIterator&>::value, "Missing constructor for FCbField");
1513 Операция — static_assert(std::is_constructible<FCbField, const FCbFieldView&, const FCbField&>::value, "Missing constructor for FCbField");
1514 Операция — static_assert(std::is_constructible<FCbField, const FCbFieldView&, const FCbArray&>::value, "Missing constructor for FCbField");
1515 Операция — static_assert(std::is_constructible<FCbField, const FCbFieldView&, const FCbObject&>::value, "Missing constructor for FCbField");
1517 Операция — static_assert(std::is_constructible<FCbField, const FCbFieldView&, FSharedBuffer&&>::value, "Missing constructor for FCbField");
1518 Операция — static_assert(std::is_constructible<FCbField, const FCbFieldView&, FCbFieldIterator&&>::value, "Missing constructor for FCbField");
1519 Операция — static_assert(std::is_constructible<FCbField, const FCbFieldView&, FCbField&&>::value, "Missing constructor for FCbField");
1520 Операция — static_assert(std::is_constructible<FCbField, const FCbFieldView&, FCbArray&&>::value, "Missing constructor for FCbField");
1521 Операция — static_assert(std::is_constructible<FCbField, const FCbFieldView&, FCbObject&&>::value, "Missing constructor for FCbField");
1525 Объявляет — FCbField DefaultField;
1526 Вызывает TestFalse(TEXT("FCbField().HasValue()"), DefaultField.HasValue())
1527 Вызывает TestFalse(TEXT("FCbField().IsOwned()"), DefaultField.IsOwned())
1528 Вызывает DefaultField.MakeOwned()
1529 Вызывает TestTrue(TEXT("FCbField().MakeOwned().IsOwned()"), DefaultField.IsOwned())
1534 Объявляет — const uint8 Value[] = { uint8(ECbFieldType::Binary), 3, 4, 5, 6 };
1535 Объявляет — FSharedBuffer ViewBuffer = FSharedBuffer::MakeView(MakeMemoryView(Value));
1536 Объявляет — FSharedBuffer OwnedBuffer = FSharedBuffer::Clone(ViewBuffer);
1538 Объявляет — FCbField View(ViewBuffer);
1539 Объявляет — FCbField ViewMove{FSharedBuffer(ViewBuffer)};
1540 Объявляет — FCbField ViewOuterField(ImplicitConv<FCbFieldView>(View), ViewBuffer);
1541 Объявляет — FCbField ViewOuterBuffer(ImplicitConv<FCbFieldView>(View), View);
1542 Объявляет — FCbField Owned(OwnedBuffer);
1543 Объявляет — FCbField OwnedMove{FSharedBuffer(OwnedBuffer)};
1544 Объявляет — FCbField OwnedOuterField(ImplicitConv<FCbFieldView>(Owned), OwnedBuffer);
1545 Объявляет — FCbField OwnedOuterBuffer(ImplicitConv<FCbFieldView>(Owned), Owned);
1551 Вызывает TestEqual(TEXT("FCbField(ViewBuffer)"), View.AsBinaryView(), ViewBuffer.GetView().Right(3))
1552 Вызывает TestEqual(TEXT("FCbField(ViewBuffer&&)"), ViewMove.AsBinaryView(), View.AsBinaryView())
1553 Вызывает TestEqual(TEXT("FCbField(ViewOuterField)"), ViewOuterField.AsBinaryView(), View.AsBinaryView())
1554 Вызывает TestEqual(TEXT("FCbField(ViewOuterBuffer)"), ViewOuterBuffer.AsBinaryView(), View.AsBinaryView())
1555 Вызывает TestEqual(TEXT("FCbField(OwnedBuffer)"), Owned.AsBinaryView(), OwnedBuffer.GetView().Right(3))
1556 Вызывает TestEqual(TEXT("FCbField(OwnedBuffer&&)"), OwnedMove.AsBinaryView(), Owned.AsBinaryView())
1557 Вызывает TestEqual(TEXT("FCbField(OwnedOuterField)"), OwnedOuterField.AsBinaryView(), Owned.AsBinaryView())
1558 Вызывает TestEqual(TEXT("FCbField(OwnedOuterBuffer)"), OwnedOuterBuffer.AsBinaryView(), Owned.AsBinaryView())
1560 Вызывает TestFalse(TEXT("FCbField(ViewBuffer).IsOwned()"), View.IsOwned())
1561 Вызывает TestFalse(TEXT("FCbField(ViewBuffer&&).IsOwned()"), ViewMove.IsOwned())
1562 Вызывает TestFalse(TEXT("FCbField(ViewOuterField).IsOwned()"), ViewOuterField.IsOwned())
1563 Вызывает TestFalse(TEXT("FCbField(ViewOuterBuffer).IsOwned()"), ViewOuterBuffer.IsOwned())
1564 Вызывает TestTrue(TEXT("FCbField(OwnedBuffer).IsOwned()"), Owned.IsOwned())
1565 Вызывает TestTrue(TEXT("FCbField(OwnedBuffer&&).IsOwned()"), OwnedMove.IsOwned())
1566 Вызывает TestTrue(TEXT("FCbField(OwnedOuterField).IsOwned()"), OwnedOuterField.IsOwned())
1567 Вызывает TestTrue(TEXT("FCbField(OwnedOuterBuffer).IsOwned()"), OwnedOuterBuffer.IsOwned())
1569 Вызывает View.MakeOwned()
1570 Вызывает Owned.MakeOwned()
1571 Вызывает TestNotEqual(TEXT("FCbField(View).MakeOwned()"), View.AsBinaryView(), ViewBuffer.GetView().Right(3))
1572 Вызывает TestTrue(TEXT("FCbField(View).MakeOwned().IsOwned()"), View.IsOwned())
1573 Вызывает TestEqual(TEXT("FCbField(Owned).MakeOwned()"), Owned.AsBinaryView(), OwnedBuffer.GetView().Right(3))
1574 Вызывает TestTrue(TEXT("FCbField(Owned).MakeOwned().IsOwned()"), Owned.IsOwned())
1579 Объявляет — const uint8 Value[] = { uint8(ECbFieldType::Binary), 3, 4, 5, 6 };
1580 Объявляет — const FCbFieldView Field(Value);
1582 Объявляет — FCbField VoidView = FCbField::MakeView(Value);
1583 Объявляет — FCbField VoidClone = FCbField::Clone(Value);
1584 Объявляет — FCbField FieldView = FCbField::MakeView(Field);
1585 Объявляет — FCbField FieldClone = FCbField::Clone(Field);
1586 Объявляет — FCbField FieldViewClone = FCbField::Clone(FieldView);
1588 Вызывает TestEqual(TEXT("FCbField::MakeView(Void)"), VoidView.AsBinaryView(), MakeMemoryView(Value).Right(3))
1589 Вызывает TestNotEqual(TEXT("FCbField::Clone(Void)"), VoidClone.AsBinaryView(), MakeMemoryView(Value).Right(3))
1590 Вызывает TestTrue(TEXT("FCbField::Clone(Void)->EqualBytes"), VoidClone.AsBinaryView().EqualBytes(VoidView.AsBinaryView()))
1591 Вызывает TestEqual(TEXT("FCbField::MakeView(Field)"), FieldView.AsBinaryView(), MakeMemoryView(Value).Right(3))
1592 Вызывает TestNotEqual(TEXT("FCbField::Clone(Field)"), FieldClone.AsBinaryView(), MakeMemoryView(Value).Right(3))
1593 Вызывает TestTrue(TEXT("FCbField::Clone(Field)->EqualBytes"), FieldClone.AsBinaryView().EqualBytes(VoidView.AsBinaryView()))
1594 Вызывает TestNotEqual(TEXT("FCbField::Clone(FieldView)"), FieldViewClone.AsBinaryView(), FieldView.AsBinaryView())
1595 Вызывает TestTrue(TEXT("FCbField::Clone(FieldView)->EqualBytes"), FieldViewClone.AsBinaryView().EqualBytes(VoidView.AsBinaryView()))
1597 Вызывает TestFalse(TEXT("FCbField::MakeView(Void).IsOwned()"), VoidView.IsOwned())
1598 Вызывает TestTrue(TEXT("FCbField::Clone(Void).IsOwned()"), VoidClone.IsOwned())
1599 Вызывает TestFalse(TEXT("FCbField::MakeView(Field).IsOwned()"), FieldView.IsOwned())
1600 Вызывает TestTrue(TEXT("FCbField::Clone(Field).IsOwned()"), FieldClone.IsOwned())
1601 Вызывает TestTrue(TEXT("FCbField::Clone(FieldView).IsOwned()"), FieldViewClone.IsOwned())
1606 Объявляет — const uint8 Value[] = { 3, 4, 5, 6 };
1607 Объявляет — const FCbFieldView Field(Value, ECbFieldType::Binary);
1609 Объявляет — FCbField FieldView = FCbField::MakeView(Field);
1610 Объявляет — FCbField FieldClone = FCbField::Clone(Field);
1611 Объявляет — FCbField FieldViewClone = FCbField::Clone(FieldView);
1613 Вызывает TestEqual(TEXT("FCbField::MakeView(Field, NoType)"), FieldView.AsBinaryView(), MakeMemoryView(Value).Right(3))
1614 Вызывает TestTrue(TEXT("FCbField::Clone(Field, NoType)"), FieldClone.AsBinaryView().EqualBytes(FieldView.AsBinaryView()))
1615 Вызывает TestTrue(TEXT("FCbField::Clone(FieldView, NoType)"), FieldViewClone.AsBinaryView().EqualBytes(FieldView.AsBinaryView()))
1617 Вызывает TestFalse(TEXT("FCbField::MakeView(Field, NoType).IsOwned()"), FieldView.IsOwned())
1618 Вызывает TestTrue(TEXT("FCbField::Clone(Field, NoType).IsOwned()"), FieldClone.IsOwned())
1619 Вызывает TestTrue(TEXT("FCbField::Clone(FieldView, NoType).IsOwned()"), FieldViewClone.IsOwned())
1621 Вызывает FieldView.MakeOwned()
1622 Вызывает TestTrue(TEXT("FCbField::MakeView(NoType).MakeOwned()"), FieldView.AsBinaryView().EqualBytes(MakeMemoryView(Value).Right(3)))
1623 Вызывает TestTrue(TEXT("FCbField::MakeView(NoType).MakeOwned().IsOwned()"), FieldView.IsOwned())
1626 Возвращает true
```

<a id="sym-1203628"></a>

## FCbArrayBufferTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1632 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCbArrayBufferTest,"System.Core.Serialization.CbArrayBuffer",CompactBinaryTestFlags)bool FCbArrayBufferTest::RunTest(const FString & Parameters)
```

AST · строки 1632–1659

```
1634 Операция — static_assert(std::is_constructible<FCbArray>::value, "Missing constructor for FCbArray");
1635 Операция — static_assert(std::is_constructible<FCbArray, const FCbArray&>::value, "Missing constructor for FCbArray");
1636 Операция — static_assert(std::is_constructible<FCbArray, FCbArray&&>::value, "Missing constructor for FCbArray");
1638 Операция — static_assert(std::is_constructible<FCbArray, const FCbArrayView&, const FSharedBuffer&>::value, "Missing constructor for FCbArray");
1639 Операция — static_assert(std::is_constructible<FCbArray, const FCbArrayView&, const FCbFieldIterator&>::value, "Missing constructor for FCbArray");
1640 Операция — static_assert(std::is_constructible<FCbArray, const FCbArrayView&, const FCbField&>::value, "Missing constructor for FCbArray");
1641 Операция — static_assert(std::is_constructible<FCbArray, const FCbArrayView&, const FCbArray&>::value, "Missing constructor for FCbArray");
1642 Операция — static_assert(std::is_constructible<FCbArray, const FCbArrayView&, const FCbObject&>::value, "Missing constructor for FCbArray");
1644 Операция — static_assert(std::is_constructible<FCbArray, const FCbArrayView&, FSharedBuffer&&>::value, "Missing constructor for FCbArray");
1645 Операция — static_assert(std::is_constructible<FCbArray, const FCbArrayView&, FCbFieldIterator&&>::value, "Missing constructor for FCbArray");
1646 Операция — static_assert(std::is_constructible<FCbArray, const FCbArrayView&, FCbField&&>::value, "Missing constructor for FCbArray");
1647 Операция — static_assert(std::is_constructible<FCbArray, const FCbArrayView&, FCbArray&&>::value, "Missing constructor for FCbArray");
1648 Операция — static_assert(std::is_constructible<FCbArray, const FCbArrayView&, FCbObject&&>::value, "Missing constructor for FCbArray");
1652 Объявляет — FCbArray DefaultArray;
1653 Вызывает TestFalse(TEXT("FCbArray().IsOwned()"), DefaultArray.IsOwned())
1654 Вызывает DefaultArray.MakeOwned()
1655 Вызывает TestTrue(TEXT("FCbArray().MakeOwned().IsOwned()"), DefaultArray.IsOwned())
1658 Возвращает true
```

<a id="sym-1203629"></a>

## FCbObjectBufferTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1664 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCbObjectBufferTest,"System.Core.Serialization.CbObjectBuffer",CompactBinaryTestFlags)bool FCbObjectBufferTest::RunTest(const FString & Parameters)
```

AST · строки 1664–1691

```
1666 Операция — static_assert(std::is_constructible<FCbObject>::value, "Missing constructor for FCbObject");
1667 Операция — static_assert(std::is_constructible<FCbObject, const FCbObject&&>::value, "Missing constructor for FCbObject");
1668 Операция — static_assert(std::is_constructible<FCbObject, FCbObject&&>::value, "Missing constructor for FCbObject");
1670 Операция — static_assert(std::is_constructible<FCbObject, const FCbObjectView&, const FSharedBuffer&>::value, "Missing constructor for FCbObject");
1671 Операция — static_assert(std::is_constructible<FCbObject, const FCbObjectView&, const FCbFieldIterator&>::value, "Missing constructor for FCbObject");
1672 Операция — static_assert(std::is_constructible<FCbObject, const FCbObjectView&, const FCbField&>::value, "Missing constructor for FCbObject");
1673 Операция — static_assert(std::is_constructible<FCbObject, const FCbObjectView&, const FCbArray&>::value, "Missing constructor for FCbObject");
1674 Операция — static_assert(std::is_constructible<FCbObject, const FCbObjectView&, const FCbObject&>::value, "Missing constructor for FCbObject");
1676 Операция — static_assert(std::is_constructible<FCbObject, const FCbObjectView&, FSharedBuffer&&>::value, "Missing constructor for FCbObject");
1677 Операция — static_assert(std::is_constructible<FCbObject, const FCbObjectView&, FCbFieldIterator&&>::value, "Missing constructor for FCbObject");
1678 Операция — static_assert(std::is_constructible<FCbObject, const FCbObjectView&, FCbField&&>::value, "Missing constructor for FCbObject");
1679 Операция — static_assert(std::is_constructible<FCbObject, const FCbObjectView&, FCbArray&&>::value, "Missing constructor for FCbObject");
1680 Операция — static_assert(std::is_constructible<FCbObject, const FCbObjectView&, FCbObject&&>::value, "Missing constructor for FCbObject");
1684 Объявляет — FCbObject DefaultObject;
1685 Вызывает TestFalse(TEXT("FCbObject().IsOwned()"), DefaultObject.IsOwned())
1686 Вызывает DefaultObject.MakeOwned()
1687 Вызывает TestTrue(TEXT("FCbObject().MakeOwned().IsOwned()"), DefaultObject.IsOwned())
1690 Возвращает true
```

<a id="sym-1203630"></a>

## FCbFieldBufferIteratorTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1696 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCbFieldBufferIteratorTest,"System.Core.Serialization.CbFieldBufferIterator",CompactBinaryTestFlags)bool FCbFieldBufferIteratorTest::RunTest(const FString & Parameters)
```

AST · строки 1696–1837

```
1698 Операция — static_assert(std::is_constructible<FCbFieldViewIterator, const FCbFieldIterator&>::value, "Missing constructor for FCbFieldViewIterator");
1699 Операция — static_assert(std::is_constructible<FCbFieldViewIterator, FCbFieldIterator&&>::value, "Missing constructor for FCbFieldViewIterator");
1701 Операция — static_assert(std::is_constructible<FCbFieldIterator, const FCbFieldIterator&>::value, "Missing constructor for FCbFieldIterator");
1702 Операция — static_assert(std::is_constructible<FCbFieldIterator, FCbFieldIterator&&>::value, "Missing constructor for FCbFieldIterator");
1704 Объявляет — const auto GetCount = [](auto It) -> uint32 { uint32 Count = 0; for (; It; ++It) { ++Count; } return Count; };
1716 Вызывает TestEqual(TEXT("FCbFieldViewIterator()"), GetCount(FCbFieldViewIterator()), 0)
1717 Вызывает TestEqual(TEXT("FCbFieldIterator()"), GetCount(FCbFieldIterator()), 0)
1722 Объявляет — constexpr uint8 T = uint8(ECbFieldType::IntegerPositive);
1723 Объявляет — const uint8 Value[] = { T, 0, T, 1, T, 2, T, 3 };
1725 Объявляет — const FSharedBuffer View = FSharedBuffer::MakeView(MakeMemoryView(Value));
1726 Объявляет — const FSharedBuffer Clone = FSharedBuffer::Clone(View);
1728 Объявляет — const FMemoryView EmptyView;
1729 Объявляет — const FSharedBuffer NullBuffer;
1731 Объявляет — const FCbFieldViewIterator FieldViewIt = FCbFieldViewIterator::MakeRange(View);
1732 Объявляет — const FCbFieldIterator FieldIt = FCbFieldIterator::MakeRange(View);
1734 Вызывает TestEqual(TEXT("FCbFieldViewIterator::GetRangeHash()"), FieldViewIt.GetRangeHash(), FIoHash::HashBuffer(View))
1735 Вызывает TestEqual(TEXT("FCbFieldIterator::GetRangeHash()"), FieldIt.GetRangeHash(), FIoHash::HashBuffer(View))
1737 Объявляет — FMemoryView RangeView;
1738 Вызывает TestTrue(TEXT("FCbFieldViewIterator::TryGetRangeView()"), FieldViewIt.TryGetRangeView(RangeView) && RangeView == MakeMemoryView(Value))
1739 Вызывает TestTrue(TEXT("FCbFieldIterator::TryGetRangeView()"), FieldIt.TryGetRangeView(RangeView) && RangeView == MakeMemoryView(Value))
1741 Вызывает TestEqual(TEXT("FCbFieldIterator::CloneRange(EmptyViewIt)"), GetCount(FCbFieldIterator::CloneRange(FCbFieldViewIterator())), 0)
1742 Вызывает TestEqual(TEXT("FCbFieldIterator::CloneRange(EmptyIt)"), GetCount(FCbFieldIterator::CloneRange(FCbFieldIterator())), 0)
1743 Объявляет — const FCbFieldIterator FieldViewItClone = FCbFieldIterator::CloneRange(FieldViewIt);
1744 Объявляет — const FCbFieldIterator FieldItClone = FCbFieldIterator::CloneRange(FieldIt);
1745 Вызывает TestEqual(TEXT("FCbFieldIterator::CloneRange(FieldViewIt)"), GetCount(FieldViewItClone), 4)
1746 Вызывает TestEqual(TEXT("FCbFieldIterator::CloneRange(FieldIt)"), GetCount(FieldItClone), 4)
1747 Вызывает TestNotEqual(TEXT("FCbFieldIterator::CloneRange(FieldViewIt).Equals()"), FieldViewItClone, FieldIt)
1748 Вызывает TestNotEqual(TEXT("FCbFieldIterator::CloneRange(FieldIt).Equals()"), FieldItClone, FieldIt)
1750 Вызывает TestEqual(TEXT("FCbFieldViewIterator::MakeRange(EmptyView)"), GetCount(FCbFieldViewIterator::MakeRange(EmptyView)), 0)
1751 Вызывает TestEqual(TEXT("FCbFieldIterator::MakeRange(BufferNullL)"), GetCount(FCbFieldIterator::MakeRange(NullBuffer)), 0)
1752 Вызывает TestEqual(TEXT("FCbFieldIterator::MakeRange(BufferNullR)"), GetCount(FCbFieldIterator::MakeRange(FSharedBuffer(NullBuffer))), 0)
1754 Вызывает TestEqual(TEXT("FCbFieldViewIterator::MakeRange(BufferView)"), GetCount(FCbFieldViewIterator::MakeRange(MakeMemoryView(Value))), 4)
1755 Вызывает TestEqual(TEXT("FCbFieldIterator::MakeRange(BufferCloneL)"), GetCount(FCbFieldIterator::MakeRange(Clone)), 4)
1756 Вызывает TestEqual(TEXT("FCbFieldIterator::MakeRange(BufferCloneR)"), GetCount(FCbFieldIterator::MakeRange(FSharedBuffer(Clone))), 4)
1758 Вызывает TestEqual(TEXT("FCbFieldIterator::MakeRangeView(FieldIt, BufferNullL)"), GetCount(FCbFieldIterator::MakeRangeView(FCbFieldViewIterator::MakeRange(View), NullBuffer)), 4)
1759 Вызывает TestEqual(TEXT("FCbFieldIterator::MakeRangeView(FieldIt, BufferNullR)"), GetCount(FCbFieldIterator::MakeRangeView(FCbFieldViewIterator::MakeRange(View), FSharedBuffer(NullBuffer))), 4)
1760 Вызывает TestEqual(TEXT("FCbFieldIterator::MakeRangeView(FieldIt, BufferViewL)"), GetCount(FCbFieldIterator::MakeRangeView(FCbFieldViewIterator::MakeRange(View), View)), 4)
1761 Вызывает TestEqual(TEXT("FCbFieldIterator::MakeRangeView(FieldIt, BufferViewR)"), GetCount(FCbFieldIterator::MakeRangeView(FCbFieldViewIterator::MakeRange(View), FSharedBuffer(View))), 4)
1762 Вызывает TestEqual(TEXT("FCbFieldIterator::MakeRangeView(FieldIt, BufferCloneL)"), GetCount(FCbFieldIterator::MakeRangeView(FCbFieldViewIterator::MakeRange(Clone), Clone)), 4)
1763 Вызывает TestEqual(TEXT("FCbFieldIterator::MakeRangeView(FieldIt, BufferCloneR)"), GetCount(FCbFieldIterator::MakeRangeView(FCbFieldViewIterator::MakeRange(Clone), FSharedBuffer(Clone))), 4)
1765 Вызывает TestEqual(TEXT("FCbFieldViewIterator(FieldItL)"), GetCount(FCbFieldViewIterator(FieldIt)), 4)
1766 Вызывает TestEqual(TEXT("FCbFieldViewIterator(FieldItR)"), GetCount(FCbFieldViewIterator(FCbFieldIterator(FieldIt))), 4)
1769 Объявляет — const uint8 UniformValue[] = { 0, 1, 2, 3 };
1770 Объявляет — const FCbFieldViewIterator UniformFieldViewIt = FCbFieldViewIterator::MakeRange(MakeMemoryView(UniformValue), ECbFieldType::IntegerPositive);
1771 Вызывает TestEqual(TEXT("FCbFieldViewIterator::MakeRange(Uniform).GetRangeHash()"), UniformFieldViewIt.GetRangeHash(), FieldViewIt.GetRangeHash())
1772 Вызывает TestFalse(TEXT("FCbFieldViewIterator::MakeRange(Uniform).TryGetRangeView()"), UniformFieldViewIt.TryGetRangeView(RangeView))
1773 Объявляет — const FSharedBuffer UniformView = FSharedBuffer::MakeView(MakeMemoryView(UniformValue));
1774 Объявляет — const FCbFieldIterator UniformFieldIt = FCbFieldIterator::MakeRange(UniformView, ECbFieldType::IntegerPositive);
1775 Вызывает TestEqual(TEXT("FCbFieldIterator::MakeRange(Uniform).GetRangeHash()"), UniformFieldIt.GetRangeHash(), FieldViewIt.GetRangeHash())
1776 Вызывает TestFalse(TEXT("FCbFieldIterator::MakeRange(Uniform).TryGetRangeView()"), UniformFieldIt.TryGetRangeView(RangeView))
1779 Вызывает TestTrue(TEXT("FCbFieldViewIterator::Equals(Self)"), FieldViewIt.Equals(AsConst(FieldViewIt)))
1780 Вызывает TestTrue(TEXT("FCbFieldViewIterator::Equals(OtherType)"), FieldViewIt.Equals(AsConst(FieldIt)))
1781 Вызывает TestTrue(TEXT("FCbFieldIterator::Equals(Self)"), FieldIt.Equals(AsConst(FieldIt)))
1782 Вызывает TestTrue(TEXT("FCbFieldIterator::Equals(OtherType)"), FieldIt.Equals(AsConst(FieldViewIt)))
1783 Вызывает TestFalse(TEXT("FCbFieldViewIterator::Equals(OtherRange)"), FieldViewIt.Equals(FieldViewItClone))
1784 Вызывает TestFalse(TEXT("FCbFieldIterator::Equals(OtherRange)"), FieldIt.Equals(FieldItClone))
1785 Вызывает TestTrue(TEXT("FCbFieldViewIterator::Equals(Uniform, Self)"), UniformFieldViewIt.Equals(AsConst(UniformFieldViewIt)))
1786 Вызывает TestTrue(TEXT("FCbFieldViewIterator::Equals(Uniform, OtherType)"), UniformFieldViewIt.Equals(UniformFieldIt))
1787 Вызывает TestTrue(TEXT("FCbFieldIterator::Equals(Uniform, Self)"), UniformFieldIt.Equals(AsConst(UniformFieldIt)))
1788 Вызывает TestTrue(TEXT("FCbFieldIterator::Equals(Uniform, OtherType)"), UniformFieldIt.Equals(UniformFieldViewIt))
1789 Вызывает TestFalse(TEXT("FCbFieldViewIterator::Equals(SameValue, DifferentEnd)"), FCbFieldViewIterator::MakeRange(MakeMemoryView(UniformValue), ECbFieldType::IntegerPositive) .Equals(FCbFieldViewIterator::MakeRange(MakeMemoryView(UniformValue).LeftChop(1), ECbFieldType::IntegerPositive)))
1792 Вызывает TestFalse(TEXT("FCbFieldViewIterator::Equals(DifferentValue, SameEnd)"), FCbFieldViewIterator::MakeRange(MakeMemoryView(UniformValue), ECbFieldType::IntegerPositive) .Equals(FCbFieldViewIterator::MakeRange(MakeMemoryView(UniformValue).RightChop(1), ECbFieldType::IntegerPositive)))
1797 Объявляет — uint8 CopyBytes[sizeof(Value)];
1798 Вызывает FieldViewIt.CopyRangeTo(MakeMemoryView(CopyBytes))
1799 Вызывает TestTrue(TEXT("FCbFieldViewIterator::MakeRange().CopyRangeTo()"), MakeMemoryView(CopyBytes).EqualBytes(MakeMemoryView(Value)))
1800 Вызывает FieldIt.CopyRangeTo(MakeMemoryView(CopyBytes))
1801 Вызывает TestTrue(TEXT("FCbFieldIterator::MakeRange().CopyRangeTo()"), MakeMemoryView(CopyBytes).EqualBytes(MakeMemoryView(Value)))
1802 Вызывает UniformFieldViewIt.CopyRangeTo(MakeMemoryView(CopyBytes))
1803 Вызывает TestTrue(TEXT("FCbFieldViewIterator::MakeRange(Uniform).CopyRangeTo()"), MakeMemoryView(CopyBytes).EqualBytes(MakeMemoryView(Value)))
1806 Объявляет — FCbFieldIterator OwnedFromView = UniformFieldIt;
1807 Вызывает OwnedFromView.MakeRangeOwned()
1808 Вызывает TestTrue(TEXT("FCbFieldIterator::MakeRangeOwned(View)"), OwnedFromView.TryGetRangeView(RangeView) && RangeView.EqualBytes(MakeMemoryView(Value)))
1809 Объявляет — FCbFieldIterator OwnedFromOwned = OwnedFromView;
1810 Вызывает OwnedFromOwned.MakeRangeOwned()
1811 Вызывает TestEqual(TEXT("FCbFieldIterator::MakeRangeOwned(Owned)"), OwnedFromOwned, OwnedFromView)
1821 Объявляет — constexpr uint8 T = uint8(ECbFieldType::IntegerPositive);
1822 Объявляет — const uint8 Value[] = { T, 0 };
1824 Объявляет — const FSharedBuffer View = FSharedBuffer::MakeView(MakeMemoryView(Value));
1825 Объявляет — const FSharedBuffer Clone = FSharedBuffer::Clone(View);
1827 Объявляет — const FCbFieldView FieldView(Value);
1828 Объявляет — const FCbField Field(View);
1830 Вызывает TestEqual(TEXT("FCbFieldViewIterator::MakeSingle(FieldViewL)"), GetCount(FCbFieldViewIterator::MakeSingle(FieldView)), 1)
1831 Вызывает TestEqual(TEXT("FCbFieldViewIterator::MakeSingle(FieldViewR)"), GetCount(FCbFieldViewIterator::MakeSingle(FCbFieldView(FieldView))), 1)
1832 Вызывает TestEqual(TEXT("FCbFieldIterator::MakeSingle(FieldL)"), GetCount(FCbFieldIterator::MakeSingle(Field)), 1)
1833 Вызывает TestEqual(TEXT("FCbFieldIterator::MakeSingle(FieldR)"), GetCount(FCbFieldIterator::MakeSingle(FCbField(Field))), 1)
1836 Возвращает true
```

<a id="sym-1203631"></a>

## FCbFieldBufferIteratorTest::RunTest::__anon04e410a60902

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1705 · function

```
uint32 FCbFieldBufferIteratorTest::RunTest::__anon04e410a60902(auto It)
```

Лямбда AST · строки 1705–1712

```
1704 Захват лямбды — []
1706 Объявляет — uint32 Count = 0;
1707 Цикл — for (; It; ++It)
1709   Операция — ++Count
1711 Возвращает Count
```

<a id="sym-1203632"></a>

## FCbFieldParseTest::RunTest

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1842 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCbFieldParseTest,"System.Core.Serialization.CbFieldParseTest",CompactBinaryTestFlags)bool FCbFieldParseTest::RunTest(const FString & Parameters)
```

AST · строки 1842–1898

```
1848 Объявляет — auto ParseObject = [this](const FCbObjectView& Object, uint32& A, uint32& B, uint32& C, uint32& D) { for (FCbFieldViewIterator It = Object.CreateViewIterator(); It;) { const FCbFieldViewIterator Last = It; if (It.GetName().Equals(UTF8TEXTVIEW("A"))) { A = It.AsUInt32(); ++It; } if (It.GetName().Equals(UTF8TEXTVIEW("B"))) { B = It.AsUInt32(); ++It; } if (It.GetName().Equals(UTF8TEXTVIEW("C"))) { C = It.AsUInt32(); ++It; } if (It.GetName().Equals(UTF8TEXTVIEW("D"))) { D = It.AsUInt32(); ++It; } if (Last == It) { ++It; } } };
1880 Объявляет — auto TestParseObject = [this, &ParseObject](std::initializer_list<uint8> Data, uint32 A, uint32 B, uint32 C, uint32 D) -> bool { uint32 ParsedA = 0, ParsedB = 0, ParsedC = 0, ParsedD = 0; ParseObject(FCbObjectView(GetData(Data), ECbFieldType::Object), ParsedA, ParsedB, ParsedC, ParsedD); return A == ParsedA && B == ParsedB && C == ParsedC && D == ParsedD; };
1887 Объявляет — constexpr uint8 T = uint8(ECbFieldType::IntegerPositive | ECbFieldType::HasFieldName);
1888 Вызывает TestTrue(TEXT("FCbObjectView Parse(None)"), TestParseObject({0}, 0, 0, 0, 0))
1889 Вызывает TestTrue(TEXT("FCbObjectView Parse(ABCD)"), TestParseObject({16, T, 1, 'A', 1, T, 1, 'B', 2, T, 1, 'C', 3, T, 1, 'D', 4}, 1, 2, 3, 4))
1890 Вызывает TestTrue(TEXT("FCbObjectView Parse(BCDA)"), TestParseObject({16, T, 1, 'B', 2, T, 1, 'C', 3, T, 1, 'D', 4, T, 1, 'A', 1}, 1, 2, 3, 4))
1891 Вызывает TestTrue(TEXT("FCbObjectView Parse(BCD)"), TestParseObject({12, T, 1, 'B', 2, T, 1, 'C', 3, T, 1, 'D', 4}, 0, 2, 3, 4))
1892 Вызывает TestTrue(TEXT("FCbObjectView Parse(BC)"), TestParseObject({8, T, 1, 'B', 2, T, 1, 'C', 3}, 0, 2, 3, 0))
1893 Вызывает TestTrue(TEXT("FCbObjectView Parse(ABCDE)"), TestParseObject({20, T, 1, 'A', 1, T, 1, 'B', 2, T, 1, 'C', 3, T, 1, 'D', 4, T, 1, 'E', 5}, 1, 2, 3, 4))
1894 Вызывает TestTrue(TEXT("FCbObjectView Parse(EABCD)"), TestParseObject({20, T, 1, 'E', 5, T, 1, 'A', 1, T, 1, 'B', 2, T, 1, 'C', 3, T, 1, 'D', 4}, 1, 2, 3, 4))
1895 Вызывает TestTrue(TEXT("FCbObjectView Parse(DCBA)"), TestParseObject({16, T, 1, 'D', 4, T, 1, 'C', 3, T, 1, 'B', 2, T, 1, 'A', 1}, 1, 2, 3, 4))
1897 Возвращает true
```

<a id="sym-1203633"></a>

## FCbFieldParseTest::RunTest::__anon04e410a60a02

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1849 · function

```
FCbFieldParseTest::RunTest::__anon04e410a60a02(const FCbObjectView& Object, uint32& A, uint32& B, uint32& C, uint32& D)
```

Лямбда AST · строки 1849–1878

```
1848 Захват лямбды — [this]
1850 Цикл — for (FCbFieldViewIterator It = Object.CreateViewIterator(); It;)
1852   Объявляет — const FCbFieldViewIterator Last = It;
1853   Если (It.GetName().Equals(UTF8TEXTVIEW("A")))
1855     Записывает в A значение It.AsUInt32()
1856     Операция — ++It
1858   Если (It.GetName().Equals(UTF8TEXTVIEW("B")))
1860     Записывает в B значение It.AsUInt32()
1861     Операция — ++It
1863   Если (It.GetName().Equals(UTF8TEXTVIEW("C")))
1865     Записывает в C значение It.AsUInt32()
1866     Операция — ++It
1868   Если (It.GetName().Equals(UTF8TEXTVIEW("D")))
1870     Записывает в D значение It.AsUInt32()
1871     Операция — ++It
1873   Если (Last == It)
1875     Операция — ++It
```

<a id="sym-1203634"></a>

## FCbFieldParseTest::RunTest::__anon04e410a60b02

Source/Runtime/Core/Private/Tests/Serialization/CompactBinaryTest.cpp, строка 1881 · function

```
bool FCbFieldParseTest::RunTest::__anon04e410a60b02(std::initializer_list<uint8> Data, uint32 A, uint32 B, uint32 C, uint32 D)
```

Лямбда AST · строки 1881–1885

```
1880 Захват лямбды — [this, &ParseObject]
1882 Объявляет — uint32 ParsedA = 0, ParsedB = 0, ParsedC = 0, ParsedD = 0;
1883 Вызывает ParseObject(FCbObjectView(GetData(Data), ECbFieldType::Object), ParsedA, ParsedB, ParsedC, ParsedD)
1884 Возвращает A == ParsedA && B == ParsedB && C == ParsedC && D == ParsedD
```

<a id="sym-1203635"></a>

## FFilterFeedback::FFilterFeedback

Source/Runtime/Core/Private/Tests/WarnFilterScope.cpp, строка 11 · function

```
FFilterFeedback::FFilterFeedback(FFeedbackContext * OldFeedback,TUniqueFunction<bool (const TCHAR * Message,ELogVerbosity::Type Verbosity,const FName & Category)> LogHandler)
```

AST · строки 11–15

```
12 Инициализирует — : OldFeedback(OldFeedback) , Handler(MoveTemp(LogHandler))
14 Пустое тело функции.
```

<a id="sym-1203636"></a>

## FFilterFeedback::Serialize

Source/Runtime/Core/Private/Tests/WarnFilterScope.cpp, строка 17 · function

```
void FFilterFeedback::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 17–23

```
19 Если (!Handler(V, Verbosity, Category))
21   Вызывает OldFeedback->Serialize(V, Verbosity, Category)
```

<a id="sym-1203637"></a>

## FFilterFeedback::Serialize

Source/Runtime/Core/Private/Tests/WarnFilterScope.cpp, строка 25 · function

```
void FFilterFeedback::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

AST · строки 25–31

```
27 Если (!Handler(V, Verbosity, Category))
29   Вызывает OldFeedback->Serialize(V, Verbosity, Category, Time)
```

<a id="sym-1203638"></a>

## FFilterFeedback::SerializeRecord

Source/Runtime/Core/Private/Tests/WarnFilterScope.cpp, строка 33 · function

```
void FFilterFeedback::SerializeRecord(const UE::FLogRecord & Record)
```

AST · строки 33–41

```
35 Объявляет — TStringBuilder<256> Message;
36 Вызывает Record.FormatMessageTo(Message)
37 Если (!Handler(*Message, Record.GetVerbosity(), Record.GetCategory()))
39   Вызывает OldFeedback->SerializeRecord(Record)
```

<a id="sym-1203639"></a>

## FWarnFilterScope::FWarnFilterScope

Source/Runtime/Core/Private/Tests/WarnFilterScope.cpp, строка 47 · function

```
FWarnFilterScope::FWarnFilterScope(TUniqueFunction<bool (const TCHAR * Message,ELogVerbosity::Type Verbosity,const FName & Category)> LogHandler)
```

AST · строки 47–52

```
48 Инициализирует — : OldWarn(GWarn) , Feedback(new FFilterFeedback(OldWarn, MoveTemp(LogHandler)))
51 Записывает в GWarn значение Feedback
```

<a id="sym-1203640"></a>

## FWarnFilterScope::~FWarnFilterScope

Source/Runtime/Core/Private/Tests/WarnFilterScope.cpp, строка 54 · function

```
FWarnFilterScope::~FWarnFilterScope()
```

AST · строки 54–58

```
56 Записывает в GWarn значение OldWarn
57 Операция — delete Feedback
```

<a id="sym-1203641"></a>

## UE::Curl::Private::LLM_DEFINE_TAG

Source/Runtime/Core/Private/Thirdparty/UECurl.cpp, строка 19 · prototype

```
UE::Curl::Private::LLM_DEFINE_TAG(Networking_Curl)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1203642"></a>

## UE::Curl::Private::CurlMalloc

Source/Runtime/Core/Private/Thirdparty/UECurl.cpp, строка 27 · function

```
void * UE::Curl::Private::CurlMalloc(size_t Size)
```

AST · строки 27–31

```
29 Вызывает LLM_SCOPE_BYTAG(Networking_Curl)
30 Возвращает FMemory::Malloc(Size)
```

<a id="sym-1203643"></a>

## UE::Curl::Private::CurlFree

Source/Runtime/Core/Private/Thirdparty/UECurl.cpp, строка 38 · function

```
void UE::Curl::Private::CurlFree(void * Ptr)
```

Передаёт управление FMemory::Free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает FMemory::Free(Ptr)
```

<a id="sym-1203644"></a>

## UE::Curl::Private::CurlRealloc

Source/Runtime/Core/Private/Thirdparty/UECurl.cpp, строка 50 · function

```
void * UE::Curl::Private::CurlRealloc(void * Ptr,size_t Size)
```

AST · строки 50–65

```
52 Объявляет — void* Return = NULL;
54 Если (Size)
56   Вызывает LLM_SCOPE_BYTAG(Networking_Curl)
57   Записывает в Return значение FMemory::Realloc(Ptr, Size)
59 Иначе
61   Вызывает FMemory::Free(Ptr)
64 Возвращает Return
```

<a id="sym-1203645"></a>

## UE::Curl::Private::CurlStrdup

Source/Runtime/Core/Private/Thirdparty/UECurl.cpp, строка 73 · function

```
char * UE::Curl::Private::CurlStrdup(const char * ZeroTerminatedString)
```

AST · строки 73–90

```
75 Объявляет — char* Copy = NULL;
76 Вызывает check(ZeroTerminatedString)
77 Если (ZeroTerminatedString)
79   Вызывает LLM_SCOPE_BYTAG(Networking_Curl)
81   Объявляет — SIZE_T StrLen = FCStringAnsi::Strlen(ZeroTerminatedString);
82   Записывает в Copy значение reinterpret_cast<char*>(FMemory::Malloc(StrLen + 1))
83   Если (Copy)
85     Вызывает FCStringAnsi::Strncpy(Copy, ZeroTerminatedString, StrLen + 1)
86     Вызывает check(FCStringAnsi::Strcmp(Copy, ZeroTerminatedString) == 0)
89 Возвращает Copy
```

<a id="sym-1203646"></a>

## UE::Curl::Private::CurlCalloc

Source/Runtime/Core/Private/Thirdparty/UECurl.cpp, строка 99 · function

```
void * UE::Curl::Private::CurlCalloc(size_t NumElems,size_t ElemSize)
```

AST · строки 99–116

```
101 Объявляет — void* Return = NULL;
102 Объявляет — const size_t Size = NumElems * ElemSize;
103 Если (Size)
105   Вызывает LLM_SCOPE_BYTAG(Networking_Curl)
107   Записывает в Return значение FMemory::Malloc(Size)
109   Если (Return)
111     Вызывает FMemory::Memzero(Return, Size)
115 Возвращает Return
```

<a id="sym-1203647"></a>

## UE::Curl::Private::CryptoMalloc

Source/Runtime/Core/Private/Thirdparty/UECurl.cpp, строка 119 · function

```
void * UE::Curl::Private::CryptoMalloc(size_t Size,const char * File,int Line)
```

AST · строки 119–129

```
121 Вызывает LLM_SCOPE_BYTAG(Networking_Curl)
122 Объявляет — void* Result = FMemory::Malloc(Size);
123 Если (LIKELY(Result))
125   Вызывает FMemory::Memzero(Result, Size)
128 Возвращает Result
```

<a id="sym-1203648"></a>

## UE::Curl::Private::CryptoRealloc

Source/Runtime/Core/Private/Thirdparty/UECurl.cpp, строка 132 · function

```
void * UE::Curl::Private::CryptoRealloc(void * Ptr,const size_t Size,const char * File,int Line)
```

AST · строки 132–143

```
134 Вызывает LLM_SCOPE_BYTAG(Networking_Curl)
135 Объявляет — size_t CurrentUsableSize = FMemory::GetAllocSize(Ptr);
136 Объявляет — void* Result = FMemory::Realloc(Ptr, Size);
137 Если (LIKELY(Result) && CurrentUsableSize < Size)
139   Вызывает FMemory::Memzero(reinterpret_cast<uint8*>(Result) + CurrentUsableSize, Size - CurrentUsableSize)
142 Возвращает Result
```

<a id="sym-1203649"></a>

## UE::Curl::Private::CryptoFree

Source/Runtime/Core/Private/Thirdparty/UECurl.cpp, строка 145 · function

```
void UE::Curl::Private::CryptoFree(void * Ptr,const char * File,int Line)
```

Возвращает результат FMemory::Free с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает FMemory::Free(Ptr)
```

<a id="sym-1203650"></a>

## UE::Curl::Private::CurlDisallowMultithreadedLockAllocate

Source/Runtime/Core/Private/Thirdparty/UECurl.cpp, строка 152 · function

```
void * UE::Curl::Private::CurlDisallowMultithreadedLockAllocate()
```

AST · строки 152–155

```
154 Возвращает new FCurlDisallowMultithreadedLock()
```

<a id="sym-1203651"></a>

## UE::Curl::Private::CurlDisallowMultithreadedLockFree

Source/Runtime/Core/Private/Thirdparty/UECurl.cpp, строка 157 · function

```
void UE::Curl::Private::CurlDisallowMultithreadedLockFree(void * In)
```

AST · строки 157–170

```
159 Если (!In)
161   Завершает вызов без значения
164 Объявляет — FCurlDisallowMultithreadedLock* Lock = (FCurlDisallowMultithreadedLock*)In;
166 Объявляет — FScopeLock ScopeLock(&Lock->EnteredLock);
167 Вызывает check(Lock->EnteredCount == 0)
169 Операция — delete Lock
```

<a id="sym-1203652"></a>

## UE::Curl::Private::CurlDisallowMultithreadedLockLock

Source/Runtime/Core/Private/Thirdparty/UECurl.cpp, строка 172 · function

```
void UE::Curl::Private::CurlDisallowMultithreadedLockLock(void * In)
```

AST · строки 172–234

```
174 Если (!In)
176   Завершает вызов без значения
179 Объявляет — FCurlDisallowMultithreadedLock* Lock = (FCurlDisallowMultithreadedLock*)In;
181 Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
183 Объявляет — FScopeLock ScopeLock(&Lock->EnteredLock);
185 Объявляет — TArray<uint64> Callstack;
186 Если (Lock->EnteredCount == 0 || Lock->ThreadOwner != CurrentThreadId)
188   Вызывает Callstack.SetNum(30)
189   Объявляет — uint32 NumFrames = FPlatformStackWalk::CaptureStackBackTrace(Callstack.GetData(), Callstack.Num());
190   Вызывает Callstack.SetNum(NumFrames)
192 Если (Lock->EnteredCount == 0)
194   Вызывает check(Lock->ThreadOwner == FThread::InvalidThreadId)
195   Записывает в Lock->ThreadOwner значение CurrentThreadId
196   Записывает в Lock->OwnerStack значение MoveTemp(Callstack)
198 Иначе
200   Если (Lock->ThreadOwner != CurrentThreadId)
202     Объявляет — TStringBuilder<2048> Text;
203     Операция — Text << TEXT("InternalCookerError: Curl TimeTree accessed from two threads at the same time.")
204     Операция — Text << TEXT("\nCallstack1:")
206     Объявляет — FString HumanReadableString;
207     Перебор — for (const uint64 ProgramCounter : Lock->OwnerStack)
209       Объявляет — FProgramCounterSymbolInfoEx SymbolInfo;
210       Вызывает FPlatformStackWalk::ProgramCounterToSymbolInfoEx(ProgramCounter, SymbolInfo)
211       Вызывает FPlatformStackWalk::SymbolInfoToHumanReadableStringEx(SymbolInfo, HumanReadableString)
213       Вызывает Text.Append(TEXT("\n\t"))
214       Вызывает Text.Append(HumanReadableString)
215       Вызывает HumanReadableString.Reset()
218     Операция — Text << TEXT("\nCallstack2:")
219     Перебор — for (const uint64 ProgramCounter : Callstack)
221       Объявляет — FProgramCounterSymbolInfoEx SymbolInfo;
222       Вызывает FPlatformStackWalk::ProgramCounterToSymbolInfoEx(ProgramCounter, SymbolInfo)
223       Вызывает FPlatformStackWalk::SymbolInfoToHumanReadableStringEx(SymbolInfo, HumanReadableString)
225       Вызывает Text.Append(TEXT("\n\t"))
226       Вызывает Text.Append(HumanReadableString)
227       Вызывает HumanReadableString.Reset()
230     Вызывает checkf(false, TEXT("%s"), Text.ToString())
233 Операция — ++Lock->EnteredCount
```

<a id="sym-1203653"></a>

## UE::Curl::Private::CurlDisallowMultithreadedLockUnlock

Source/Runtime/Core/Private/Thirdparty/UECurl.cpp, строка 236 · function

```
void UE::Curl::Private::CurlDisallowMultithreadedLockUnlock(void * In)
```

AST · строки 236–257

```
238 Если (!In)
240   Завершает вызов без значения
243 Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
245 Объявляет — FCurlDisallowMultithreadedLock* Lock = (FCurlDisallowMultithreadedLock*)In;
246 Объявляет — FScopeLock ScopeLock(&Lock->EnteredLock);
247 Если (Lock->ThreadOwner == CurrentThreadId)
249   Вызывает check(Lock->EnteredCount > 0)
250   Операция — --Lock->EnteredCount
251   Если (Lock->EnteredCount == 0)
253     Записывает в Lock->ThreadOwner значение FThread::InvalidThreadId
254     Вызывает Lock->OwnerStack.Empty()
```

<a id="sym-1203654"></a>

## UE::Curl::Private::CurlSetTimeTree

Source/Runtime/Core/Private/Thirdparty/UECurl.cpp, строка 261 · function

```
void UE::Curl::Private::CurlSetTimeTree(void * Easy,void * Multi,bool bAdded)
```

AST · строки 261–300

```
263 Объявляет — FScopeLock SetTimeTreeScopeLock(&GSetTimeTreeLock);
264 Если (!Multi)
266   Вызывает check(bAdded == false)
267   Объявляет — void* ExistingMulti = nullptr;
268   Вызывает GCurlMultiUsedByCurlEasy.RemoveAndCopyValue(Easy, ExistingMulti)
269   Если (ExistingMulti != nullptr)
271     Вызывает GCurlMultiUsedByCurlEasy.Add(Easy, ExistingMulti)
272     Объявляет — FString Message = TEXT("InternalCookerError: a Curl_Easy is being destructed while still in use in the TimeTree for a Curl_Multi.");
273     Вызывает checkf(false, TEXT("%s"), *Message)
276 Иначе
276   Если (bAdded)
278     Объявляет — void*& ExistingMulti = GCurlMultiUsedByCurlEasy.FindOrAdd(Easy, nullptr);
279     Если (ExistingMulti != nullptr && ExistingMulti != Multi)
281       Объявляет — FString Message = TEXT("InternalCookerError: a Curl_Easy is being added to the TimeTree for two Curl_Multis at the same time. Each Curl_Easy is supposed to be used by only one Curl_Multi at once.");
282       Вызывает checkf(false, TEXT("%s"), *Message)
284     Иначе
286       Записывает в ExistingMulti значение Multi
289   Иначе
291     Объявляет — void* ExistingMulti = nullptr;
292     Вызывает GCurlMultiUsedByCurlEasy.RemoveAndCopyValue(Easy, ExistingMulti)
293     Если (ExistingMulti != Multi && ExistingMulti != nullptr)
295       Вызывает GCurlMultiUsedByCurlEasy.Add(Easy, ExistingMulti)
296       Объявляет — FString Message = TEXT("InternalCookerError: a Curl_Easy is being removed from the TimeTree for one Curl_Multi while still in use in the TimeTree for another Curl_Multi. Each Curl_Easy is supposed to be used by only one Curl_Multi at once.");
297       Вызывает checkf(false, TEXT("%s"), *Message)
```

<a id="sym-1203655"></a>

## __anon3956f1610111::FNotCopyable::FNotCopyable

Source/Runtime/Core/Private/Traits/IsImplicitlyConstructibleTests.cpp, строка 17 · prototype

```
__anon3956f1610111::FNotCopyable::FNotCopyable(const FNotCopyable &)
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1203656"></a>

## __anon3956f1610111::FNotCopyableButDefaultConstructible::FNotCopyableButDefaultConstructible

Source/Runtime/Core/Private/Traits/IsImplicitlyConstructibleTests.cpp, строка 24 · prototype

```
__anon3956f1610111::FNotCopyableButDefaultConstructible::FNotCopyableButDefaultConstructible()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1203657"></a>

## __anon3956f1610111::FNotCopyableButDefaultConstructible::FNotCopyableButDefaultConstructible

Source/Runtime/Core/Private/Traits/IsImplicitlyConstructibleTests.cpp, строка 25 · prototype

```
__anon3956f1610111::FNotCopyableButDefaultConstructible::FNotCopyableButDefaultConstructible(const FNotCopyableButDefaultConstructible &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1203658"></a>

## __anon3956f1610111::FDefaultedDefaultConstructor::FDefaultedDefaultConstructor

Source/Runtime/Core/Private/Traits/IsImplicitlyConstructibleTests.cpp, строка 32 · prototype

```
__anon3956f1610111::FDefaultedDefaultConstructor::FDefaultedDefaultConstructor()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1203659"></a>

## __anon3956f1610111::FUserDefinedDefaultConstructor::FUserDefinedDefaultConstructor

Source/Runtime/Core/Private/Traits/IsImplicitlyConstructibleTests.cpp, строка 39 · prototype

```
__anon3956f1610111::FUserDefinedDefaultConstructor::FUserDefinedDefaultConstructor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1203660"></a>

## __anon3956f1610111::FDefaultedExplicitDefaultConstructor::FDefaultedExplicitDefaultConstructor

Source/Runtime/Core/Private/Traits/IsImplicitlyConstructibleTests.cpp, строка 46 · prototype

```
__anon3956f1610111::FDefaultedExplicitDefaultConstructor::FDefaultedExplicitDefaultConstructor()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1203661"></a>

## __anon3956f1610111::FUserDefinedExplicitDefaultConstructor::FUserDefinedExplicitDefaultConstructor

Source/Runtime/Core/Private/Traits/IsImplicitlyConstructibleTests.cpp, строка 53 · prototype

```
__anon3956f1610111::FUserDefinedExplicitDefaultConstructor::FUserDefinedExplicitDefaultConstructor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1203662"></a>

## __anon3956f1610111::FSingleArgConstructor::FSingleArgConstructor

Source/Runtime/Core/Private/Traits/IsImplicitlyConstructibleTests.cpp, строка 78 · prototype

```
__anon3956f1610111::FSingleArgConstructor::FSingleArgConstructor(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1203663"></a>

## __anon3956f1610111::FExplicitSingleArgConstructor::FExplicitSingleArgConstructor

Source/Runtime/Core/Private/Traits/IsImplicitlyConstructibleTests.cpp, строка 87 · prototype

```
__anon3956f1610111::FExplicitSingleArgConstructor::FExplicitSingleArgConstructor(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1203664"></a>

## __anon3956f1610111::FTwoArgConstructor::FTwoArgConstructor

Source/Runtime/Core/Private/Traits/IsImplicitlyConstructibleTests.cpp, строка 120 · prototype

```
__anon3956f1610111::FTwoArgConstructor::FTwoArgConstructor(void *,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1203665"></a>

## __anon3956f1610111::FTwoArgConstructorWithDefaults::FTwoArgConstructorWithDefaults

Source/Runtime/Core/Private/Traits/IsImplicitlyConstructibleTests.cpp, строка 131 · prototype

```
__anon3956f1610111::FTwoArgConstructorWithDefaults::FTwoArgConstructorWithDefaults(void * =nullptr,bool=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1203666"></a>

## __anon3956f1610111::FImplicitlyConvertible::operator FEmpty

Source/Runtime/Core/Private/Traits/IsImplicitlyConstructibleTests.cpp, строка 142 · prototype

```
__anon3956f1610111::FImplicitlyConvertible::operator FEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1203667"></a>

## __anon3956f1610111::FExplicitlyConvertible::operator FEmpty

Source/Runtime/Core/Private/Traits/IsImplicitlyConstructibleTests.cpp, строка 149 · prototype

```
__anon3956f1610111::FExplicitlyConvertible::operator FEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1203668"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 42 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDevObjectVersion,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1203669"></a>

## FDevSystemGuidRegistry::RegisterSystemGuids

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 53 · prototype

```
void FDevSystemGuidRegistry::RegisterSystemGuids(const TMap<FGuid,FGuid> & SystemGuids)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203675)

<a id="sym-1203670"></a>

## FDevSystemGuidRegistry::GetSystemGuid

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 54 · prototype

```
FGuid FDevSystemGuidRegistry::GetSystemGuid(FGuid System)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203676)

<a id="sym-1203671"></a>

## FDevSystemGuidRegistry::RegisterSystemGuid

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 64 · prototype

```
void FDevSystemGuidRegistry::RegisterSystemGuid(FGuid System,FGuid Guid)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203674)

<a id="sym-1203672"></a>

## GetSystemGuidRegistry

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 70 · function

```
FDevSystemGuidRegistry & GetSystemGuidRegistry()
```

Границы Ctags · строки 70–76

```
74 Объявляет — static FDevSystemGuidRegistry GSystemGuidRegistry;
75 Возвращает GSystemGuidRegistry
```

<a id="sym-1203673"></a>

## FDevSystemGuidRegistration::FDevSystemGuidRegistration

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 78 · function

```
FDevSystemGuidRegistration::FDevSystemGuidRegistration(const TMap<FGuid,FGuid> & SystemGuids)
```

AST · строки 78–81

```
80 Вызывает GetSystemGuidRegistry().RegisterSystemGuids(SystemGuids)
```

<a id="sym-1203674"></a>

## FDevSystemGuidRegistry::RegisterSystemGuid

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 83 · function

```
void FDevSystemGuidRegistry::RegisterSystemGuid(FGuid System,FGuid Guid)
```

AST · строки 83–102

```
85 Ветка препроцессора — #if !UE_BUILD_SHIPPING
86   Объявляет — TArray<FGuid> RegisteredGuids;
87   Вызывает GRegisteredSystemGuids.MultiFind(System, RegisteredGuids)
88   Если (ensureMsgf(!RegisteredGuids.Contains(Guid), TEXT("Registering a duplicate guid for the same system. Validate that each system has a unique Guid and you are not registering a system twice.")))
90     Вызывает GRegisteredSystemGuids.Add(System, Guid)
94 Объявляет — FRegisteredGuid& RegisteredGuid = RegisteredSystemGuids.FindOrAdd(System);
96 Вызывает ensureMsgf(!RegisteredGuid.bHasBeenRead, TEXT("Registering a system guid after it has already been read."))
98 Обновляет RegisteredGuid.Guid.A операцией ^= с Guid.A
99 Обновляет RegisteredGuid.Guid.B операцией ^= с Guid.B
100 Обновляет RegisteredGuid.Guid.C операцией ^= с Guid.C
101 Обновляет RegisteredGuid.Guid.D операцией ^= с Guid.D
```

<a id="sym-1203675"></a>

## FDevSystemGuidRegistry::RegisterSystemGuids

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 104 · function

```
void FDevSystemGuidRegistry::RegisterSystemGuids(const TMap<FGuid,FGuid> & SystemGuids)
```

AST · строки 104–114

```
106 Объявляет — FScopeLock Scope(&Lock);
108 Перебор — for (const TPair<FGuid, FGuid>& SystemGuid : SystemGuids)
110   Вызывает check(SystemGuid.Key.IsValid())
111   Вызывает check(SystemGuid.Value.IsValid())
112   Вызывает RegisterSystemGuid(SystemGuid.Key, SystemGuid.Value)
```

<a id="sym-1203676"></a>

## FDevSystemGuidRegistry::GetSystemGuid

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 116 · function

```
FGuid FDevSystemGuidRegistry::GetSystemGuid(FGuid System)
```

AST · строки 116–123

```
118 Объявляет — FScopeLock Scope(&Lock);
120 Объявляет — FRegisteredGuid& RegisteredGuid = RegisteredSystemGuids.FindOrAdd(System);
121 Записывает в RegisteredGuid.bHasBeenRead значение true
122 Возвращает RegisteredGuid.Guid
```

<a id="sym-1203677"></a>

## FDevSystemGuids::FDevSystemGuids

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 129 · function

```
FDevSystemGuids::FDevSystemGuids()
```

AST · строки 129–143

```
130 Инициализирует — : GLOBALSHADERMAP_DERIVEDDATA_VER(0x7BB10A3C, 0xAC4E46F3, 0xAC78F4C1, 0xEFB3E34F) , GROOM_BINDING_DERIVED_DATA_VERSION(0x30769E53, 0x0C574C7B, 0xA15C56F2, 0x24A64E32) , GROOM_DERIVED_DATA_VERSION(0x8D2064FA, 0x4EDF4DB7, 0x99B33838, 0xA79A8B79) , LANDSCAPE_MOBILE_COOK_VERSION(0x0E9ADF72, 0xD6B64E0D, 0x81C4A92B, 0x081A37AB) , MATERIALSHADERMAP_DERIVEDDATA_VER(0x5421F350, 0xA448491B, 0x95422D86, 0xB105837C) , NANITE_DERIVEDDATA_VER(0xBEB0226A, 0x070E4ECA, 0x972C1E7D, 0xD8599E68) , NIAGARASHADERMAP_DERIVEDDATA_VER(0x7BBD9913, 0xC1554D20, 0xADAE9F17, 0xB006299E) , Niagara_LatestScriptCompileVersion(0x6D32B8EE, 0x909FCA7E, 0xA5CE4F17, 0x066A5F25) , POSESEARCHDB_DERIVEDDATA_VER(0x389117E4, 0x807A4CC0, 0x9F37C2E6, 0xD808A78D) , SkeletalMeshDerivedDataVersion(0x9B5F4544, 0x76D7481C, 0x9AD3F614, 0xA6C07904) , STATICMESH_DERIVEDDATA_VER(0x2C6C400C, 0x2EDF47B3, 0x9BD36689, 0x7B77B208) , MaterialTranslationDDCVersion(0x086219B8, 0x6E3F435D, 0xA9D99249, 0xD681D5DD)
142 Пустое тело функции.
```

<a id="sym-1203678"></a>

## FDevSystemGuids::Get

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 145 · function

```
const FDevSystemGuids & FDevSystemGuids::Get()
```

Границы Ctags · строки 145–149

```
147 Объявляет — static FDevSystemGuids Guids;
148 Возвращает Guids
```

<a id="sym-1203679"></a>

## FDevSystemGuids::GetSystemGuid

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 151 · function

```
FGuid FDevSystemGuids::GetSystemGuid(FGuid System)
```

AST · строки 151–154

```
153 Возвращает GetSystemGuidRegistry().GetSystemGuid(System)
```

<a id="sym-1203680"></a>

## FDevVersionRegistration::RecordDevVersion

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 156 · function

```
void FDevVersionRegistration::RecordDevVersion(FGuid Key)
```

AST · строки 156–161

```
158 Ветка препроцессора — #if !UE_BUILD_SHIPPING
159   Вызывает GDevVersions.Add(Key)
```

<a id="sym-1203681"></a>

## FDevVersionRegistration::DumpVersionsToLog

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 162 · function

```
void FDevVersionRegistration::DumpVersionsToLog()
```

AST · строки 162–172

```
164 Ветка препроцессора — #if !UE_BUILD_SHIPPING
165   Вызывает UE_LOGF(LogDevObjectVersion, Log, "Number of dev versions registered: %d", GDevVersions.Num())
166   Перебор — for (FGuid& Guid : GDevVersions)
168     Объявляет — FCustomVersion Version = FCurrentCustomVersions::Get(Guid).GetValue();
169     Вызывает UE_LOGF(LogDevObjectVersion, Log, "  %ls (%ls): %d", *Version.GetFriendlyName().ToString(), *Version.Key.ToString(EGuidFormats::DigitsWithHyphens), Version.Version)
```

<a id="sym-1203682"></a>

## GRegisterFortniteMainBranchSystemGuids

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 272 · prototype

```
FDevSystemGuidRegistration GRegisterFortniteMainBranchSystemGuids(FFortniteMainBranchObjectVersion::GetSystemGuids ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1203683"></a>

## GRegisterFortniteSeasonBranchSystemGuids

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 283 · prototype

```
FDevSystemGuidRegistration GRegisterFortniteSeasonBranchSystemGuids(FFortniteSeasonBranchObjectVersion::GetSystemGuids ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1203684"></a>

## GRegisterParallelRenderingBranchSystemGuids

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 286 · prototype

```
FDevSystemGuidRegistration GRegisterParallelRenderingBranchSystemGuids(FParallelRenderingObjectVersion::GetSystemGuids ())
```

Комментарий исходника

```
Register Dev-ParallelRendering custom version with Core
```

<a id="sym-1203685"></a>

## GRegisterFortniteReleaseBranchSystemGuids

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 292 · prototype

```
FDevSystemGuidRegistration GRegisterFortniteReleaseBranchSystemGuids(FFortniteReleaseBranchCustomObjectVersion::GetSystemGuids ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1203686"></a>

## GRegisterUE5MainBranchSystemGuids

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 335 · prototype

```
FDevSystemGuidRegistration GRegisterUE5MainBranchSystemGuids(FUE5MainStreamObjectVersion::GetSystemGuids ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1203687"></a>

## GRegisterUE5ReleaseBranchSystemGuids

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 341 · prototype

```
FDevSystemGuidRegistration GRegisterUE5ReleaseBranchSystemGuids(FUE5ReleaseStreamObjectVersion::GetSystemGuids ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1203688"></a>

## GRegisterUE5SpecialProjectStreamSystemGuids

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 347 · prototype

```
FDevSystemGuidRegistration GRegisterUE5SpecialProjectStreamSystemGuids(FUE5SpecialProjectStreamObjectVersion::GetSystemGuids ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1203689"></a>

## GRegisterNaniteResearchStreamSystemGuids

Source/Runtime/Core/Private/UObject/DevObjectVersion.cpp, строка 357 · prototype

```
FDevSystemGuidRegistration GRegisterNaniteResearchStreamSystemGuids(FNaniteResearchStreamObjectVersion::GetSystemGuids ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1203690"></a>

## FFortniteMainBranchObjectVersion::GetSystemGuids

Source/Runtime/Core/Private/UObject/FortniteMainBranchObjectVersion.cpp, строка 6 · function

```
TMap<FGuid,FGuid> FFortniteMainBranchObjectVersion::GetSystemGuids()
```

AST · строки 6–25

```
8 Объявляет — TMap<FGuid, FGuid> SystemGuids;
9 Объявляет — const FDevSystemGuids& DevGuids = FDevSystemGuids::Get();
11 Вызывает SystemGuids.Add(DevGuids.GLOBALSHADERMAP_DERIVEDDATA_VER, FGuid("C340EEF623494448979F6D24B496E85A"))
12 Вызывает SystemGuids.Add(DevGuids.LANDSCAPE_MOBILE_COOK_VERSION, FGuid("32D02EF867C74B71A0D4E0FA41392732"))
13 Вызывает SystemGuids.Add(DevGuids.MATERIALSHADERMAP_DERIVEDDATA_VER, FGuid("49B25321CC344253B87962AD4236096E"))
14 Вызывает SystemGuids.Add(DevGuids.NIAGARASHADERMAP_DERIVEDDATA_VER, FGuid("87F6AE6C269A4592B281752A582E7F13"))
15 Вызывает SystemGuids.Add(DevGuids.Niagara_LatestScriptCompileVersion, FGuid("266FBE22ADCD4773B98124B68DBE3A4C"))
16 Вызывает SystemGuids.Add(DevGuids.MaterialTranslationDDCVersion, FGuid("B79683EE9E684C13BAC2FDE8B180477F"))
23 Вызывает AppendRestrictedFortniteMainStreamObjectVersionGuids(SystemGuids)
24 Возвращает SystemGuids
```

<a id="sym-1203691"></a>

## AppendRestrictedFortniteMainStreamObjectVersionGuids

Source/Runtime/Core/Private/UObject/FortniteMainBranchObjectVersion_Restricted.inl, строка 3 · function

```
void AppendRestrictedFortniteMainStreamObjectVersionGuids(TMap<FGuid,FGuid> & SystemGuids)
```

AST · строки 3–11

```
7 Объявляет — const FDevSystemGuids& DevGuids = FDevSystemGuids::Get();
8 Вызывает SystemGuids.Add(DevGuids.NANITE_DERIVEDDATA_VER, FGuid("F365D7A48F454525AAADC0678EA085A0"))
9 Вызывает SystemGuids.Add(DevGuids.SkeletalMeshDerivedDataVersion, FGuid("A3F92C1D4E7B108AD61C8F4209B5E3F0"))
10 Вызывает SystemGuids.Add(DevGuids.STATICMESH_DERIVEDDATA_VER, FGuid("3ABF32149F9D4D838750368AB95573BE"))
```

<a id="sym-1203692"></a>

## FFortniteReleaseBranchCustomObjectVersion::GetSystemGuids

Source/Runtime/Core/Private/UObject/FortniteReleaseBranchCustomObjectVersion.cpp, строка 4 · function

```
TMap<FGuid,FGuid> FFortniteReleaseBranchCustomObjectVersion::GetSystemGuids()
```

AST · строки 4–17

```
6 Объявляет — TMap<FGuid, FGuid> SystemGuids;
7 Объявляет — const FDevSystemGuids& DevGuids = FDevSystemGuids::Get();
9 Вызывает SystemGuids.Add(DevGuids.Niagara_LatestScriptCompileVersion, FGuid("213B319D239D438C82A946BB164152DE"))
10 Вызывает SystemGuids.Add(DevGuids.SkeletalMeshDerivedDataVersion, FGuid("84A80681A98747F3BD0C2257703712D6"))
11 Вызывает SystemGuids.Add(DevGuids.MaterialTranslationDDCVersion, FGuid("3CD389BC871B4FFF8351228666EAE54F"))
12 Вызывает SystemGuids.Add(DevGuids.GLOBALSHADERMAP_DERIVEDDATA_VER, FGuid("43D841E68BB14DF4A45F6D09B35501F7"))
13 Вызывает SystemGuids.Add(DevGuids.MATERIALSHADERMAP_DERIVEDDATA_VER, FGuid("D52C1D148C294A6A8C6CD75505081A31"))
14 Вызывает SystemGuids.Add(DevGuids.STATICMESH_DERIVEDDATA_VER, FGuid("C3F59BCDA9C84065BCF3A91BA0533B0E"))
15 Вызывает SystemGuids.Add(DevGuids.NANITE_DERIVEDDATA_VER, FGuid("2A6C3CB2933840498122C6B81BDCB33D"))
16 Возвращает SystemGuids
```

<a id="sym-1203693"></a>

## FFortniteSeasonBranchObjectVersion::GetSystemGuids

Source/Runtime/Core/Private/UObject/FortniteSeasonBranchObjectVersion.cpp, строка 4 · function

```
TMap<FGuid,FGuid> FFortniteSeasonBranchObjectVersion::GetSystemGuids()
```

AST · строки 4–14

```
6 Объявляет — TMap<FGuid, FGuid> SystemGuids;
7 Объявляет — const FDevSystemGuids& DevGuids = FDevSystemGuids::Get();
9 Вызывает SystemGuids.Add(DevGuids.STATICMESH_DERIVEDDATA_VER, FGuid("C8B712A947FA4A42B783183B1176DB99"))
10 Вызывает SystemGuids.Add(DevGuids.NANITE_DERIVEDDATA_VER, FGuid("08F9E554F3544CE7895C8A4D0FA8C7F0"))
11 Вызывает SystemGuids.Add(DevGuids.Niagara_LatestScriptCompileVersion, FGuid("08A58144744FCA4A9BF6DD45DFC4EC13"))
13 Возвращает SystemGuids
```

<a id="sym-1203694"></a>

## FNameInvalidCharsTest::RunTest

Source/Runtime/Core/Private/UObject/NameTypesTests.cpp, строка 11 · function

```
bool FNameInvalidCharsTest::RunTest(const FString InvalidChars,const FString & StringViewToTest,const FString & ExpectedErrorMessage,bool bExpectedIsValid,FAutomationTestBase & TestBase)
```

AST · строки 11–23

```
17 Объявляет — FText OutMessage;
18 Объявляет — const bool bActualIsValid = FName::IsValidXName(FStringView(StringViewToTest), InvalidChars, &OutMessage);
19 Объявляет — const bool bErrorMessageResult = TestBase.TestEqual("Generated error message", OutMessage.ToString(), ExpectedErrorMessage);
20 Объявляет — const bool bValidityResult = TestBase.TestEqual("validity return value from FName::IsValidXName", bActualIsValid, bExpectedIsValid);
22 Возвращает bErrorMessageResult && bValidityResult
```

<a id="sym-1203695"></a>

## DoubleBadCharactersTest::RunTest

Source/Runtime/Core/Private/UObject/NameTypesTests.cpp, строка 27 · function

```
bool DoubleBadCharactersTest::RunTest(const FString & Parameters)
```

AST · строки 27–37

```
29 Возвращает FNameInvalidCharsTest::RunTest( " \n\"\r\''\t\x000B", TEXT(" \t\r\n'\"'  \r\n\'\"' \x000B"), TEXT( "Name may not contain whitespace characters (space, line feed [\\n], carriage return [\\r], tab) or the following characters: \" \' U+000B" ), false, *this)
```

<a id="sym-1203696"></a>

## SingleInvalidWhitespaceCharacterTest::RunTest

Source/Runtime/Core/Private/UObject/NameTypesTests.cpp, строка 40 · function

```
bool SingleInvalidWhitespaceCharacterTest::RunTest(const FString & Parameters)
```

AST · строки 40–50

```
42 Возвращает FNameInvalidCharsTest::RunTest( " \n\"\r\''", TEXT("test\nstring"), TEXT( "Name may not contain whitespace characters (line feed [\\n])" ), false, *this)
```

<a id="sym-1203697"></a>

## SingleInvalidNonWhitespaceCharacterTest::RunTest

Source/Runtime/Core/Private/UObject/NameTypesTests.cpp, строка 53 · function

```
bool SingleInvalidNonWhitespaceCharacterTest::RunTest(const FString & Parameters)
```

AST · строки 53–61

```
55 Возвращает FNameInvalidCharsTest::RunTest( " \n\"\r\''", TEXT("test\nstring"), TEXT("Name may not contain whitespace characters (line feed [\\n])"), false, *this)
```

<a id="sym-1203698"></a>

## InvalidNonWhitespaceCharactersTest::RunTest

Source/Runtime/Core/Private/UObject/NameTypesTests.cpp, строка 64 · function

```
bool InvalidNonWhitespaceCharactersTest::RunTest(const FString & Parameters)
```

AST · строки 64–73

```
66 Возвращает FNameInvalidCharsTest::RunTest( "\";:QWop \n", TEXT("test\";:QWERts \ntringyuiopQWERtstringyuiopqwertstringyuiop"), TEXT( "Name may not contain whitespace characters (space, line feed [\\n]) or the following characters: \" ; : Q W o p"), false, *this)
```

<a id="sym-1203699"></a>

## ValidFNameTest::RunTest

Source/Runtime/Core/Private/UObject/NameTypesTests.cpp, строка 76 · function

```
bool ValidFNameTest::RunTest(const FString & Parameters)
```

AST · строки 76–84

```
78 Возвращает FNameInvalidCharsTest::RunTest( "\"\n\r", TEXT("ValidName"), TEXT(""), true, *this)
```

<a id="sym-1203700"></a>

## FNaniteResearchStreamObjectVersion::GetSystemGuids

Source/Runtime/Core/Private/UObject/NaniteResearchStreamObjectVersion.cpp, строка 8 · function

```
TMap<FGuid,FGuid> FNaniteResearchStreamObjectVersion::GetSystemGuids()
```

AST · строки 8–20

```
10 Объявляет — TMap<FGuid, FGuid> SystemGuids;
11 Объявляет — const FDevSystemGuids& DevGuids = FDevSystemGuids::Get();
13 Вызывает SystemGuids.Add(DevGuids.NANITE_DERIVEDDATA_VER, FGuid("759C3B6C-C86B-456F-CD86-D12151DAD5FC"))
14 Вызывает SystemGuids.Add(DevGuids.STATICMESH_DERIVEDDATA_VER, FGuid("E5FAD907-D19B-4754-8325-9C48E405CCCC"))
15 Вызывает SystemGuids.Add(DevGuids.SkeletalMeshDerivedDataVersion, FGuid("9B0FD28E-09DA-4E72-BFF8-7019EEE7270B"))
16 Вызывает SystemGuids.Add(DevGuids.MaterialTranslationDDCVersion, FGuid("36815964-232F-430C-89F5-0B76827F63C1"))
17 Вызывает SystemGuids.Add(DevGuids.GROOM_DERIVED_DATA_VERSION, FGuid("AC70F226-CEFB-47FF-A67E-C3606FF53B66"))
19 Возвращает SystemGuids
```

<a id="sym-1203701"></a>

## GPackageFileUEVersion

Source/Runtime/Core/Private/UObject/ObjectVersion.cpp, строка 17 · prototype

```
const FPackageFileVersion GPackageFileUEVersion(VER_LATEST_ENGINE_UE4,EUnrealEngineObjectUE5Version::AUTOMATIC_VERSION)
```

Реализация для этой записи пока не установлена.

<a id="sym-1203702"></a>

## FPackageFileVersion::CreateUE4Version

Source/Runtime/Core/Private/UObject/ObjectVersion.cpp, строка 22 · function

```
FPackageFileVersion FPackageFileVersion::CreateUE4Version(int32 Version)
```

AST · строки 22–26

```
24 Вызывает check(Version <= EUnrealEngineObjectUE4Version::VER_UE4_AUTOMATIC_VERSION)
25 Возвращает FPackageFileVersion(Version, (EUnrealEngineObjectUE5Version)0)
```

<a id="sym-1203703"></a>

## FPackageFileVersion::CreateUE4Version

Source/Runtime/Core/Private/UObject/ObjectVersion.cpp, строка 28 · function

```
FPackageFileVersion FPackageFileVersion::CreateUE4Version(EUnrealEngineObjectUE4Version Version)
```

AST · строки 28–32

```
30 Вызывает check(Version <= EUnrealEngineObjectUE4Version::VER_UE4_AUTOMATIC_VERSION)
31 Возвращает FPackageFileVersion(Version, (EUnrealEngineObjectUE5Version)0)
```

<a id="sym-1203704"></a>

## operator <<

Source/Runtime/Core/Private/UObject/ObjectVersion.cpp, строка 34 · function

```
FArchive & operator <<(FArchive & Ar,FPackageFileVersion & Version)
```

Границы Ctags · строки 34–40

```
36 Операция — Ar << Version.FileVersionUE4
37 Операция — Ar << Version.FileVersionUE5
39 Возвращает Ar
```

<a id="sym-1203705"></a>

## FPackageFileVersion::Write

Source/Runtime/Core/Private/UObject/ObjectVersion.cpp, строка 42 · function

```
FCbWriter & FPackageFileVersion::Write(FCbWriter & Writer) const
```

Границы Ctags · строки 42–49

```
44 Вызывает Writer.BeginObject()
45 Операция — Writer << "ue4version" << FileVersionUE4
46 Операция — Writer << "ue5version" << FileVersionUE5
47 Вызывает Writer.EndObject()
48 Возвращает Writer
```

<a id="sym-1203706"></a>

## FPackageFileVersion::TryRead

Source/Runtime/Core/Private/UObject/ObjectVersion.cpp, строка 51 · function

```
bool FPackageFileVersion::TryRead(const FCbFieldView & FieldView)
```

AST · строки 51–56

```
53 Объявляет — bool bOk = LoadFromCompactBinary(FieldView["ue4version"], FileVersionUE4);
54 Записывает в bOk значение LoadFromCompactBinary(FieldView["ue5version"], FileVersionUE5) & bOk
55 Возвращает bOk
```

<a id="sym-1203707"></a>

## FParallelRenderingObjectVersion::GetSystemGuids

Source/Runtime/Core/Private/UObject/ParallelRenderingObjectVersion.cpp, строка 4 · function

```
TMap<FGuid,FGuid> FParallelRenderingObjectVersion::GetSystemGuids()
```

AST · строки 4–13

```
6 Объявляет — TMap<FGuid, FGuid> SystemGuids;
7 Объявляет — const FDevSystemGuids& DevGuids = FDevSystemGuids::Get();
9 Вызывает SystemGuids.Add(DevGuids.NANITE_DERIVEDDATA_VER, FGuid("6ED76D6068904EBB9B3ADAC259F0F53E"))
10 Вызывает SystemGuids.Add(DevGuids.STATICMESH_DERIVEDDATA_VER, FGuid("EB4D2761094040DD889CC1BE3D24E1B3"))
11 Вызывает SystemGuids.Add(DevGuids.MATERIALSHADERMAP_DERIVEDDATA_VER, FGuid("21EC97751B084536AE887AA52996DA1C"))
12 Возвращает SystemGuids
```

<a id="sym-1203708"></a>

## EnumToString

Source/Runtime/Core/Private/UObject/RemoteObjectCore.cpp, строка 11 · function

```
const TCHAR * EnumToString(EResidence InResidence)
```

AST · строки 11–26

```
13 Выбор ветви — switch (InResidence)
15   Ветка EResidence::Local
16     Возвращает TEXT("Local")
17   Ветка EResidence::LocalNotReady
18     Возвращает TEXT("LocalNotReady")
19   Ветка EResidence::Remote
20     Возвращает TEXT("Remote")
21   Ветка default
22     Вызывает checkf(false, TEXT("EnumToString: Unknown EResidence"))
23     Выходит из ближайшего цикла или switch — break;
24 Операция — ;
25 Возвращает TEXT("")
```

<a id="sym-1203709"></a>

## FUE5MainStreamObjectVersion::GetSystemGuids

Source/Runtime/Core/Private/UObject/UE5MainStreamObjectVersion.cpp, строка 8 · function

```
TMap<FGuid,FGuid> FUE5MainStreamObjectVersion::GetSystemGuids()
```

AST · строки 8–31

```
10 Объявляет — TMap<FGuid, FGuid> SystemGuids;
11 Объявляет — const FDevSystemGuids& DevGuids = FDevSystemGuids::Get();
13 Вызывает SystemGuids.Add(DevGuids.GLOBALSHADERMAP_DERIVEDDATA_VER, FGuid("FEAB692FBBDD4113857BCD32C2B644BC"))
14 Вызывает SystemGuids.Add(DevGuids.LANDSCAPE_MOBILE_COOK_VERSION, FGuid("71000000000000000000000000000035"))
15 Вызывает SystemGuids.Add(DevGuids.MATERIALSHADERMAP_DERIVEDDATA_VER, FGuid("D28F2FDCCAC4499B8F8E87728235A46C"))
16 Вызывает SystemGuids.Add(DevGuids.NIAGARASHADERMAP_DERIVEDDATA_VER, FGuid("8A37C45D24F2423CBE5F8F371DE33575"))
17 Вызывает SystemGuids.Add(DevGuids.Niagara_LatestScriptCompileVersion, FGuid("9C8812406D824DE29BBC6F303964BB7E"))
18 Вызывает SystemGuids.Add(DevGuids.POSESEARCHDB_DERIVEDDATA_VER, FGuid("4E595C2AC5E947D6BA9ABC874353E5BC"))
19 Вызывает SystemGuids.Add(DevGuids.GROOM_BINDING_DERIVED_DATA_VERSION, FGuid("156678D4F9084D7CAE98FADC6AB93573"))
20 Вызывает SystemGuids.Add(DevGuids.GROOM_DERIVED_DATA_VERSION, FGuid("00B8207248CC44B88F7DEC8F328A5D8B"))
21 Вызывает SystemGuids.Add(DevGuids.MaterialTranslationDDCVersion, FGuid("5E6E21D1AC364AACA1921EE46BF10B4C"))
28 Вызывает AppendRestrictedUE5MainStreamObjectVersionGuids(SystemGuids)
30 Возвращает SystemGuids
```

<a id="sym-1203710"></a>

## AppendRestrictedUE5MainStreamObjectVersionGuids

Source/Runtime/Core/Private/UObject/UE5MainStreamObjectVersion_Restricted.inl, строка 3 · function

```
void AppendRestrictedUE5MainStreamObjectVersionGuids(TMap<FGuid,FGuid> & SystemGuids)
```

AST · строки 3–11

```
7 Объявляет — const FDevSystemGuids& DevGuids = FDevSystemGuids::Get();
8 Вызывает SystemGuids.Add(DevGuids.NANITE_DERIVEDDATA_VER, FGuid("10723B2C576B477590594B071647B4B7"))
9 Вызывает SystemGuids.Add(DevGuids.SkeletalMeshDerivedDataVersion, FGuid("D107D9EFBABA44B3B404E1D77243F3DD"))
10 Вызывает SystemGuids.Add(DevGuids.STATICMESH_DERIVEDDATA_VER, FGuid("98F7D79A5811013825E75BBCC41ED3E9"))
```

<a id="sym-1203711"></a>

## FUE5ReleaseStreamObjectVersion::GetSystemGuids

Source/Runtime/Core/Private/UObject/UE5ReleaseStreamObjectVersion.cpp, строка 6 · function

```
TMap<FGuid,FGuid> FUE5ReleaseStreamObjectVersion::GetSystemGuids()
```

AST · строки 6–20

```
8 Объявляет — TMap<FGuid, FGuid> SystemGuids;
9 Объявляет — const FDevSystemGuids& DevGuids = FDevSystemGuids::Get();
11 Вызывает SystemGuids.Add(DevGuids.GLOBALSHADERMAP_DERIVEDDATA_VER, FGuid("AACA8C54724D4E9386927BA2A165ACA6"))
12 Вызывает SystemGuids.Add(DevGuids.MATERIALSHADERMAP_DERIVEDDATA_VER, FGuid("6727B49695474CCC8BC1C1B211A6B83A"))
13 Вызывает SystemGuids.Add(DevGuids.NANITE_DERIVEDDATA_VER, FGuid("AC88CFBDDA614A9C8488F64D2DAF699D"))
14 Вызывает SystemGuids.Add(DevGuids.NIAGARASHADERMAP_DERIVEDDATA_VER, FGuid("26325805F5744BC2815552A21D95CECA"))
15 Вызывает SystemGuids.Add(DevGuids.Niagara_LatestScriptCompileVersion, FGuid("14BEE7BD97194A7BBB8374D34DC49915"))
16 Вызывает SystemGuids.Add(DevGuids.SkeletalMeshDerivedDataVersion, FGuid("BA91E71F642E4813A1B74B80D0448928"))
17 Вызывает SystemGuids.Add(DevGuids.STATICMESH_DERIVEDDATA_VER, FGuid("14B86848953D46989C69A8B195AD7F6C"))
19 Возвращает SystemGuids
```

<a id="sym-1203712"></a>

## FUE5SpecialProjectStreamObjectVersion::GetSystemGuids

Source/Runtime/Core/Private/UObject/UE5SpecialProjectStreamObjectVersion.cpp, строка 8 · function

```
TMap<FGuid,FGuid> FUE5SpecialProjectStreamObjectVersion::GetSystemGuids()
```

AST · строки 8–18

```
10 Объявляет — TMap<FGuid, FGuid> SystemGuids;
11 Объявляет — const FDevSystemGuids& DevGuids = FDevSystemGuids::Get();
13 Вызывает SystemGuids.Add(DevGuids.NANITE_DERIVEDDATA_VER, FGuid("C73C42D8-4CA0-4EAF-8968-722EB9EEF812"))
14 Вызывает SystemGuids.Add(DevGuids.SkeletalMeshDerivedDataVersion, FGuid("56B88323-F44D-46B8-A3A3-B3441BC8F448"))
15 Вызывает SystemGuids.Add(DevGuids.MaterialTranslationDDCVersion, FGuid("BFB09A107AD8451294FFD3B321C3565C"))
17 Возвращает SystemGuids
```

<a id="sym-1203713"></a>

## AndroidThunkCpp_GetCacheDir

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 60 · prototype

```
FString AndroidThunkCpp_GetCacheDir()
```

Реализация для этой записи пока не установлена.

<a id="sym-1203714"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 66 · prototype

```
PRAGMA_DISABLE_UNSAFE_TYPECAST_WARNINGS DEFINE_LOG_CATEGORY_STATIC(LogUnrealNames,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1203715"></a>

## UE::Name::Private::ListFNames

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 74 · prototype

```
void UE::Name::Private::ListFNames(const TArray<FString> &,UWorld *,FOutputDevice &)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204171)

Комментарий исходника

```
List FNames to the output device
```

<a id="sym-1203716"></a>

## UE::Name::Private::DumpFNames

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 76 · prototype

```
void UE::Name::Private::DumpFNames(const TArray<FString> &,UWorld *,FOutputDevice &)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204172)

Комментарий исходника

```
Dump FNames to a file
```

<a id="sym-1203717"></a>

## UE::Name::Private::ListNumberedFNames

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 79 · prototype

```
void UE::Name::Private::ListNumberedFNames(const TArray<FString> &,UWorld *,FOutputDevice &)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204173)

Комментарий исходника

```
List FNames to the output device
```

<a id="sym-1203718"></a>

## UE::Name::Private::DumpNumberedFNames

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 81 · prototype

```
void UE::Name::Private::DumpNumberedFNames(const TArray<FString> &,UWorld *,FOutputDevice &)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204174)

Комментарий исходника

```
Dump FNames to a file
```

<a id="sym-1203719"></a>

## UE::Name::Private::GetFNameStats

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 84 · prototype

```
void UE::Name::Private::GetFNameStats(FOutputDevice &)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204175)

Комментарий исходника

```
Write FName stats to the output device
```

<a id="sym-1203720"></a>

## UE::Name::Private::DumpHashCsv

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 87 · prototype

```
void UE::Name::Private::DumpHashCsv(FOutputDevice &)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204176)

Комментарий исходника

```
Write csv stats on hash distribution
```

<a id="sym-1203721"></a>

## LexToString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 127 · function

```
const TCHAR * LexToString(EName Ename)
```

AST · строки 127–137

```
129 Выбор ветви — switch (Ename)
131   Операция — #define REGISTER_NAME(num,name) case EName::name: return TEXT(UE_STRINGIZE(name));
132   Операция — #include "UObject/UnrealNames.inl"
133   Операция — #undef REGISTER_NAME
134   Ветка default
135     Возвращает TEXT("*INVALID*")
```

<a id="sym-1203722"></a>

## operator ==

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 148 · function

```
bool operator ==(FNameEntryHeader A,FNameEntryHeader B)
```

AST · строки 148–152

```
150 Операция — static_assert(sizeof(FNameEntryHeader) == 2, "");
151 Возвращает (uint16&)A == (uint16&)B
```

<a id="sym-1203723"></a>

## ConvertInPlace

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 155 · function

```
ToCharType * ConvertInPlace(FromCharType * Str,uint32 Len)
```

AST · строки 155–159

```
157 Операция — static_assert(std::is_same_v<FromCharType, ToCharType>, "Unsupported conversion");
158 Возвращает Str
```

<a id="sym-1203724"></a>

## ConvertInPlace

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 162 · function

```
WIDECHAR * ConvertInPlace(ANSICHAR * Str,uint32 Len)
```

AST · строки 162–170

```
164 Цикл — for (uint32 Index = Len; Index--; )
166   Записывает в reinterpret_cast<WIDECHAR*>(Str)[Index] значение Str[Index]
169 Возвращает reinterpret_cast<WIDECHAR*>(Str)
```

<a id="sym-1203725"></a>

## ConvertInPlace

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 173 · function

```
ANSICHAR * ConvertInPlace(WIDECHAR * Str,uint32 Len)
```

AST · строки 173–181

```
175 Цикл — for (uint32 Index = 0; Index < Len; ++Index)
177   Записывает в reinterpret_cast<ANSICHAR*>(Str)[Index] значение Str[Index]
180 Возвращает reinterpret_cast<ANSICHAR*>(Str)
```

<a id="sym-1203726"></a>

## FNameStringView::FNameStringView

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 191 · function

```
FNameStringView::FNameStringView()
```

AST · строки 191–191

```
191 Инициализирует — : Data(nullptr), Len(0), bIsWide(false)
191 Пустое тело функции.
```

<a id="sym-1203727"></a>

## FNameStringView::FNameStringView

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 192 · function

```
FNameStringView::FNameStringView(const ANSICHAR * Str,uint32 InLen)
```

AST · строки 192–192

```
192 Инициализирует — : Ansi(Str), Len(InLen), bIsWide(false)
192 Пустое тело функции.
```

<a id="sym-1203728"></a>

## FNameStringView::FNameStringView

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 193 · function

```
FNameStringView::FNameStringView(const WIDECHAR * Str,uint32 InLen)
```

AST · строки 193–193

```
193 Инициализирует — : Wide(Str), Len(InLen), bIsWide(true)
193 Пустое тело функции.
```

<a id="sym-1203729"></a>

## FNameStringView::FNameStringView

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 194 · function

```
FNameStringView::FNameStringView(const void * InData,uint32 InLen,bool bInIsWide)
```

AST · строки 194–194

```
194 Инициализирует — : Data(InData), Len(InLen), bIsWide(bInIsWide)
194 Пустое тело функции.
```

<a id="sym-1203730"></a>

## FNameStringView::IsAnsi

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 206 · function

```
bool FNameStringView::IsAnsi() const
```

Возвращает результат применения оператора ! к bIsWide.

AST · строки 206–206

```
206 Возвращает !bIsWide
```

<a id="sym-1203731"></a>

## FNameStringView::IsNoneString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 207 · prototype

```
bool FNameStringView::IsNoneString() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203806)

<a id="sym-1203732"></a>

## FNameStringView::BytesWithTerminator

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 209 · function

```
int32 FNameStringView::BytesWithTerminator() const
```

AST · строки 209–212

```
211 Возвращает (Len + 1) * (bIsWide ? sizeof(WIDECHAR) : sizeof(ANSICHAR))
```

<a id="sym-1203733"></a>

## FNameStringView::BytesWithoutTerminator

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 214 · function

```
int32 FNameStringView::BytesWithoutTerminator() const
```

AST · строки 214–217

```
216 Возвращает Len * (bIsWide ? sizeof(WIDECHAR) : sizeof(ANSICHAR))
```

<a id="sym-1203734"></a>

## EqualsSameDimensions

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 221 · function

```
bool EqualsSameDimensions(FNameStringView A,FNameStringView B)
```

AST · строки 221–236

```
223 Вызывает checkSlow(A.Len == B.Len && A.IsAnsi() == B.IsAnsi())
225 Объявляет — int32 Len = A.Len;
227 Если (Sensitivity == ENameCase::CaseSensitive)
229   Возвращает B.IsAnsi() ? !FPlatformString::Strncmp(A.Ansi, B.Ansi, Len) : !FPlatformString::Strncmp(A.Wide, B.Wide, Len)
231 Иначе
233   Возвращает B.IsAnsi() ? !FPlatformString::Strnicmp(A.Ansi, B.Ansi, Len) : !FPlatformString::Strnicmp(A.Wide, B.Wide, Len)
```

<a id="sym-1203735"></a>

## Equals

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 239 · function

```
bool Equals(FNameStringView A,FNameStringView B)
```

AST · строки 239–242

```
241 Возвращает (A.Len == B.Len & A.IsAnsi() == B.IsAnsi()) && EqualsSameDimensions<Sensitivity>(A, B)
```

<a id="sym-1203736"></a>

## EqualsSameDimensions

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 245 · function

```
bool EqualsSameDimensions(const FNameEntry & Entry,FNameStringView Name)
```

AST · строки 245–249

```
247 Объявляет — FNameBuffer DecodeBuffer;
248 Возвращает EqualsSameDimensions<Sensitivity>(Entry.MakeView(DecodeBuffer), Name)
```

<a id="sym-1203737"></a>

## FDefaultNameStore::TryPlace

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 266 · function

```
uint32 FDefaultNameStore::TryPlace(uint8 * OutEntry,uint32 OutSize,FNameStringView Name)
```

AST · строки 266–270

```
268 Объявляет — uint32 Bytes = GetDefaultSize(Name.Len, Name.bIsWide);
269 Возвращает Bytes <= OutSize ? Bytes : 0
```

<a id="sym-1203738"></a>

## FDefaultNameStore::Finalize

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 273 · function

```
void FDefaultNameStore::Finalize(uint8 * OutNameData,FNameStringView Name)
```

AST · строки 273–276

```
275 Вызывает FMemory::Memcpy(OutNameData, Name.Data, Name.BytesWithoutTerminator())
```

<a id="sym-1203739"></a>

## FDefaultNameStore::Copy

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 278 · function

```
void FDefaultNameStore::Copy(ANSICHAR * Out,const uint8 * NameData,uint32 NameLen)
```

AST · строки 278–281

```
280 Вызывает FMemory::Memcpy(Out, NameData, sizeof(ANSICHAR) * NameLen)
```

<a id="sym-1203740"></a>

## FDefaultNameStore::Copy

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 283 · function

```
void FDefaultNameStore::Copy(WIDECHAR * Out,const uint8 * NameData,uint32 NameLen)
```

AST · строки 283–286

```
285 Вызывает FMemory::Memcpy(Out, NameData, sizeof(WIDECHAR) * NameLen)
```

<a id="sym-1203741"></a>

## FDefaultNameStore::GetSize

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 288 · function

```
uint32 FDefaultNameStore::GetSize(const FNameEntry & Entry)
```

AST · строки 288–291

```
290 Возвращает GetDefaultSize(uint32(Entry.GetNameLength()), Entry.IsWide())
```

<a id="sym-1203742"></a>

## FDefaultNameStore::TryGetAnsi

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 293 · function

```
const ANSICHAR * FDefaultNameStore::TryGetAnsi(const void * NameData)
```

AST · строки 293–296

```
295 Возвращает static_cast<const ANSICHAR*>(NameData)
```

<a id="sym-1203743"></a>

## FDefaultNameStore::TryGetWide

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 298 · function

```
const WIDECHAR * FDefaultNameStore::TryGetWide(const void * NameData)
```

AST · строки 298–301

```
300 Возвращает static_cast<const WIDECHAR*>(NameData)
```

<a id="sym-1203744"></a>

## FDefaultNameStore::GetDefaultSize

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 304 · function

```
uint32 FDefaultNameStore::GetDefaultSize(uint32 Len,bool bIsWide)
```

AST · строки 304–309

```
306 Объявляет — uint32 HeaderSize = FNameEntry::GetDataOffset();
307 Объявляет — uint32 FooterSize = Len * (bIsWide ? sizeof(WIDECHAR) : sizeof(ANSICHAR));
308 Возвращает HeaderSize + FooterSize
```

<a id="sym-1203745"></a>

## FNameEntryHandle::FNameEntryHandle

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 331 · function

```
FNameEntryHandle::FNameEntryHandle(uint32 InBlock,uint32 InOffset)
```

AST · строки 331–337

```
332 Инициализирует — : Block(InBlock) , Offset(InOffset)
335 Вызывает checkName(Block < FNameMaxBlocks)
336 Вызывает checkName(Offset < FNameBlockOffsets)
```

<a id="sym-1203746"></a>

## FNameEntryHandle::FNameEntryHandle

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 339 · function

```
FNameEntryHandle::FNameEntryHandle(FNameEntryId Id)
```

AST · строки 339–343

```
340 Инициализирует — : Block(Id.ToUnstableInt() >> FNameBlockOffsetBits) , Offset(Id.ToUnstableInt() & (FNameBlockOffsets - 1))
342 Пустое тело функции.
```

<a id="sym-1203747"></a>

## FNameEntryHandle::operator FNameEntryId

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 345 · function

```
FNameEntryHandle::operator FNameEntryId() const
```

Возвращает результат FNameEntryId::FromUnstableInt с аргументами Block << FNameBlockOffsetBits | Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 345–348

```
347 Возвращает FNameEntryId::FromUnstableInt(Block << FNameBlockOffsetBits | Offset)
```

<a id="sym-1203748"></a>

## FNameEntryHandle::operator bool

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 350 · function

```
FNameEntryHandle::operator bool() const
```

Границы Ctags · строки 350–350

```
350 Возвращает Block | Offset
```

<a id="sym-1203749"></a>

## operator <<

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 353 · function

```
FArchive & operator <<(FArchive & Ar,FNameEntryId & Id)
```

Границы Ctags · строки 353–368

```
355 Если (Ar.IsLoading())
357   Объявляет — uint32 UnstableInt = 0;
358   Операция — Ar << UnstableInt
359   Записывает в Id значение FNameEntryId::FromUnstableInt(UnstableInt)
361 Иначе
363   Объявляет — uint32 UnstableInt = Id.ToUnstableInt();
364   Операция — Ar << UnstableInt
367 Возвращает Ar
```

<a id="sym-1203750"></a>

## TNameAtomicBitSet::SetBitAtomic

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 386 · function

```
bool TNameAtomicBitSet::SetBitAtomic(uint32 Index)
```

AST · строки 386–395

```
388 Объявляет — const uint32 WordIndex = Index / BitsPerWord;
389 Объявляет — const uint32 BitIndex = Index & BitIndexMask;
390 Объявляет — const WordType ValueMask = WordType(1) << BitIndex;
391 Объявляет — volatile WordType* DestDword = GetBuffer() + WordIndex;
392 Вызывает checkSlow(DestDword >= GetBuffer() && DestDword < (GetBuffer() + NumWords))
393 Объявляет — const WordType PrevDwordValue = std::atomic_fetch_or((std::atomic<WordType>*)DestDword, ValueMask);
394 Возвращает !!(PrevDwordValue & ValueMask)
```

<a id="sym-1203751"></a>

## TNameAtomicBitSet::ClearBitAtomic

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 402 · function

```
bool TNameAtomicBitSet::ClearBitAtomic(uint32 Index)
```

AST · строки 402–411

```
404 Объявляет — const uint32 WordIndex = Index / BitsPerWord;
405 Объявляет — const uint32 BitIndex = Index & BitIndexMask;
406 Объявляет — const WordType ValueMask = WordType(1) << BitIndex;
407 Объявляет — volatile WordType* DestDword = GetBuffer() + WordIndex;
408 Вызывает checkSlow(DestDword >= GetBuffer() && DestDword < (GetBuffer() + NumWords))
409 Объявляет — const WordType PrevDwordValue = std::atomic_fetch_and((std::atomic<WordType>*)DestDword, ~ValueMask);
410 Возвращает !!(PrevDwordValue & ValueMask)
```

<a id="sym-1203752"></a>

## TNameAtomicBitSet::ForEachSetBit

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 418 · function

```
void TNameAtomicBitSet::ForEachSetBit(Lambda Func) const
```

AST · строки 418–439

```
420 Объявляет — const WordType* Words = Data.load(std::memory_order_relaxed);
421 Если (!Words)
423   Завершает вызов без значения
426 Объявляет — uint32 WordIndex(0);
427 Перебор — for (std::atomic<WordType> AtomicWord : MakeArrayView(Words, NumWords))
429   Объявляет — const WordType Word = AtomicWord.load();
430   Цикл — for (uint32 BitIdx = 0; BitIdx < BitsPerWord; ++BitIdx)
432     Если (Word & (WordType(1) << BitIdx))
434       Вызывает Func(BitIdx + (WordIndex * BitsPerWord))
437   Операция — ++WordIndex
```

<a id="sym-1203753"></a>

## TNameAtomicBitSet::GetBuffer

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 448 · function

```
WordType * TNameAtomicBitSet::GetBuffer()
```

AST · строки 448–469

```
450 Объявляет — WordType* Buffer = Data.load(std::memory_order_relaxed);
451 Если (!Buffer)
453   Вызывает LLM_SCOPE(ELLMTag::FName)
454   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
455   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
456   Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
457   Объявляет — constexpr uint32 BufferSizeBytes = NumWords * sizeof(WordType);
458   Записывает в Buffer значение (WordType*) FMemory::MallocZeroed(BufferSizeBytes, alignof(WordType))
459   Объявляет — WordType* Expected = nullptr;
460   Если (UNLIKELY(!Data.compare_exchange_strong(Expected, Buffer)))
464     Вызывает FMemory::Free(Buffer)
465     Записывает в Buffer значение Expected
468 Возвращает Buffer
```

<a id="sym-1203754"></a>

## FNameSlot::FNameSlot

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 483 · function

```
FNameSlot::FNameSlot()
```

AST · строки 483–483

```
483 Пустое тело функции.
```

<a id="sym-1203755"></a>

## FNameSlot::FNameSlot

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 484 · function

```
FNameSlot::FNameSlot(FNameEntryId Value,uint32 ProbeHash)
```

AST · строки 484–488

```
485 Инициализирует — : IdAndHash(Value.ToUnstableInt() | ProbeHash)
487 Вызывает check(!(Value.ToUnstableInt() & ProbeHashMask) && !(ProbeHash & EntryIdMask) && Used())
```

<a id="sym-1203756"></a>

## FNameSlot::GetId

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 490 · function

```
FNameEntryId FNameSlot::GetId() const
```

Возвращает результат FNameEntryId::FromUnstableInt с аргументами IdAndHash & EntryIdMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–490

```
490 Возвращает FNameEntryId::FromUnstableInt(IdAndHash & EntryIdMask)
```

<a id="sym-1203757"></a>

## FNameSlot::GetProbeHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 491 · function

```
uint32 FNameSlot::GetProbeHash() const
```

AST · строки 491–491

```
491 Возвращает IdAndHash & ProbeHashMask
```

<a id="sym-1203758"></a>

## FNameSlot::operator ==

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 493 · function

```
bool FNameSlot::operator ==(FNameSlot Rhs) const
```

Результат определяет оператор == для левого операнда IdAndHash и правого операнда Rhs.IdAndHash.

AST · строки 493–493

```
493 Возвращает IdAndHash == Rhs.IdAndHash
```

<a id="sym-1203759"></a>

## FNameSlot::Used

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 495 · function

```
bool FNameSlot::Used() const
```

AST · строки 495–495

```
495 Возвращает !!IdAndHash
```

<a id="sym-1203760"></a>

## FNumberedEntry::IsEmpty

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 508 · function

```
bool FNumberedEntry::IsEmpty() const
```

AST · строки 508–508

```
508 Возвращает Id.IsNone() && Number == 0
```

<a id="sym-1203761"></a>

## FNameEntryAllocator::IsBlockMmapped

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 526 · function

```
bool FNameEntryAllocator::IsBlockMmapped(uint8 * BlockAddress)
```

AST · строки 526–536

```
528 Перебор — for (uint8* Address : MmappedAddresses)
530   Если (BlockAddress >= Address && BlockAddress < (Address + MmapSizeBytes))
532     Возвращает true
535 Возвращает false
```

<a id="sym-1203762"></a>

## FNameEntryAllocator::FNameEntryAllocator

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 541 · function

```
FNameEntryAllocator::FNameEntryAllocator()
```

AST · строки 541–544

```
543 Записывает в Blocks[0] значение AllocBlock()
```

<a id="sym-1203763"></a>

## FNameEntryAllocator::~FNameEntryAllocator

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 546 · function

```
FNameEntryAllocator::~FNameEntryAllocator()
```

AST · строки 546–568

```
548 Цикл — for (int32 Index = CurrentBlock; Index >= 0; --Index)
550   Ветка препроцессора — #if USE_FNAME_MMAP
551     Если (IsBlockMmapped(Blocks[Index]))
553       Переходит к следующей итерации — continue;
556   Вызывает FMemory::Free(Blocks[Index])
558 Ветка препроцессора — #if USE_FNAME_MMAP
559   Перебор — for (uint8* Address : MmappedAddresses)
561     Вызывает munmap(Address, MmapSizeBytes)
563   Если (MmapFile != -1)
565     Вызывает close(MmapFile)
```

<a id="sym-1203764"></a>

## FNameEntryAllocator::ReserveBlocks

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 570 · function

```
void FNameEntryAllocator::ReserveBlocks(uint32 Num)
```

AST · строки 570–578

```
572 Объявляет — FWriteScopeLock _(Lock);
574 Цикл — for (uint32 Idx = Num - 1; Idx > CurrentBlock && Blocks[Idx] == nullptr; --Idx)
576   Записывает в Blocks[Idx] значение AllocBlock()
```

<a id="sym-1203765"></a>

## FNameEntryAllocator::Allocate

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 581 · function

```
FNameEntryHandle FNameEntryAllocator::Allocate(uint32 Bytes)
```

AST · строки 581–593

```
583 Вызывает checkSlow(CurrentByteCursor % Stride == 0)
584 Вызывает checkSlow(CurrentByteCursor + Bytes <= BlockSizeBytes)
587 Объявляет — uint32 ByteOffset = CurrentByteCursor;
589 Объявляет — uint32 Step = Align(Bytes, alignof(FNameEntry));
590 Обновляет Waste операцией += с Step - Bytes
591 Обновляет CurrentByteCursor операцией += с Step
592 Возвращает FNameEntryHandle(CurrentBlock, ByteOffset / Stride)
```

<a id="sym-1203766"></a>

## FNameEntryAllocator::AllocateNumbered

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 597 · function

```
FNameEntryHandle FNameEntryAllocator::AllocateNumbered()
```

AST · строки 597–609

```
599 Объявляет — ScopeLock _(Lock);
601 Вызывает PadNumberedEntry()
602 Если (CurrentByteCursor + NumberedEntrySize > BlockSizeBytes)
604   Вызывает AllocateNewBlock()
605   Вызывает PadNumberedEntry()
608 Возвращает Allocate(NumberedEntrySize)
```

<a id="sym-1203767"></a>

## FNameEntryAllocator::AllocateRegular

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 614 · function

```
FNameEntryHandle FNameEntryAllocator::AllocateRegular(FNameStringView Name)
```

AST · строки 614–630

```
616 Объявляет — ScopeLock _(Lock);
618 Объявляет — uint32 Bytes = BlockSizeBytes < CurrentByteCursor ? 0 : FNameStore::TryPlace(Blocks[CurrentBlock] + CurrentByteCursor, BlockSizeBytes - CurrentByteCursor, Name);
622 Если (Bytes == 0)
624   Вызывает AllocateNewBlock()
625   Записывает в Bytes значение FNameStore::TryPlace(Blocks[CurrentBlock] + CurrentByteCursor, BlockSizeBytes - CurrentByteCursor, Name)
626   Вызывает check(Bytes)
629 Возвращает Allocate(Bytes)
```

<a id="sym-1203768"></a>

## FNameEntryAllocator::Create

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 633 · function

```
FNameEntryHandle FNameEntryAllocator::Create(FNameStringView Name,TOptional<FNameEntryId> ComparisonId,FNameEntryHeader Header)
```

AST · строки 633–649

```
635 Вызывает LLM_SCOPE(ELLMTag::FName)
636 Вызывает FPlatformMisc::Prefetch(Blocks[CurrentBlock])
638 Объявляет — FNameEntryHandle Handle = AllocateRegular<ScopeLock>(Name);
639 Объявляет — FNameEntry& Entry = Resolve(Handle);
641 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
642   Записывает в Entry.ComparisonId значение ComparisonId.IsSet() ? ComparisonId.GetValue() : FNameEntryId(Handle)
645 Записывает в Entry.Header значение Header
646 Вызывает FNameStore::Finalize(Entry.NameData, Name)
648 Возвращает Handle
```

<a id="sym-1203769"></a>

## FNameEntryAllocator::offsetof

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 653 · prototype

```
static_assert (-offsetof (FNameEntry::FNumberedData,Id)==offsetof (FNumberedEntry,Number)-offsetof (FNumberedEntry,Id)) FNameEntryAllocator::offsetof(FNameEntry::FNumberedData,Number)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-1203770"></a>

## FNameEntryAllocator::CreateWithNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 657 · function

```
FNameEntryHandle FNameEntryAllocator::CreateWithNumber(const FNameEntryId & StringPart,uint32 NumberPart,TOptional<FNameEntryId> ComparisonId,FNameEntryHeader Header)
```

AST · строки 657–673

```
659 Вызывает LLM_SCOPE(ELLMTag::FName)
660 Вызывает FPlatformMisc::Prefetch(Blocks[CurrentBlock])
661 Объявляет — FNameEntryHandle Handle = AllocateNumbered<ScopeLock>();
662 Объявляет — FNameEntry& Entry = Resolve(Handle);
664 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
665   Записывает в Entry.ComparisonId значение ComparisonId.IsSet() ? ComparisonId.GetValue() : FNameEntryId(Handle)
668 Записывает в Entry.Header значение Header
669 Вызывает checkf((uint64)&Entry.GetNumberedName() % alignof(FNumberedEntry) == 0, TEXT("Failed to align numbered FName data"))
670 Записывает в reinterpret_cast<FNumberedEntry&>(Entry.NumberedName.Id[0]) значение {StringPart, NumberPart}
672 Возвращает Handle
```

<a id="sym-1203771"></a>

## FNameEntryAllocator::Resolve

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 676 · function

```
FNameEntry & FNameEntryAllocator::Resolve(FNameEntryHandle Handle) const
```

Границы Ctags · строки 676–680

```
679 Возвращает *reinterpret_cast<FNameEntry*>(Blocks[Handle.Block] + Stride * Handle.Offset)
```

<a id="sym-1203772"></a>

## FNameEntryAllocator::BatchLock

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 682 · function

```
void FNameEntryAllocator::BatchLock() const
```

Передаёт управление Lock.WriteLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 682–685

```
684 Вызывает Lock.WriteLock()
```

<a id="sym-1203773"></a>

## FNameEntryAllocator::BatchUnlock

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 687 · function

```
void FNameEntryAllocator::BatchUnlock() const
```

Передаёт управление Lock.WriteUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 687–690

```
689 Вызывает Lock.WriteUnlock()
```

<a id="sym-1203774"></a>

## FNameEntryAllocator::NumBlocks

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 693 · function

```
uint32 FNameEntryAllocator::NumBlocks() const
```

AST · строки 693–696

```
695 Возвращает CurrentBlock + 1
```

<a id="sym-1203775"></a>

## FNameEntryAllocator::GetWaste

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 698 · function

```
int64 FNameEntryAllocator::GetWaste() const
```

AST · строки 698–701

```
700 Возвращает Waste
```

<a id="sym-1203776"></a>

## FNameEntryAllocator::GetBlocksForDebugVisualizer

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 703 · function

```
uint8 ** FNameEntryAllocator::GetBlocksForDebugVisualizer()
```

AST · строки 703–703

```
703 Возвращает (uint8**)Blocks
```

<a id="sym-1203777"></a>

## FNameEntryAllocator::DebugDump

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 705 · function

```
void FNameEntryAllocator::DebugDump(TArray<const FNameEntry * > & Out) const
```

AST · строки 705–715

```
707 Объявляет — FRWScopeLock _(Lock, FRWScopeLockType::SLT_ReadOnly);
709 Цикл — for (uint32 BlockIdx = 0; BlockIdx < CurrentBlock; ++BlockIdx)
711   Вызывает DebugDumpBlock(Blocks[BlockIdx], BlockSizeBytes, Out)
714 Вызывает DebugDumpBlock(Blocks[CurrentBlock], CurrentByteCursor, Out)
```

<a id="sym-1203778"></a>

## FNameEntryAllocator::IsUnalignedNumberedEntry

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 720 · function

```
bool FNameEntryAllocator::IsUnalignedNumberedEntry(uint32 BlockOffset)
```

AST · строки 720–724

```
722 Объявляет — constexpr bool bRuntimeAlign = alignof(FNameEntry) < alignof(FNumberedEntry);
723 Возвращает bRuntimeAlign && (BlockOffset + offsetof(FNameEntry, NumberedName) + offsetof(FNameEntry::FNumberedData, Id)) % alignof(FNumberedEntry) != 0
```

<a id="sym-1203779"></a>

## FNameEntryAllocator::PadNumberedEntry

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 729 · function

```
void FNameEntryAllocator::PadNumberedEntry()
```

AST · строки 729–736

```
731 Если (IsUnalignedNumberedEntry(CurrentByteCursor) && (BlockSizeBytes - CurrentByteCursor) >= sizeof(FNameEntryHeader))
733   Операция — (FNameEntryHeader&)Blocks[CurrentBlock][CurrentByteCursor] = NumberPadHeader
734   Обновляет CurrentByteCursor операцией += с sizeof(NumberPadHeader)
```

<a id="sym-1203780"></a>

## FNameEntryAllocator::DebugDumpBlock

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 739 · function

```
void FNameEntryAllocator::DebugDumpBlock(const uint8 * Block,uint32 BlockSize,TArray<const FNameEntry * > & Out)
```

AST с фрагментами · строки 739–774

```
741 Объявляет — const uint8* It = Block;
742 Объявляет — const uint8* End = It + BlockSize - FNameEntry::GetDataOffset();
743 Цикл с условием — while (It < End)
745   Объявляет — const FNameEntry* Entry = (const FNameEntry*)It;
746   Если (uint32 Len = Entry->Header.Len)
748     Вызывает Out.Add(Entry)
749     Обновляет It операцией += с Entry->GetSizeInBytes()
751   Ветка препроцессора — #if !UE_FNAME_OUTLINE_NUMBER
752     Операция — else { break; // Normal terminator with Header.Len == 0 }
756     Ветка препроцессора — #else
757       Объявляет — else if (End - It < NumberedEntrySize || Entry->GetNumberedName().IsEmpty())
759       Выходит из ближайшего цикла или switch — break;
761       Объявляет — else if (IsUnalignedNumberedEntry(It - Block))
763       Вызывает check(!WITH_CASE_PRESERVING_NAME)
764       Вызывает check(Entry->Header == NumberPadHeader)
765       Обновляет It операцией += с sizeof(NumberPadHeader)
767       Операция — else { Out.Add(Entry)
770       Обновляет It операцией += с NumberedEntrySize
771     Фрагмент с неоднозначным синтаксисом — }
```

<a id="sym-1203781"></a>

## FNameEntryAllocator::AllocBlock

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 776 · function

```
uint8 * FNameEntryAllocator::AllocBlock()
```

AST · строки 776–837

```
778 Вызывает LLM_SCOPE(ELLMTag::FName)
779 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
780 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
781 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
783 Ветка препроцессора — #if USE_FNAME_MMAP
784   Если (GFNameUseMmap)
786     Ветка препроцессора — #if PLATFORM_ANDROID
787       Если (MmapFile == -1)
789         Объявляет — FString CacheDirectoryPath = AndroidThunkCpp_GetCacheDir();
790         Если (!CacheDirectoryPath.IsEmpty())
792           Объявляет — auto CacheDirectoryPathCStr = StringCast<char>(*CacheDirectoryPath);
793           Записывает в MmapFile значение open(CacheDirectoryPathCStr.Get(), O_TMPFILE | O_EXCL | O_RDWR, S_IRUSR | S_IWUSR)
796       Ветка препроцессора — #else
797         Если (MmapFile == -1)
799           Записывает в MmapFile значение fileno(tmpfile())
803     Если (MmapFile != -1)
806       Объявляет — char Zero = 0;
807       Вызывает pwrite(MmapFile, &Zero, 1, MmapFileOffset + PageAlignedBlockSizeBytes - 1)
809       Если (CurrentMmapAddress == nullptr || CurrentMmapOffset >= MmapSizeBytes)
811         Объявляет — void* AddressHint = NULL;
812         Если (CurrentMmapAddress != nullptr)
814           Записывает в AddressHint значение CurrentMmapAddress + MmapSizeBytes
817         Записывает в CurrentMmapAddress значение (uint8*)mmap(AddressHint, MmapSizeBytes, PROT_NONE, MAP_SHARED, MmapFile, MmapFileOffset)
820         Записывает в CurrentMmapOffset значение 0
821         Вызывает MmappedAddresses.Add(CurrentMmapAddress)
824       Обновляет MmapFileOffset операцией += с PageAlignedBlockSizeBytes
826       Объявляет — uint8* MappedPointer = CurrentMmapAddress + CurrentMmapOffset;
827       Обновляет CurrentMmapOffset операцией += с PageAlignedBlockSizeBytes
830       Вызывает mprotect(MappedPointer, PageAlignedBlockSizeBytes, PROT_READ | PROT_WRITE)
832       Возвращает MappedPointer
836 Возвращает (uint8*)FMemory::Malloc(BlockSizeBytes, Stride)
```

<a id="sym-1203782"></a>

## FNameEntryAllocator::AllocateNewBlock

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 839 · function

```
void FNameEntryAllocator::AllocateNewBlock()
```

AST · строки 839–879

```
842 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
843   Если (CurrentByteCursor + NumberedEntrySize <= BlockSizeBytes)
845     Объявляет — FNameEntry* Terminator = (FNameEntry*)(Blocks[CurrentBlock] + CurrentByteCursor);
846     Записывает в Terminator->Header.Len значение 0
847     Записывает в Terminator->NumberedName значение {}
849   Ветка препроцессора — #else
850     Если (CurrentByteCursor + FNameEntry::GetDataOffset() <= BlockSizeBytes)
852       Объявляет — FNameEntry* Terminator = (FNameEntry*)(Blocks[CurrentBlock] + CurrentByteCursor);
853       Записывает в Terminator->Header.Len значение 0
857 Если (CurrentByteCursor < BlockSizeBytes)
859   Обновляет Waste операцией += с (BlockSizeBytes - CurrentByteCursor)
862 Операция — ++CurrentBlock
863 Записывает в CurrentByteCursor значение 0
865 Вызывает checkf(CurrentBlock < FNameMaxBlocks, TEXT("FName overflow, allocated %dMB of string data. " "FName strings are never freed and should be created sparingly. " "Some system might be generating too many FNames, see call stack. "), FNameMaxBlocks * BlockSizeBytes >> 20)
870 Если (Blocks[CurrentBlock] == nullptr)
872   Записывает в Blocks[CurrentBlock] значение AllocBlock()
875 Если (!GFNameUseMmap)
877   Вызывает FPlatformMisc::Prefetch(Blocks[CurrentBlock])
```

<a id="sym-1203783"></a>

## FNameEntryAllocator::TSAN_ATOMIC

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 882 · prototype

```
FNameEntryAllocator::TSAN_ATOMIC(uint32)
```

[Одноимённые определения макроса](macros.md#macro-1881)

<a id="sym-1203784"></a>

## FNameEntryAllocator::TSAN_ATOMIC

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 884 · prototype

```
FNameEntryAllocator::TSAN_ATOMIC(uint8 *)
```

[Одноимённые определения макроса](macros.md#macro-1881)

<a id="sym-1203785"></a>

## FNameEntryAllocator::TSAN_ATOMIC

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 885 · prototype

```
FNameEntryAllocator::TSAN_ATOMIC(int64)
```

[Одноимённые определения макроса](macros.md#macro-1881)

<a id="sym-1203786"></a>

## FNameHash::GetShardIndexFromHiBits

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 941 · function

```
uint32 FNameHash::GetShardIndexFromHiBits(uint32 HiBits)
```

AST · строки 941–944

```
943 Возвращает HiBits % FNamePoolShards
```

<a id="sym-1203787"></a>

## FNameHash::GetShardIndex

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 946 · function

```
uint32 FNameHash::GetShardIndex(uint64 Hash)
```

AST · строки 946–949

```
948 Возвращает GetShardIndexFromHiBits(static_cast<uint32>(Hash >> 32))
```

<a id="sym-1203788"></a>

## FNameHash::GenerateHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 952 · function

```
uint64 FNameHash::GenerateHash(const CharType * Str,int32 Len)
```

AST · строки 952–955

```
954 Возвращает CityHash64(reinterpret_cast<const char*>(Str), Len * sizeof(CharType))
```

<a id="sym-1203789"></a>

## FNameHash::GenerateHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 957 · function

```
uint64 FNameHash::GenerateHash(FNameEntryId StringPart,int32 NumberPart)
```

AST · строки 957–960

```
959 Возвращает CityHash128to64(Uint128_64(NumberPart, StringPart.ToUnstableInt()))
```

<a id="sym-1203790"></a>

## FNameHash::FNameHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 963 · function

```
FNameHash::FNameHash(const CharType * Str,int32 Len)
```

AST · строки 963–965

```
964 Инициализирует — : FNameHash(GenerateHash(Str, Len), Len, (bool)IsAnsiNone(Str, Len), sizeof(CharType) == sizeof(WIDECHAR))
965 Пустое тело функции.
```

<a id="sym-1203791"></a>

## FNameHash::FNameHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 968 · function

```
FNameHash::FNameHash(const CharType * Str,int32 Len,uint64 Hash)
```

AST · строки 968–971

```
969 Инициализирует — : FNameHash(Hash, Len, (bool)IsAnsiNone(Str, Len), sizeof(CharType) == sizeof(WIDECHAR))
970 Пустое тело функции.
```

<a id="sym-1203792"></a>

## FNameHash::FNameHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 973 · function

```
FNameHash::FNameHash(FNameEntryId StringPart,int32 NumberPart)
```

AST · строки 973–976

```
974 Инициализирует — : FNameHash(GenerateHash(StringPart, NumberPart), 0, false, false)
975 Пустое тело функции.
```

<a id="sym-1203793"></a>

## FNameHash::FNameHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 978 · function

```
FNameHash::FNameHash(ENoInit)
```

AST · строки 978–981

```
979 Пустое тело функции.
```

<a id="sym-1203794"></a>

## FNameHash::FNameHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 983 · function

```
FNameHash::FNameHash(uint64 Hash,int32 Len,bool IsNone,bool bIsWide)
```

AST · строки 983–1005

```
985 Объявляет — uint32 Hi = static_cast<uint32>(Hash >> 32);
986 Объявляет — uint32 Lo = static_cast<uint32>(Hash);
991 Объявляет — uint32 IsNoneBit = IsNone << FNameSlot::ProbeHashShift;
993 Записывает в ShardIndex значение GetShardIndexFromHiBits(Hi)
994 Записывает в UnmaskedSlotIndex значение Lo
995 Записывает в SlotProbeHash значение (Hi & FNameSlot::ProbeHashMask) | IsNoneBit
996 Записывает в EntryProbeHeader.Len значение Len
997 Записывает в EntryProbeHeader.bIsWide значение bIsWide
1001 Ветка препроцессора — #if !WITH_CASE_PRESERVING_NAME
1002   Объявляет — static constexpr uint32 EntryProbeMask = (1u << FNameEntryHeader::ProbeHashBits) - 1;
1003   Записывает в EntryProbeHeader.LowercaseProbeHash значение static_cast<uint16>((Hi >> FNamePoolShardBits) & EntryProbeMask)
```

<a id="sym-1203795"></a>

## FNameHash::GetProbeStart

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1007 · function

```
uint32 FNameHash::GetProbeStart(uint32 SlotMask) const
```

AST · строки 1007–1010

```
1009 Возвращает UnmaskedSlotIndex & SlotMask
```

<a id="sym-1203796"></a>

## FNameHash::GetProbeStart

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1012 · function

```
uint32 FNameHash::GetProbeStart(uint32 UnmaskedSlotIndex,uint32 SlotMask)
```

AST · строки 1012–1015

```
1014 Возвращает UnmaskedSlotIndex & SlotMask
```

<a id="sym-1203797"></a>

## FNameHash::IsAnsiNone

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1017 · function

```
uint32 FNameHash::IsAnsiNone(const WIDECHAR * Str,int32 Len)
```

AST · строки 1017–1020

```
1019 Возвращает 0
```

<a id="sym-1203798"></a>

## FNameHash::IsAnsiNone

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1022 · function

```
uint32 FNameHash::IsAnsiNone(const ANSICHAR * Str,int32 Len)
```

AST · строки 1022–1038

```
1024 Если (Len != 4)
1026   Возвращает 0
1029 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
1030   Объявляет — static constexpr uint32 NoneAsInt = 0x454e4f4e;
1031   Ветка препроцессора — #else
1032     Объявляет — static constexpr uint32 NoneAsInt = 0x4e4f4e45;
1034 Объявляет — static constexpr uint32 ToUpperMask = 0xdfdfdfdf;
1036 Объявляет — uint32 FourChars = FPlatformMemory::ReadUnaligned<uint32>(Str);
1037 Возвращает (FourChars & ToUpperMask) == NoneAsInt
```

<a id="sym-1203799"></a>

## FNameHash::operator ==

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1040 · function

```
bool FNameHash::operator ==(const FNameHash & Rhs) const
```

AST · строки 1040–1046

```
1042 Возвращает ShardIndex == Rhs.ShardIndex && UnmaskedSlotIndex == Rhs.UnmaskedSlotIndex && SlotProbeHash == Rhs.SlotProbeHash && EntryProbeHeader == Rhs.EntryProbeHeader
```

<a id="sym-1203800"></a>

## GenerateLowerCaseHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1050 · function

```
FORCENOINLINE uint64 GenerateLowerCaseHash(const CharType * Str,uint32 Len)
```

AST · строки 1050–1059

```
1052 Объявляет — CharType LowerStr[NAME_SIZE];
1053 Цикл — for (uint32 I = 0; I < Len; ++I)
1055   Записывает в LowerStr[I] значение TChar<CharType>::ToLower(Str[I])
1058 Возвращает FNameHash::GenerateHash(LowerStr, Len)
```

<a id="sym-1203801"></a>

## GenerateLowerCaseHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1061 · function

```
uint64 GenerateLowerCaseHash(FNameStringView Name)
```

AST · строки 1061–1064

```
1063 Возвращает Name.bIsWide ? GenerateLowerCaseHash(Name.Wide, Name.Len) : GenerateLowerCaseHash(Name.Ansi, Name.Len)
```

<a id="sym-1203802"></a>

## HashLowerCase

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1067 · function

```
FORCENOINLINE FNameHash HashLowerCase(const CharType * Str,uint32 Len)
```

AST · строки 1067–1078

```
1069 Объявляет — CharType LowerStr[NAME_SIZE];
1070 Вызывает UE_CLOGF(Len > NAME_SIZE, LogCore, Fatal, "FName length is too long; HashLowerCase value is undefined. Length = %d, MaxLength = %d, Name=%.*ls...", Len, NAME_SIZE, NAME_SIZE, StringCast<TCHAR>(Str, NAME_SIZE).Get())
1073 Цикл — for (uint32 I = 0; I < Len; ++I)
1075   Записывает в LowerStr[I] значение TChar<CharType>::ToLower(Str[I])
1077 Возвращает FNameHash(LowerStr, Len)
```

<a id="sym-1203803"></a>

## HashName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1081 · prototype

```
FNameHash HashName(FNameStringView Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1203804"></a>

## HashName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1084 · function

```
FNameHash HashName(FNameStringView Name)
```

AST · строки 1084–1087

```
1086 Возвращает Name.IsAnsi() ? HashLowerCase(Name.Ansi, Name.Len) : HashLowerCase(Name.Wide, Name.Len)
```

<a id="sym-1203805"></a>

## HashName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1089 · function

```
FNameHash HashName(FNameStringView Name)
```

AST · строки 1089–1092

```
1091 Возвращает Name.IsAnsi() ? FNameHash(Name.Ansi, Name.Len) : FNameHash(Name.Wide, Name.Len)
```

<a id="sym-1203806"></a>

## FNameStringView::IsNoneString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1094 · function

```
bool FNameStringView::IsNoneString() const
```

AST · строки 1094–1097

```
1096 Возвращает bool(bIsWide ? FNameHash::IsAnsiNone(Wide, Len) : FNameHash::IsAnsiNone(Ansi, Len))
```

<a id="sym-1203807"></a>

## FNameValue::FNameValue

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1102 · function

```
FNameValue::FNameValue(FNameStringView InName)
```

AST · строки 1102–1105

```
1103 Инициализирует — : Name(InName) , Hash(HashName<Sensitivity>(InName))
1105 Пустое тело функции.
```

<a id="sym-1203808"></a>

## FNameValue::FNameValue

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1107 · function

```
FNameValue::FNameValue(FNameStringView InName,FNameHash InHash)
```

AST · строки 1107–1110

```
1108 Инициализирует — : Name(InName) , Hash(InHash)
1110 Пустое тело функции.
```

<a id="sym-1203809"></a>

## FNameValue::FNameValue

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1112 · function

```
FNameValue::FNameValue(FNameStringView InName,uint64 InHash)
```

AST · строки 1112–1115

```
1113 Инициализирует — : Name(InName) , Hash(Name.bIsWide ? FNameHash(Name.Wide, Name.Len, InHash) : FNameHash(Name.Ansi, Name.Len, InHash))
1115 Пустое тело функции.
```

<a id="sym-1203810"></a>

## FNumberedNameValue::FNumberedNameValue

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1128 · function

```
FNumberedNameValue::FNumberedNameValue()
```

AST · строки 1128–1131

```
1129 Инициализирует — : Hash(NoInit)
1130 Пустое тело функции.
```

<a id="sym-1203811"></a>

## FNumberedNameValue::FNumberedNameValue

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1133 · function

```
FNumberedNameValue::FNumberedNameValue(FNameEntryId InStringPart,int32 InNumberPart)
```

AST · строки 1133–1138

```
1134 Инициализирует — : StringPart(InStringPart) , NumberPart(InNumberPart) , Hash(InStringPart, NumberPart)
1137 Пустое тело функции.
```

<a id="sym-1203812"></a>

## GetExistingComparisonId

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1160 · function

```
TOptional<FNameEntryId> GetExistingComparisonId(const FNameComparisonValue & Value)
```

AST · строки 1160–1160

```
1160 Возвращает TOptional<FNameEntryId>()
```

<a id="sym-1203813"></a>

## GetExistingComparisonId

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1162 · function

```
TOptional<FNameEntryId> GetExistingComparisonId(const FNameDisplayValue & Value)
```

AST · строки 1162–1162

```
1162 Возвращает Value.ComparisonId
```

<a id="sym-1203814"></a>

## GetExistingComparisonId

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1166 · function

```
TOptional<FNameEntryId> GetExistingComparisonId(const FNumberedNameComparisonValue & Value)
```

AST · строки 1166–1166

```
1166 Возвращает TOptional<FNameEntryId>()
```

<a id="sym-1203815"></a>

## GetExistingComparisonId

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1168 · function

```
TOptional<FNameEntryId> GetExistingComparisonId(const FNumberedNameDisplayValue & Value)
```

AST · строки 1168–1168

```
1168 Возвращает Value.ComparisonId
```

<a id="sym-1203816"></a>

## FNullScopeLock::FNullScopeLock

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1175 · function

```
FNullScopeLock::FNullScopeLock(FRWLock &)
```

AST · строки 1175–1175

```
1175 Пустое тело функции.
```

<a id="sym-1203817"></a>

## FNameLoad::SetOut

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1187 · prototype

```
void FNameLoad::SetOut(FNameEntryId Id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1203818"></a>

## FNameComparisonLoad::SetOut

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1191 · function

```
void FNameComparisonLoad::SetOut(FNameEntryId Id)
```

Передаёт управление Out->SetLoadedComparisonId с аргументами Id. Сам вызов записан как отдельная инструкция.

AST · строки 1191–1191

```
1191 Вызывает Out->SetLoadedComparisonId(Id)
```

<a id="sym-1203819"></a>

## FNameDisplayLoad::SetOut

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1194 · function

```
void FNameDisplayLoad::SetOut(FNameEntryId Id)
```

Передаёт управление Out->SetLoadedDifferentDisplayId с аргументами Id. Сам вызов записан как отдельная инструкция.

AST · строки 1194–1194

```
1194 Вызывает Out->SetLoadedDifferentDisplayId(Id)
```

<a id="sym-1203820"></a>

## FNamePoolShardBase::Initialize

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1200 · function

```
void FNamePoolShardBase::Initialize(FNameEntryAllocator & InEntries)
```

AST · строки 1200–1211

```
1202 Вызывает LLM_SCOPE(ELLMTag::FName)
1203 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
1204 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
1205 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
1206 Записывает в Entries значение &InEntries
1208 Записывает в Slots значение (FNameSlot*)FMemory::Malloc(FNamePoolInitialSlotsPerShard * sizeof(FNameSlot), alignof(FNameSlot))
1209 Вызывает memset(Slots, 0, FNamePoolInitialSlotsPerShard * sizeof(FNameSlot))
1210 Записывает в CapacityMask значение FNamePoolInitialSlotsPerShard - 1
```

<a id="sym-1203821"></a>

## FNamePoolShardBase::~FNamePoolShardBase

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1215 · function

```
FNamePoolShardBase::~FNamePoolShardBase()
```

AST · строки 1215–1223

```
1217 Вызывает FMemory::Free(Slots)
1218 Записывает в UsedSlots значение 0
1219 Записывает в CapacityMask значение 0
1220 Записывает в Slots значение nullptr
1221 Записывает в NumCreatedEntries значение 0
1222 Записывает в NumCreatedWideEntries значение 0
```

<a id="sym-1203822"></a>

## FNamePoolShardBase::Capacity

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1225 · function

```
uint32 FNamePoolShardBase::Capacity() const
```

AST · строки 1225–1225

```
1225 Возвращает CapacityMask + 1
```

<a id="sym-1203823"></a>

## FNamePoolShardBase::NumCreated

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1226 · function

```
uint32 FNamePoolShardBase::NumCreated() const
```

Возвращает результат NumCreatedEntries.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1226–1226

```
1226 Возвращает NumCreatedEntries.load(std::memory_order_relaxed)
```

<a id="sym-1203824"></a>

## FNamePoolShardBase::NumCreatedWide

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1227 · function

```
uint32 FNamePoolShardBase::NumCreatedWide() const
```

Возвращает результат NumCreatedWideEntries.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1227–1227

```
1227 Возвращает NumCreatedWideEntries.load(std::memory_order_relaxed)
```

<a id="sym-1203825"></a>

## FNamePoolShardBase::NumCreatedWithNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1228 · function

```
uint32 FNamePoolShardBase::NumCreatedWithNumber() const
```

Возвращает результат NumCreatedWithNumberEntries.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1228–1228

```
1228 Возвращает NumCreatedWithNumberEntries.load(std::memory_order_relaxed)
```

<a id="sym-1203826"></a>

## FNamePoolShardBase::EntryEqualsValue

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1244 · function

```
bool FNamePoolShardBase::EntryEqualsValue(const FNameEntry & Entry,const FNameValue<Sensitivity> & Value)
```

AST · строки 1244–1249

```
1248 Возвращает Entry.Header == Value.Hash.EntryProbeHeader && EqualsSameDimensions<Sensitivity>(Entry, Value.Name)
```

<a id="sym-1203827"></a>

## FNamePoolShardBase::EntryEqualsValue

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1253 · function

```
bool FNamePoolShardBase::EntryEqualsValue(const FNameEntry & Entry,const FNumberedNameValue<Sensitivity> & Value)
```

AST · строки 1253–1262

```
1257 Если ( Entry.Header == Value.Hash.EntryProbeHeader )
1259   Возвращает Entry.GetNumberedName().Id == Value.StringPart && Entry.GetNumberedName().Number == Value.NumberPart
1261 Возвращает false
```

<a id="sym-1203828"></a>

## FNamePoolShardBase::RehashNameWithNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1265 · function

```
bool FNamePoolShardBase::RehashNameWithNumber(const FNameEntry & Entry,FNumberedNameValue<Sensitivity> & OutValue)
```

AST · строки 1265–1273

```
1267 Если (Entry.Header.Len == 0)
1269   Записывает в OutValue значение FNumberedNameValue<Sensitivity>(Entry.GetNumberedName().Id, Entry.GetNumberedName().Number)
1270   Возвращает true
1272 Возвращает false
```

<a id="sym-1203829"></a>

## FNamePoolShard::LogCsvHeader

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1283 · function

```
void FNamePoolShard::LogCsvHeader(FOutputDevice & Ar) const
```

AST с фрагментами · строки 1283–1290

```
1285 Вызывает Ar.Logf(TEXT(",NumEntries,NumWideEntries,NumNumberedEntries,UsedSlots,Capacity,") TEXT("UniqueUnmaskedIndices,NumUnmaskedIndexCollisions,MaxUnmaskedIndexCollisions,") TEXT("UniqueMaskedIndices,NumMaskedIndexCollisions,MaxMaskedIndexCollisions,") TEXT("UniqueProbeHashes,NumProbeHashCollisions,MaxProbeHashCollisions") )
```

<a id="sym-1203830"></a>

## FNamePoolShard::LogStatsCsv

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1292 · function

```
void FNamePoolShard::LogStatsCsv(FOutputDevice & Ar) const
```

AST с фрагментами · строки 1292–1368

```
1294 Объявляет — FRWScopeLock _(Lock, FRWScopeLockType::SLT_ReadOnly);
1296 Объявляет — TMap<uint32, int32> CountByUnmaskedIndex;
1297 Объявляет — TMap<uint32, int32> CountByMaskedIndex;
1298 Объявляет — TMap<uint32, int32> CountBySlotProbeHash;
1300 Цикл — for (uint32 i = 0; i < Capacity(); ++i)
1302   Объявляет — FNameSlot& Slot = Slots[i];
1303   Если (!Slot.Used())
1305     Переходит к следующей итерации — continue;
1308   Объявляет — const FNameEntry& Entry = Entries->Resolve(Slot.GetId());
1309   Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
1310     Объявляет — FNumberedNameValue<Sensitivity> Value;
1311     Если (RehashNameWithNumber(Entry, Value))
1313       Операция — CountByUnmaskedIndex.FindOrAdd(Value.Hash.UnmaskedSlotIndex)++
1314       Операция — CountByMaskedIndex.FindOrAdd(FNameHash::GetProbeStart(Value.Hash.UnmaskedSlotIndex, CapacityMask))++
1315       Операция — CountBySlotProbeHash.FindOrAdd(Value.Hash.SlotProbeHash)++
1317     Фрагмент с неоднозначным синтаксисом — else
1320   Объявляет — FNameBuffer DecodeBuffer;
1321   Объявляет — FNameStringView Name = Entry.MakeView(DecodeBuffer);
1322   Объявляет — FNameHash Hash = HashName<Sensitivity>(Name);
1323   Операция — CountByUnmaskedIndex.FindOrAdd(Hash.UnmaskedSlotIndex)++
1324   Операция — CountByMaskedIndex.FindOrAdd(FNameHash::GetProbeStart(Hash.UnmaskedSlotIndex, CapacityMask))++
1325   Операция — CountBySlotProbeHash.FindOrAdd(Hash.SlotProbeHash)++
1329 Вызывает CountByUnmaskedIndex.ValueSort(TGreater<int32>())
1330 Вызывает CountByMaskedIndex.ValueSort(TGreater<int32>())
1331 Вызывает CountBySlotProbeHash.ValueSort(TGreater<int32>())
1334 Объявляет — const uint32 UniqueUnmaskedIndices = CountByUnmaskedIndex.Num();
1335 Объявляет — const uint32 UniqueMaskedIndices = CountByMaskedIndex.Num();
1336 Объявляет — const uint32 UniqueProbeHashes = CountBySlotProbeHash.Num();
1338 Объявляет — int32 MaxUnmaskedIndexCollisions = MIN_int32;
1339 Объявляет — int32 NumUnmaskedIndexCollisions = 0;
1340 Перебор — for (const TPair<uint32, int32>& Pair : CountByUnmaskedIndex)
1342   Обновляет NumUnmaskedIndexCollisions операцией += с Pair.Value - 1
1343   Записывает в MaxUnmaskedIndexCollisions значение FMath::Max(MaxUnmaskedIndexCollisions, Pair.Value)
1346 Объявляет — int32 MaxMaskedIndexCollisions = MIN_int32;
1347 Объявляет — int32 NumMaskedIndexCollisions = 0;
1348 Перебор — for (const TPair<uint32, int32>& Pair : CountByMaskedIndex)
1350   Обновляет NumMaskedIndexCollisions операцией += с Pair.Value - 1
1351   Записывает в MaxMaskedIndexCollisions значение FMath::Max(MaxMaskedIndexCollisions, Pair.Value)
1354 Объявляет — int32 MaxProbeHashCollisions = MIN_int32;
1355 Объявляет — int32 NumProbeHashCollisions = 0;
1356 Перебор — for (const TPair<uint32, int32>& Pair : CountBySlotProbeHash)
1358   Обновляет NumProbeHashCollisions операцией += с Pair.Value - 1
1359   Записывает в MaxProbeHashCollisions значение FMath::Max(MaxProbeHashCollisions, Pair.Value)
1362 Вызывает Ar.Logf(TEXT(",%u,%u,%u,%u,%u,%u,%d,%d,%u,%d,%d,%u,%d,%d"), NumCreated(), NumCreatedWide(), NumCreatedWithNumber(), UsedSlots, Capacity(), UniqueUnmaskedIndices, NumUnmaskedIndexCollisions, MaxUnmaskedIndexCollisions, UniqueMaskedIndices, NumMaskedIndexCollisions, MaxMaskedIndexCollisions, UniqueProbeHashes, NumProbeHashCollisions, MaxProbeHashCollisions )
```

<a id="sym-1203831"></a>

## FNamePoolShard::Find

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1371 · function

```
FNameEntryId FNamePoolShard::Find(const FNameValue<Sensitivity> & Value) const
```

AST с фрагментами · строки 1371–1382

```
1373 Объявляет — FNameEntryId Result;
1374 Операция — UE_AUTORTFM_OPEN { FRWScopeLock _(Lock, FRWScopeLockType::SLT_ReadOnly)
1378 Объявляет — FNameSlot& Slot = Probe(Value);
1379 Записывает в Result значение Slot.GetId()
```

<a id="sym-1203832"></a>

## FNamePoolShard::Insert

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1385 · function

```
FNameEntryId FNamePoolShard::Insert(const FNameValue<Sensitivity> & Value,bool & bCreatedNewEntry)
```

AST · строки 1385–1397

```
1387 Объявляет — ScopeLock _(Lock);
1388 Объявляет — FNameSlot& Slot = Probe(Value);
1390 Если (Slot.Used())
1392   Возвращает Slot.GetId()
1395 Записывает в bCreatedNewEntry значение true
1396 Возвращает CreateAndInsertEntry<ScopeLock>(Slot, Value)
```

<a id="sym-1203833"></a>

## FNamePoolShard::InsertExistingEntry

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1399 · function

```
void FNamePoolShard::InsertExistingEntry(FNameHash Hash,FNameEntryId ExistingId)
```

AST · строки 1399–1402

```
1401 Вызывает InsertExistingEntryImpl<FWriteScopeLock>(Hash, ExistingId)
```

<a id="sym-1203834"></a>

## FNamePoolShard::FindWithNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1405 · function

```
FNameEntryId FNamePoolShard::FindWithNumber(const FNumberedNameValue<Sensitivity> & Value) const
```

AST · строки 1405–1411

```
1407 Объявляет — FRWScopeLock _(Lock, FRWScopeLockType::SLT_ReadOnly);
1409 Объявляет — FNameSlot& Slot = ProbeWithNumber(Value);
1410 Возвращает Slot.GetId()
```

<a id="sym-1203835"></a>

## FNamePoolShard::InsertWithNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1414 · function

```
FNameEntryId FNamePoolShard::InsertWithNumber(const FNumberedNameValue<Sensitivity> & Value,bool & bCreatedNewEntry)
```

AST · строки 1414–1426

```
1416 Объявляет — ScopeLock _(Lock);
1417 Объявляет — FNameSlot& Slot = ProbeWithNumber(Value);
1419 Если (Slot.Used())
1421   Возвращает Slot.GetId()
1424 Записывает в bCreatedNewEntry значение true
1425 Возвращает CreateAndInsertEntryWithNumber<ScopeLock>(Slot, Value)
```

<a id="sym-1203836"></a>

## FNamePoolShard::InsertExistingEntryWithNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1429 · function

```
void FNamePoolShard::InsertExistingEntryWithNumber(FNumberedNameValue<Sensitivity> Value)
```

AST · строки 1429–1432

```
1431 Вызывает InsertExistingEntryWithNumberImpl<FWriteScopeLock>(Value)
```

<a id="sym-1203837"></a>

## FNamePoolShard::InsertExistingEntryImpl

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1438 · function

```
void FNamePoolShard::InsertExistingEntryImpl(FNameHash Hash,FNameEntryId ExistingId)
```

AST · строки 1438–1449

```
1440 Объявляет — FNameSlot NewLookup(ExistingId, Hash.SlotProbeHash);
1442 Объявляет — ShardScopeLock _(Lock);
1444 Объявляет — FNameSlot& Slot = Probe(Hash.UnmaskedSlotIndex, [=](FNameSlot Old) { return Old == NewLookup; });
1445 Если (!Slot.Used())
1447   Вызывает ClaimSlot(Slot, NewLookup)
```

<a id="sym-1203838"></a>

## FNamePoolShard::InsertExistingEntryImpl::__anon395176610502

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1444 · function

```
FNamePoolShard::InsertExistingEntryImpl::__anon395176610502(FNameSlot Old)
```

Лямбда AST · строки 1444–1444

```
1444 Захват лямбды — [=]
1444 Возвращает Old == NewLookup
```

<a id="sym-1203839"></a>

## FNamePoolShard::InsertExistingEntryWithNumberImpl

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1453 · function

```
void FNamePoolShard::InsertExistingEntryWithNumberImpl(FNumberedNameDisplayValue Value)
```

AST · строки 1453–1465

```
1455 Объявляет — FNameSlot NewLookup(Value.ComparisonId, Value.Hash.SlotProbeHash);
1457 Объявляет — ShardScopeLock _(Lock);
1459 Объявляет — FNameSlot& Slot = ProbeWithNumber(Value);
1461 Если (!Slot.Used())
1463   Вызывает ClaimSlot(Slot, NewLookup)
```

<a id="sym-1203840"></a>

## FNamePoolShard::InsertBatch

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1469 · function

```
void FNamePoolShard::InsertBatch(const TArrayView<FNameLoad<Sensitivity>> Batch)
```

AST · строки 1469–1539

```
1471 Если (Batch.Num() <= 0)
1473   Завершает вызов без значения
1476 Объявляет — uint32 ProbeLookAhead = FMath::Min(Batch.Num() - 1, 4);
1478 Объявляет — FWriteScopeLock _(Lock);
1481 Цикл — for (uint32 BatchIdx = 0; BatchIdx < ProbeLookAhead; ++BatchIdx)
1483   Вызывает ProbePrefetch(Batch[BatchIdx].In)
1485 Объявляет — const FNameLoad<Sensitivity>* PrefetchIt = Batch.GetData() + ProbeLookAhead;
1488 Объявляет — uint32 NumNewSlots = 0;
1489 Перебор — for (FNameLoad<Sensitivity>& Request : Batch)
1492   Если (Sensitivity == ENameCase::CaseSensitive && Request.bInReuseComparisonEntry)
1495     Вызывает check(*Request.Out == GetExistingComparisonId(Request.In).GetValue())
1496     Записывает в Request.bOutCreatedNewEntry значение false
1497     Операция — ++NumNewSlots
1499   Иначе
1503     Вызывает ProbePrefetch(PrefetchIt->In)
1504     Обновляет PrefetchIt операцией += с PrefetchIt != &Batch.Last()
1508     Объявляет — FNameSlot Slot = Probe(Request.In);
1509     Вызывает Request.SetOut(Slot.GetId())
1510     Записывает в Request.bOutCreatedNewEntry значение !Slot.Used()
1511     Обновляет NumNewSlots операцией += с !Slot.Used()
1516 Если (NumNewSlots > 0)
1518   Вызывает ReserveImpl<FNullScopeLock>(UsedSlots + NumNewSlots)
1520   Вызывает Entries->BatchLock()
1521   Перебор — for (FNameLoad<Sensitivity>& Request : Batch)
1523     Вызывает FPlatformMisc::Prefetch(Request.In.Name.Data)
1525     Если (Sensitivity == ENameCase::CaseSensitive && Request.bInReuseComparisonEntry)
1527       Вызывает InsertExistingEntryImpl<FNullScopeLock>(Request.In.Hash, GetExistingComparisonId(Request.In).GetValue())
1529     Иначе
1529       Если (Request.bOutCreatedNewEntry)
1532         Объявляет — FNameSlot& Slot = Probe(Request.In);
1533         Записывает в Request.bOutCreatedNewEntry значение !Slot.Used()
1534         Вызывает Request.SetOut(Slot.Used() ? Slot.GetId() : CreateAndInsertEntry<FNullScopeLock>(Slot, Request.In))
1537   Вызывает Entries->BatchUnlock()
```

<a id="sym-1203841"></a>

## FNamePoolShard::Reserve

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1541 · function

```
void FNamePoolShard::Reserve(uint32 Num)
```

AST · строки 1541–1544

```
1543 Вызывает ReserveImpl<FWriteScopeLock>(Num)
```

<a id="sym-1203842"></a>

## FNamePoolShard::ReserveImpl

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1548 · function

```
void FNamePoolShard::ReserveImpl(uint32 Num)
```

AST · строки 1548–1558

```
1551 Объявляет — uint32 WantedCapacity = FMath::RoundUpToPowerOfTwo((Num + 1) * LoadFactorDivisor / LoadFactorQuotient);
1553 Объявляет — ShardScopeLock _(Lock);
1554 Если (WantedCapacity > Capacity())
1556   Вызывает Grow(WantedCapacity)
```

<a id="sym-1203843"></a>

## FNamePoolShard::ClaimSlot

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1560 · function

```
void FNamePoolShard::ClaimSlot(FNameSlot & UnusedSlot,FNameSlot NewValue)
```

AST · строки 1560–1571

```
1562 Вызывает checkSlow(!UnusedSlot.Used())
1564 Записывает в UnusedSlot значение NewValue
1566 Операция — ++UsedSlots
1567 Если (UsedSlots * LoadFactorDivisor > LoadFactorQuotient * Capacity())
1569   Вызывает Grow()
```

<a id="sym-1203844"></a>

## FNamePoolShard::CreateAndInsertEntry

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1574 · function

```
FNameEntryId FNamePoolShard::CreateAndInsertEntry(FNameSlot & Slot,const FNameValue<Sensitivity> & Value)
```

AST · строки 1574–1584

```
1576 Объявляет — FNameEntryId NewEntryId = Entries->Create<EntryScopeLock>(Value.Name, GetExistingComparisonId(Value), Value.Hash.EntryProbeHeader);
1578 Вызывает ClaimSlot(Slot, FNameSlot(NewEntryId, Value.Hash.SlotProbeHash))
1580 Вызывает NumCreatedEntries.fetch_add(1, std::memory_order_relaxed)
1581 Вызывает NumCreatedWideEntries.fetch_add(Value.Name.bIsWide, std::memory_order_relaxed)
1583 Возвращает NewEntryId
```

<a id="sym-1203845"></a>

## FNamePoolShard::CreateAndInsertEntryWithNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1588 · function

```
FNameEntryId FNamePoolShard::CreateAndInsertEntryWithNumber(FNameSlot & Slot,const FNumberedNameValue<Sensitivity> & Value)
```

AST · строки 1588–1597

```
1590 Объявляет — FNameEntryId NewEntryId = Entries->CreateWithNumber<EntryScopeLock>(Value.StringPart, Value.NumberPart, GetExistingComparisonId(Value), Value.Hash.EntryProbeHeader);
1592 Вызывает ClaimSlot(Slot, FNameSlot(NewEntryId, Value.Hash.SlotProbeHash))
1594 Вызывает NumCreatedWithNumberEntries.fetch_add(1, std::memory_order_relaxed)
1594 Операция — ;
1596 Возвращает NewEntryId
```

<a id="sym-1203846"></a>

## FNamePoolShard::Grow

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1600 · function

```
void FNamePoolShard::Grow()
```

AST · строки 1600–1603

```
1602 Вызывает Grow(Capacity() * 2)
```

<a id="sym-1203847"></a>

## FNamePoolShard::Grow

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1605 · function

```
void FNamePoolShard::Grow(const uint32 NewCapacity)
```

AST · строки 1605–1652

```
1607 Вызывает LLM_SCOPE(ELLMTag::FName)
1608 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
1609 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
1610 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
1611 Объявляет — TArrayView<FNameSlot> OldSlots(Slots, Capacity());
1612 Объявляет — const uint32 OldUsedSlots = UsedSlots;
1614 Записывает в Slots значение (FNameSlot*)FMemory::Malloc(NewCapacity * sizeof(FNameSlot), alignof(FNameSlot))
1615 Вызывает memset(Slots, 0, NewCapacity * sizeof(FNameSlot))
1616 Записывает в UsedSlots значение 0
1617 Записывает в CapacityMask значение NewCapacity - 1
1620 Объявляет — constexpr uint32 PrefetchDepth = 8;
1621 Объявляет — FNameSlot PrefetchedSlots[PrefetchDepth];
1622 Объявляет — uint32 NumPrefetched = 0;
1624 Перебор — for (FNameSlot OldSlot : OldSlots)
1626   Если (OldSlot.Used())
1628     Вызывает FPlatformMisc::Prefetch(&Entries->Resolve(OldSlot.GetId()))
1629     Записывает в PrefetchedSlots[NumPrefetched] значение OldSlot
1631     Если (++NumPrefetched == PrefetchDepth)
1633       Перебор — for (FNameSlot PrefetchedSlot : PrefetchedSlots)
1635         Вызывает RehashAndInsert(PrefetchedSlot)
1638       Записывает в NumPrefetched значение 0
1643 Перебор — for (FNameSlot PrefetchedSlot : MakeArrayView(PrefetchedSlots, NumPrefetched))
1645   Вызывает RehashAndInsert(PrefetchedSlot)
1649 Вызывает check(OldUsedSlots == UsedSlots)
1651 Вызывает FMemory::Free(OldSlots.GetData())
```

<a id="sym-1203848"></a>

## FNamePoolShard::ProbePrefetch

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1654 · function

```
void FNamePoolShard::ProbePrefetch(const FNameValue<Sensitivity> & Value) const
```

AST · строки 1654–1664

```
1657 Вызывает FPlatformMisc::Prefetch(Value.Name.Data)
1658 Вызывает FPlatformMisc::Prefetch(Slots + FNameHash::GetProbeStart(Value.Hash.UnmaskedSlotIndex, CapacityMask))
```

<a id="sym-1203849"></a>

## FNamePoolShard::Probe

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1667 · function

```
FNameSlot & FNamePoolShard::Probe(const FNameValue<Sensitivity> & Value) const
```

Границы Ctags · строки 1667–1672

```
1669 Возвращает Probe(Value.Hash.UnmaskedSlotIndex, [&](FNameSlot Slot) { return Slot.GetProbeHash() == Value.Hash.SlotProbeHash && EntryEqualsValue<Sensitivity>(Entries->Resolve(Slot.GetId()), Value); })
```

<a id="sym-1203850"></a>

## FNamePoolShard::Probe::__anon395176610602

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1670 · function

```
FNamePoolShard::Probe::__anon395176610602(FNameSlot Slot)
```

Лямбда AST · строки 1670–1671

```
1670 Захват лямбды — [&]
1670 Возвращает Slot.GetProbeHash() == Value.Hash.SlotProbeHash && EntryEqualsValue<Sensitivity>(Entries->Resolve(Slot.GetId()), Value)
```

<a id="sym-1203851"></a>

## FNamePoolShard::Probe

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1676 · function

```
FNameSlot & FNamePoolShard::Probe(uint32 UnmaskedSlotIndex,PredicateFn Predicate) const
```

Границы Ctags · строки 1676–1687

```
1678 Объявляет — const uint32 Mask = CapacityMask;
1679 Цикл — for (uint32 I = FNameHash::GetProbeStart(UnmaskedSlotIndex, Mask); true; I = (I + 1) & Mask)
1681   Объявляет — FNameSlot& Slot = Slots[I];
1682   Если (!Slot.Used() || Predicate(Slot))
1684     Возвращает Slot
```

<a id="sym-1203852"></a>

## FNamePoolShard::ProbeWithNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1691 · function

```
FNameSlot & FNamePoolShard::ProbeWithNumber(const FNumberedNameValue<Sensitivity> & Value) const
```

Границы Ctags · строки 1691–1696

```
1693 Возвращает Probe(Value.Hash.UnmaskedSlotIndex, [&](FNameSlot Slot) { return Slot.GetProbeHash() == Value.Hash.SlotProbeHash && EntryEqualsValue(Entries->Resolve(Slot.GetId()), Value); })
```

<a id="sym-1203853"></a>

## FNamePoolShard::ProbeWithNumber::__anon395176610702

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1694 · function

```
FNamePoolShard::ProbeWithNumber::__anon395176610702(FNameSlot Slot)
```

Лямбда AST · строки 1694–1695

```
1694 Захват лямбды — [&]
1694 Возвращает Slot.GetProbeHash() == Value.Hash.SlotProbeHash && EntryEqualsValue(Entries->Resolve(Slot.GetId()), Value)
```

<a id="sym-1203854"></a>

## FNamePoolShard::RehashAndInsert

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1700 · function

```
FORCENOINLINE void FNamePoolShard::RehashAndInsert(FNameSlot OldSlot)
```

AST с фрагментами · строки 1700–1723

```
1702 Вызывает check(OldSlot.Used())
1704 Объявляет — const FNameEntry& Entry = Entries->Resolve(OldSlot.GetId());
1705 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
1706   Объявляет — FNumberedNameValue<Sensitivity> Value;
1707   Если (RehashNameWithNumber(Entry, Value))
1709     Объявляет — FNameSlot& NewSlot = Probe(Value.Hash.UnmaskedSlotIndex, [](FNameSlot Slot) { return false; });
1710     Записывает в NewSlot значение OldSlot
1711     Операция — ++UsedSlots
1713   Фрагмент с неоднозначным синтаксисом — else
1716 Объявляет — FNameBuffer DecodeBuffer;
1717 Объявляет — FNameStringView Name = Entry.MakeView(DecodeBuffer);
1718 Объявляет — FNameHash Hash = HashName<Sensitivity>(Name);
1719 Объявляет — FNameSlot& NewSlot = Probe(Hash.UnmaskedSlotIndex, [](FNameSlot Slot) { return false; });
1720 Записывает в NewSlot значение OldSlot
1721 Операция — ++UsedSlots
```

<a id="sym-1203855"></a>

## FNamePoolShard::RehashAndInsert::__anon395176610802

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1709 · function

```
FNamePoolShard::RehashAndInsert::__anon395176610802(FNameSlot Slot)
```

Лямбда AST · строки 1709–1709

```
1709 Захват лямбды — []
1709 Возвращает false
```

<a id="sym-1203856"></a>

## FNamePoolShard::RehashAndInsert::__anon395176610902

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1719 · function

```
FNamePoolShard::RehashAndInsert::__anon395176610902(FNameSlot Slot)
```

Лямбда AST · строки 1719–1719

```
1719 Захват лямбды — []
1719 Возвращает false
```

<a id="sym-1203857"></a>

## FNamePool::FNamePool

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1730 · prototype

```
FNamePool::FNamePool()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203886)

<a id="sym-1203858"></a>

## FNamePool::Reserve

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1732 · prototype

```
void FNamePool::Reserve(uint32 NumBlocks,uint32 NumEntries)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203911)

<a id="sym-1203859"></a>

## FNamePool::Store

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1733 · prototype

```
FNameEntryId FNamePool::Store(FNameStringView View)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203890)

<a id="sym-1203860"></a>

## FNamePool::Find

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1734 · prototype

```
FNameEntryId FNamePool::Find(FNameStringView View) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203889)

<a id="sym-1203861"></a>

## FNamePool::Find

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1735 · prototype

```
FNameEntryId FNamePool::Find(EName Ename) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203888)

<a id="sym-1203862"></a>

## FNamePool::FindEName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1736 · prototype

```
const EName * FNamePool::FindEName(FNameEntryId Id) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203910)

<a id="sym-1203863"></a>

## FNamePool::StoreWithNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1739 · prototype

```
FNameEntryId FNamePool::StoreWithNumber(FNameEntryIds StringParts,int32 NumberPart)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203891)

<a id="sym-1203864"></a>

## FNamePool::FindWithNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1740 · prototype

```
FNameEntryId FNamePool::FindWithNumber(FNameEntryId StringPart,int32 NumberPart) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203892)

<a id="sym-1203865"></a>

## FNamePool::StoreValueWithNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1743 · prototype

```
FNameEntryId FNamePool::StoreValueWithNumber(FNumberedNameDisplayValue Value,bool bReuseComparisonId)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203893)

<a id="sym-1203866"></a>

## FNamePool::Resolve

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1748 · function

```
FNameEntry & FNamePool::Resolve(FNameEntryHandle Handle) const
```

Возвращает результат Entries.Resolve с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1748–1748

```
1748 Возвращает Entries.Resolve(Handle)
```

<a id="sym-1203867"></a>

## FNamePool::IsValid

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1750 · prototype

```
bool FNamePool::IsValid(FNameEntryHandle Handle) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203909)

<a id="sym-1203868"></a>

## FNamePool::StoreValue

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1752 · prototype

```
FDisplayNameEntryId FNamePool::StoreValue(const FNameComparisonValue & Value)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203894)

<a id="sym-1203869"></a>

## FNamePool::StoreBatch

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1753 · function

```
void FNamePool::StoreBatch(uint32 ShardIdx,TArrayView<FNameComparisonLoad> Batch)
```

AST · строки 1753–1753

```
1753 Вызывает ComparisonShards[ShardIdx].InsertBatch(Batch)
```

<a id="sym-1203870"></a>

## FNamePool::StoreValue

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1755 · prototype

```
FDisplayNameEntryId FNamePool::StoreValue(const FNameDisplayValue & Value,bool bReuseComparisonId)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203896)

<a id="sym-1203871"></a>

## FNamePool::StoreBatch

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1756 · function

```
void FNamePool::StoreBatch(uint32 ShardIdx,TArrayView<FNameDisplayLoad> Batch)
```

AST · строки 1756–1756

```
1756 Вызывает DisplayShards[ShardIdx].InsertBatch(Batch)
```

<a id="sym-1203872"></a>

## FNamePool::ReuseComparisonEntry

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1757 · prototype

```
bool FNamePool::ReuseComparisonEntry(bool bAddedComparisonEntry,const FNameDisplayValue & DisplayValue)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203895)

<a id="sym-1203873"></a>

## FNamePool::NumEntries

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1761 · prototype

```
uint32 FNamePool::NumEntries() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203897)

<a id="sym-1203874"></a>

## FNamePool::NumAnsiEntries

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1762 · prototype

```
uint32 FNamePool::NumAnsiEntries() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203898)

<a id="sym-1203875"></a>

## FNamePool::NumWideEntries

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1763 · prototype

```
uint32 FNamePool::NumWideEntries() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203899)

<a id="sym-1203876"></a>

## FNamePool::NumNumberedEntries

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1764 · prototype

```
uint32 FNamePool::NumNumberedEntries() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203900)

<a id="sym-1203877"></a>

## FNamePool::NumBlocks

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1765 · function

```
uint32 FNamePool::NumBlocks() const
```

Возвращает результат Entries.NumBlocks без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1765–1765

```
1765 Возвращает Entries.NumBlocks()
```

<a id="sym-1203878"></a>

## FNamePool::NumSlots

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1766 · prototype

```
uint32 FNamePool::NumSlots() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203901)

<a id="sym-1203879"></a>

## FNamePool::LogStats

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1767 · prototype

```
void FNamePool::LogStats(FOutputDevice & Ar) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203906)

<a id="sym-1203880"></a>

## FNamePool::LogHashStats

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1768 · prototype

```
void FNamePool::LogHashStats(FOutputDevice & Ar) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203907)

<a id="sym-1203881"></a>

## FNamePool::GetBlocksForDebugVisualizer

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1769 · function

```
uint8 ** FNamePool::GetBlocksForDebugVisualizer()
```

Возвращает результат Entries.GetBlocksForDebugVisualizer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1769–1769

```
1769 Возвращает Entries.GetBlocksForDebugVisualizer()
```

<a id="sym-1203882"></a>

## FNamePool::DebugDump

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1770 · prototype

```
TArray<const FNameEntry * > FNamePool::DebugDump() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203908)

<a id="sym-1203883"></a>

## FNamePool::Trace

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1773 · prototype

```
UE::Trace::FEventRef32 FNamePool::Trace(const FNameEntryId & EntryId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1203884"></a>

## FNamePool::TraceDefinition

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1774 · prototype

```
UE::Trace::FEventRef32 FNamePool::TraceDefinition(const FNameEntryId & EntryId) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203903)

<a id="sym-1203885"></a>

## FNamePool::RetraceAll

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1775 · prototype

```
void FNamePool::RetraceAll() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203904)

<a id="sym-1203886"></a>

## FNamePool::FNamePool

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1799 · function

```
FNamePool::FNamePool()
```

AST · строки 1799–1844

```
1801 Перебор — for (FNamePoolShardBase& Shard : ComparisonShards)
1803   Вызывает Shard.Initialize(Entries)
1806 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
1807   Перебор — for (FNamePoolShardBase& Shard : DisplayShards)
1809     Вызывает Shard.Initialize(Entries)
1814 Операция — #define REGISTER_NAME(num, name) ENameToEntry[num] = Store(FNameStringView(#name, FCStringAnsi::Strlen(#name)));
1815 Операция — #include "UObject/UnrealNames.inl"
1816 Операция — #undef REGISTER_NAME
1819 Записывает в LargestEnameUnstableId значение 0
1820 Цикл — for (uint32 ENameIndex = 0; ENameIndex < (uint32)EName::MaxHardcodedNameIndex; ++ENameIndex)
1822   Если (ENameIndex == (uint32)NAME_None || ENameToEntry[ENameIndex])
1824     Вызывает EntryToEName.Add(ENameToEntry[ENameIndex], (EName)ENameIndex)
1825     Записывает в LargestEnameUnstableId значение FMath::Max(LargestEnameUnstableId, ENameToEntry[ENameIndex].ToUnstableInt())
1830 Если (NumAnsiEntries() != EntryToEName.Num())
1833   Если (FPlatformMisc::IsDebuggerPresent())
1835     Вызывает UE_DEBUG_BREAK()
1837   Иначе
1839     Вызывает FPlatformMisc::PromptForRemoteDebugging(false)
1840     Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "DuplicatedHardcodedName", "Duplicate hardcoded name"))
1841     Вызывает FPlatformMisc::RequestExit(false, TEXT("FNamePool.DuplicateHardcodedName"))
```

<a id="sym-1203887"></a>

## IsPureAnsi

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1846 · function

```
bool IsPureAnsi(const WIDECHAR * Str,const int32 Len)
```

AST · строки 1846–1855

```
1849 Объявляет — uint32 Result = 0;
1850 Цикл — for (int32 I = 0; I < Len; ++I)
1852   Обновляет Result операцией |= с TChar<WIDECHAR>::ToUnsigned(Str[I])
1854 Возвращает !(Result & 0xffffff80u)
```

<a id="sym-1203888"></a>

## FNamePool::Find

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1857 · function

```
FNameEntryId FNamePool::Find(EName Ename) const
```

AST · строки 1857–1861

```
1859 Вызывает checkSlow(Ename < EName::MaxHardcodedNameIndex)
1860 Возвращает ENameToEntry[(uint32)Ename]
```

<a id="sym-1203889"></a>

## FNamePool::Find

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1863 · function

```
FNameEntryId FNamePool::Find(FNameStringView Name) const
```

AST · строки 1863–1876

```
1865 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
1867   Объявляет — FNameDisplayValue DisplayValue(Name);
1868   Если (FNameEntryId Existing = DisplayShards[DisplayValue.Hash.ShardIndex].Find(DisplayValue))
1870     Возвращает Existing
1874 Объявляет — FNameComparisonValue ComparisonValue(Name);
1875 Возвращает ComparisonShards[ComparisonValue.Hash.ShardIndex].Find(ComparisonValue)
```

<a id="sym-1203890"></a>

## FNamePool::Store

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1878 · function

```
FNameEntryId FNamePool::Store(FNameStringView Name)
```

AST · строки 1878–1901

```
1880 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
1882   Объявляет — FNameDisplayValue DisplayValue(Name);
1883   Если (FNameEntryId Existing = DisplayShards[DisplayValue.Hash.ShardIndex].Find(DisplayValue))
1885     Возвращает Existing
1889 Объявляет — bool bAdded = false;
1892 Объявляет — FNameComparisonValue ComparisonValue(Name);
1893 Объявляет — FNameEntryId ComparisonId = ComparisonShards[ComparisonValue.Hash.ShardIndex].Insert(ComparisonValue, bAdded);
1895 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
1896   Записывает в DisplayValue.ComparisonId значение ComparisonId
1897   Возвращает StoreValue(DisplayValue, bAdded).ToDisplayId()
1898   Ветка препроцессора — #else
1899     Возвращает ComparisonId
```

<a id="sym-1203891"></a>

## FNamePool::StoreWithNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1904 · function

```
FNameEntryId FNamePool::StoreWithNumber(FNameEntryIds StringParts,int32 NumberPart)
```

AST с фрагментами · строки 1904–1936

```
1906 Объявляет — FNameEntryId Result;
1908 Фрагмент с неоднозначным синтаксисом — UE_AUTORTFM_OPEN {
1910 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
1912   Объявляет — FNumberedNameDisplayValue DisplayValue(StringParts.DisplayId, NumberPart);
1913   Если (FNameEntryId Existing = DisplayShards[DisplayValue.Hash.ShardIndex].FindWithNumber(DisplayValue))
1915     Записывает в Result значение Existing
1917   Иначе
1919     Операция — #endif
1920     Объявляет — bool bAdded = false;
1923     Объявляет — FNumberedNameComparisonValue ComparisonValue(StringParts.ComparisonId, NumberPart);
1924     Объявляет — FNameEntryId ComparisonId = ComparisonShards[ComparisonValue.Hash.ShardIndex].InsertWithNumber(ComparisonValue, bAdded);
1926     Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
1927       Записывает в DisplayValue.ComparisonId значение ComparisonId
1928       Записывает в Result значение StoreValueWithNumber(DisplayValue, bAdded)
1929       Фрагмент с неоднозначным синтаксисом — }
1930       Ветка препроцессора — #else
1931         Записывает в Result значение ComparisonId
1933   Операция — ;
1935   Возвращает Result
```

<a id="sym-1203892"></a>

## FNamePool::FindWithNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1938 · function

```
FNameEntryId FNamePool::FindWithNumber(FNameEntryId StringPart,int32 NumberPart) const
```

AST · строки 1938–1952

```
1940 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
1942   Объявляет — FNumberedNameDisplayValue DisplayValue(StringPart, NumberPart);
1943   Если (FNameEntryId Existing = DisplayShards[DisplayValue.Hash.ShardIndex].FindWithNumber(DisplayValue))
1945     Возвращает Existing
1950 Объявляет — FNumberedNameComparisonValue ComparisonValue(StringPart, NumberPart);
1951 Возвращает ComparisonShards[ComparisonValue.Hash.ShardIndex].FindWithNumber(ComparisonValue)
```

<a id="sym-1203893"></a>

## FNamePool::StoreValueWithNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1955 · function

```
FNameEntryId FNamePool::StoreValueWithNumber(FNumberedNameDisplayValue Value,bool bAddedComparisonEntry)
```

AST · строки 1955–1967

```
1957 Объявляет — FNamePoolShard<ENameCase::CaseSensitive>& DisplayShard = DisplayShards[Value.Hash.ShardIndex];
1958 Если (bAddedComparisonEntry || Value.StringPart == Value.ComparisonId)
1960   Вызывает DisplayShard.InsertExistingEntryWithNumber(Value)
1961   Возвращает Value.ComparisonId
1963 Иначе
1965   Возвращает DisplayShard.InsertWithNumber(Value, bAddedComparisonEntry)
```

<a id="sym-1203894"></a>

## FNamePool::StoreValue

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1971 · function

```
FDisplayNameEntryId FNamePool::StoreValue(const FNameComparisonValue & ComparisonValue)
```

AST · строки 1971–1983

```
1973 Объявляет — bool bAdded = false;
1974 Объявляет — FNameEntryId ComparisonId = ComparisonShards[ComparisonValue.Hash.ShardIndex].Insert(ComparisonValue, bAdded);
1976 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
1977   Объявляет — FNameDisplayValue DisplayValue(ComparisonValue.Name);
1978   Записывает в DisplayValue.ComparisonId значение ComparisonId
1979   Возвращает StoreValue(DisplayValue, bAdded)
1980   Ветка препроцессора — #else
1981     Возвращает FDisplayNameEntryId::FromComparisonId(ComparisonId)
```

<a id="sym-1203895"></a>

## FNamePool::ReuseComparisonEntry

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1986 · function

```
bool FNamePool::ReuseComparisonEntry(bool bAddedComparisonEntry,const FNameDisplayValue & DisplayValue)
```

AST · строки 1986–1989

```
1988 Возвращает bAddedComparisonEntry || EqualsSameDimensions<ENameCase::CaseSensitive>(Resolve(DisplayValue.ComparisonId), DisplayValue.Name)
```

<a id="sym-1203896"></a>

## FNamePool::StoreValue

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 1991 · function

```
FDisplayNameEntryId FNamePool::StoreValue(const FNameDisplayValue & DisplayValue,bool bAddedComparisonEntry)
```

AST · строки 1991–2006

```
1993 Объявляет — FDisplayNameEntryId Out = FDisplayNameEntryId::FromComparisonId(DisplayValue.ComparisonId);
1995 Объявляет — FNamePoolShard<ENameCase::CaseSensitive>& DisplayShard = DisplayShards[DisplayValue.Hash.ShardIndex];
1996 Если (ReuseComparisonEntry(bAddedComparisonEntry, DisplayValue))
1998   Вызывает DisplayShard.InsertExistingEntry(DisplayValue.Hash, DisplayValue.ComparisonId)
2000 Иначе
2002   Вызывает Out.SetLoadedDifferentDisplayId(DisplayShard.Insert(DisplayValue, bAddedComparisonEntry))
2005 Возвращает Out
```

<a id="sym-1203897"></a>

## FNamePool::NumEntries

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2009 · function

```
uint32 FNamePool::NumEntries() const
```

AST · строки 2009–2026

```
2011 Объявляет — uint32 Out = 0;
2012 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
2013   Перебор — for (const FNamePoolShardBase& Shard : DisplayShards)
2015     Обновляет Out операцией += с Shard.NumCreated()
2016     Обновляет Out операцией += с Shard.NumCreatedWithNumber()
2019 Перебор — for (const FNamePoolShardBase& Shard : ComparisonShards)
2021   Обновляет Out операцией += с Shard.NumCreated()
2022   Обновляет Out операцией += с Shard.NumCreatedWithNumber()
2025 Возвращает Out
```

<a id="sym-1203898"></a>

## FNamePool::NumAnsiEntries

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2028 · function

```
uint32 FNamePool::NumAnsiEntries() const
```

AST · строки 2028–2031

```
2030 Возвращает NumEntries() - NumWideEntries() - NumNumberedEntries()
```

<a id="sym-1203899"></a>

## FNamePool::NumWideEntries

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2033 · function

```
uint32 FNamePool::NumWideEntries() const
```

AST · строки 2033–2048

```
2035 Объявляет — uint32 Out = 0;
2036 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
2037   Перебор — for (const FNamePoolShardBase& Shard : DisplayShards)
2039     Обновляет Out операцией += с Shard.NumCreatedWide()
2042 Перебор — for (const FNamePoolShardBase& Shard : ComparisonShards)
2044   Обновляет Out операцией += с Shard.NumCreatedWide()
2047 Возвращает Out
```

<a id="sym-1203900"></a>

## FNamePool::NumNumberedEntries

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2050 · function

```
uint32 FNamePool::NumNumberedEntries() const
```

AST · строки 2050–2067

```
2052 Объявляет — uint32 Out = 0;
2053 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
2054   Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
2055     Перебор — for (const FNamePoolShardBase& Shard : DisplayShards)
2057       Обновляет Out операцией += с Shard.NumCreatedWithNumber()
2060   Перебор — for (const FNamePoolShardBase& Shard : ComparisonShards)
2062     Обновляет Out операцией += с Shard.NumCreatedWithNumber()
2066 Возвращает Out
```

<a id="sym-1203901"></a>

## FNamePool::NumSlots

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2069 · function

```
uint32 FNamePool::NumSlots() const
```

AST · строки 2069–2084

```
2071 Объявляет — uint32 SlotCapacity = 0;
2072 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
2073   Перебор — for (const FNamePoolShardBase& Shard : DisplayShards)
2075     Обновляет SlotCapacity операцией += с Shard.Capacity()
2078 Перебор — for (const FNamePoolShardBase& Shard : ComparisonShards)
2080   Обновляет SlotCapacity операцией += с Shard.Capacity()
2083 Возвращает SlotCapacity
```

<a id="sym-1203902"></a>

## FNamePool::Trace

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2088 · function

```
UE_AUTORTFM_ALWAYS_OPEN UE::Trace::FEventRef32 FNamePool::Trace(const FNameEntryId & EntryId)
```

AST · строки 2088–2097

```
2090 Объявляет — const FNameEntryHandle Handle(EntryId);
2091 Объявляет — const uint32 DefinitionId = EntryId.ToUnstableInt();
2092 Если (!TracedNames[Handle.Block].SetBitAtomic(Handle.Offset))
2094   Возвращает TraceDefinition(EntryId)
2096 Возвращает UE::Trace::MakeEventRef(DefinitionId, UE_TRACE_GET_DEFINITION_TYPE_ID(Strings, FName))
```

<a id="sym-1203903"></a>

## FNamePool::TraceDefinition

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2099 · function

```
UE::Trace::FEventRef32 FNamePool::TraceDefinition(const FNameEntryId & EntryId) const
```

AST · строки 2099–2137

```
2101 Объявляет — const uint32 DefinitionId = EntryId.ToUnstableInt();
2102 Объявляет — FNameEntry* DisplayEntry = &Resolve(EntryId);
2103 Объявляет — uint32 Number = 0;
2105 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
2106   Если (DisplayEntry->IsNumbered())
2108     Записывает в Number значение DisplayEntry->GetNumber()
2109     Записывает в DisplayEntry значение DisplayEntry->IsNumbered() ? &Resolve(DisplayEntry->GetNumberedName().Id) : DisplayEntry
2113 Если (DisplayEntry->IsWide())
2115   Объявляет — TStringBuilder<NAME_SIZE> NameString;
2116   Вызывает DisplayEntry->AppendNameToString(NameString)
2117   Если (Number)
2119     Операция — NameString << TEXT("_") << NAME_INTERNAL_TO_EXTERNAL(Number)
2121   Объявляет — const auto Ref = UE_TRACE_LOG_DEFINITION(Strings, FName, DefinitionId, true) << FName.DisplayWide(NameString.GetData(), NameString.Len());
2123   Возвращает Ref
2125 Иначе
2127   Объявляет — TAnsiStringBuilder<NAME_SIZE> NameString;
2128   Вызывает DisplayEntry->AppendAnsiNameToString(NameString)
2129   Если (Number)
2131     Операция — NameString << "_" << NAME_INTERNAL_TO_EXTERNAL(Number)
2133   Объявляет — const auto Ref = UE_TRACE_LOG_DEFINITION(Strings, FName, DefinitionId, true) << FName.DisplayAnsi(NameString.GetData(), NameString.Len());
2135   Возвращает Ref
```

<a id="sym-1203904"></a>

## FNamePool::RetraceAll

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2139 · function

```
void FNamePool::RetraceAll() const
```

AST · строки 2139–2152

```
2141 Цикл — for (uint32 Block = 0; Block < FNameMaxBlocks; ++Block)
2143   Объявляет — const FTracedBitSet& Set = TracedNames[Block];
2145   Вызывает Set.ForEachSetBit([&](uint32 Index) { const FNameEntryHandle Handle(Block, Index); const FNameEntryId EntryId = Handle; TraceDefinition(EntryId); })
```

<a id="sym-1203905"></a>

## FNamePool::RetraceAll::__anon395176610b02

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2146 · function

```
FNamePool::RetraceAll::__anon395176610b02(uint32 Index)
```

Лямбда AST · строки 2146–2150

```
2145 Захват лямбды — [&]
2147 Объявляет — const FNameEntryHandle Handle(Block, Index);
2148 Объявляет — const FNameEntryId EntryId = Handle;
2149 Вызывает TraceDefinition(EntryId)
```

<a id="sym-1203906"></a>

## FNamePool::LogStats

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2155 · function

```
void FNamePool::LogStats(FOutputDevice & Ar) const
```

AST · строки 2155–2170

```
2157 Вызывает Ar.Logf(TEXT("%i FNames using in %iKB static memory, %.2fMB / %.2fMB in block storage, %.2fMB in lookup"), NumEntries(), sizeof(FNamePool) / 1024, Entries.NumBlocks() * (int64)FNameEntryAllocator::BlockSizeBytes / 1024.0 / 1024.0, FNameMaxBlocks * (int64)FNameEntryAllocator::BlockSizeBytes / 1024.0 / 1024.0, NumSlots() * sizeof(FNameSlot) / 1024.0 / 1024.0 )
2164 Вызывает Ar.Logf(TEXT("%.2fMB of waste from aligning entries"), Entries.GetWaste() / 1024.0 / 1024.0)
2165 Вызывает Ar.Logf(TEXT("%d ansi FNames"), NumAnsiEntries())
2166 Вызывает Ar.Logf(TEXT("%d wide FNames"), NumWideEntries())
2167 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
2168   Вызывает Ar.Logf(TEXT("%d FNames with numbers stored in entries"), NumNumberedEntries())
```

<a id="sym-1203907"></a>

## FNamePool::LogHashStats

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2172 · function

```
void FNamePool::LogHashStats(FOutputDevice & Ar) const
```

AST · строки 2172–2181

```
2174 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2175   Вызывает ComparisonShards[0].LogCsvHeader(Ar)
2176   Цикл — for (int32 i = 0; i < FNamePoolShards; ++i)
2178     Вызывает ComparisonShards[i].LogStatsCsv(Ar)
```

<a id="sym-1203908"></a>

## FNamePool::DebugDump

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2183 · function

```
TArray<const FNameEntry * > FNamePool::DebugDump() const
```

AST · строки 2183–2189

```
2185 Объявляет — TArray<const FNameEntry*> Out;
2186 Вызывает Out.Reserve(NumEntries())
2187 Вызывает Entries.DebugDump(Out)
2188 Возвращает Out
```

<a id="sym-1203909"></a>

## FNamePool::IsValid

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2191 · function

```
bool FNamePool::IsValid(FNameEntryHandle Handle) const
```

AST · строки 2191–2194

```
2193 Возвращает Handle.Block < Entries.NumBlocks()
```

<a id="sym-1203910"></a>

## FNamePool::FindEName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2196 · function

```
const EName * FNamePool::FindEName(FNameEntryId Id) const
```

AST · строки 2196–2199

```
2198 Возвращает Id.ToUnstableInt() > LargestEnameUnstableId ? nullptr : EntryToEName.Find(Id)
```

<a id="sym-1203911"></a>

## FNamePool::Reserve

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2201 · function

```
void FNamePool::Reserve(uint32 NumBytes,uint32 InNumEntries)
```

AST · строки 2201–2221

```
2203 Объявляет — uint32 NumBlocks = NumBytes / FNameEntryAllocator::BlockSizeBytes + 1;
2204 Вызывает Entries.ReserveBlocks(NumBlocks)
2206 Если (NumEntries() < InNumEntries)
2208   Объявляет — uint32 NumEntriesPerShard = InNumEntries / FNamePoolShards + 1;
2210   Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
2211     Перебор — for (FNamePoolShard<ENameCase::CaseSensitive>& Shard : DisplayShards)
2213       Вызывает Shard.Reserve(NumEntriesPerShard)
2216   Перебор — for (FNamePoolShard<ENameCase::IgnoreCase>& Shard : ComparisonShards)
2218     Вызывает Shard.Reserve(NumEntriesPerShard)
```

<a id="sym-1203912"></a>

## GetNamePool

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2229 · function

```
FNamePool & GetNamePool()
```

Границы Ctags с фрагментами · строки 2229–2246

```
2231 Если (bNamePoolInitialized)
2233   Возвращает *(FNamePool*)NamePoolData
2236 Объявляет — FNamePool* Singleton = nullptr;
2238 Операция — UE_AUTORTFM_OPEN { Singleton = new (NamePoolData) FNamePool
2241 Записывает в bNamePoolInitialized значение true
2242 Вызывает LLM(FLowLevelMemTracker::Get().FinishInitialise())
```

<a id="sym-1203913"></a>

## GetNamePoolPostInit

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2249 · function

```
FNamePool & GetNamePoolPostInit()
```

Границы Ctags · строки 2249–2253

```
2251 Вызывает checkSlow(bNamePoolInitialized)
2252 Возвращает (FNamePool&)NamePoolData
```

<a id="sym-1203914"></a>

## CompareDifferentIdsAlphabetically

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2256 · function

```
int32 CompareDifferentIdsAlphabetically(FNameEntryId AId,FNameEntryId BId)
```

AST · строки 2256–2295

```
2258 Вызывает checkSlow(AId != BId)
2260 Объявляет — FNamePool& Pool = GetNamePool();
2261 Объявляет — FNameBuffer ABuffer, BBuffer;
2262 Объявляет — FNameStringView AView = Pool.Resolve(AId).MakeView(ABuffer);
2263 Объявляет — FNameStringView BView = Pool.Resolve(BId).MakeView(BBuffer);
2266 Если (AView.bIsWide != BView.bIsWide)
2268   Объявляет — FNameStringView& AnsiView = AView.bIsWide ? BView : AView;
2269   Объявляет — FNameBuffer& AnsiBuffer = AView.bIsWide ? BBuffer : ABuffer;
2271   Вызывает FPlatformMemory::Memcpy(AnsiBuffer.AnsiName, AnsiView.Ansi, AnsiView.Len * sizeof(ANSICHAR))
2272   Записывает в AnsiView.Ansi значение AnsiBuffer.AnsiName
2274   Вызывает ConvertInPlace<ANSICHAR, WIDECHAR>(AnsiBuffer.AnsiName, AnsiView.Len)
2275   Записывает в AnsiView.bIsWide значение true
2278 Объявляет — int32 MinLen = FMath::Min(AView.Len, BView.Len);
2279 Объявляет — int32 StrDiff;
2280 Если (SearchCase == ESearchCase::IgnoreCase)
2282   Записывает в StrDiff значение AView.bIsWide ? FCStringWide::Strnicmp(AView.Wide, BView.Wide, MinLen) : FCStringAnsi::Strnicmp(AView.Ansi, BView.Ansi, MinLen)
2286 Иначе
2288   Записывает в StrDiff значение AView.bIsWide ? FCStringWide::Strncmp(AView.Wide, BView.Wide, MinLen) : FCStringAnsi::Strncmp(AView.Ansi, BView.Ansi, MinLen)
2292 Если (StrDiff)
2292   Возвращает StrDiff
2294 Возвращает AView.Len - BView.Len
```

<a id="sym-1203915"></a>

## FNameEntryId::CompareLexical

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2297 · function

```
int32 FNameEntryId::CompareLexical(FNameEntryId Rhs) const
```

AST · строки 2297–2300

```
2299 Возвращает Value != Rhs.Value ? CompareDifferentIdsAlphabetically<ESearchCase::IgnoreCase>(*this, Rhs) : 0
```

<a id="sym-1203916"></a>

## FNameEntryId::CompareLexicalSensitive

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2302 · function

```
int32 FNameEntryId::CompareLexicalSensitive(FNameEntryId Rhs) const
```

AST · строки 2302–2305

```
2304 Возвращает Value != Rhs.Value ? CompareDifferentIdsAlphabetically<ESearchCase::CaseSensitive>(*this, Rhs) : 0
```

<a id="sym-1203917"></a>

## CallNameCreationHook

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2308 · prototype

```
void CallNameCreationHook()
```

Реализация для этой записи пока не установлена.

<a id="sym-1203918"></a>

## CallNameCreationHook

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2310 · function

```
void CallNameCreationHook()
```

AST · строки 2310–2312

```
2311 Пустое тело функции.
```

<a id="sym-1203919"></a>

## DebugCastNameEntryId

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2315 · function

```
FNameEntryId DebugCastNameEntryId(int32 Id)
```

AST · строки 2315–2315

```
2315 Возвращает (FNameEntryId&)(Id)
```

<a id="sym-1203920"></a>

## DebugFName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2323 · function

```
const TCHAR * DebugFName(FNameEntryId Index)
```

AST · строки 2323–2329

```
2326 Объявляет — static TCHAR TempName[NAME_SIZE];
2327 Вызывает FCString::Strcpy(TempName, *FName::SafeString(Index))
2328 Возвращает TempName
```

<a id="sym-1203921"></a>

## DebugFName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2338 · function

```
const TCHAR * DebugFName(int32 Index,int32 Number)
```

AST · строки 2338–2344

```
2341 Объявляет — static TCHAR TempName[FName::StringBufferSize];
2342 Вызывает FCString::Strcpy(TempName, *FName::SafeString(DebugCastNameEntryId(Index), Number))
2343 Возвращает TempName
```

<a id="sym-1203922"></a>

## DebugFName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2352 · function

```
const TCHAR * DebugFName(FName & Name)
```

AST · строки 2352–2358

```
2355 Объявляет — static TCHAR TempName[FName::StringBufferSize];
2356 Вызывает FCString::Strcpy(TempName, *FName::SafeString(Name.GetDisplayIndex(), Name.GetNumber()))
2357 Возвращает TempName
```

<a id="sym-1203923"></a>

## GetRawCasePreservingHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2361 · function

```
uint16 GetRawCasePreservingHash(const TCharType * Source)
```

AST · строки 2361–2365

```
2363 Возвращает FCrc::StrCrc32(Source) & 0xFFFF
```

<a id="sym-1203924"></a>

## GetRawNonCasePreservingHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2367 · function

```
uint16 GetRawNonCasePreservingHash(const TCharType * Source)
```

AST · строки 2367–2370

```
2369 Возвращает FCrc::Strihash_DEPRECATED(Source) & 0xFFFF
```

<a id="sym-1203925"></a>

## FNameEntry::FNameEntry

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2377 · function

```
FNameEntry::FNameEntry(FClangKeepDebugInfo)
```

AST · строки 2377–2377

```
2377 Пустое тело функции.
```

<a id="sym-1203926"></a>

## FNameEntry::CopyUnterminatedName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2379 · function

```
void FNameEntry::CopyUnterminatedName(ANSICHAR * Out,uint32 Len) const
```

Передаёт управление FNameStore::Copy с аргументами Out, NameData, Len. Сам вызов записан как отдельная инструкция.

AST · строки 2379–2382

```
2381 Вызывает FNameStore::Copy(Out, NameData, Len)
```

<a id="sym-1203927"></a>

## FNameEntry::CopyUnterminatedName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2384 · function

```
void FNameEntry::CopyUnterminatedName(WIDECHAR * Out,uint32 Len) const
```

Передаёт управление FNameStore::Copy с аргументами Out, NameData, Len. Сам вызов записан как отдельная инструкция.

AST · строки 2384–2387

```
2386 Вызывает FNameStore::Copy(Out, NameData, Len)
```

<a id="sym-1203928"></a>

## FNameEntry::GetUnterminatedName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2389 · function

```
const WIDECHAR * FNameEntry::GetUnterminatedName(WIDECHAR (& OptionalDecodeBuffer)[NAME_SIZE]) const
```

AST · строки 2389–2397

```
2391 Если (const WIDECHAR* StoredPtr = FNameStore::TryGetWide(NameData))
2393   Возвращает StoredPtr
2395 Вызывает FNameStore::Copy(OptionalDecodeBuffer, NameData, Header.Len)
2396 Возвращает OptionalDecodeBuffer
```

<a id="sym-1203929"></a>

## FNameEntry::GetUnterminatedName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2399 · function

```
ANSICHAR const * FNameEntry::GetUnterminatedName(ANSICHAR (& OptionalDecodeBuffer)[NAME_SIZE]) const
```

AST · строки 2399–2408

```
2401 Если (const ANSICHAR* StoredPtr = FNameStore::TryGetAnsi(NameData))
2403   Возвращает StoredPtr
2406 Вызывает FNameStore::Copy(OptionalDecodeBuffer, NameData, Header.Len)
2407 Возвращает OptionalDecodeBuffer
```

<a id="sym-1203930"></a>

## FNameEntry::GetNameLengthUtf8

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2410 · function

```
int32 FNameEntry::GetNameLengthUtf8() const
```

AST · строки 2410–2421

```
2412 Если (Header.bIsWide)
2414   Объявляет — FNameBuffer Temp;
2415   Возвращает FPlatformString::ConvertedLength<UTF8CHAR>(GetUnterminatedName(Temp.WideName), Header.Len)
2417 Иначе
2419   Возвращает Header.Len
```

<a id="sym-1203931"></a>

## FNameEntry::MakeView

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2423 · function

```
FNameStringView FNameEntry::MakeView(FNameBuffer & OptionalDecodeBuffer) const
```

AST · строки 2423–2432

```
2425 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
2426   Вызывает checkf(Header.Len != 0, TEXT("Cannot make a string view for a name-with-number entry"))
2427   Ветка препроцессора — #else // UE_FNAME_OUTLINE_NUMBER
2428     Вызывает check(Header.Len != 0)
2430 Возвращает IsWide() ? FNameStringView(GetUnterminatedName(OptionalDecodeBuffer.WideName), GetNameLength()) : FNameStringView(GetUnterminatedName(OptionalDecodeBuffer.AnsiName), GetNameLength())
```

<a id="sym-1203932"></a>

## FNameEntry::GetUnterminatedName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2434 · function

```
void FNameEntry::GetUnterminatedName(TCHAR * OutName,uint32 OutLen) const
```

AST · строки 2434–2437

```
2436 Вызывает CopyAndConvertUnterminatedName(OutName, FMath::Min<uint32>(Header.Len, OutLen))
```

<a id="sym-1203933"></a>

## FNameEntry::GetName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2439 · function

```
void FNameEntry::GetName(TCHAR (& OutName)[NAME_SIZE]) const
```

AST · строки 2439–2443

```
2441 Вызывает CopyAndConvertUnterminatedName(OutName, Header.Len)
2442 Записывает в OutName[GetNameLength()] значение TEXT('\0')
```

<a id="sym-1203934"></a>

## FNameEntry::CopyAndConvertUnterminatedName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2445 · function

```
void FNameEntry::CopyAndConvertUnterminatedName(TCHAR * OutName,uint32 Len) const
```

AST · строки 2445–2464

```
2447 Если (sizeof(TCHAR) < sizeof(WIDECHAR) && IsWide())
2449   Объявляет — FNameBuffer Temp;
2450   Вызывает CopyUnterminatedName(Temp.WideName, Len)
2451   Вызывает ConvertInPlace<WIDECHAR, TCHAR>(Temp.WideName, Len)
2452   Вызывает FPlatformMemory::Memcpy(OutName, Temp.AnsiName, Len * sizeof(TCHAR))
2454 Иначе
2454   Если (IsWide())
2456     Вызывает CopyUnterminatedName((WIDECHAR*)OutName, Len)
2457     Вызывает ConvertInPlace<WIDECHAR, TCHAR>((WIDECHAR*)OutName, Len)
2459   Иначе
2461     Вызывает CopyUnterminatedName((ANSICHAR*)OutName, Len)
2462     Вызывает ConvertInPlace<ANSICHAR, TCHAR>((ANSICHAR*)OutName, Len)
```

<a id="sym-1203935"></a>

## FNameEntry::GetAnsiName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2466 · function

```
void FNameEntry::GetAnsiName(ANSICHAR (& Out)[NAME_SIZE]) const
```

AST · строки 2466–2471

```
2468 Вызывает check(!IsWide())
2469 Вызывает CopyUnterminatedName(Out, Header.Len)
2470 Записывает в Out[Header.Len] значение '\0'
```

<a id="sym-1203936"></a>

## FNameEntry::GetWideName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2473 · function

```
void FNameEntry::GetWideName(WIDECHAR (& Out)[NAME_SIZE]) const
```

AST · строки 2473–2478

```
2475 Вызывает check(IsWide())
2476 Вызывает CopyUnterminatedName(Out, Header.Len)
2477 Записывает в Out[Header.Len] значение '\0'
```

<a id="sym-1203937"></a>

## EntryToCString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2481 · function

```
const TCHAR * EntryToCString(const FNameEntry & Entry,FNameBuffer & Temp)
```

AST · строки 2481–2493

```
2483 Если (Entry.IsWide())
2485   Вызывает Entry.GetWideName(Temp.WideName)
2486   Возвращает ConvertInPlace<WIDECHAR, TCHAR>(Temp.WideName, Entry.GetNameLength() + 1)
2488 Иначе
2490   Вызывает Entry.GetAnsiName(Temp.AnsiName)
2491   Возвращает ConvertInPlace<ANSICHAR, TCHAR>(Temp.AnsiName, Entry.GetNameLength() + 1)
```

<a id="sym-1203938"></a>

## FNameEntry::GetPlainNameSharedString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2495 · function

```
UE::FSharedString FNameEntry::GetPlainNameSharedString() const
```

AST · строки 2495–2500

```
2497 Вызывает checkName(Header.Len != 0)
2498 Объявляет — FNameBuffer Temp;
2499 Возвращает UE::FSharedString(TStringView<TCHAR>(EntryToCString(*this, Temp), Header.Len))
```

<a id="sym-1203939"></a>

## FNameEntry::GetPlainNameString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2502 · function

```
FString FNameEntry::GetPlainNameString() const
```

AST · строки 2502–2514

```
2504 Вызывает checkName(Header.Len != 0)
2505 Объявляет — FNameBuffer Temp;
2506 Если (Header.bIsWide)
2508   Возвращает FString::ConstructFromPtrSize(GetUnterminatedName(Temp.WideName), Header.Len)
2510 Иначе
2512   Возвращает FString::ConstructFromPtrSize(GetUnterminatedName(Temp.AnsiName), Header.Len)
```

<a id="sym-1203940"></a>

## FNameEntry::GetPlainNameUtf8String

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2516 · function

```
FUtf8String FNameEntry::GetPlainNameUtf8String() const
```

AST · строки 2516–2528

```
2518 Вызывает checkName(Header.Len != 0)
2519 Объявляет — FNameBuffer Temp;
2520 Если (Header.bIsWide)
2522   Возвращает FUtf8String::ConstructFromPtrSize(GetUnterminatedName(Temp.WideName), Header.Len)
2524 Иначе
2526   Возвращает FUtf8String::ConstructFromPtrSize(GetUnterminatedName(Temp.AnsiName), Header.Len)
```

<a id="sym-1203941"></a>

## FNameEntry::AppendNameToString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2530 · function

```
void FNameEntry::AppendNameToString(FString & Out) const
```

AST · строки 2530–2535

```
2532 Вызывает checkName(Header.Len != 0)
2533 Объявляет — FNameBuffer Temp;
2534 Вызывает Out.Append(EntryToCString(*this, Temp), Header.Len)
```

<a id="sym-1203942"></a>

## FNameEntry::AppendNameToString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2537 · function

```
void FNameEntry::AppendNameToString(FUtf8String & Out) const
```

AST · строки 2537–2542

```
2539 Вызывает checkName(Header.Len != 0)
2540 Объявляет — FNameBuffer Temp;
2541 Вызывает Out.Append(EntryToCString(*this, Temp), Header.Len)
```

<a id="sym-1203943"></a>

## FNameEntry::AppendNameToString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2544 · function

```
void FNameEntry::AppendNameToString(FWideStringBuilderBase & Out) const
```

AST · строки 2544–2559

```
2546 Вызывает checkName(Header.Len != 0)
2547 Объявляет — const int32 Offset = Out.AddUninitialized(Header.Len);
2548 Объявляет — TCHAR* OutChars = Out.GetData() + Offset;
2549 Если (Header.bIsWide)
2551   Вызывает CopyUnterminatedName(reinterpret_cast<WIDECHAR*>(OutChars), Header.Len)
2552   Вызывает ConvertInPlace<WIDECHAR, TCHAR>(reinterpret_cast<WIDECHAR*>(OutChars), Header.Len)
2554 Иначе
2556   Вызывает CopyUnterminatedName(reinterpret_cast<ANSICHAR*>(OutChars), Header.Len)
2557   Вызывает ConvertInPlace<ANSICHAR, TCHAR>(reinterpret_cast<ANSICHAR*>(OutChars), Header.Len)
```

<a id="sym-1203944"></a>

## FNameEntry::AppendNameToString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2561 · function

```
void FNameEntry::AppendNameToString(FUtf8StringBuilderBase & Out) const
```

AST · строки 2561–2576

```
2563 Вызывает checkName(Header.Len != 0)
2564 Если (Header.bIsWide)
2566   Объявляет — FNameBuffer DecodeBuffer;
2567   Объявляет — FNameStringView View = MakeView(DecodeBuffer);
2568   Операция — Out << FWideStringView(View.Wide, View.Len)
2570 Иначе
2572   Объявляет — const int32 Offset = Out.AddUninitialized(Header.Len);
2573   Объявляет — UTF8CHAR* OutChars = Out.GetData() + Offset;
2574   Вызывает CopyUnterminatedName(reinterpret_cast<ANSICHAR*>(OutChars), Header.Len)
```

<a id="sym-1203945"></a>

## FNameEntry::AppendAnsiNameToString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2578 · function

```
void FNameEntry::AppendAnsiNameToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 2578–2584

```
2580 Вызывает checkName(Header.Len != 0)
2581 Вызывает check(!IsWide())
2582 Объявляет — const int32 Offset = Out.AddUninitialized(Header.Len);
2583 Вызывает CopyUnterminatedName(Out.GetData() + Offset, Header.Len)
```

<a id="sym-1203946"></a>

## FNameEntry::AppendNameToPathString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2586 · function

```
void FNameEntry::AppendNameToPathString(FString & Out) const
```

AST · строки 2586–2591

```
2588 Вызывает checkName(Header.Len != 0)
2589 Объявляет — FNameBuffer Temp;
2590 Вызывает Out.PathAppend(EntryToCString(*this, Temp), Header.Len)
```

<a id="sym-1203947"></a>

## FNameEntry::GetNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2594 · function

```
uint32 FNameEntry::GetNumber() const
```

AST · строки 2594–2598

```
2596 Вызывает checkName(Header.Len == 0)
2597 Возвращает GetNumberedName().Number
```

<a id="sym-1203948"></a>

## FNameEntry::GetSizeInBytes

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2601 · function

```
int32 FNameEntry::GetSizeInBytes() const
```

AST с фрагментами · строки 2601–2613

```
2603 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
2604   Если (Header.Len == 0)
2606     Возвращает FNameEntryAllocator::NumberedEntrySize
2608   Фрагмент с неоднозначным синтаксисом — else
2611 Возвращает Align(FNameStore::GetSize(*this), alignof(FNameEntry))
```

<a id="sym-1203949"></a>

## FNameEntrySerialized::FNameEntrySerialized

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2615 · function

```
FNameEntrySerialized::FNameEntrySerialized(const FNameEntry & NameEntry)
```

AST · строки 2615–2630

```
2617 Записывает в bIsWide значение NameEntry.IsWide()
2618 Если (bIsWide)
2620   Вызывает NameEntry.GetWideName(WideName)
2621   Записывает в NonCasePreservingHash значение GetRawNonCasePreservingHash(WideName)
2622   Записывает в CasePreservingHash значение GetRawCasePreservingHash(WideName)
2624 Иначе
2626   Вызывает NameEntry.GetAnsiName(AnsiName)
2627   Записывает в NonCasePreservingHash значение GetRawNonCasePreservingHash(AnsiName)
2628   Записывает в CasePreservingHash значение GetRawCasePreservingHash(AnsiName)
```

<a id="sym-1203950"></a>

## FNameEntrySerialized::GetPlainNameString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2635 · function

```
FString FNameEntrySerialized::GetPlainNameString() const
```

AST · строки 2635–2645

```
2637 Если (bIsWide)
2639   Возвращает FString(WideName)
2641 Иначе
2643   Возвращает FString(AnsiName)
```

<a id="sym-1203951"></a>

## FName::Reserve

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2654 · function

```
void FName::Reserve(uint32 NumBytes,uint32 NumNames)
```

AST · строки 2654–2658

```
2656 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FName Reserve")
2657 Вызывает GetNamePoolPostInit().Reserve(NumBytes, NumNames)
```

<a id="sym-1203952"></a>

## FName::GetNameEntryMemorySize

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2660 · function

```
int64 FName::GetNameEntryMemorySize()
```

AST · строки 2660–2663

```
2662 Возвращает GetNamePool().NumBlocks() * (int64)FNameEntryAllocator::BlockSizeBytes
```

<a id="sym-1203953"></a>

## FName::GetNameEntryMemoryEstimatedAvailable

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2665 · function

```
int64 FName::GetNameEntryMemoryEstimatedAvailable()
```

AST · строки 2665–2669

```
2667 Объявляет — FNamePool& Pool = GetNamePool();
2668 Возвращает (FNameMaxBlocks - Pool.NumBlocks()) * (int64)FNameEntryAllocator::BlockSizeBytes
```

<a id="sym-1203954"></a>

## FName::GetNameTableMemorySize

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2671 · function

```
int64 FName::GetNameTableMemorySize()
```

AST · строки 2671–2674

```
2673 Возвращает GetNameEntryMemorySize() + sizeof(FNamePool) + GetNamePool().NumSlots() * sizeof(FNameSlot)
```

<a id="sym-1203955"></a>

## FName::GetNumAnsiNames

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2676 · function

```
int32 FName::GetNumAnsiNames()
```

AST · строки 2676–2679

```
2678 Возвращает GetNamePool().NumAnsiEntries()
```

<a id="sym-1203956"></a>

## FName::GetNumWideNames

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2681 · function

```
int32 FName::GetNumWideNames()
```

AST · строки 2681–2684

```
2683 Возвращает GetNamePool().NumWideEntries()
```

<a id="sym-1203957"></a>

## FName::GetNumNumberedNames

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2687 · function

```
int32 FName::GetNumNumberedNames()
```

AST · строки 2687–2690

```
2689 Возвращает GetNamePool().NumNumberedEntries()
```

<a id="sym-1203958"></a>

## FName::DebugDump

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2693 · function

```
TArray<const FNameEntry * > FName::DebugDump()
```

AST · строки 2693–2696

```
2695 Возвращает GetNamePool().DebugDump()
```

<a id="sym-1203959"></a>

## FName::GetEntry

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2698 · function

```
FNameEntry const * FName::GetEntry(EName Ename)
```

AST · строки 2698–2702

```
2700 Объявляет — FNamePool& Pool = GetNamePool();
2701 Возвращает &Pool.Resolve(Pool.Find(Ename))
```

<a id="sym-1203960"></a>

## FName::GetEntry

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2704 · function

```
FNameEntry const * FName::GetEntry(FNameEntryId Id)
```

Возвращает результат ResolveEntryRecursive с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2704–2708

```
2707 Возвращает ResolveEntryRecursive(Id)
```

<a id="sym-1203961"></a>

## FName::TraceName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2711 · function

```
UE::Trace::FEventRef32 FName::TraceName(const FName & Name)
```

AST · строки 2711–2715

```
2713 Объявляет — const FNameEntryId DisplayId = Name.GetDisplayIndexFast();
2714 Возвращает GetNamePool().Trace(DisplayId)
```

<a id="sym-1203962"></a>

## FName::TraceNamesOnConnection

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2717 · function

```
void FName::TraceNamesOnConnection()
```

AST · строки 2717–2721

```
2719 Объявляет — const FNamePool& Pool = GetNamePool();
2720 Вызывает Pool.RetraceAll()
```

<a id="sym-1203963"></a>

## FName::NameToDisplayString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2724 · function

```
FString FName::NameToDisplayString(const FString & InDisplayName,const bool bIsBool)
```

AST · строки 2724–2891

```
2727 Объявляет — const TArray< TCHAR, FString::AllocatorType >& Chars = InDisplayName.GetCharArray();
2730 Объявляет — constexpr FAsciiSet EndOfWord(" .,;:?!)");
2732 Объявляет — UE::TReadScopeLock Lock(NameToDisplayStringExemptionLock);
2734 Объявляет — const FStringView DisplayNameStringView = InDisplayName;
2735 Объявляет — const int32 DisplayNameLength = InDisplayName.Len();
2739 Объявляет — bool bInARun = false;
2740 Объявляет — bool bWasSpace = false;
2741 Объявляет — bool bWasOpenParen = false;
2742 Объявляет — bool bWasNumber = false;
2743 Объявляет — bool bWasMinusSign = false;
2745 Объявляет — FString OutDisplayName;
2746 Вызывает OutDisplayName.GetCharArray().Reserve(Chars.Num())
2747 Цикл — for( int32 CharIndex = 0 ; CharIndex < Chars.Num() ; ++CharIndex )
2749   Объявляет — TCHAR ch = Chars[CharIndex];
2751   Объявляет — bool bLowerCase = FChar::IsLower( ch );
2752   Объявляет — bool bUpperCase = FChar::IsUpper( ch );
2753   Объявляет — bool bIsDigit = FChar::IsDigit( ch );
2754   Объявляет — bool bIsUnderscore = FChar::IsUnderscore( ch );
2757   Если ( CharIndex == 0 && bIsBool && ch == 'b' )
2760     Если (Chars.Num() > 1 && FChar::IsUpper(Chars[1]))
2762       Переходит к следующей итерации — continue;
2767   Если (CharIndex == 0 || bWasSpace || bWasOpenParen)
2769     Объявляет — bool bExemptionFound = false;
2771     Перебор — for (const FString& Exemption : NameToDisplayStringExemptions)
2773       Если (DisplayNameStringView.Mid(CharIndex).StartsWith(Exemption, ESearchCase::CaseSensitive))
2775         Записывает в bExemptionFound значение true
2777         Обновляет OutDisplayName операцией += с Exemption
2779         Объявляет — const int32 ExceptionLength = Exemption.Len();
2781         Если (CharIndex + ExceptionLength < DisplayNameLength && !EndOfWord.Contains(Chars[CharIndex + ExceptionLength]))
2783           Обновляет OutDisplayName операцией += с TEXT(' ')
2784           Записывает в bWasSpace значение true
2787         Обновляет CharIndex операцией += с ExceptionLength - 1
2788         Выходит из ближайшего цикла или switch — break;
2792     Если (bExemptionFound)
2794       Переходит к следующей итерации — continue;
2800   Если ( (bUpperCase || (bIsDigit && !bWasMinusSign)) && !bInARun && !bWasOpenParen && !bWasNumber)
2802     Если ( !bWasSpace && OutDisplayName.Len() > 0 )
2804       Обновляет OutDisplayName операцией += с TEXT( ' ' )
2805       Записывает в bWasSpace значение true
2807     Записывает в bInARun значение true
2811   Если ( bLowerCase )
2813     Записывает в bInARun значение false
2817   Если ( bIsUnderscore )
2819     Записывает в ch значение TEXT( ' ' )
2820     Записывает в bInARun значение true
2824   Если ( OutDisplayName.Len() == 0 )
2826     Записывает в ch значение FChar::ToUpper( ch )
2828   Иначе
2828     Если ( !bIsDigit && (bWasSpace || bWasOpenParen))
2831       Объявляет — const TCHAR* Articles[] = { TEXT( "In" ), TEXT( "As" ), TEXT( "To" ), TEXT( "Or" ), TEXT( "At" ), TEXT( "On" ), TEXT( "If" ), TEXT( "Be" ), TEXT( "By" ), TEXT( "The" ), TEXT( "For" ), TEXT( "And" ), TEXT( "With" ), TEXT( "When" ), TEXT( "From" ), };
2851       Объявляет — bool bIsArticle = false;
2852       Цикл — for( int32 CurArticleIndex = 0; CurArticleIndex < UE_ARRAY_COUNT( Articles ); ++CurArticleIndex )
2855         Объявляет — const int32 ArticleLength = FCString::Strlen( Articles[ CurArticleIndex ] );
2856         Если ( ( Chars.Num() - CharIndex ) > ArticleLength && !FChar::IsLower( Chars[ CharIndex + ArticleLength ] ) && Chars[ CharIndex + ArticleLength ] != '\0' )
2859           Если ( FCString::Strncmp( &Chars[ CharIndex ], Articles[ CurArticleIndex ], ArticleLength ) == 0 )
2861             Записывает в bIsArticle значение true
2862             Выходит из ближайшего цикла или switch — break;
2868       Если ( bIsArticle )
2870         Записывает в ch значение FChar::ToLower( ch )
2872       Иначе
2874         Записывает в ch значение FChar::ToUpper( ch )
2878   Записывает в bWasSpace значение ( ch == TEXT( ' ' ) ? true : false )
2879   Записывает в bWasOpenParen значение ( ch == TEXT( '(' ) ? true : false )
2883   Записывает в bWasMinusSign значение (ch == TEXT('-'))
2884   Объявляет — const bool bPotentialNumericalChar = bWasMinusSign || (ch == TEXT('.'));
2885   Записывает в bWasNumber значение bIsDigit || (bWasNumber && bPotentialNumericalChar)
2887   Обновляет OutDisplayName операцией += с ch
2890 Возвращает OutDisplayName
```

<a id="sym-1203964"></a>

## FName::AddNameToDisplayStringExemption

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2893 · function

```
void FName::AddNameToDisplayStringExemption(const FString & InExemption)
```

AST · строки 2893–2898

```
2895 Объявляет — UE::TWriteScopeLock Lock(NameToDisplayStringExemptionLock);
2897 Вызывает NameToDisplayStringExemptions.Add(InExemption)
```

<a id="sym-1203965"></a>

## FName::RemoveNameToDisplayStringExemption

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2900 · function

```
void FName::RemoveNameToDisplayStringExemption(const FString & InExemption)
```

AST · строки 2900–2905

```
2902 Объявляет — UE::TWriteScopeLock Lock(NameToDisplayStringExemptionLock);
2904 Вызывает NameToDisplayStringExemptions.Remove(InExemption)
```

<a id="sym-1203966"></a>

## FName::ToEName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2907 · function

```
const EName * FName::ToEName() const
```

AST · строки 2907–2910

```
2909 Возвращает GetNamePoolPostInit().FindEName(ComparisonIndex)
```

<a id="sym-1203967"></a>

## FName::IsWithinBounds

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2912 · function

```
bool FName::IsWithinBounds(FNameEntryId Id)
```

AST · строки 2912–2915

```
2914 Возвращает GetNamePoolPostInit().IsValid(Id)
```

<a id="sym-1203968"></a>

## FName::ReportInvalidInternalNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2918 · function

```
void FName::ReportInvalidInternalNumber(FNameEntryId ComparisonId,int32 InternalNumber)
```

AST · строки 2918–2922

```
2920 Вызывает UE_LOGF(LogCore, Fatal, "Trying to construct an invalid FName '%ls' with internal number: %d", *GetNamePool().Resolve(ComparisonId).GetPlainNameString(), InternalNumber)
2921 Цикл — for (;;)
2921   Операция — ;
```

<a id="sym-1203969"></a>

## MakeUnconvertedView

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2955 · function

```
FNameAnsiStringView MakeUnconvertedView(const ANSICHAR * Str,int32 Len)
```

AST · строки 2955–2958

```
2957 Возвращает { Str, Len }
```

<a id="sym-1203970"></a>

## MakeUnconvertedView

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2960 · function

```
FNameAnsiStringView MakeUnconvertedView(const ANSICHAR * Str)
```

AST · строки 2960–2963

```
2962 Возвращает { Str, Str ? FCStringAnsi::Strlen(Str) : 0 }
```

<a id="sym-1203971"></a>

## IsWide

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2966 · function

```
bool IsWide(const CharType * Str,const int32 Len)
```

AST · строки 2966–2974

```
2968 Объявляет — uint32 UserCharBits = 0;
2969 Цикл — for (int32 I = 0; I < Len; ++I)
2971   Обновляет UserCharBits операцией |= с TChar<CharType>::ToUnsigned(Str[I])
2973 Возвращает UserCharBits & 0xffffff80u
```

<a id="sym-1203972"></a>

## GetLengthAndWidth

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2977 · function

```
int32 GetLengthAndWidth(const CharType * Str,bool & bOutIsWide)
```

AST · строки 2977–2993

```
2979 Объявляет — uint32 UserCharBits = 0;
2980 Объявляет — const CharType* It = Str;
2981 Если (Str)
2983   Цикл с условием — while (*It)
2985     Обновляет UserCharBits операцией |= с TChar<CharType>::ToUnsigned(*It)
2986     Операция — ++It
2990 Записывает в bOutIsWide значение UserCharBits & 0xffffff80u
2992 Возвращает UE_PTRDIFF_TO_INT32(It - Str)
```

<a id="sym-1203973"></a>

## MakeUnconvertedView

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 2995 · function

```
FNameUtf8StringViewWithWidth MakeUnconvertedView(const UTF8CHAR * Str,int32 Len)
```

AST · строки 2995–2998

```
2997 Возвращает { Str, Len, IsWide(Str, Len) }
```

<a id="sym-1203974"></a>

## MakeUnconvertedView

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3000 · function

```
FNameUtf8StringViewWithWidth MakeUnconvertedView(const UTF8CHAR * Str)
```

AST · строки 3000–3006

```
3002 Объявляет — FNameUtf8StringViewWithWidth View;
3003 Записывает в View.Str значение Str
3004 Записывает в View.Len значение GetLengthAndWidth(Str, View.bIsWide)
3005 Возвращает View
```

<a id="sym-1203975"></a>

## MakeUnconvertedView

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3008 · function

```
FWideStringViewWithWidth MakeUnconvertedView(const WIDECHAR * Str,int32 Len)
```

AST · строки 3008–3011

```
3010 Возвращает { Str, Len, IsWide(Str, Len) }
```

<a id="sym-1203976"></a>

## MakeUnconvertedView

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3013 · function

```
FWideStringViewWithWidth MakeUnconvertedView(const WIDECHAR * Str)
```

AST · строки 3013–3019

```
3015 Объявляет — FWideStringViewWithWidth View;
3016 Записывает в View.Str значение Str
3017 Записывает в View.Len значение GetLengthAndWidth(Str, View.bIsWide)
3018 Возвращает View
```

<a id="sym-1203977"></a>

## FNameHelper::MakeDetectNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3025 · function

```
FName FNameHelper::MakeDetectNumber(ViewType View,EFindName FindType)
```

AST · строки 3025–3034

```
3027 Если (View.Len == 0)
3029   Возвращает FName()
3032 Объявляет — uint32 InternalNumber = UE::Core::Private::ParseNumberFromName(View.Str, /* may be shortened */ View.Len);
3033 Возвращает MakeWithInternalNumber(View, FindType, InternalNumber)
```

<a id="sym-1203978"></a>

## FNameHelper::MakeWithInternalNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3036 · function

```
FName FNameHelper::MakeWithInternalNumber(FNameAnsiStringView View,EFindName FindType,int32 InternalNumber)
```

AST · строки 3036–3046

```
3040 Если (View.Len == 0)
3042   Возвращает FName()
3045 Возвращает MakeInternal(FNameStringView(View.Str, View.Len), FindType, InternalNumber)
```

<a id="sym-1203979"></a>

## FNameHelper::MakeWithInternalNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3048 · function

```
FName FNameHelper::MakeWithInternalNumber(FNameUtf8StringViewWithWidth View,EFindName FindType,int32 InternalNumber)
```

AST · строки 3048–3066

```
3052 Если (View.Len == 0)
3054   Возвращает FName()
3057 Если (!View.bIsWide)
3059   Возвращает MakeInternal(FNameStringView(reinterpret_cast<const ANSICHAR*>(View.Str), View.Len), FindType, InternalNumber)
3061 Иначе
3063   Объявляет — TStringConversion<FUTF8ToTCHAR_Convert, NAME_SIZE> WideName(View.Str, View.Len);
3064   Возвращает MakeInternal(FNameStringView(WideName.Get(), WideName.Length()), FindType, InternalNumber)
```

<a id="sym-1203980"></a>

## FNameHelper::MakeWithInternalNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3068 · function

```
FName FNameHelper::MakeWithInternalNumber(const FWideStringViewWithWidth View,EFindName FindType,int32 InternalNumber)
```

AST · строки 3068–3092

```
3072 Если (View.Len == 0)
3074   Возвращает FName()
3078 Если (!View.bIsWide)
3081   Объявляет — ANSICHAR AnsiName[NAME_SIZE];
3082   Цикл — for (int32 I = 0, Len = FMath::Min<int32>(View.Len, NAME_SIZE); I < Len; ++I)
3084     Записывает в AnsiName[I] значение View.Str[I]
3086   Возвращает MakeInternal(FNameStringView(AnsiName, View.Len), FindType, InternalNumber)
3088 Иначе
3090   Возвращает MakeInternal(FNameStringView(View.Str, View.Len), FindType, InternalNumber)
```

<a id="sym-1203981"></a>

## FNameHelper::MakeFromLoaded

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3094 · function

```
FName FNameHelper::MakeFromLoaded(const FNameEntrySerialized & LoadedEntry)
```

AST · строки 3094–3101

```
3096 Объявляет — FNameStringView View = LoadedEntry.bIsWide ? FNameStringView(LoadedEntry.WideName, FCStringWide::Strlen(LoadedEntry.WideName)) : FNameStringView(LoadedEntry.AnsiName, FCStringAnsi::Strlen(LoadedEntry.AnsiName));
3100 Возвращает MakeInternal(View, FNAME_Add, NAME_NO_NUMBER_INTERNAL)
```

<a id="sym-1203982"></a>

## FNameHelper::MakeWithInternalNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3103 · function

```
FName FNameHelper::MakeWithInternalNumber(FNameEntryIds BaseIds,EFindName FindType,int32 InternalNumber)
```

AST с фрагментами · строки 3103–3146

```
3105 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
3106   Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
3108     Вызывает checkName(FName::ResolveEntry(BaseIds.DisplayId)->ComparisonId == BaseIds.ComparisonId)
3113   Если (InternalNumber == NAME_NO_NUMBER_INTERNAL)
3115     Возвращает FinalConstruct(BaseIds)
3118   Объявляет — FNamePool& Pool = GetNamePool();
3119   Если (FindType == FNAME_Add)
3121     Объявляет — FNameEntryId DisplayId;
3122     Операция — UE_AUTORTFM_OPEN { DisplayId = Pool.StoreWithNumber(BaseIds, InternalNumber); }
3126     Возвращает FinalConstruct(FNameEntryIds{ ResolveComparisonId(DisplayId), DisplayId })
3128   Иначе
3130     Вызывает check(FindType == FNAME_Find)
3131     Объявляет — FNameEntryId DisplayId = Pool.FindWithNumber(BaseIds.DisplayId, InternalNumber);
3132     Если (DisplayId)
3134       Возвращает FinalConstruct(FNameEntryIds{ ResolveComparisonId(DisplayId), DisplayId })
3136     Иначе
3139       Возвращает FName()
3142   Ветка препроцессора — #else
3144     Возвращает FinalConstruct(BaseIds, InternalNumber)
```

<a id="sym-1203983"></a>

## FNameHelper::EqualsString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3149 · function

```
bool FNameHelper::EqualsString(FName Name,const CharType * Str,int32 Len)
```

AST · строки 3149–3192

```
3151 Вызывает check(Len >= 0)
3154 Если (Len == 0)
3156   Возвращает Name.IsNone()
3160 Если (Name.IsNone() & (Str[0] == '_'))
3162   Вызывает UE::Core::Private::ParseNumberFromName(Str, /* in-out */ Len)
3163   Возвращает Len == 0
3166 Объявляет — const FNameEntry* Entry = FName::ResolveEntry(Name.GetComparisonIndexInternal());
3168 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
3169   Объявляет — int32 Number = Entry->IsNumbered() ? Entry->GetNumber() : NAME_NO_NUMBER_INTERNAL;
3170   Записывает в Entry значение Entry->IsNumbered() ? FName::ResolveEntry(Entry->GetNumberedName().Id) : Entry
3171   Вызывает check(!Entry->IsNumbered())
3172   Ветка препроцессора — #else
3173     Объявляет — int32 Number = Name.GetNumber();
3177 Если (Number != NAME_NO_NUMBER_INTERNAL && Number != UE::Core::Private::ParseNumberFromName(Str, /* in-out */ Len))
3180   Возвращает false
3183 Если (Len != Entry->GetNameLength())
3185   Возвращает false
3188 Объявляет — FNameBuffer Temp;
3189 Возвращает Entry->IsWide() ? !FPlatformString::Strnicmp(Str, Entry->GetUnterminatedName(Temp.WideName), Len) : !FPlatformString::Strnicmp(Str, Entry->GetUnterminatedName(Temp.AnsiName), Len)
```

<a id="sym-1203984"></a>

## FNameHelper::MakeInternal

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3197 · function

```
FName FNameHelper::MakeInternal(FNameStringView View,EFindName FindType,int32 InternalNumber)
```

AST с фрагментами · строки 3197–3227

```
3199 Объявляет — FNameEntryIds Ids;
3200 Операция — UE_AUTORTFM_OPEN { Ids = FindOrStoreString(View, FindType); }
3204 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
3205   Если (FindType == FNAME_Find && !Ids.DisplayId)
3208     Если (View.IsNoneString())
3210       Возвращает MakeWithInternalNumber(Ids, FindType, InternalNumber)
3212     Иначе
3214       Возвращает FName()
3219 Ветка препроцессора — #if DO_CHECK
3220   Если (!FName::IsValidInternalNumber(InternalNumber))
3222     Вызывает FName::ReportInvalidInternalNumber(Ids.ComparisonId, InternalNumber)
3226 Возвращает MakeWithInternalNumber(Ids, FindType, InternalNumber)
```

<a id="sym-1203985"></a>

## FNameHelper::FinalConstruct

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3232 · function

```
FName FNameHelper::FinalConstruct(FNameEntryIds Ids)
```

AST · строки 3232–3246

```
3237 Объявляет — FName Out;
3238 Записывает в Out.ComparisonIndex значение Ids.ComparisonId
3239 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
3240   Записывает в Out.DisplayIndex значение Ids.DisplayId
3242 Ветка препроцессора — #if !UE_FNAME_OUTLINE_NUMBER
3243   Записывает в Out.Number значение InternalNumber
3245 Возвращает Out
```

<a id="sym-1203986"></a>

## FNameHelper::ResolveComparisonId

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3249 · function

```
FNameEntryId FNameHelper::ResolveComparisonId(FNameEntryId DisplayId)
```

AST · строки 3249–3255

```
3251 Если (DisplayId.IsNone())
3251   Возвращает FNameEntryId()
3253 Возвращает GetNamePool().Resolve(DisplayId).ComparisonId
```

<a id="sym-1203987"></a>

## FNameHelper::ResolveComparisonId

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3257 · function

```
FNameEntryId FNameHelper::ResolveComparisonId(FNameEntryId DisplayId)
```

AST · строки 3257–3260

```
3259 Возвращает DisplayId
```

<a id="sym-1203988"></a>

## FNameHelper::FindOrStoreString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3265 · function

```
FNameEntryIds FNameHelper::FindOrStoreString(FNameStringView View,EFindName FindType)
```

AST с фрагментами · строки 3265–3306

```
3267 Объявляет — FNameEntryIds Result{};
3269 Операция — UE_AUTORTFM_OPEN { if (View.Len >= NAME_SIZE) { // If we're doing a find, and the string is too long, then clearly we didn't find it if (FindType == FNAME_Find) { Result = FNameEntryIds{}; } else { checkf(false, TEXT("FName's %d max length exceeded. Got %d characters excluding null-terminator:\n%.*s"), NAME_SIZE - 1, View.Len, NAME_SIZE, View.IsAnsi() ? ANSI_TO_TCHAR(View.Ansi) : View.Wide) const ANSICHAR* ErrorString = "ERROR_NAME_SIZE_EXCEEDED"; Result = FindOrStoreString(FNameStringView(ErrorString, FCStringAnsi::Strlen(ErrorString), false), FNAME_Add); } } else { FNamePool& Pool = GetNamePool(); if (FindType == FNAME_Add) { FNameEntryId DisplayId = Pool.Store(View); Result = FNameEntryIds{ ResolveComparisonId(DisplayId), DisplayId }; } else { check(FindType == FNAME_Find); FNameEntryId DisplayId = Pool.Find(View); Result = FNameEntryIds{ ResolveComparisonId(DisplayId), DisplayId }; } } }
3305 Возвращает Result
```

<a id="sym-1203989"></a>

## FNameHelper::FindNumbered

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3309 · function

```
FName FNameHelper::FindNumbered(FNameEntryId InDisplayIndex,int32 InternalNumber)
```

AST · строки 3309–3322

```
3311 Объявляет — FNamePool& Pool = GetNamePool();
3312 Объявляет — FNameEntryId DisplayId = Pool.FindWithNumber(InDisplayIndex, InternalNumber);
3313 Если (DisplayId)
3315   Объявляет — FNameEntryId ComparisonId = ResolveComparisonId(DisplayId);
3316   Возвращает FinalConstruct(FNameEntryIds{ ComparisonId, DisplayId })
3318 Иначе
3320   Возвращает FName()
```

<a id="sym-1203990"></a>

## FName::GetComparisonIdFromDisplayId

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3328 · function

```
FNameEntryId FName::GetComparisonIdFromDisplayId(FNameEntryId DisplayId)
```

AST · строки 3328–3331

```
3330 Возвращает GetEntry(DisplayId)->ComparisonId
```

<a id="sym-1203991"></a>

## FName::GetComparisonIndex

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3335 · function

```
FNameEntryId FName::GetComparisonIndex() const
```

AST · строки 3335–3346

```
3337 Объявляет — const FNameEntry& Entry = GetNamePool().Resolve(ComparisonIndex);
3338 Если (Entry.Header.Len == 0)
3340   Возвращает Entry.GetNumberedName().Id
3342 Иначе
3344   Возвращает ComparisonIndex
```

<a id="sym-1203992"></a>

## FName::GetDisplayIndex

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3348 · function

```
FNameEntryId FName::GetDisplayIndex() const
```

AST · строки 3348–3363

```
3350 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
3351   Объявляет — const FNameEntry& Entry = GetNamePool().Resolve(DisplayIndex);
3352   Если (Entry.Header.Len == 0)
3354     Возвращает Entry.GetNumberedName().Id
3356   Иначе
3358     Возвращает DisplayIndex
3360   Ветка препроцессора — #else
3361     Возвращает GetComparisonIndex()
```

<a id="sym-1203993"></a>

## FName::FindNumberedName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3365 · function

```
FName FName::FindNumberedName(FNameEntryId DisplayId,int32 InInternalNumber)
```

AST · строки 3365–3368

```
3367 Возвращает FNameHelper::MakeWithInternalNumber(FNameEntryIds{FName::GetComparisonIdFromDisplayId(DisplayId), DisplayId}, FNAME_Find, InInternalNumber)
```

<a id="sym-1203994"></a>

## FName::GetNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3370 · function

```
int32 FName::GetNumber() const
```

AST · строки 3370–3383

```
3372 Объявляет — FNameEntryId Id = GetDisplayIndexInternal();
3374 Объявляет — const FNameEntry* Entry = ResolveEntry(Id);
3375 Если (Entry->Header.Len == 0)
3377   Возвращает Entry->GetNumberedName().Number
3379 Иначе
3381   Возвращает NAME_NO_NUMBER_INTERNAL
```

<a id="sym-1203995"></a>

## FName::SetNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3384 · function

```
void FName::SetNumber(int32 InInternalNumber)
```

AST · строки 3384–3388

```
3386 Объявляет — FName NewName = FNameHelper::MakeWithInternalNumber(FNameEntryIds{GetComparisonIndex(), GetDisplayIndex()}, FNAME_Add, InInternalNumber);
3387 Записывает в *this значение NewName
```

<a id="sym-1203996"></a>

## FName::ResolveEntry

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3392 · function

```
const FNameEntry * FName::ResolveEntry(FNameEntryId LookupId)
```

AST · строки 3392–3395

```
3394 Возвращает &GetNamePool().Resolve(LookupId)
```

<a id="sym-1203997"></a>

## FName::ResolveEntryRecursive

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3398 · function

```
const FNameEntry * FName::ResolveEntryRecursive(FNameEntryId LookupId)
```

AST с фрагментами · строки 3398–3411

```
3400 Объявляет — const FNameEntry* Entry = ResolveEntry(LookupId);
3401 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
3402   Если (Entry->Header.Len == 0)
3404     Возвращает ResolveEntry(Entry->GetNumberedName().Id)
3406   Фрагмент с неоднозначным синтаксисом — else
3409 Возвращает Entry
```

<a id="sym-1203998"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3414 · function

```
FName::FName(const WIDECHAR * Name)
```

AST · строки 3414–3416

```
3415 Инициализирует — : FName(FNameHelper::MakeDetectNumber(MakeUnconvertedView(Name), FNAME_Add))
3416 Пустое тело функции.
```

<a id="sym-1203999"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3418 · function

```
FName::FName(const ANSICHAR * Name)
```

AST · строки 3418–3420

```
3419 Инициализирует — : FName(FNameHelper::MakeDetectNumber(MakeUnconvertedView(Name), FNAME_Add))
3420 Пустое тело функции.
```

<a id="sym-1204000"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3422 · function

```
FName::FName(const UTF8CHAR * Name)
```

AST · строки 3422–3424

```
3423 Инициализирует — : FName(FNameHelper::MakeDetectNumber(MakeUnconvertedView(Name), FNAME_Add))
3424 Пустое тело функции.
```

