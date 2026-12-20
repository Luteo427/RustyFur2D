# Записи 988001–989000

[По модулям](README.md) · [Предыдущий том](symbols-0988.md) · [Следующий том](symbols-0990.md)

<a id="sym-988001"></a>

## TraceServices::FThreadProvider::SortThreads

Source/Developer/TraceServices/Private/Model/Threads.cpp, строка 118 · function

```
void TraceServices::FThreadProvider::SortThreads()
```

AST · строки 118–124

```
120 Вызывает Algo::SortBy(SortedThreads, [](const FThreadInfoInternal* In) -> const FThreadInfoInternal& { return *In; })
```

<a id="sym-988002"></a>

## TraceServices::FThreadProvider::SortThreads::__anon03234fa20102

Source/Developer/TraceServices/Private/Model/Threads.cpp, строка 121 · function

```
const FThreadInfoInternal & TraceServices::FThreadProvider::SortThreads::__anon03234fa20102(const FThreadInfoInternal* In)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — []
122 Возвращает *In
```

<a id="sym-988003"></a>

## TraceServices::FThreadProvider::GetGroupSortOrder

Source/Developer/TraceServices/Private/Model/Threads.cpp, строка 126 · function

```
uint32 TraceServices::FThreadProvider::GetGroupSortOrder(const TCHAR * GroupName)
```

AST · строки 126–172

```
128 Если (!GroupName)
130   Возвращает uint32(-1)
132 Иначе
132   Если (!FCString::Strcmp(GroupName, TEXT("Render")))
134     Возвращает 0
136   Иначе
136     Если (!FCString::Strcmp(GroupName, TEXT("AsyncLoading")))
138       Возвращает 1
140     Иначе
140       Если (!FCString::Strcmp(GroupName, TEXT("TaskGraphHigh")))
142         Возвращает 2
144       Иначе
144         Если (!FCString::Strcmp(GroupName, TEXT("TaskGraphNormal")))
146           Возвращает 3
148         Иначе
148           Если (!FCString::Strcmp(GroupName, TEXT("TaskGraphLow")))
150             Возвращает 4
152           Иначе
152             Если (!FCString::Strcmp(GroupName, TEXT("LargeThreadPool")))
154               Возвращает 5
156             Иначе
156               Если (!FCString::Strcmp(GroupName, TEXT("ThreadPool")))
158                 Возвращает 6
160               Иначе
160                 Если (!FCString::Strcmp(GroupName, TEXT("BackgroundThreadPool")))
162                   Возвращает 7
164                 Иначе
164                   Если (!FCString::Strcmp(GroupName, TEXT("IOThreadPool")))
166                     Возвращает 8
168                   Иначе
170                     Возвращает FCrc::Strihash_DEPRECATED(GroupName)
```

<a id="sym-988004"></a>

## TraceServices::FThreadProvider::GetPrioritySortOrder

Source/Developer/TraceServices/Private/Model/Threads.cpp, строка 174 · function

```
int32 TraceServices::FThreadProvider::GetPrioritySortOrder(EThreadPriority ThreadPriority)
```

AST · строки 174–195

```
176 Выбор ветви — switch (ThreadPriority)
178   Ветка TPri_TimeCritical
179     Возвращает 0
180   Ветка TPri_Highest
181     Возвращает 1
182   Ветка TPri_AboveNormal
183     Возвращает 2
184   Ветка TPri_Normal
185     Возвращает 3
186   Ветка TPri_SlightlyBelowNormal
187     Возвращает 4
188   Ветка TPri_BelowNormal
189     Возвращает 5
190   Ветка TPri_Lowest
191     Возвращает 6
192   Ветка default
193     Возвращает int32(ThreadPriority)
```

<a id="sym-988005"></a>

## TraceServices::FThreadProvider::FThreadInfoInternal::operator <

Source/Developer/TraceServices/Private/Model/Threads.cpp, строка 197 · function

```
bool TraceServices::FThreadProvider::FThreadInfoInternal::operator <(const FThreadInfoInternal & Other) const
```

Границы Ctags · строки 197–213

```
199 Если (PrioritySortOrder < 0 || Other.PrioritySortOrder < 0)
201   Возвращает PrioritySortOrder < Other.PrioritySortOrder
204 Если (GroupSortOrder == Other.GroupSortOrder)
206   Если (PrioritySortOrder == Other.PrioritySortOrder)
208     Возвращает FallbackSortOrder < Other.FallbackSortOrder
210   Возвращает PrioritySortOrder < Other.PrioritySortOrder
212 Возвращает GroupSortOrder < Other.GroupSortOrder
```

<a id="sym-988006"></a>

## TraceServices::GetThreadProviderName

Source/Developer/TraceServices/Private/Model/Threads.cpp, строка 215 · function

```
FName TraceServices::GetThreadProviderName()
```

AST · строки 215–219

```
217 Объявляет — static const FName Name("ThreadProvider");
218 Возвращает Name
```

<a id="sym-988007"></a>

## TraceServices::ReadThreadProvider

Source/Developer/TraceServices/Private/Model/Threads.cpp, строка 221 · function

```
const IThreadProvider & TraceServices::ReadThreadProvider(const IAnalysisSession & Session)
```

Границы Ctags · строки 221–224

```
223 Возвращает *Session.ReadProvider<IThreadProvider>(GetThreadProviderName())
```

<a id="sym-988008"></a>

## TraceServices::EditThreadProvider

Source/Developer/TraceServices/Private/Model/Threads.cpp, строка 226 · function

```
IEditableThreadProvider & TraceServices::EditThreadProvider(IAnalysisSession & Session)
```

Границы Ctags · строки 226–229

```
228 Возвращает *Session.EditProvider<IEditableThreadProvider>(GetThreadProviderName())
```

<a id="sym-988009"></a>

## TraceServices::FThreadProvider::FThreadProvider

Source/Developer/TraceServices/Private/Model/ThreadsPrivate.h, строка 19 · prototype

```
TraceServices::FThreadProvider::FThreadProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987993)

<a id="sym-988010"></a>

## TraceServices::FThreadProvider::~FThreadProvider

Source/Developer/TraceServices/Private/Model/ThreadsPrivate.h, строка 20 · prototype

```
TraceServices::FThreadProvider::~FThreadProvider()
```

[Разбор связанной реализации](symbols-0988.md#sym-987994)

<a id="sym-988011"></a>

## TraceServices::FThreadProvider::AddThread

Source/Developer/TraceServices/Private/Model/ThreadsPrivate.h, строка 23 · prototype

```
void TraceServices::FThreadProvider::AddThread(uint32 Id,const TCHAR * Name,EThreadPriority Priority)
```

[Разбор связанной реализации](symbols-0988.md#sym-987996)

Комментарий исходника

```
IEditableThreadProvider
```

<a id="sym-988012"></a>

## TraceServices::FThreadProvider::GetReadProvider

Source/Developer/TraceServices/Private/Model/ThreadsPrivate.h, строка 24 · function

```
const IThreadProvider * TraceServices::FThreadProvider::GetReadProvider() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 24–24

```
24 Возвращает this
```

<a id="sym-988013"></a>

## TraceServices::FThreadProvider::AddGameThread

Source/Developer/TraceServices/Private/Model/ThreadsPrivate.h, строка 26 · prototype

```
void TraceServices::FThreadProvider::AddGameThread(uint32 Id)
```

[Разбор связанной реализации](symbols-0988.md#sym-987995)

<a id="sym-988014"></a>

## TraceServices::FThreadProvider::SetThreadPriority

Source/Developer/TraceServices/Private/Model/ThreadsPrivate.h, строка 27 · prototype

```
void TraceServices::FThreadProvider::SetThreadPriority(uint32 Id,EThreadPriority Priority)
```

[Разбор связанной реализации](symbols-0988.md#sym-987997)

<a id="sym-988015"></a>

## TraceServices::FThreadProvider::SetThreadGroup

Source/Developer/TraceServices/Private/Model/ThreadsPrivate.h, строка 28 · prototype

```
void TraceServices::FThreadProvider::SetThreadGroup(uint32 Id,const TCHAR * GroupName)
```

[Разбор связанной реализации](symbols-0988.md#sym-987998)

<a id="sym-988016"></a>

## TraceServices::FThreadProvider::GetModCount

Source/Developer/TraceServices/Private/Model/ThreadsPrivate.h, строка 31 · function

```
uint64 TraceServices::FThreadProvider::GetModCount() const
```

AST · строки 31–31

```
31 Возвращает ModCount
```

<a id="sym-988017"></a>

## TraceServices::FThreadProvider::EnumerateThreads

Source/Developer/TraceServices/Private/Model/ThreadsPrivate.h, строка 32 · prototype

```
void TraceServices::FThreadProvider::EnumerateThreads(TFunctionRef<void (const FThreadInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987999)

<a id="sym-988018"></a>

## TraceServices::FThreadProvider::GetThreadName

Source/Developer/TraceServices/Private/Model/ThreadsPrivate.h, строка 33 · prototype

```
const TCHAR * TraceServices::FThreadProvider::GetThreadName(uint32 ThreadId) const
```

[Разбор связанной реализации](symbols-0988.md#sym-988000)

<a id="sym-988019"></a>

## TraceServices::FThreadProvider::FThreadInfoInternal::operator <

Source/Developer/TraceServices/Private/Model/ThreadsPrivate.h, строка 45 · prototype

```
bool TraceServices::FThreadProvider::FThreadInfoInternal::operator <(const FThreadInfoInternal & Other) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988005)

<a id="sym-988020"></a>

## TraceServices::FThreadProvider::SortThreads

Source/Developer/TraceServices/Private/Model/ThreadsPrivate.h, строка 48 · prototype

```
void TraceServices::FThreadProvider::SortThreads()
```

[Разбор связанной реализации](symbols-0989.md#sym-988001)

<a id="sym-988021"></a>

## TraceServices::FThreadProvider::GetPrioritySortOrder

Source/Developer/TraceServices/Private/Model/ThreadsPrivate.h, строка 49 · prototype

```
int32 TraceServices::FThreadProvider::GetPrioritySortOrder(EThreadPriority ThreadPriority)
```

[Разбор связанной реализации](symbols-0989.md#sym-988004)

<a id="sym-988022"></a>

## TraceServices::FThreadProvider::GetGroupSortOrder

Source/Developer/TraceServices/Private/Model/ThreadsPrivate.h, строка 50 · prototype

```
uint32 TraceServices::FThreadProvider::GetGroupSortOrder(const TCHAR * GroupName)
```

[Разбор связанной реализации](symbols-0989.md#sym-988003)

<a id="sym-988023"></a>

## TraceServices::FTimingProfilerProvider::FTimingProfilerProvider

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 23 · function

```
TraceServices::FTimingProfilerProvider::FTimingProfilerProvider(IAnalysisSession & InSession)
```

AST · строки 23–62

```
24 Инициализирует — : Session(InSession)
26 Цикл — for (uint32 Index = 0; Index < uint32(ETimingProfilerTimerType::Count); ++Index)
28   Записывает в bHasData[Index] значение false
32 Вызывает Timelines.Add(MakeShared<TimelineInternal>(Session.GetLinearAllocator()))
33 Вызывает Timelines.Add(MakeShared<TimelineInternal>(Session.GetLinearAllocator()))
36 Вызывает Timelines.Add(MakeShared<TimelineInternal>(Session.GetLinearAllocator()))
38 Вызывает AggregatedStatsTableLayout. AddColumn<const TCHAR*>([](const FTimingProfilerAggregatedStats& Row) { return Row.Timer->Name; }, TEXT("Name")). AddColumn(&FTimingProfilerAggregatedStats::InstanceCount, TEXT("Count")). AddColumn(&FTimingProfilerAggregatedStats::AverageInstanceCount, TEXT("C.Avg")). AddColumn(&FTimingProfilerAggregatedStats::TotalInclusiveTime, TEXT("Incl")). AddColumn(&FTimingProfilerAggregatedStats::MinInclusiveTime, TEXT("I.Min")). AddColumn(&FTimingProfilerAggregatedStats::MaxInclusiveTime, TEXT("I.Max")). AddColumn(&FTimingProfilerAggregatedStats::AverageInclusiveTime, TEXT("I.Avg")). AddColumn(&FTimingProfilerAggregatedStats::MedianInclusiveTime, TEXT("I.Med")). AddColumn(&FTimingProfilerAggregatedStats::TotalExclusiveTime, TEXT("Excl")). AddColumn(&FTimingProfilerAggregatedStats::MinExclusiveTime, TEXT("E.Min")). AddColumn(&FTimingProfilerAggregatedStats::MaxExclusiveTime, TEXT("E.Max")). AddColumn(&FTimingProfilerAggregatedStats::AverageExclusiveTime, TEXT("E.Avg")). AddColumn(&FTimingProfilerAggregatedStats::MedianExclusiveTime, TEXT("E.Med"))
58 Объявляет — FTimingProfilerTimer& Timer = Timers.AddDefaulted_GetRef();
59 Записывает в Timer.Id значение 0
60 Записывает в Timer.Name значение TEXT("<default>")
61 Записывает в Timer.Type значение ETimingProfilerTimerType::CpuScope
```

<a id="sym-988024"></a>

## TraceServices::FTimingProfilerProvider::FTimingProfilerProvider::__anonb9ef7ce20102

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 40 · function

```
TraceServices::FTimingProfilerProvider::FTimingProfilerProvider::__anonb9ef7ce20102(const FTimingProfilerAggregatedStats& Row)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — []
41 Возвращает Row.Timer->Name
```

<a id="sym-988025"></a>

## TraceServices::FTimingProfilerProvider::~FTimingProfilerProvider

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 64 · function

```
TraceServices::FTimingProfilerProvider::~FTimingProfilerProvider()
```

AST · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-988026"></a>

## TraceServices::FTimingProfilerProvider::HasCpuTiming

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 68 · function

```
bool TraceServices::FTimingProfilerProvider::HasCpuTiming() const
```

AST · строки 68–73

```
70 Вызывает Session.ReadAccessCheck()
72 Возвращает bHasData[uint32(ETimingProfilerTimerType::CpuScope)]
```

<a id="sym-988027"></a>

## TraceServices::FTimingProfilerProvider::HasGpuTiming

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 75 · function

```
bool TraceServices::FTimingProfilerProvider::HasGpuTiming() const
```

AST · строки 75–82

```
77 Вызывает Session.ReadAccessCheck()
79 Возвращает bHasData[uint32(ETimingProfilerTimerType::GpuScope)] || Timelines[GpuTimelineIndex]->GetEventCount() > 0 || Timelines[Gpu2TimelineIndex]->GetEventCount() > 0
```

<a id="sym-988028"></a>

## TraceServices::FTimingProfilerProvider::HasVerseTiming

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 84 · function

```
bool TraceServices::FTimingProfilerProvider::HasVerseTiming() const
```

AST · строки 84–90

```
86 Вызывает Session.ReadAccessCheck()
88 Возвращает bHasData[uint32(ETimingProfilerTimerType::VerseSampling)] || Timelines[VerseTimelineIndex]->GetEventCount() > 0
```

<a id="sym-988029"></a>

## TraceServices::FTimingProfilerProvider::ReadTimers

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 92 · function

```
void TraceServices::FTimingProfilerProvider::ReadTimers(TFunctionRef<void (const ITimingProfilerTimerReader &)> Callback) const
```

AST · строки 92–96

```
94 Вызывает Session.ReadAccessCheck()
95 Вызывает Callback(*this)
```

<a id="sym-988030"></a>

## TraceServices::FTimingProfilerProvider::GetTimerCount

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 98 · function

```
uint32 TraceServices::FTimingProfilerProvider::GetTimerCount() const
```

Возвращает результат Timers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает Timers.Num()
```

<a id="sym-988031"></a>

## TraceServices::FTimingProfilerProvider::GetTimer

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 103 · function

```
const FTimingProfilerTimer * TraceServices::FTimingProfilerProvider::GetTimer(uint32 TimerId) const
```

AST · строки 103–111

```
105 Если (int32(TimerId) < 0)
107   Записывает в TimerId значение ~TimerId
108   Записывает в TimerId значение Metadatas[TimerId].TimerId
110 Возвращает (TimerId < uint32(Timers.Num())) ? Timers.GetData() + TimerId : nullptr
```

<a id="sym-988032"></a>

## TraceServices::FTimingProfilerProvider::AddTimer

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 113 · function

```
uint32 TraceServices::FTimingProfilerProvider::AddTimer(ETimingProfilerTimerType TimerType)
```

AST · строки 113–124

```
115 Вызывает Session.WriteAccessCheck()
117 Вызывает check(uint32(TimerType) < uint32(ETimingProfilerTimerType::Count))
118 Записывает в bHasData[uint32(TimerType)] значение true
120 Объявляет — FTimingProfilerTimer& Timer = Timers.AddDefaulted_GetRef();
121 Записывает в Timer.Id значение Timers.Num() - 1
122 Записывает в Timer.Type значение TimerType
123 Возвращает Timer.Id
```

<a id="sym-988033"></a>

## TraceServices::FTimingProfilerProvider::AddTimer

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 126 · function

```
uint32 TraceServices::FTimingProfilerProvider::AddTimer(ETimingProfilerTimerType TimerType,FStringView TimerName)
```

AST · строки 126–138

```
128 Вызывает Session.WriteAccessCheck()
130 Вызывает check(uint32(TimerType) < uint32(ETimingProfilerTimerType::Count))
131 Записывает в bHasData[uint32(TimerType)] значение true
133 Объявляет — FTimingProfilerTimer& Timer = Timers.AddDefaulted_GetRef();
134 Записывает в Timer.Id значение Timers.Num() - 1
135 Записывает в Timer.Name значение Session.StoreString(TimerName)
136 Записывает в Timer.Type значение TimerType
137 Возвращает Timer.Id
```

<a id="sym-988034"></a>

## TraceServices::FTimingProfilerProvider::AddTimer

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 140 · function

```
uint32 TraceServices::FTimingProfilerProvider::AddTimer(ETimingProfilerTimerType TimerType,FStringView TimerName,const TCHAR * File,uint32 Line)
```

AST · строки 140–154

```
142 Вызывает Session.WriteAccessCheck()
144 Вызывает check(uint32(TimerType) < uint32(ETimingProfilerTimerType::Count))
145 Записывает в bHasData[uint32(TimerType)] значение true
147 Объявляет — FTimingProfilerTimer& Timer = Timers.AddDefaulted_GetRef();
148 Записывает в Timer.Id значение Timers.Num() - 1
149 Записывает в Timer.Name значение Session.StoreString(TimerName)
150 Записывает в Timer.File значение File ? Session.StoreString(File) : nullptr
151 Записывает в Timer.Line значение Line
152 Записывает в Timer.Type значение TimerType
153 Возвращает Timer.Id
```

<a id="sym-988035"></a>

## TraceServices::FTimingProfilerProvider::SetTimerName

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 156 · function

```
void TraceServices::FTimingProfilerProvider::SetTimerName(uint32 TimerId,FStringView Name)
```

AST · строки 156–174

```
158 Вызывает Session.WriteAccessCheck()
160 Если (ensure(TimerId < uint32(Timers.Num())))
162   Объявляет — FTimingProfilerTimer& Timer = Timers[TimerId];
164   Объявляет — const TCHAR* NewName = Session.StoreString(Name);
165   Ветка препроцессора — #if TIMING_PROFILER_DETECT_TIMER_CHANGES
166     Если (!ensure(Timer.Name == nullptr || Timer.Name == NewName || Timer.Name[0] == TEXT('<')))
168       Вызывает UE_LOGF(LogTraceServices, Warning, "[TimingProfiler] Name changed for timer %u: from \"%ls\" to \"%ls\" !!!", TimerId, Timer.Name, NewName)
172   Записывает в Timer.Name значение NewName
```

<a id="sym-988036"></a>

## TraceServices::FTimingProfilerProvider::SetTimerNameAndLocation

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 176 · function

```
void TraceServices::FTimingProfilerProvider::SetTimerNameAndLocation(uint32 TimerId,FStringView Name,const TCHAR * File,uint32 Line)
```

AST · строки 176–206

```
178 Вызывает Session.WriteAccessCheck()
180 Если (ensure(TimerId < uint32(Timers.Num())))
182   Объявляет — FTimingProfilerTimer& Timer = Timers[TimerId];
184   Объявляет — const TCHAR* NewName = Session.StoreString(Name);
185   Ветка препроцессора — #if TIMING_PROFILER_DETECT_TIMER_CHANGES
186     Если (!ensure(Timer.Name == nullptr || Timer.Name == NewName || Timer.Name[0] == TEXT('<')))
188       Вызывает UE_LOGF(LogTraceServices, Warning, "[TimingProfiler] Name changed for timer %u: from \"%ls\" to \"%ls\" !!!", TimerId, Timer.Name, NewName)
192   Записывает в Timer.Name значение NewName
194   Объявляет — const TCHAR* NewFile = File ? Session.StoreString(File) : nullptr;
195   Ветка препроцессора — #if TIMING_PROFILER_DETECT_TIMER_CHANGES
196     Если (!ensure(Timer.File == nullptr || Timer.File == NewFile))
198       Вызывает UE_LOGF(LogTraceServices, Warning, "[TimingProfiler] Location changed for timer %u (%ls): from \"%ls\" (%u) to \"%ls\" (%u) !!!", TimerId, Timer.Name, Timer.File, Timer.Line, NewFile, Line)
202   Записывает в Timer.File значение NewFile
204   Записывает в Timer.Line значение Line
```

<a id="sym-988037"></a>

## TraceServices::FTimingProfilerProvider::SetTimerLocation

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 208 · function

```
void TraceServices::FTimingProfilerProvider::SetTimerLocation(uint32 TimerId,const TCHAR * File,uint32 Line)
```

AST · строки 208–228

```
210 Вызывает Session.WriteAccessCheck()
212 Если (ensure(TimerId < uint32(Timers.Num())))
214   Объявляет — FTimingProfilerTimer& Timer = Timers[TimerId];
216   Объявляет — const TCHAR* NewFile = File ? Session.StoreString(File) : nullptr;
217   Ветка препроцессора — #if TIMING_PROFILER_DETECT_TIMER_CHANGES
218     Если (!ensure(Timer.File == nullptr || Timer.File == NewFile))
220       Вызывает UE_LOGF(LogTraceServices, Warning, "[TimingProfiler] Location changed for timer %u (%ls): from \"%ls\" (%u) to \"%ls\" (%u) !!!", TimerId, Timer.Name, Timer.File, Timer.Line, NewFile, Line)
224   Записывает в Timer.File значение NewFile
226   Записывает в Timer.Line значение Line
```

<a id="sym-988038"></a>

## TraceServices::FTimingProfilerProvider::SetMetadataSpec

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 230 · function

```
void TraceServices::FTimingProfilerProvider::SetMetadataSpec(uint32 TimerId,uint32 MetadataSpecId)
```

AST · строки 230–249

```
232 Вызывает Session.WriteAccessCheck()
234 Если (ensure(TimerId < uint32(Timers.Num())))
236   Объявляет — FTimingProfilerTimer& Timer = Timers[TimerId];
237   Ветка препроцессора — #if TIMING_PROFILER_DETECT_TIMER_CHANGES
238     Если (!ensure(Timer.MetadataSpecId == FMetadataSpec::InvalidMetadataSpecId || Timer.MetadataSpecId == MetadataSpecId))
241       Вызывает UE_LOGF(LogTraceServices, Warning, "Metadata changed for timer %u (%ls): from \"%ls\" (%d fields) to \"%ls\" (%d fields) !!!", TimerId, Timer.Name, MetadataSpecs[Timer.MetadataSpecId].Format, MetadataSpecs[Timer.MetadataSpecId].FieldNames.Num(), MetadataSpecs[MetadataSpecId].Format, MetadataSpecs[MetadataSpecId].FieldNames.Num())
247   Записывает в Timer.MetadataSpecId значение MetadataSpecId
```

<a id="sym-988039"></a>

## TraceServices::FTimingProfilerProvider::AddMetadata

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 251 · function

```
uint32 TraceServices::FTimingProfilerProvider::AddMetadata(uint32 OriginalTimerId,TArray<uint8> && Metadata)
```

AST · строки 251–259

```
253 Вызывает Session.WriteAccessCheck()
255 Объявляет — uint32 MetadataId = Metadatas.Num();
256 Вызывает Metadatas.Add({ MoveTemp(Metadata), OriginalTimerId })
258 Возвращает ~MetadataId
```

<a id="sym-988040"></a>

## TraceServices::FTimingProfilerProvider::GetOriginalTimerIdFromMetadata

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 261 · function

```
uint32 TraceServices::FTimingProfilerProvider::GetOriginalTimerIdFromMetadata(uint32 MetadataTimerId) const
```

AST · строки 261–280

```
263 Вызывает Session.ReadAccessCheck()
265 Если (int32(MetadataTimerId) >= 0)
267   Операция — TIMING_PROFILER_LOG_INVALID_METADATA_1
268   Возвращает MetadataTimerId
271 Записывает в MetadataTimerId значение ~MetadataTimerId
272 Если (MetadataTimerId >= uint32(Metadatas.Num()))
274   Операция — TIMING_PROFILER_LOG_INVALID_METADATA_2
275   Возвращает 0
278 Объявляет — const FMetadata& Metadata = Metadatas[MetadataTimerId];
279 Возвращает Metadata.TimerId
```

<a id="sym-988041"></a>

## TraceServices::FTimingProfilerProvider::GetMetadata

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 282 · function

```
TArrayView<const uint8> TraceServices::FTimingProfilerProvider::GetMetadata(uint32 MetadataTimerId) const
```

AST · строки 282–301

```
284 Вызывает Session.ReadAccessCheck()
286 Если (int32(MetadataTimerId) >= 0)
289   Возвращает TArrayView<const uint8>()
292 Записывает в MetadataTimerId значение ~MetadataTimerId
293 Если (MetadataTimerId >= uint32(Metadatas.Num()))
295   Операция — TIMING_PROFILER_LOG_INVALID_METADATA_2
296   Возвращает TArrayView<const uint8>()
299 Объявляет — const FMetadata& Metadata = Metadatas[MetadataTimerId];
300 Возвращает Metadata.Payload
```

<a id="sym-988042"></a>

## TraceServices::FTimingProfilerProvider::SetMetadata

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 303 · function

```
void TraceServices::FTimingProfilerProvider::SetMetadata(uint32 MetadataTimerId,TArray<uint8> && Metadata)
```

AST · строки 303–322

```
305 Вызывает Session.WriteAccessCheck()
307 Если (int32(MetadataTimerId) >= 0)
309   Операция — TIMING_PROFILER_LOG_INVALID_METADATA_1
310   Завершает вызов без значения
313 Записывает в MetadataTimerId значение ~MetadataTimerId
314 Если (MetadataTimerId >= uint32(Metadatas.Num()))
316   Операция — TIMING_PROFILER_LOG_INVALID_METADATA_2
317   Завершает вызов без значения
320 Объявляет — FMetadata& MetadataToReplace = Metadatas[MetadataTimerId];
321 Записывает в MetadataToReplace.Payload значение Metadata
```

<a id="sym-988043"></a>

## TraceServices::FTimingProfilerProvider::SetMetadata

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 324 · function

```
void TraceServices::FTimingProfilerProvider::SetMetadata(uint32 MetadataTimerId,TArray<uint8> && Metadata,uint32 NewTimerId)
```

AST · строки 324–344

```
326 Вызывает Session.WriteAccessCheck()
328 Если (int32(MetadataTimerId) >= 0)
330   Операция — TIMING_PROFILER_LOG_INVALID_METADATA_1
331   Завершает вызов без значения
334 Записывает в MetadataTimerId значение ~MetadataTimerId
335 Если (MetadataTimerId >= uint32(Metadatas.Num()))
337   Операция — TIMING_PROFILER_LOG_INVALID_METADATA_2
338   Завершает вызов без значения
341 Объявляет — FMetadata& MetadataToReplace = Metadatas[MetadataTimerId];
342 Записывает в MetadataToReplace.TimerId значение NewTimerId
343 Записывает в MetadataToReplace.Payload значение Metadata
```

<a id="sym-988044"></a>

## TraceServices::FTimingProfilerProvider::GetEditableMetadata

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 346 · function

```
TArrayView<uint8> TraceServices::FTimingProfilerProvider::GetEditableMetadata(uint32 MetadataTimerId)
```

AST · строки 346–365

```
348 Вызывает Session.WriteAccessCheck()
350 Если (int32(MetadataTimerId) >= 0)
352   Операция — TIMING_PROFILER_LOG_INVALID_METADATA_1
353   Возвращает TArrayView<uint8>()
356 Записывает в MetadataTimerId значение ~MetadataTimerId
357 Если (MetadataTimerId >= uint32(Metadatas.Num()))
359   Операция — TIMING_PROFILER_LOG_INVALID_METADATA_2
360   Возвращает TArrayView<uint8>()
363 Объявляет — FMetadata& Metadata = Metadatas[MetadataTimerId];
364 Возвращает Metadata.Payload
```

<a id="sym-988045"></a>

## TraceServices::FTimingProfilerProvider::AddMetadataSpec

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 367 · function

```
uint32 TraceServices::FTimingProfilerProvider::AddMetadataSpec(FMetadataSpec && Metadata)
```

AST · строки 367–416

```
369 Вызывает Session.WriteAccessCheck()
371 Объявляет — uint32 Hash = PointerHash(Metadata.Format);
372 Перебор — for (const TCHAR* Field : Metadata.FieldNames)
374   Обновляет Hash операцией ^= с PointerHash(Field)
377 Объявляет — TArray<uint32> FoundMetadataSpecIds;
378 Вызывает MetadataSpecMap.MultiFind(Hash, FoundMetadataSpecIds)
379 Если (FoundMetadataSpecIds.Num() > 0)
381   Перебор — for (uint32 FoundMetadataSpecId : FoundMetadataSpecIds)
383     Вызывает check(FoundMetadataSpecId < uint32(MetadataSpecs.Num()))
384     Объявляет — const FMetadataSpec& FoundMetadataSpec = MetadataSpecs[FoundMetadataSpecId];
385     Если (Metadata.Format == FoundMetadataSpec.Format)
388       Объявляет — const int32 NumFields = Metadata.FieldNames.Num();
389       Если (NumFields == FoundMetadataSpec.FieldNames.Num())
391         Объявляет — bool bSame = true;
392         Цикл — for (int32 FieldIndex = 0; FieldIndex < NumFields; ++FieldIndex)
394           Если (Metadata.FieldNames[FieldIndex] == FoundMetadataSpec.FieldNames[FieldIndex])
397             Переходит к следующей итерации — continue;
399           Записывает в bSame значение false
400           Выходит из ближайшего цикла или switch — break;
402         Если (bSame)
404           Возвращает FoundMetadataSpecId
411 Объявляет — uint32 MetadataSpecId = MetadataSpecs.Num();
412 Вызывает MetadataSpecs.Add(MoveTemp(Metadata))
413 Вызывает MetadataSpecMap.Add(Hash, MetadataSpecId)
415 Возвращает MetadataSpecId
```

<a id="sym-988046"></a>

## TraceServices::FTimingProfilerProvider::GetMetadataSpec

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 418 · function

```
const FMetadataSpec * TraceServices::FTimingProfilerProvider::GetMetadataSpec(uint32 MetadataSpecId) const
```

AST · строки 418–429

```
420 Вызывает Session.ReadAccessCheck()
422 Если (MetadataSpecId >= (uint32)MetadataSpecs.Num())
424   Операция — TIMING_PROFILER_LOG_INVALID_METADATA_SPEC
425   Возвращает nullptr
428 Возвращает &MetadataSpecs[MetadataSpecId]
```

<a id="sym-988047"></a>

## TraceServices::FTimingProfilerProvider::MakeTimerDisplayName

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 431 · function

```
void TraceServices::FTimingProfilerProvider::MakeTimerDisplayName(const FTimingProfilerTimer & InTimer,TStringBuilder<1024> & InOutDisplayName) const
```

AST · строки 431–454

```
433 Вызывает Session.ReadAccessCheck()
435 Если (InTimer.Name)
437   Вызывает InOutDisplayName.Append(InTimer.Name)
440 Если (InTimer.HasValidMetadataSpecId())
442   Объявляет — const TraceServices::FMetadataSpec* Spec = GetMetadataSpec(InTimer.MetadataSpecId);
443   Если (Spec && Spec->Format)
445     Объявляет — TStringView Format = Spec->Format;
446     Вызывает Format.TrimStartInline()
447     Если (!Format.StartsWith(TEXT("- ")) && !Format.StartsWith(TEXT("= ")))
449       Вызывает InOutDisplayName.Append(TEXT(" - "))
451     Вызывает InOutDisplayName.Append(Format)
```

<a id="sym-988048"></a>

## TraceServices::FTimingProfilerProvider::GetCpuThreadEditableTimeline

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 456 · function

```
IEditableTimeline<FTimingProfilerEvent> & TraceServices::FTimingProfilerProvider::GetCpuThreadEditableTimeline(uint32 ThreadId)
```

Границы Ctags · строки 456–474

```
458 Вызывает Session.WriteAccessCheck()
460 Объявляет — const uint32* FoundTimelineIndex = CpuThreadTimelineIndexMap.Find(ThreadId);
461 Если (!FoundTimelineIndex)
463   Объявляет — TSharedRef<TimelineInternal> Timeline = MakeShared<TimelineInternal>(Session.GetLinearAllocator());
464   Объявляет — uint32 TimelineIndex = Timelines.Num();
465   Вызывает CpuThreadTimelineIndexMap.Add(ThreadId, TimelineIndex)
466   Вызывает Timelines.Add(Timeline)
467   Записывает в bHasData[uint32(ETimingProfilerTimerType::CpuScope)] значение true
468   Возвращает Timeline.Get()
470 Иначе
472   Возвращает Timelines[*FoundTimelineIndex].Get()
```

<a id="sym-988049"></a>

## TraceServices::FTimingProfilerProvider::EditGpuTimeline

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 476 · function

```
FTimingProfilerProvider::TimelineInternal & TraceServices::FTimingProfilerProvider::EditGpuTimeline()
```

Границы Ctags · строки 476–482

```
478 Вызывает Session.WriteAccessCheck()
480 Записывает в bHasData[uint32(ETimingProfilerTimerType::GpuScope)] значение true
481 Возвращает Timelines[GpuTimelineIndex].Get()
```

<a id="sym-988050"></a>

## TraceServices::FTimingProfilerProvider::EditGpu2Timeline

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 484 · function

```
FTimingProfilerProvider::TimelineInternal & TraceServices::FTimingProfilerProvider::EditGpu2Timeline()
```

Границы Ctags · строки 484–490

```
486 Вызывает Session.WriteAccessCheck()
488 Записывает в bHasData[uint32(ETimingProfilerTimerType::GpuScope)] значение true
489 Возвращает Timelines[Gpu2TimelineIndex].Get()
```

<a id="sym-988051"></a>

## TraceServices::FTimingProfilerProvider::AddGpuQueue

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 492 · function

```
void TraceServices::FTimingProfilerProvider::AddGpuQueue(uint32 QueueId,uint8 GPU,uint8 Index,uint8 Type,const TCHAR * Name)
```

AST · строки 492–520

```
494 Вызывает Session.WriteAccessCheck()
496 Объявляет — const uint32* FoundQueueIndex = GpuQueueIdToQueueIndexMap.Find(QueueId);
497 Если (!FoundQueueIndex)
499   Вызывает GpuQueueIdToQueueIndexMap.Add(QueueId, (uint32)GpuQueues.Num())
501   Вызывает GpuQueueData.AddDefaulted()
502   Объявляет — FGpuQueueInfo& GpuQueue = GpuQueues.AddDefaulted_GetRef();
504   Записывает в GpuQueue.Id значение QueueId
505   Записывает в GpuQueue.GPU значение GPU
506   Записывает в GpuQueue.Index значение Index
507   Записывает в GpuQueue.Type значение Type
508   Записывает в GpuQueue.Name значение Name
510   Записывает в GpuQueue.TimelineIndex значение Timelines.Num()
511   Объявляет — TSharedRef<TimelineInternal> Timeline = MakeShared<TimelineInternal>(Session.GetLinearAllocator());
512   Вызывает Timelines.Add(Timeline)
514   Записывает в GpuQueue.WorkTimelineIndex значение Timelines.Num()
515   Объявляет — TSharedRef<TimelineInternal> WorkTimeline = MakeShared<TimelineInternal>(Session.GetLinearAllocator());
516   Вызывает Timelines.Add(WorkTimeline)
518   Записывает в bHasData[uint32(ETimingProfilerTimerType::GpuScope)] значение true
```

<a id="sym-988052"></a>

## TraceServices::FTimingProfilerProvider::AddGpuSignalFence

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 522 · function

```
void TraceServices::FTimingProfilerProvider::AddGpuSignalFence(uint32 QueueId,const FGpuSignalFence & Fence)
```

AST · строки 522–540

```
524 Вызывает Session.WriteAccessCheck()
526 Объявляет — const uint32* FoundQueueIndex = GpuQueueIdToQueueIndexMap.Find(QueueId);
527 Если (FoundQueueIndex)
529   Вызывает check(*FoundQueueIndex < (uint32)GpuQueueData.Num())
531   Объявляет — FGpuQueueData& Data = GpuQueueData[*FoundQueueIndex];
533   Если (Data.SignalFenceArray.Num())
535     Вызывает ensure(Fence.Timestamp >= Data.SignalFenceArray.Last().Timestamp)
538   Вызывает Data.SignalFenceArray.Add(Fence)
```

<a id="sym-988053"></a>

## TraceServices::FTimingProfilerProvider::AddGpuWaitFence

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 542 · function

```
void TraceServices::FTimingProfilerProvider::AddGpuWaitFence(uint32 QueueId,const FGpuWaitFence & Fence)
```

AST · строки 542–560

```
544 Вызывает Session.WriteAccessCheck()
546 Объявляет — const uint32* FoundQueueIndex = GpuQueueIdToQueueIndexMap.Find(QueueId);
547 Если (FoundQueueIndex)
549   Вызывает check(*FoundQueueIndex < (uint32)GpuQueueData.Num())
551   Объявляет — FGpuQueueData& Data = GpuQueueData[*FoundQueueIndex];
553   Если (Data.WaitFenceArray.Num())
555     Вызывает ensure(Fence.Timestamp >= Data.WaitFenceArray.Last().Timestamp)
558   Вызывает Data.WaitFenceArray.Add(Fence)
```

<a id="sym-988054"></a>

## TraceServices::FTimingProfilerProvider::EnumerateGpuSignalFences

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 562 · function

```
void TraceServices::FTimingProfilerProvider::EnumerateGpuSignalFences(uint32 QueueId,double StartTime,double EndTime,EnumerateGpuSignalFencesCallback Callback) const
```

AST · строки 562–585

```
564 Вызывает Session.ReadAccessCheck()
566 Объявляет — const uint32* FoundQueueIndex = GpuQueueIdToQueueIndexMap.Find(QueueId);
567 Если (FoundQueueIndex == nullptr)
569   Завершает вызов без значения
572 Объявляет — const FGpuQueueData& Data = GpuQueueData[*FoundQueueIndex];
573 Объявляет — const TArray<FGpuSignalFence>& Array = Data.SignalFenceArray;
575 Объявляет — int32 StartIndex = Algo::LowerBoundBy(Array, StartTime, [](const FGpuSignalFence& Fence) { return Fence.Timestamp; });
578 Цикл — for (int32 Index = StartIndex; Index < Array.Num() && Array[Index].Timestamp <= EndTime; ++Index)
580   Если (Callback(Array[Index]) == EEnumerateResult::Stop)
582     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-988055"></a>

## TraceServices::FTimingProfilerProvider::EnumerateGpuSignalFences::__anonb9ef7ce20202

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 576 · function

```
TraceServices::FTimingProfilerProvider::EnumerateGpuSignalFences::__anonb9ef7ce20202(const FGpuSignalFence& Fence)
```

Лямбда AST · строки 576–576

```
576 Захват лямбды — []
576 Возвращает Fence.Timestamp
```

<a id="sym-988056"></a>

## TraceServices::FTimingProfilerProvider::EnumerateGpuWaitFences

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 587 · function

```
void TraceServices::FTimingProfilerProvider::EnumerateGpuWaitFences(uint32 QueueId,double StartTime,double EndTime,EnumerateGpuWaitFencesCallback Callback) const
```

AST · строки 587–610

```
589 Вызывает Session.ReadAccessCheck()
591 Объявляет — const uint32* FoundQueueIndex = GpuQueueIdToQueueIndexMap.Find(QueueId);
592 Если (FoundQueueIndex == nullptr)
594   Завершает вызов без значения
597 Объявляет — const FGpuQueueData& Data = GpuQueueData[*FoundQueueIndex];
598 Объявляет — const TArray<FGpuWaitFence>& Array = Data.WaitFenceArray;
600 Объявляет — int32 StartIndex = Algo::LowerBoundBy(Array, StartTime, [](const FGpuWaitFence& Fence) { return Fence.Timestamp; });
603 Цикл — for (int32 Index = StartIndex; Index < Array.Num() && Array[Index].Timestamp <= EndTime; ++Index)
605   Если (Callback(Array[Index]) == EEnumerateResult::Stop)
607     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-988057"></a>

## TraceServices::FTimingProfilerProvider::EnumerateGpuWaitFences::__anonb9ef7ce20302

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 601 · function

```
TraceServices::FTimingProfilerProvider::EnumerateGpuWaitFences::__anonb9ef7ce20302(const FGpuWaitFence& Fence)
```

Лямбда AST · строки 601–601

```
601 Захват лямбды — []
601 Возвращает Fence.Timestamp
```

<a id="sym-988058"></a>

## TraceServices::FTimingProfilerProvider::EnumerateGpuFences

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 612 · function

```
void TraceServices::FTimingProfilerProvider::EnumerateGpuFences(uint32 QueueId,double StartTime,double EndTime,EnumerateGpuFencesCallback Callback) const
```

AST · строки 612–683

```
614 Вызывает Session.ReadAccessCheck()
616 Объявляет — const uint32* FoundQueueIndex = GpuQueueIdToQueueIndexMap.Find(QueueId);
617 Если (FoundQueueIndex == nullptr)
619   Завершает вызов без значения
622 Объявляет — const FGpuQueueData& Data = GpuQueueData[*FoundQueueIndex];
623 Объявляет — const TArray<FGpuSignalFence>& SignalArray = Data.SignalFenceArray;
624 Объявляет — const TArray<FGpuWaitFence>& WaitArray = Data.WaitFenceArray;
626 Объявляет — int32 SignalFenceIndex = Algo::LowerBoundBy(SignalArray, StartTime, [](const FGpuSignalFence& Fence) { return Fence.Timestamp; });
629 Объявляет — int32 WaitFenceIndex = Algo::LowerBoundBy(WaitArray, StartTime, [](const FGpuWaitFence& Fence) { return Fence.Timestamp; });
632 Объявляет — FGpuFenceWrapper Wrapper;
634 Цикл с условием — while (true)
636   Объявляет — const FGpuSignalFence* SignalFence = nullptr;
637   Объявляет — const FGpuWaitFence* WaitFence = nullptr;
639   Если (SignalFenceIndex < SignalArray.Num() && SignalArray[SignalFenceIndex].Timestamp <= EndTime)
641     Записывает в SignalFence значение &SignalArray[SignalFenceIndex]
644   Если (WaitFenceIndex < WaitArray.Num() && WaitArray[WaitFenceIndex].Timestamp <= EndTime)
646     Записывает в WaitFence значение &WaitArray[WaitFenceIndex]
649   Если (SignalFence && WaitFence)
651     Если (SignalFence->Timestamp <= WaitFence->Timestamp)
653       Записывает в Wrapper.FenceType значение EGpuFenceType::SignalFence
654       Вызывает Wrapper.Fence.Set<const FGpuSignalFence*>(SignalFence)
655       Операция — ++SignalFenceIndex
657     Иначе
659       Записывает в Wrapper.FenceType значение EGpuFenceType::WaitFence
660       Вызывает Wrapper.Fence.Set<const FGpuWaitFence*>(WaitFence)
661       Операция — ++WaitFenceIndex
664   Иначе
664     Если (SignalFence)
666       Записывает в Wrapper.FenceType значение EGpuFenceType::SignalFence
667       Вызывает Wrapper.Fence.Set<const FGpuSignalFence*>(SignalFence)
668       Операция — ++SignalFenceIndex
670     Иначе
670       Если (WaitFence)
672         Записывает в Wrapper.FenceType значение EGpuFenceType::WaitFence
673         Вызывает Wrapper.Fence.Set<const FGpuWaitFence*>(WaitFence)
674         Операция — ++WaitFenceIndex
676       Иначе
678         Выходит из ближайшего цикла или switch — break;
681   Вызывает Callback(Wrapper)
```

<a id="sym-988059"></a>

## TraceServices::FTimingProfilerProvider::EnumerateGpuFences::__anonb9ef7ce20402

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 627 · function

```
TraceServices::FTimingProfilerProvider::EnumerateGpuFences::__anonb9ef7ce20402(const FGpuSignalFence& Fence)
```

Лямбда AST · строки 627–627

```
627 Захват лямбды — []
627 Возвращает Fence.Timestamp
```

<a id="sym-988060"></a>

## TraceServices::FTimingProfilerProvider::EnumerateGpuFences::__anonb9ef7ce20502

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 630 · function

```
TraceServices::FTimingProfilerProvider::EnumerateGpuFences::__anonb9ef7ce20502(const FGpuWaitFence& Fence)
```

Лямбда AST · строки 630–630

```
630 Захват лямбды — []
630 Возвращает Fence.Timestamp
```

<a id="sym-988061"></a>

## TraceServices::FTimingProfilerProvider::EnumerateResolvedGpuFences

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 685 · function

```
void TraceServices::FTimingProfilerProvider::EnumerateResolvedGpuFences(uint32 QueueId,double StartTime,double EndTime,EnumerateResolvedGpuFencesCallback Callback) const
```

AST · строки 685–767

```
687 Вызывает Session.ReadAccessCheck()
689 Объявляет — const uint32* FoundQueueIndex = GpuQueueIdToQueueIndexMap.Find(QueueId);
690 Если (FoundQueueIndex == nullptr)
692   Завершает вызов без значения
695 Объявляет — const FGpuQueueData& QueueData = GpuQueueData[*FoundQueueIndex];
696 Объявляет — const TArray<FGpuSignalFence>& SignalFenceArray = QueueData.SignalFenceArray;
698 Объявляет — int32 SignalFenceIndex = Algo::LowerBoundBy(SignalFenceArray, StartTime, [](const FGpuSignalFence& Fence) { return Fence.Timestamp; });
701 Цикл с условием — while (SignalFenceIndex < SignalFenceArray.Num() && SignalFenceArray[SignalFenceIndex].Timestamp <= EndTime)
703   Объявляет — const FGpuSignalFence& SignalFence = SignalFenceArray[SignalFenceIndex];
704   Объявляет — uint64 PrevSignalFenceValue = 0;
705   Если (SignalFenceIndex > 0)
707     Записывает в PrevSignalFenceValue значение SignalFenceArray[SignalFenceIndex - 1].Value
710   Цикл — for (uint32 QueueIndex = 0; QueueIndex < (uint32) GpuQueueData.Num(); ++QueueIndex)
712     Если (QueueIndex == *FoundQueueIndex)
714       Переходит к следующей итерации — continue;
717     Объявляет — const FGpuQueueData& TargetQueueData = GpuQueueData[QueueIndex];
718     Объявляет — const TArray<FGpuWaitFence>& TargetQueueArray = TargetQueueData.WaitFenceArray;
720     Объявляет — int32 TargetIndex = Algo::LowerBoundBy(TargetQueueArray, PrevSignalFenceValue, [](const FGpuWaitFence& Fence) { return Fence.Value; });
723     Цикл с условием — while (TargetIndex < TargetQueueArray.Num() && TargetQueueArray[TargetIndex].QueueToWaitForId == QueueId && TargetQueueArray[TargetIndex].Value <= SignalFence.Value)
727       Если (((TargetQueueArray[TargetIndex].Value > PrevSignalFenceValue) || SignalFence.Value == 0))
729         Объявляет — uint32 WaitFenceQueueId = GpuQueues[QueueIndex].Id;
730         Вызывает Callback(QueueId, SignalFence, WaitFenceQueueId, TargetQueueArray[TargetIndex])
732       Операция — ++TargetIndex
735   Операция — ++SignalFenceIndex
738 Объявляет — const TArray<FGpuWaitFence>& WaitFenceArray = QueueData.WaitFenceArray;
740 Объявляет — int32 WaitFenceIndex = Algo::LowerBoundBy(WaitFenceArray, StartTime, [](const FGpuWaitFence& Fence) { return Fence.Timestamp; });
743 Цикл с условием — while (WaitFenceIndex < WaitFenceArray.Num() && WaitFenceArray[WaitFenceIndex].Timestamp <= EndTime)
745   Объявляет — const FGpuWaitFence& WaitFence = WaitFenceArray[WaitFenceIndex];
747   Объявляет — const uint32* SignalQueueIndex = GpuQueueIdToQueueIndexMap.Find(WaitFence.QueueToWaitForId);
748   Если (SignalQueueIndex == nullptr)
750     Переходит к следующей итерации — continue;
753   Объявляет — const FGpuQueueData& SignalQueueData = GpuQueueData[*SignalQueueIndex];
755   Объявляет — const TArray<FGpuSignalFence>& TargetQueueArray = SignalQueueData.SignalFenceArray;
757   Объявляет — int32 TargetIndex = Algo::LowerBoundBy(TargetQueueArray, WaitFence.Value, [](const FGpuSignalFence& Fence) { return Fence.Value; });
760   Если (TargetIndex < TargetQueueArray.Num())
762     Вызывает Callback(WaitFence.QueueToWaitForId, TargetQueueArray[TargetIndex], QueueId, WaitFence)
765   Операция — ++WaitFenceIndex
```

<a id="sym-988062"></a>

## TraceServices::FTimingProfilerProvider::EnumerateResolvedGpuFences::__anonb9ef7ce20602

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 699 · function

```
TraceServices::FTimingProfilerProvider::EnumerateResolvedGpuFences::__anonb9ef7ce20602(const FGpuSignalFence& Fence)
```

Лямбда AST · строки 699–699

```
699 Захват лямбды — []
699 Возвращает Fence.Timestamp
```

<a id="sym-988063"></a>

## TraceServices::FTimingProfilerProvider::EnumerateResolvedGpuFences::__anonb9ef7ce20702

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 721 · function

```
TraceServices::FTimingProfilerProvider::EnumerateResolvedGpuFences::__anonb9ef7ce20702(const FGpuWaitFence& Fence)
```

Лямбда AST · строки 721–721

```
721 Захват лямбды — []
721 Возвращает Fence.Value
```

<a id="sym-988064"></a>

## TraceServices::FTimingProfilerProvider::EnumerateResolvedGpuFences::__anonb9ef7ce20802

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 741 · function

```
TraceServices::FTimingProfilerProvider::EnumerateResolvedGpuFences::__anonb9ef7ce20802(const FGpuWaitFence& Fence)
```

Лямбда AST · строки 741–741

```
741 Захват лямбды — []
741 Возвращает Fence.Timestamp
```

<a id="sym-988065"></a>

## TraceServices::FTimingProfilerProvider::EnumerateResolvedGpuFences::__anonb9ef7ce20902

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 758 · function

```
TraceServices::FTimingProfilerProvider::EnumerateResolvedGpuFences::__anonb9ef7ce20902(const FGpuSignalFence& Fence)
```

Лямбда AST · строки 758–758

```
758 Захват лямбды — []
758 Возвращает Fence.Value
```

<a id="sym-988066"></a>

## TraceServices::FTimingProfilerProvider::GetGpuQueueEditableTimeline

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 769 · function

```
IEditableTimeline<FTimingProfilerEvent> * TraceServices::FTimingProfilerProvider::GetGpuQueueEditableTimeline(uint32 QueueId)
```

AST · строки 769–783

```
771 Вызывает Session.WriteAccessCheck()
773 Объявляет — const uint32* FoundQueueIndex = GpuQueueIdToQueueIndexMap.Find(QueueId);
774 Если (FoundQueueIndex)
776   Вызывает check(*FoundQueueIndex < (uint32)GpuQueues.Num())
777   Объявляет — uint32 TimelineIndex = GpuQueues[*FoundQueueIndex].TimelineIndex;
778   Вызывает check(TimelineIndex < (uint32)Timelines.Num())
779   Возвращает &Timelines[TimelineIndex].Get()
782 Возвращает nullptr
```

<a id="sym-988067"></a>

## TraceServices::FTimingProfilerProvider::GetGpuQueueWorkEditableTimeline

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 785 · function

```
IEditableTimeline<FTimingProfilerEvent> * TraceServices::FTimingProfilerProvider::GetGpuQueueWorkEditableTimeline(uint32 QueueId)
```

AST · строки 785–799

```
787 Вызывает Session.WriteAccessCheck()
789 Объявляет — const uint32* FoundQueueIndex = GpuQueueIdToQueueIndexMap.Find(QueueId);
790 Если (FoundQueueIndex)
792   Вызывает check(*FoundQueueIndex < (uint32)GpuQueues.Num())
793   Объявляет — uint32 TimelineIndex = GpuQueues[*FoundQueueIndex].WorkTimelineIndex;
794   Вызывает check(TimelineIndex < (uint32)Timelines.Num())
795   Возвращает &Timelines[TimelineIndex].Get()
798 Возвращает nullptr
```

<a id="sym-988068"></a>

## TraceServices::FTimingProfilerProvider::GetCpuThreadTimelineIndex

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 801 · function

```
bool TraceServices::FTimingProfilerProvider::GetCpuThreadTimelineIndex(uint32 ThreadId,uint32 & OutTimelineIndex) const
```

AST · строки 801–812

```
803 Вызывает Session.ReadAccessCheck()
805 Объявляет — const uint32* FoundTimelineIndex = CpuThreadTimelineIndexMap.Find(ThreadId);
806 Если (FoundTimelineIndex)
808   Записывает в OutTimelineIndex значение *FoundTimelineIndex
809   Возвращает true
811 Возвращает false
```

<a id="sym-988069"></a>

## TraceServices::FTimingProfilerProvider::GetGpuTimelineIndex

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 814 · function

```
bool TraceServices::FTimingProfilerProvider::GetGpuTimelineIndex(uint32 & OutTimelineIndex) const
```

AST · строки 814–820

```
816 Вызывает Session.ReadAccessCheck()
818 Записывает в OutTimelineIndex значение GpuTimelineIndex
819 Возвращает true
```

<a id="sym-988070"></a>

## TraceServices::FTimingProfilerProvider::GetGpu2TimelineIndex

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 822 · function

```
bool TraceServices::FTimingProfilerProvider::GetGpu2TimelineIndex(uint32 & OutTimelineIndex) const
```

AST · строки 822–828

```
824 Вызывает Session.ReadAccessCheck()
826 Записывает в OutTimelineIndex значение Gpu2TimelineIndex
827 Возвращает true
```

<a id="sym-988071"></a>

## TraceServices::FTimingProfilerProvider::EnumerateGpuQueues

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 830 · function

```
void TraceServices::FTimingProfilerProvider::EnumerateGpuQueues(TFunctionRef<void (const FGpuQueueInfo &)> Callback) const
```

AST · строки 830–838

```
832 Вызывает Session.ReadAccessCheck()
834 Перебор — for (const FGpuQueueInfo& GpuQueue : GpuQueues)
836   Вызывает Callback(GpuQueue)
```

<a id="sym-988072"></a>

## TraceServices::FTimingProfilerProvider::GetGpuQueueTimelineIndex

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 840 · function

```
bool TraceServices::FTimingProfilerProvider::GetGpuQueueTimelineIndex(uint32 QueueId,uint32 & OutTimelineIndex) const
```

AST · строки 840–851

```
842 Вызывает Session.ReadAccessCheck()
844 Объявляет — const uint32* Index = GpuQueueIdToQueueIndexMap.Find(QueueId);
845 Если (Index)
847   Записывает в OutTimelineIndex значение GpuQueues[*Index].TimelineIndex
848   Возвращает true
850 Возвращает false
```

<a id="sym-988073"></a>

## TraceServices::FTimingProfilerProvider::GetVerseTimelineIndex

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 853 · function

```
bool TraceServices::FTimingProfilerProvider::GetVerseTimelineIndex(uint32 & OutTimelineIndex) const
```

AST · строки 853–859

```
855 Вызывает Session.ReadAccessCheck()
857 Записывает в OutTimelineIndex значение VerseTimelineIndex
858 Возвращает true
```

<a id="sym-988074"></a>

## TraceServices::FTimingProfilerProvider::GetVerseEditableTimeline

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 861 · function

```
IEditableTimeline<FTimingProfilerEvent> * TraceServices::FTimingProfilerProvider::GetVerseEditableTimeline()
```

AST · строки 861–866

```
863 Вызывает Session.WriteAccessCheck()
865 Возвращает &Timelines[VerseTimelineIndex].Get()
```

<a id="sym-988075"></a>

## TraceServices::FTimingProfilerProvider::ReadTimeline

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 868 · function

```
bool TraceServices::FTimingProfilerProvider::ReadTimeline(uint32 Index,TFunctionRef<void (const Timeline &)> Callback) const
```

AST · строки 868–881

```
870 Вызывает Session.ReadAccessCheck()
872 Если (Index < uint32(Timelines.Num()))
874   Вызывает Callback(*Timelines[Index])
875   Возвращает true
877 Иначе
879   Возвращает false
```

<a id="sym-988076"></a>

## TraceServices::FTimingProfilerProvider::EnumerateTimelines

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 883 · function

```
void TraceServices::FTimingProfilerProvider::EnumerateTimelines(TFunctionRef<void (const Timeline &)> Callback) const
```

AST · строки 883–891

```
885 Вызывает Session.ReadAccessCheck()
887 Перебор — for (const auto& Timeline : Timelines)
889   Вызывает Callback(*Timeline)
```

<a id="sym-988077"></a>

## TraceServices::FTimingProfilerProvider::CreateAggregation

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 893 · function

```
ITable<FTimingProfilerAggregatedStats> * TraceServices::FTimingProfilerProvider::CreateAggregation(const FCreateAggregationParams & Params) const
```

AST · строки 893–954

```
895 Вызывает Session.ReadAccessCheck()
897 Объявляет — TArray<const ITimingProfilerTimeline*> IncludedTimelines;
902 Если (Params.GpuQueueFilter)
904   Перебор — for (const FGpuQueueInfo& GpuQueue : GpuQueues)
906     Если (Params.GpuQueueFilter(GpuQueue.Id))
908       Вызывает IncludedTimelines.Add(&Timelines[GpuQueue.TimelineIndex].Get())
912 Если (Params.bIncludeOldGpu1)
914   Вызывает IncludedTimelines.Add(&Timelines[GpuTimelineIndex].Get())
916 Если (Params.bIncludeOldGpu2)
918   Вызывает IncludedTimelines.Add(&Timelines[Gpu2TimelineIndex].Get())
924 Если (Params.bIncludeVerseSampling)
926   Вызывает IncludedTimelines.Add(&Timelines[VerseTimelineIndex].Get())
932 Если (Params.CpuThreadFilter)
934   Перебор — for (const auto& KV : CpuThreadTimelineIndexMap)
936     Если (Params.CpuThreadFilter(KV.Key))
938       Вызывает IncludedTimelines.Add(&Timelines[KV.Value].Get())
946 Перебор — for (const ITimingProfilerTimeline* Timeline : Params.CustomTimelines)
948   Вызывает IncludedTimelines.Add(Timeline)
953 Возвращает CreateAggregationInternal(IncludedTimelines, Params)
```

<a id="sym-988078"></a>

## TraceServices::FTimingProfilerProvider::CreateAggregationInternal

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 956 · function

```
ITable<FTimingProfilerAggregatedStats> * TraceServices::FTimingProfilerProvider::CreateAggregationInternal(TArray<const ITimingProfilerTimeline * > & IncludedTimelines,const FCreateAggregationParams & Params) const
```

AST · строки 956–1050

```
958 Вызывает Session.ReadAccessCheck()
960 Объявляет — auto BucketMappingFunc = [this](const TimelineInternal::EventType& Event) -> const FTimingProfilerTimer* { return GetTimer(Event.TimerIndex); };
965 Объявляет — FTimelineStatistics::TAggregationResult<const FTimingProfilerTimer*, FAggregatedTimingStats> Aggregation;
967 Если (Params.FrameType == ETraceFrameType::TraceFrameType_Count)
969   Если (Params.IntervalStart <= Session.GetDurationSeconds())
972     Объявляет — double EndTime = FMath::Min(Params.IntervalEnd, Session.GetDurationSeconds());
973     Вызывает FTimelineStatistics::CreateAggregation(IncludedTimelines, BucketMappingFunc, Params.IntervalStart, EndTime, Params.CancellationToken, Aggregation)
976 Иначе
978   Объявляет — TArray<FFrameData> Frames;
979   Объявляет — const IFrameProvider& FrameProvider = ReadFrameProvider(Session);
980   Вызывает FrameProvider.EnumerateFrames(Params.FrameType, Params.IntervalStart, Params.IntervalEnd, [&Frames] (const FFrame& Frame) { FFrameData NewFrameData; NewFrameData.StartTime = Frame.StartTime; NewFrameData.EndTime = Frame.EndTime; Frames.Add(NewFrameData); })
991   Если (Frames.Num() > 0)
994     Записывает в Frames[Frames.Num() - 1].EndTime значение FMath::Min(Session.GetDurationSeconds(), Frames[Frames.Num() - 1].EndTime)
995     Вызывает FTimelineStatistics::CreateFrameStatsAggregation(IncludedTimelines, BucketMappingFunc, Frames, Params.CancellationToken, Aggregation, RatioOfThreadsToUse)
999 Объявляет — TTable<FTimingProfilerAggregatedStats>* Table = new TTable<FTimingProfilerAggregatedStats>(AggregatedStatsTableLayout);
1001 Если (Params.CancellationToken.IsValid() && Params.CancellationToken->ShouldCancel())
1003   Возвращает Table
1006 Если (Params.SortBy == FCreateAggregationParams::ESortBy::TotalInclusiveTime)
1008   Объявляет — auto SortLambda = (Params.SortOrder == FCreateAggregationParams::ESortOrder::Descending) ? [](const FAggregatedTimingStats& First, const FAggregatedTimingStats& Second) -> bool { return First.TotalInclusiveTime > Second.TotalInclusiveTime; } : [](const FAggregatedTimingStats& First, const FAggregatedTimingStats& Second) -> bool { return First.TotalInclusiveTime < Second.TotalInclusiveTime; };
1019   Вызывает Aggregation.GetMap().ValueStableSort(SortLambda)
1022 Объявляет — int EntryLimit = Params.TableEntryLimit;
1023 Перебор — for (const auto& KV : Aggregation.GetMap())
1025   Объявляет — FTimingProfilerAggregatedStats& Row = Table->AddRow();
1026   Записывает в Row.Timer значение KV.Key
1027   Объявляет — const FAggregatedTimingStats& Stats = KV.Value;
1028   Записывает в Row.InstanceCount значение Stats.InstanceCount
1029   Записывает в Row.AverageInstanceCount значение Stats.AverageInstanceCount
1030   Записывает в Row.TotalInclusiveTime значение Stats.TotalInclusiveTime
1031   Записывает в Row.MinInclusiveTime значение Stats.MinInclusiveTime
1032   Записывает в Row.MaxInclusiveTime значение Stats.MaxInclusiveTime
1033   Записывает в Row.AverageInclusiveTime значение Stats.AverageInclusiveTime
1034   Записывает в Row.MedianInclusiveTime значение Stats.MedianInclusiveTime
1035   Записывает в Row.TotalExclusiveTime значение Stats.TotalExclusiveTime
1036   Записывает в Row.MinExclusiveTime значение Stats.MinExclusiveTime
1037   Записывает в Row.MaxExclusiveTime значение Stats.MaxExclusiveTime
1038   Записывает в Row.AverageExclusiveTime значение Stats.AverageExclusiveTime
1039   Записывает в Row.MedianExclusiveTime значение Stats.MedianExclusiveTime
1041   Если (UNLIKELY(EntryLimit > 0))
1043     Если (UNLIKELY(--EntryLimit == 0))
1045       Выходит из ближайшего цикла или switch — break;
1049 Возвращает Table
```

<a id="sym-988079"></a>

## TraceServices::FTimingProfilerProvider::CreateAggregationInternal::__anonb9ef7ce20a02

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 961 · function

```
const FTimingProfilerTimer * TraceServices::FTimingProfilerProvider::CreateAggregationInternal::__anonb9ef7ce20a02(const TimelineInternal::EventType& Event)
```

Лямбда AST · строки 961–963

```
960 Захват лямбды — [this]
962 Возвращает GetTimer(Event.TimerIndex)
```

<a id="sym-988080"></a>

## TraceServices::FTimingProfilerProvider::CreateAggregationInternal::__anonb9ef7ce20b02

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 983 · function

```
TraceServices::FTimingProfilerProvider::CreateAggregationInternal::__anonb9ef7ce20b02(const FFrame& Frame)
```

Лямбда AST · строки 983–989

```
981 Захват лямбды — [&Frames]
984 Объявляет — FFrameData NewFrameData;
985 Записывает в NewFrameData.StartTime значение Frame.StartTime
986 Записывает в NewFrameData.EndTime значение Frame.EndTime
988 Вызывает Frames.Add(NewFrameData)
```

<a id="sym-988081"></a>

## TraceServices::FTimingProfilerProvider::CreateAggregationInternal::__anonb9ef7ce20c02

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1010 · function

```
bool TraceServices::FTimingProfilerProvider::CreateAggregationInternal::__anonb9ef7ce20c02(const FAggregatedTimingStats& First, const FAggregatedTimingStats& Second)
```

Лямбда AST · строки 1010–1012

```
1009 Захват лямбды — []
1011 Возвращает First.TotalInclusiveTime > Second.TotalInclusiveTime
```

<a id="sym-988082"></a>

## TraceServices::FTimingProfilerProvider::CreateAggregationInternal::__anonb9ef7ce20d02

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1015 · function

```
bool TraceServices::FTimingProfilerProvider::CreateAggregationInternal::__anonb9ef7ce20d02(const FAggregatedTimingStats& First, const FAggregatedTimingStats& Second)
```

Лямбда AST · строки 1015–1017

```
1014 Захват лямбды — []
1016 Возвращает First.TotalInclusiveTime < Second.TotalInclusiveTime
```

<a id="sym-988083"></a>

## TraceServices::FTimingProfilerButterfly::FTimingProfilerButterfly

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1060 · prototype

```
TraceServices::FTimingProfilerButterfly::FTimingProfilerButterfly()
```

[Разбор связанной реализации](symbols-0989.md#sym-988089)

<a id="sym-988084"></a>

## TraceServices::FTimingProfilerButterfly::~FTimingProfilerButterfly

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1061 · prototype

```
TraceServices::FTimingProfilerButterfly::~FTimingProfilerButterfly()
```

Явное объявление · строки 1061–1061

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988085"></a>

## TraceServices::FTimingProfilerButterfly::GenerateCallersTree

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1062 · prototype

```
const FTimingProfilerButterflyNode & TraceServices::FTimingProfilerButterfly::GenerateCallersTree(uint32 TimerId)
```

[Разбор связанной реализации](symbols-0989.md#sym-988091)

<a id="sym-988086"></a>

## TraceServices::FTimingProfilerButterfly::GenerateCalleesTree

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1063 · prototype

```
const FTimingProfilerButterflyNode & TraceServices::FTimingProfilerButterfly::GenerateCalleesTree(uint32 TimerId)
```

[Разбор связанной реализации](symbols-0989.md#sym-988093)

<a id="sym-988087"></a>

## TraceServices::FTimingProfilerButterfly::CreateCallersTreeRecursive

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1066 · prototype

```
void TraceServices::FTimingProfilerButterfly::CreateCallersTreeRecursive(const FTimingProfilerButterflyNode * TimerNode,const FTimingProfilerButterflyNode * RootNode,FTimingProfilerButterflyNode * OutputParent)
```

[Разбор связанной реализации](symbols-0989.md#sym-988090)

<a id="sym-988088"></a>

## TraceServices::FTimingProfilerButterfly::CreateCalleesTreeRecursive

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1067 · prototype

```
void TraceServices::FTimingProfilerButterfly::CreateCalleesTreeRecursive(const FTimingProfilerButterflyNode * TimerNode,FTimingProfilerButterflyNode * OutputParent)
```

[Разбор связанной реализации](symbols-0989.md#sym-988092)

<a id="sym-988089"></a>

## TraceServices::FTimingProfilerButterfly::FTimingProfilerButterfly

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1078 · function

```
TraceServices::FTimingProfilerButterfly::FTimingProfilerButterfly()
```

AST · строки 1078–1082

```
1079 Инициализирует — : Allocator(2 << 20) , Nodes(Allocator, 1024)
1081 Пустое тело функции.
```

<a id="sym-988090"></a>

## TraceServices::FTimingProfilerButterfly::CreateCallersTreeRecursive

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1084 · function

```
void TraceServices::FTimingProfilerButterfly::CreateCallersTreeRecursive(const FTimingProfilerButterflyNode * TimerNode,const FTimingProfilerButterflyNode * RootNode,FTimingProfilerButterflyNode * OutputParent)
```

AST · строки 1084–1112

```
1086 Если (!TimerNode)
1088   Завершает вызов без значения
1090 Объявляет — FTimingProfilerButterflyNode* AggregatedChildNode = nullptr;
1091 Перебор — for (FTimingProfilerButterflyNode* Candidate : OutputParent->Children)
1093   Если (Candidate->Timer == TimerNode->Timer)
1095     Записывает в AggregatedChildNode значение Candidate
1096     Выходит из ближайшего цикла или switch — break;
1099 Если (!AggregatedChildNode)
1101   Записывает в AggregatedChildNode значение &Nodes.PushBack()
1102   Записывает в AggregatedChildNode->Timer значение TimerNode->Timer
1103   Вызывает OutputParent->Children.Add(AggregatedChildNode)
1104   Записывает в AggregatedChildNode->Parent значение OutputParent
1107 Обновляет AggregatedChildNode->InclusiveTime операцией += с RootNode->InclusiveTime
1108 Обновляет AggregatedChildNode->ExclusiveTime операцией += с RootNode->ExclusiveTime
1109 Обновляет AggregatedChildNode->Count операцией += с RootNode->Count
1111 Вызывает CreateCallersTreeRecursive(TimerNode->Parent, RootNode, AggregatedChildNode)
```

<a id="sym-988091"></a>

## TraceServices::FTimingProfilerButterfly::GenerateCallersTree

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1114 · function

```
const FTimingProfilerButterflyNode & TraceServices::FTimingProfilerButterfly::GenerateCallersTree(uint32 TimerId)
```

Границы Ctags · строки 1114–1134

```
1116 Объявляет — FTimingProfilerButterflyNode** Cached = CachedCallerTrees.Find(TimerId);
1117 Если (Cached)
1119   Возвращает **Cached
1122 Объявляет — FTimingProfilerButterflyNode* Root = &Nodes.PushBack();
1123 Перебор — for (FTimingProfilerButterflyNode* TimerNode : TimerCallstacksMap[TimerId])
1125   Записывает в Root->Timer значение TimerNode->Timer
1126   Обновляет Root->InclusiveTime операцией += с TimerNode->InclusiveTime
1127   Обновляет Root->ExclusiveTime операцией += с TimerNode->ExclusiveTime
1128   Обновляет Root->Count операцией += с TimerNode->Count
1130   Вызывает CreateCallersTreeRecursive(TimerNode->Parent, TimerNode, Root)
1132 Вызывает CachedCallerTrees.Add(TimerId, Root)
1133 Возвращает *Root
```

<a id="sym-988092"></a>

## TraceServices::FTimingProfilerButterfly::CreateCalleesTreeRecursive

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1136 · function

```
void TraceServices::FTimingProfilerButterfly::CreateCalleesTreeRecursive(const FTimingProfilerButterflyNode * TimerNode,FTimingProfilerButterflyNode * OutputParent)
```

AST · строки 1136–1162

```
1138 Перебор — for (const FTimingProfilerButterflyNode* ChildNode : TimerNode->Children)
1140   Объявляет — FTimingProfilerButterflyNode* AggregatedChildNode = nullptr;
1141   Перебор — for (FTimingProfilerButterflyNode* Candidate : OutputParent->Children)
1143     Если (Candidate->Timer == ChildNode->Timer)
1145       Записывает в AggregatedChildNode значение Candidate
1146       Выходит из ближайшего цикла или switch — break;
1149   Если (!AggregatedChildNode)
1151     Записывает в AggregatedChildNode значение &Nodes.PushBack()
1152     Записывает в AggregatedChildNode->Timer значение ChildNode->Timer
1153     Вызывает OutputParent->Children.Add(AggregatedChildNode)
1154     Записывает в AggregatedChildNode->Parent значение OutputParent
1156   Обновляет AggregatedChildNode->InclusiveTime операцией += с ChildNode->InclusiveTime
1157   Обновляет AggregatedChildNode->ExclusiveTime операцией += с ChildNode->ExclusiveTime
1158   Обновляет AggregatedChildNode->Count операцией += с ChildNode->Count
1160   Вызывает CreateCalleesTreeRecursive(ChildNode, AggregatedChildNode)
```

<a id="sym-988093"></a>

## TraceServices::FTimingProfilerButterfly::GenerateCalleesTree

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1164 · function

```
const FTimingProfilerButterflyNode & TraceServices::FTimingProfilerButterfly::GenerateCalleesTree(uint32 TimerId)
```

Границы Ctags · строки 1164–1184

```
1166 Объявляет — FTimingProfilerButterflyNode** Cached = CachedCalleeTrees.Find(TimerId);
1167 Если (Cached)
1169   Возвращает **Cached
1172 Объявляет — FTimingProfilerButterflyNode* Root = &Nodes.PushBack();
1173 Перебор — for (FTimingProfilerButterflyNode* TimerNode : TimerCallstacksMap[TimerId])
1175   Записывает в Root->Timer значение TimerNode->Timer
1176   Обновляет Root->InclusiveTime операцией += с TimerNode->InclusiveTime
1177   Обновляет Root->ExclusiveTime операцией += с TimerNode->ExclusiveTime
1178   Обновляет Root->Count операцией += с TimerNode->Count
1180   Вызывает CreateCalleesTreeRecursive(TimerNode, Root)
1182 Вызывает CachedCalleeTrees.Add(TimerId, Root)
1183 Возвращает *Root
```

<a id="sym-988094"></a>

## TraceServices::FTimingProfilerCallstackKey::operator ==

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1190 · function

```
bool TraceServices::FTimingProfilerCallstackKey::operator ==(const FTimingProfilerCallstackKey & Other) const
```

Результат определяет оператор == для левого операнда Other.TimerStack и правого операнда TimerStack.

AST · строки 1190–1193

```
1192 Возвращает Other.TimerStack == TimerStack
```

<a id="sym-988095"></a>

## TraceServices::GetTypeHash

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1195 · function

```
uint32 TraceServices::GetTypeHash(const FTimingProfilerCallstackKey & Key)
```

AST · строки 1195–1198

```
1197 Возвращает Key.Hash
```

<a id="sym-988096"></a>

## TraceServices::FTimingProfilerProvider::CreateButterfly

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1206 · function

```
ITimingProfilerButterfly * TraceServices::FTimingProfilerProvider::CreateButterfly(const FCreateButterflyParams & Params) const
```

AST · строки 1206–1267

```
1208 Вызывает Session.ReadAccessCheck()
1210 Объявляет — TArray<const ITimingProfilerTimeline*> IncludedTimelines;
1215 Если (Params.GpuQueueFilter)
1217   Перебор — for (const FGpuQueueInfo& GpuQueue : GpuQueues)
1219     Если (Params.GpuQueueFilter(GpuQueue.Id))
1221       Вызывает IncludedTimelines.Add(&Timelines[GpuQueue.TimelineIndex].Get())
1225 Если (Params.bIncludeOldGpu1)
1227   Вызывает IncludedTimelines.Add(&Timelines[GpuTimelineIndex].Get())
1229 Если (Params.bIncludeOldGpu2)
1231   Вызывает IncludedTimelines.Add(&Timelines[Gpu2TimelineIndex].Get())
1237 Если (Params.bIncludeVerseSampling)
1239   Вызывает IncludedTimelines.Add(&Timelines[VerseTimelineIndex].Get())
1245 Если (Params.CpuThreadFilter)
1247   Перебор — for (const auto& KV : CpuThreadTimelineIndexMap)
1249     Если (Params.CpuThreadFilter(KV.Key))
1251       Вызывает IncludedTimelines.Add(&Timelines[KV.Value].Get())
1259 Перебор — for (const ITimingProfilerTimeline* Timeline : Params.CustomTimelines)
1261   Вызывает IncludedTimelines.Add(Timeline)
1266 Возвращает CreateButterflyInternal(IncludedTimelines, Params)
```

<a id="sym-988097"></a>

## TraceServices::FTimingProfilerProvider::CreateButterflyInternal

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1271 · function

```
ITimingProfilerButterfly * TraceServices::FTimingProfilerProvider::CreateButterflyInternal(TArray<const ITimingProfilerTimeline * > & IncludedTimelines,const FCreateButterflyParams & Params) const
```

AST · строки 1271–1382

```
1273 Вызывает Session.ReadAccessCheck()
1275 Объявляет — FTimingProfilerButterfly* Butterfly = new FTimingProfilerButterfly();
1276 Вызывает Butterfly->TimerCallstacksMap.AddDefaulted(Timers.Num())
1278 Объявляет — FTimingProfilerCallstackKey CurrentCallstackKey;
1279 Вызывает CurrentCallstackKey.TimerStack.Reserve(1024)
1281 Операция — struct FLocalStackEntry { FTimingProfilerButterflyNode* Node = nullptr; double StartTime = 0.0; double ExclusiveTime = 0.0; uint32 CurrentCallstackHash = 0; bool bIsRecursive = false; }
1290 Объявляет — TArray<FLocalStackEntry> CurrentCallstack;
1291 Вызывает CurrentCallstack.Reserve(1024)
1293 Объявляет — TMap<FTimingProfilerCallstackKey, TTuple<FTimingProfilerButterflyNode*, bool>> CallstackNodeMap;
1295 Объявляет — double LastTime = 0.0;
1296 Перебор — for (const ITimingProfilerTimeline* Timeline : IncludedTimelines)
1298   Вызывает Timeline->EnumerateEvents(Params.IntervalStart, Params.IntervalEnd, [this, &Params, &CurrentCallstackKey, &CurrentCallstack, &CallstackNodeMap, &LastTime, Butterfly] (bool IsEnter, double Time, const FTimingProfilerEvent& Event) { Time = FMath::Clamp(Time, Params.IntervalStart, Params.IntervalEnd); FTimingProfilerButterflyNode* ParentNode = nullptr; uint32 ParentCallstackHash = 17; if (CurrentCallstack.Num()) { FLocalStackEntry& StackEntry = CurrentCallstack.Top(); ParentNode = StackEntry.Node; ParentCallstackHash = StackEntry.CurrentCallstackHash; StackEntry.ExclusiveTime += Time - LastTime; } LastTime = Time; if (IsEnter) { const FTimingProfilerTimer* Timer = GetTimer(Event.TimerIndex); check(Timer != nullptr); FLocalStackEntry& StackEntry = CurrentCallstack.AddDefaulted_GetRef(); StackEntry.StartTime = Time; StackEntry.CurrentCallstackHash = ParentCallstackHash * 17 + Timer->Id; CurrentCallstackKey.TimerStack.Push(Timer->Id); CurrentCallstackKey.Hash = StackEntry.CurrentCallstackHash; TTuple<FTimingProfilerButterflyNode*, bool>* FindIt = CallstackNodeMap.Find(CurrentCallstackKey); if (FindIt) { StackEntry.Node = FindIt->Get<0>(); StackEntry.bIsRecursive = FindIt->Get<1>(); } else { for (int32 StackIndex = 0, StackEnd = CurrentCallstack.Num() - 1; StackIndex < StackEnd; ++StackIndex) { if (CurrentCallstack[StackIndex].Node->Timer == Timer) { StackEntry.Node = CurrentCallstack[StackIndex].Node; StackEntry.bIsRecursive = true; break; } } if (!StackEntry.Node) { StackEntry.Node = &Butterfly->Nodes.PushBack(); StackEntry.Node->InclusiveTime = 0.0; StackEntry.Node->ExclusiveTime = 0.0; StackEntry.Node->Count = 0; StackEntry.Node->Timer = Timer; Butterfly->TimerCallstacksMap[Timer->Id].Add(StackEntry.Node); StackEntry.Node->Parent = ParentNode; if (ParentNode) { ParentNode->Children.Add(StackEntry.Node); } } CallstackNodeMap.Add(CurrentCallstackKey, MakeTuple(StackEntry.Node, StackEntry.bIsRecursive)); } } else { FLocalStackEntry& StackEntry = CurrentCallstack.Top(); double InclusiveTime = Time - StackEntry.StartTime; check(InclusiveTime >= 0.0); check(StackEntry.ExclusiveTime >= 0.0 && StackEntry.ExclusiveTime <= InclusiveTime); if (!StackEntry.bIsRecursive) { StackEntry.Node->InclusiveTime += InclusiveTime; } StackEntry.Node->ExclusiveTime += StackEntry.ExclusiveTime; ++StackEntry.Node->Count; CurrentCallstack.Pop(EAllowShrinking::No); CurrentCallstackKey.TimerStack.Pop(EAllowShrinking::No); } return EEventEnumerate::Continue; })
1381 Возвращает Butterfly
```

<a id="sym-988098"></a>

## TraceServices::FTimingProfilerProvider::CreateButterflyInternal::__anonb9ef7ce20e02

Source/Developer/TraceServices/Private/Model/TimingProfiler.cpp, строка 1301 · function

```
TraceServices::FTimingProfilerProvider::CreateButterflyInternal::__anonb9ef7ce20e02(bool IsEnter, double Time, const FTimingProfilerEvent& Event)
```

Лямбда AST · строки 1301–1379

```
1299 Захват лямбды — [this, &Params, &CurrentCallstackKey, &CurrentCallstack, &CallstackNodeMap, &LastTime, Butterfly]
1302 Записывает в Time значение FMath::Clamp(Time, Params.IntervalStart, Params.IntervalEnd)
1303 Объявляет — FTimingProfilerButterflyNode* ParentNode = nullptr;
1304 Объявляет — uint32 ParentCallstackHash = 17;
1305 Если (CurrentCallstack.Num())
1307   Объявляет — FLocalStackEntry& StackEntry = CurrentCallstack.Top();
1308   Записывает в ParentNode значение StackEntry.Node
1309   Записывает в ParentCallstackHash значение StackEntry.CurrentCallstackHash
1310   Обновляет StackEntry.ExclusiveTime операцией += с Time - LastTime
1312 Записывает в LastTime значение Time
1313 Если (IsEnter)
1315   Объявляет — const FTimingProfilerTimer* Timer = GetTimer(Event.TimerIndex);
1316   Вызывает check(Timer != nullptr)
1318   Объявляет — FLocalStackEntry& StackEntry = CurrentCallstack.AddDefaulted_GetRef();
1319   Записывает в StackEntry.StartTime значение Time
1320   Записывает в StackEntry.CurrentCallstackHash значение ParentCallstackHash * 17 + Timer->Id
1322   Вызывает CurrentCallstackKey.TimerStack.Push(Timer->Id)
1323   Записывает в CurrentCallstackKey.Hash значение StackEntry.CurrentCallstackHash
1325   Объявляет — TTuple<FTimingProfilerButterflyNode*, bool>* FindIt = CallstackNodeMap.Find(CurrentCallstackKey);
1326   Если (FindIt)
1328     Записывает в StackEntry.Node значение FindIt->Get<0>()
1329     Записывает в StackEntry.bIsRecursive значение FindIt->Get<1>()
1331   Иначе
1333     Цикл — for (int32 StackIndex = 0, StackEnd = CurrentCallstack.Num() - 1; StackIndex < StackEnd; ++StackIndex)
1335       Если (CurrentCallstack[StackIndex].Node->Timer == Timer)
1337         Записывает в StackEntry.Node значение CurrentCallstack[StackIndex].Node
1338         Записывает в StackEntry.bIsRecursive значение true
1339         Выходит из ближайшего цикла или switch — break;
1343     Если (!StackEntry.Node)
1345       Записывает в StackEntry.Node значение &Butterfly->Nodes.PushBack()
1346       Записывает в StackEntry.Node->InclusiveTime значение 0.0
1347       Записывает в StackEntry.Node->ExclusiveTime значение 0.0
1348       Записывает в StackEntry.Node->Count значение 0
1349       Записывает в StackEntry.Node->Timer значение Timer
1350       Вызывает Butterfly->TimerCallstacksMap[Timer->Id].Add(StackEntry.Node)
1352       Записывает в StackEntry.Node->Parent значение ParentNode
1353       Если (ParentNode)
1355         Вызывает ParentNode->Children.Add(StackEntry.Node)
1358     Вызывает CallstackNodeMap.Add(CurrentCallstackKey, MakeTuple(StackEntry.Node, StackEntry.bIsRecursive))
1361 Иначе
1363   Объявляет — FLocalStackEntry& StackEntry = CurrentCallstack.Top();
1364   Объявляет — double InclusiveTime = Time - StackEntry.StartTime;
1365   Вызывает check(InclusiveTime >= 0.0)
1366   Вызывает check(StackEntry.ExclusiveTime >= 0.0 && StackEntry.ExclusiveTime <= InclusiveTime)
1367   Если (!StackEntry.bIsRecursive)
1369     Обновляет StackEntry.Node->InclusiveTime операцией += с InclusiveTime
1371   Обновляет StackEntry.Node->ExclusiveTime операцией += с StackEntry.ExclusiveTime
1372   Операция — ++StackEntry.Node->Count
1374   Вызывает CurrentCallstack.Pop(EAllowShrinking::No)
1375   Вызывает CurrentCallstackKey.TimerStack.Pop(EAllowShrinking::No)
1378 Возвращает EEventEnumerate::Continue
```

<a id="sym-988099"></a>

## TraceServices::FTimingProfilerProvider::FTimingProfilerProvider

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 30 · prototype

```
TraceServices::FTimingProfilerProvider::FTimingProfilerProvider(IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0989.md#sym-988023)

<a id="sym-988100"></a>

## TraceServices::FTimingProfilerProvider::~FTimingProfilerProvider

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 31 · prototype

```
TraceServices::FTimingProfilerProvider::~FTimingProfilerProvider()
```

[Разбор связанной реализации](symbols-0989.md#sym-988025)

<a id="sym-988101"></a>

## TraceServices::FTimingProfilerProvider::ReadTimeline

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 38 · prototype

```
bool TraceServices::FTimingProfilerProvider::ReadTimeline(uint32 Index,TFunctionRef<void (const Timeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988075)

<a id="sym-988102"></a>

## TraceServices::FTimingProfilerProvider::GetTimelineCount

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 39 · function

```
uint32 TraceServices::FTimingProfilerProvider::GetTimelineCount() const
```

Возвращает результат Timelines.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает Timelines.Num()
```

<a id="sym-988103"></a>

## TraceServices::FTimingProfilerProvider::EnumerateTimelines

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 40 · prototype

```
void TraceServices::FTimingProfilerProvider::EnumerateTimelines(TFunctionRef<void (const Timeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988076)

<a id="sym-988104"></a>

## TraceServices::FTimingProfilerProvider::ReadTimers

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 44 · prototype

```
void TraceServices::FTimingProfilerProvider::ReadTimers(TFunctionRef<void (const ITimingProfilerTimerReader &)> Callback) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988029)

<a id="sym-988105"></a>

## TraceServices::FTimingProfilerProvider::GetTimerReader

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 45 · function

```
const ITimingProfilerTimerReader & TraceServices::FTimingProfilerProvider::GetTimerReader() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 45–45

```
45 Возвращает *this
```

<a id="sym-988106"></a>

## TraceServices::FTimingProfilerProvider::GetOriginalTimerIdFromMetadata

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 49 · prototype

```
uint32 TraceServices::FTimingProfilerProvider::GetOriginalTimerIdFromMetadata(uint32 MetadataTimerId) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988040)

<a id="sym-988107"></a>

## TraceServices::FTimingProfilerProvider::GetMetadata

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 50 · prototype

```
TArrayView<const uint8> TraceServices::FTimingProfilerProvider::GetMetadata(uint32 MetadataTimerId) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988041)

<a id="sym-988108"></a>

## TraceServices::FTimingProfilerProvider::GetMetadataSpec

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 51 · prototype

```
const FMetadataSpec * TraceServices::FTimingProfilerProvider::GetMetadataSpec(uint32 MetadataSpecId) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988046)

<a id="sym-988109"></a>

## TraceServices::FTimingProfilerProvider::MakeTimerDisplayName

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 52 · prototype

```
void TraceServices::FTimingProfilerProvider::MakeTimerDisplayName(const FTimingProfilerTimer & InTimer,TStringBuilder<1024> & InOutDisplayName) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988047)

<a id="sym-988110"></a>

## TraceServices::FTimingProfilerProvider::HasGpuTiming

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 56 · prototype

```
bool TraceServices::FTimingProfilerProvider::HasGpuTiming() const
```

[Разбор связанной реализации](symbols-0989.md#sym-988027)

<a id="sym-988111"></a>

## TraceServices::FTimingProfilerProvider::GetGpuTimelineIndex

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 57 · prototype

```
bool TraceServices::FTimingProfilerProvider::GetGpuTimelineIndex(uint32 & OutTimelineIndex) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988069)

<a id="sym-988112"></a>

## TraceServices::FTimingProfilerProvider::GetGpu2TimelineIndex

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 58 · prototype

```
bool TraceServices::FTimingProfilerProvider::GetGpu2TimelineIndex(uint32 & OutTimelineIndex) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988070)

<a id="sym-988113"></a>

## TraceServices::FTimingProfilerProvider::EnumerateGpuQueues

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 59 · prototype

```
void TraceServices::FTimingProfilerProvider::EnumerateGpuQueues(TFunctionRef<void (const FGpuQueueInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988071)

<a id="sym-988114"></a>

## TraceServices::FTimingProfilerProvider::GetGpuQueueTimelineIndex

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 60 · prototype

```
bool TraceServices::FTimingProfilerProvider::GetGpuQueueTimelineIndex(uint32 QueueId,uint32 & OutTimelineIndex) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988072)

<a id="sym-988115"></a>

## TraceServices::FTimingProfilerProvider::EnumerateGpuSignalFences

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 61 · prototype

```
void TraceServices::FTimingProfilerProvider::EnumerateGpuSignalFences(uint32 QueueId,double StartTime,double EndTime,EnumerateGpuSignalFencesCallback Callback) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988054)

<a id="sym-988116"></a>

## TraceServices::FTimingProfilerProvider::EnumerateGpuWaitFences

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 62 · prototype

```
void TraceServices::FTimingProfilerProvider::EnumerateGpuWaitFences(uint32 QueueId,double StartTime,double EndTime,EnumerateGpuWaitFencesCallback Callback) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988056)

<a id="sym-988117"></a>

## TraceServices::FTimingProfilerProvider::EnumerateGpuFences

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 63 · prototype

```
void TraceServices::FTimingProfilerProvider::EnumerateGpuFences(uint32 QueueId,double StartTime,double EndTime,EnumerateGpuFencesCallback Callback) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988058)

<a id="sym-988118"></a>

## TraceServices::FTimingProfilerProvider::EnumerateResolvedGpuFences

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 64 · prototype

```
void TraceServices::FTimingProfilerProvider::EnumerateResolvedGpuFences(uint32 QueueId,double StartTime,double EndTime,EnumerateResolvedGpuFencesCallback Callback) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988061)

<a id="sym-988119"></a>

## TraceServices::FTimingProfilerProvider::HasVerseTiming

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 68 · prototype

```
bool TraceServices::FTimingProfilerProvider::HasVerseTiming() const
```

[Разбор связанной реализации](symbols-0989.md#sym-988028)

<a id="sym-988120"></a>

## TraceServices::FTimingProfilerProvider::GetVerseTimelineIndex

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 69 · prototype

```
bool TraceServices::FTimingProfilerProvider::GetVerseTimelineIndex(uint32 & OutTimelineIndex) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988073)

<a id="sym-988121"></a>

## TraceServices::FTimingProfilerProvider::HasCpuTiming

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 73 · prototype

```
bool TraceServices::FTimingProfilerProvider::HasCpuTiming() const
```

[Разбор связанной реализации](symbols-0989.md#sym-988026)

<a id="sym-988122"></a>

## TraceServices::FTimingProfilerProvider::GetCpuThreadTimelineIndex

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 74 · prototype

```
bool TraceServices::FTimingProfilerProvider::GetCpuThreadTimelineIndex(uint32 ThreadId,uint32 & OutTimelineIndex) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988068)

<a id="sym-988123"></a>

## TraceServices::FTimingProfilerProvider::CreateAggregation

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 78 · prototype

```
ITable<FTimingProfilerAggregatedStats> * TraceServices::FTimingProfilerProvider::CreateAggregation(const FCreateAggregationParams & Params) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988077)

<a id="sym-988124"></a>

## TraceServices::FTimingProfilerProvider::CreateButterfly

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 79 · prototype

```
ITimingProfilerButterfly * TraceServices::FTimingProfilerProvider::CreateButterfly(const FCreateButterflyParams & Params) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988096)

<a id="sym-988125"></a>

## TraceServices::FTimingProfilerProvider::GetRatioOfThreadsToUse

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 83 · function

```
double TraceServices::FTimingProfilerProvider::GetRatioOfThreadsToUse() const
```

AST · строки 83–83

```
83 Вызывает Session.ReadAccessCheck()
83 Возвращает RatioOfThreadsToUse
```

<a id="sym-988126"></a>

## TraceServices::FTimingProfilerProvider::GetTimerCount

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 88 · prototype

```
uint32 TraceServices::FTimingProfilerProvider::GetTimerCount() const
```

[Разбор связанной реализации](symbols-0989.md#sym-988030)

<a id="sym-988127"></a>

## TraceServices::FTimingProfilerProvider::GetTimer

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 91 · prototype

```
const FTimingProfilerTimer * TraceServices::FTimingProfilerProvider::GetTimer(uint32 TimerId) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988031)

Комментарий исходника

```
The returned FTimingProfilerTimer* is only valid under the current read lock.
```

<a id="sym-988128"></a>

## TraceServices::FTimingProfilerProvider::AddTimer

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 101 · prototype

```
uint32 TraceServices::FTimingProfilerProvider::AddTimer(ETimingProfilerTimerType Type)
```

[Разбор связанной реализации](symbols-0989.md#sym-988032)

<a id="sym-988129"></a>

## TraceServices::FTimingProfilerProvider::AddTimer

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 102 · prototype

```
uint32 TraceServices::FTimingProfilerProvider::AddTimer(ETimingProfilerTimerType Type,FStringView Name)
```

[Разбор связанной реализации](symbols-0989.md#sym-988033)

<a id="sym-988130"></a>

## TraceServices::FTimingProfilerProvider::AddTimer

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 103 · prototype

```
uint32 TraceServices::FTimingProfilerProvider::AddTimer(ETimingProfilerTimerType Type,FStringView Name,const TCHAR * File,uint32 Line)
```

[Разбор связанной реализации](symbols-0989.md#sym-988034)

<a id="sym-988131"></a>

## TraceServices::FTimingProfilerProvider::SetTimerName

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 105 · prototype

```
void TraceServices::FTimingProfilerProvider::SetTimerName(uint32 TimerId,FStringView Name)
```

[Разбор связанной реализации](symbols-0989.md#sym-988035)

<a id="sym-988132"></a>

## TraceServices::FTimingProfilerProvider::SetTimerNameAndLocation

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 106 · prototype

```
void TraceServices::FTimingProfilerProvider::SetTimerNameAndLocation(uint32 TimerId,FStringView Name,const TCHAR * File,uint32 Line)
```

[Разбор связанной реализации](symbols-0989.md#sym-988036)

<a id="sym-988133"></a>

## TraceServices::FTimingProfilerProvider::SetTimerLocation

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 107 · prototype

```
void TraceServices::FTimingProfilerProvider::SetTimerLocation(uint32 TimerId,const TCHAR * File,uint32 Line)
```

[Разбор связанной реализации](symbols-0989.md#sym-988037)

<a id="sym-988134"></a>

## TraceServices::FTimingProfilerProvider::AddMetadata

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 111 · prototype

```
uint32 TraceServices::FTimingProfilerProvider::AddMetadata(uint32 OriginalTimerId,TArray<uint8> && Metadata)
```

[Разбор связанной реализации](symbols-0989.md#sym-988039)

<a id="sym-988135"></a>

## TraceServices::FTimingProfilerProvider::SetMetadata

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 112 · prototype

```
void TraceServices::FTimingProfilerProvider::SetMetadata(uint32 MetadataTimerId,TArray<uint8> && Metadata)
```

[Разбор связанной реализации](symbols-0989.md#sym-988042)

<a id="sym-988136"></a>

## TraceServices::FTimingProfilerProvider::SetMetadata

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 113 · prototype

```
void TraceServices::FTimingProfilerProvider::SetMetadata(uint32 MetadataTimerId,TArray<uint8> && Metadata,uint32 NewTimerId)
```

[Разбор связанной реализации](symbols-0989.md#sym-988043)

<a id="sym-988137"></a>

## TraceServices::FTimingProfilerProvider::GetEditableMetadata

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 114 · prototype

```
TArrayView<uint8> TraceServices::FTimingProfilerProvider::GetEditableMetadata(uint32 MetadataTimerId)
```

[Разбор связанной реализации](symbols-0989.md#sym-988044)

<a id="sym-988138"></a>

## TraceServices::FTimingProfilerProvider::AddMetadataSpec

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 115 · prototype

```
uint32 TraceServices::FTimingProfilerProvider::AddMetadataSpec(FMetadataSpec && Metadata)
```

[Разбор связанной реализации](symbols-0989.md#sym-988045)

<a id="sym-988139"></a>

## TraceServices::FTimingProfilerProvider::SetMetadataSpec

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 116 · prototype

```
void TraceServices::FTimingProfilerProvider::SetMetadataSpec(uint32 TimerId,uint32 MetadataSpecId)
```

[Разбор связанной реализации](symbols-0989.md#sym-988038)

<a id="sym-988140"></a>

## TraceServices::FTimingProfilerProvider::AddGpuQueue

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 120 · prototype

```
void TraceServices::FTimingProfilerProvider::AddGpuQueue(uint32 QueueId,uint8 GPU,uint8 Index,uint8 Type,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0989.md#sym-988051)

<a id="sym-988141"></a>

## TraceServices::FTimingProfilerProvider::AddGpuSignalFence

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 121 · prototype

```
void TraceServices::FTimingProfilerProvider::AddGpuSignalFence(uint32 QueueId,const FGpuSignalFence & SignalFence)
```

[Разбор связанной реализации](symbols-0989.md#sym-988052)

<a id="sym-988142"></a>

## TraceServices::FTimingProfilerProvider::AddGpuWaitFence

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 122 · prototype

```
void TraceServices::FTimingProfilerProvider::AddGpuWaitFence(uint32 QueueId,const FGpuWaitFence & WaitFence)
```

[Разбор связанной реализации](symbols-0989.md#sym-988053)

<a id="sym-988143"></a>

## TraceServices::FTimingProfilerProvider::GetGpuQueueEditableTimeline

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 123 · prototype

```
IEditableTimeline<FTimingProfilerEvent> * TraceServices::FTimingProfilerProvider::GetGpuQueueEditableTimeline(uint32 QueueId)
```

[Разбор связанной реализации](symbols-0989.md#sym-988066)

<a id="sym-988144"></a>

## TraceServices::FTimingProfilerProvider::GetGpuQueueWorkEditableTimeline

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 124 · prototype

```
IEditableTimeline<FTimingProfilerEvent> * TraceServices::FTimingProfilerProvider::GetGpuQueueWorkEditableTimeline(uint32 QueueId)
```

[Разбор связанной реализации](symbols-0989.md#sym-988067)

<a id="sym-988145"></a>

## TraceServices::FTimingProfilerProvider::GetVerseEditableTimeline

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 128 · prototype

```
IEditableTimeline<FTimingProfilerEvent> * TraceServices::FTimingProfilerProvider::GetVerseEditableTimeline()
```

[Разбор связанной реализации](symbols-0989.md#sym-988074)

<a id="sym-988146"></a>

## TraceServices::FTimingProfilerProvider::GetCpuThreadEditableTimeline

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 132 · prototype

```
IEditableTimeline<FTimingProfilerEvent> & TraceServices::FTimingProfilerProvider::GetCpuThreadEditableTimeline(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0989.md#sym-988048)

<a id="sym-988147"></a>

## TraceServices::FTimingProfilerProvider::SetRatioOfThreadsToUse

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 136 · function

```
void TraceServices::FTimingProfilerProvider::SetRatioOfThreadsToUse(double InRatioOfThreadsToUse)
```

AST · строки 136–136

```
136 Вызывает Session.WriteAccessCheck()
136 Записывает в RatioOfThreadsToUse значение InRatioOfThreadsToUse
```

<a id="sym-988148"></a>

## TraceServices::FTimingProfilerProvider::GetReadProvider

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 137 · function

```
const ITimingProfilerProvider * TraceServices::FTimingProfilerProvider::GetReadProvider() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 137–137

```
137 Возвращает this
```

<a id="sym-988149"></a>

## TraceServices::FTimingProfilerProvider::EditGpuTimeline

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 141 · prototype

```
TimelineInternal & TraceServices::FTimingProfilerProvider::EditGpuTimeline()
```

[Разбор связанной реализации](symbols-0989.md#sym-988049)

<a id="sym-988150"></a>

## TraceServices::FTimingProfilerProvider::EditGpu2Timeline

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 142 · prototype

```
TimelineInternal & TraceServices::FTimingProfilerProvider::EditGpu2Timeline()
```

[Разбор связанной реализации](symbols-0989.md#sym-988050)

<a id="sym-988151"></a>

## TraceServices::FTimingProfilerProvider::AddTimerInternal

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 145 · prototype

```
FTimingProfilerTimer & TraceServices::FTimingProfilerProvider::AddTimerInternal(ETimingProfilerTimerType TimerType,FStringView Name,const TCHAR * File,uint32 Line)
```

Реализация для этой записи пока не установлена.

<a id="sym-988152"></a>

## TraceServices::FTimingProfilerProvider::CreateAggregationInternal

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 146 · prototype

```
ITable<FTimingProfilerAggregatedStats> * TraceServices::FTimingProfilerProvider::CreateAggregationInternal(TArray<const ITimingProfilerTimeline * > & IncludedTimelines,const FCreateAggregationParams & Params) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988078)

<a id="sym-988153"></a>

## TraceServices::FTimingProfilerProvider::CreateButterflyInternal

Source/Developer/TraceServices/Private/Model/TimingProfilerPrivate.h, строка 147 · prototype

```
ITimingProfilerButterfly * TraceServices::FTimingProfilerProvider::CreateButterflyInternal(TArray<const ITimingProfilerTimeline * > & IncludedTimelines,const FCreateButterflyParams & Params) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988097)

<a id="sym-988154"></a>

## LLM_DECLARE_TAG

Source/Developer/TraceServices/Private/ModuleService.cpp, строка 10 · prototype

```
LLM_DECLARE_TAG(Insights_TraceServices)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-988155"></a>

## TraceServices::FModuleService::FModuleService

Source/Developer/TraceServices/Private/ModuleService.cpp, строка 17 · function

```
TraceServices::FModuleService::FModuleService()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-988156"></a>

## TraceServices::FModuleService::Initialize

Source/Developer/TraceServices/Private/ModuleService.cpp, строка 21 · function

```
void TraceServices::FModuleService::Initialize()
```

AST · строки 21–41

```
23 Если (bIsInitialized)
25   Завершает вызов без значения
28 Объявляет — TArray<IModule*> Modules = IModularFeatures::Get().GetModularFeatureImplementations<IModule>(ModuleFeatureName);
29 Перебор — for (IModule* Module : Modules)
31   Объявляет — FModuleInfo ModuleInfo;
32   Вызывает Module->GetModuleInfo(ModuleInfo)
33   Вызывает ModulesMap.Add(ModuleInfo.Name, Module)
34   Если (Module->ShouldBeEnabledByDefault())
36     Вызывает EnabledModules.Add(Module)
40 Записывает в bIsInitialized значение true
```

<a id="sym-988157"></a>

## TraceServices::FModuleService::GetAvailableModules

Source/Developer/TraceServices/Private/ModuleService.cpp, строка 43 · function

```
void TraceServices::FModuleService::GetAvailableModules(TArray<FModuleInfo> & OutModules)
```

AST · строки 43–54

```
45 Объявляет — FScopeLock Lock(&CriticalSection);
46 Вызывает Initialize()
47 Вызывает OutModules.Empty(ModulesMap.Num())
48 Перебор — for (const auto& KV : ModulesMap)
50   Объявляет — IModule* Module = KV.Value;
51   Объявляет — FModuleInfo& ModuleInfo = OutModules.AddDefaulted_GetRef();
52   Вызывает Module->GetModuleInfo(ModuleInfo)
```

<a id="sym-988158"></a>

## TraceServices::FModuleService::GetAvailableModulesEx

Source/Developer/TraceServices/Private/ModuleService.cpp, строка 56 · function

```
void TraceServices::FModuleService::GetAvailableModulesEx(TArray<FModuleInfoEx> & OutModules)
```

AST · строки 56–68

```
58 Объявляет — FScopeLock Lock(&CriticalSection);
59 Вызывает Initialize()
60 Вызывает OutModules.Empty(ModulesMap.Num())
61 Перебор — for (const auto& KV : ModulesMap)
63   Объявляет — IModule* Module = KV.Value;
64   Объявляет — FModuleInfoEx& ModuleInfoEx = OutModules.AddDefaulted_GetRef();
65   Вызывает Module->GetModuleInfo(ModuleInfoEx.Info)
66   Записывает в ModuleInfoEx.bIsEnabled значение EnabledModules.Contains(Module)
```

<a id="sym-988159"></a>

## TraceServices::FModuleService::GetEnabledModules

Source/Developer/TraceServices/Private/ModuleService.cpp, строка 70 · function

```
void TraceServices::FModuleService::GetEnabledModules(TArray<FModuleInfo> & OutModules)
```

AST · строки 70–80

```
72 Объявляет — FScopeLock Lock(&CriticalSection);
73 Вызывает Initialize()
74 Вызывает OutModules.Empty(ModulesMap.Num())
75 Перебор — for (IModule* Module : EnabledModules)
77   Объявляет — FModuleInfo& ModuleInfo = OutModules.AddDefaulted_GetRef();
78   Вызывает Module->GetModuleInfo(ModuleInfo)
```

<a id="sym-988160"></a>

## TraceServices::FModuleService::SetModuleEnabled

Source/Developer/TraceServices/Private/ModuleService.cpp, строка 82 · function

```
void TraceServices::FModuleService::SetModuleEnabled(const FName & ModuleName,bool bEnabled)
```

AST · строки 82–104

```
84 Объявляет — FScopeLock Lock(&CriticalSection);
85 Вызывает Initialize()
86 Объявляет — IModule** FindIt = ModulesMap.Find(ModuleName);
87 Если (!FindIt)
89   Завершает вызов без значения
91 Объявляет — bool bWasEnabled = !!EnabledModules.Find(*FindIt);
92 Если (bEnabled == bWasEnabled)
94   Завершает вызов без значения
96 Если (bEnabled)
98   Вызывает EnabledModules.Add(*FindIt)
100 Иначе
102   Вызывает EnabledModules.Remove(*FindIt)
```

<a id="sym-988161"></a>

## TraceServices::FModuleService::OnAnalysisBegin

Source/Developer/TraceServices/Private/ModuleService.cpp, строка 106 · function

```
void TraceServices::FModuleService::OnAnalysisBegin(IAnalysisSession & Session)
```

AST · строки 106–115

```
108 Вызывает LLM_SCOPE_BYTAG(Insights_TraceServices)
109 Объявляет — FScopeLock Lock(&CriticalSection);
110 Вызывает Initialize()
111 Перебор — for (IModule* Module : EnabledModules)
113   Вызывает Module->OnAnalysisBegin(Session)
```

<a id="sym-988162"></a>

## TraceServices::FModuleService::GetModuleLoggers

Source/Developer/TraceServices/Private/ModuleService.cpp, строка 117 · function

```
TArray<const TCHAR * > TraceServices::FModuleService::GetModuleLoggers(const FName & ModuleName)
```

AST · строки 117–129

```
119 Объявляет — TArray<const TCHAR*> Loggers;
121 Объявляет — FScopeLock Lock(&CriticalSection);
122 Вызывает Initialize()
123 Объявляет — IModule* FindIt = ModulesMap.FindRef(ModuleName);
124 Если (FindIt)
126   Вызывает FindIt->GetLoggers(Loggers)
128 Возвращает Loggers
```

<a id="sym-988163"></a>

## TraceServices::FModuleService::GetEnabledModulesFromCommandLine

Source/Developer/TraceServices/Private/ModuleService.cpp, строка 131 · function

```
TSet<FName> TraceServices::FModuleService::GetEnabledModulesFromCommandLine(const TCHAR * CommandLine)
```

AST · строки 131–152

```
133 Объявляет — TSet<FName> EnabledModulesFromCommandLine;
135 Если (!CommandLine)
137   Возвращает EnabledModulesFromCommandLine
140 Объявляет — FScopeLock Lock(&CriticalSection);
141 Вызывает Initialize()
142 Перебор — for (const auto& KV : ModulesMap)
144   Объявляет — IModule* Module = KV.Value;
145   Объявляет — const TCHAR* ModuleCommandLineArgument = Module->GetCommandLineArgument();
146   Если (ModuleCommandLineArgument && FParse::Param(CommandLine, ModuleCommandLineArgument))
148     Вызывает EnabledModulesFromCommandLine.Add(KV.Key)
151 Возвращает EnabledModulesFromCommandLine
```

<a id="sym-988164"></a>

## TraceServices::FModuleService::GenerateReports

Source/Developer/TraceServices/Private/ModuleService.cpp, строка 154 · function

```
void TraceServices::FModuleService::GenerateReports(const IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 154–162

```
156 Объявляет — FScopeLock Lock(&CriticalSection);
157 Вызывает Initialize()
158 Перебор — for (IModule* Module : EnabledModules)
160   Вызывает Module->GenerateReports(Session, CmdLine, OutputDirectory)
```

<a id="sym-988165"></a>

## TraceServices::FModuleService::FModuleService

Source/Developer/TraceServices/Private/ModuleServicePrivate.h, строка 20 · prototype

```
TraceServices::FModuleService::FModuleService()
```

[Разбор связанной реализации](symbols-0989.md#sym-988155)

<a id="sym-988166"></a>

## TraceServices::FModuleService::GetAvailableModules

Source/Developer/TraceServices/Private/ModuleServicePrivate.h, строка 22 · prototype

```
void TraceServices::FModuleService::GetAvailableModules(TArray<FModuleInfo> & OutModules)
```

[Разбор связанной реализации](symbols-0989.md#sym-988157)

<a id="sym-988167"></a>

## TraceServices::FModuleService::GetAvailableModulesEx

Source/Developer/TraceServices/Private/ModuleServicePrivate.h, строка 23 · prototype

```
void TraceServices::FModuleService::GetAvailableModulesEx(TArray<FModuleInfoEx> & OutModules)
```

[Разбор связанной реализации](symbols-0989.md#sym-988158)

<a id="sym-988168"></a>

## TraceServices::FModuleService::GetEnabledModules

Source/Developer/TraceServices/Private/ModuleServicePrivate.h, строка 24 · prototype

```
void TraceServices::FModuleService::GetEnabledModules(TArray<FModuleInfo> & OutModules)
```

[Разбор связанной реализации](symbols-0989.md#sym-988159)

<a id="sym-988169"></a>

## TraceServices::FModuleService::SetModuleEnabled

Source/Developer/TraceServices/Private/ModuleServicePrivate.h, строка 25 · prototype

```
void TraceServices::FModuleService::SetModuleEnabled(const FName & ModuleName,bool bEnabled)
```

[Разбор связанной реализации](symbols-0989.md#sym-988160)

<a id="sym-988170"></a>

## TraceServices::FModuleService::GenerateReports

Source/Developer/TraceServices/Private/ModuleServicePrivate.h, строка 26 · prototype

```
void TraceServices::FModuleService::GenerateReports(const IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0989.md#sym-988164)

<a id="sym-988171"></a>

## TraceServices::FModuleService::OnAnalysisBegin

Source/Developer/TraceServices/Private/ModuleServicePrivate.h, строка 28 · prototype

```
void TraceServices::FModuleService::OnAnalysisBegin(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988161)

<a id="sym-988172"></a>

## TraceServices::FModuleService::GetModuleLoggers

Source/Developer/TraceServices/Private/ModuleServicePrivate.h, строка 30 · prototype

```
TArray<const TCHAR * > TraceServices::FModuleService::GetModuleLoggers(const FName & ModuleName)
```

[Разбор связанной реализации](symbols-0989.md#sym-988162)

<a id="sym-988173"></a>

## TraceServices::FModuleService::Initialize

Source/Developer/TraceServices/Private/ModuleServicePrivate.h, строка 33 · prototype

```
void TraceServices::FModuleService::Initialize()
```

[Разбор связанной реализации](symbols-0989.md#sym-988156)

<a id="sym-988174"></a>

## TraceServices::FModuleService::GetEnabledModulesFromCommandLine

Source/Developer/TraceServices/Private/ModuleServicePrivate.h, строка 34 · prototype

```
TSet<FName> TraceServices::FModuleService::GetEnabledModulesFromCommandLine(const TCHAR * CommandLine)
```

[Разбор связанной реализации](symbols-0989.md#sym-988163)

<a id="sym-988175"></a>

## TraceServices::FCookProfilerModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/CookProfilerModule.cpp, строка 12 · function

```
void TraceServices::FCookProfilerModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

AST · строки 12–18

```
14 Объявляет — static const FName CookProfilerModuleName("TraceModule_CookProfiler");
16 Записывает в OutModuleInfo.Name значение CookProfilerModuleName
17 Записывает в OutModuleInfo.DisplayName значение TEXT("Cook Profiling")
```

<a id="sym-988176"></a>

## TraceServices::FCookProfilerModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/CookProfilerModule.cpp, строка 20 · function

```
void TraceServices::FCookProfilerModule::OnAnalysisBegin(IAnalysisSession & Session)
```

AST · строки 20–25

```
22 Объявляет — TSharedPtr<FCookProfilerProvider> CookProfilerProvider = MakeShared<FCookProfilerProvider>(Session);
23 Вызывает Session.AddProvider(GetCookProfilerProviderName(), CookProfilerProvider, CookProfilerProvider)
24 Вызывает Session.AddAnalyzer(new FCookAnalyzer(Session, *CookProfilerProvider))
```

<a id="sym-988177"></a>

## TraceServices::FCookProfilerModule::GetLoggers

Source/Developer/TraceServices/Private/Modules/CookProfilerModule.cpp, строка 27 · function

```
void TraceServices::FCookProfilerModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 27–30

```
29 Вызывает OutLoggers.Add(TEXT("CookProfiler"))
```

<a id="sym-988178"></a>

## TraceServices::GetCookProfilerProviderName

Source/Developer/TraceServices/Private/Modules/CookProfilerModule.cpp, строка 32 · function

```
FName TraceServices::GetCookProfilerProviderName()
```

AST · строки 32–36

```
34 Объявляет — static const FName Name("CookProfilerProvider");
35 Возвращает Name
```

<a id="sym-988179"></a>

## TraceServices::ReadCookProfilerProvider

Source/Developer/TraceServices/Private/Modules/CookProfilerModule.cpp, строка 38 · function

```
const ICookProfilerProvider * TraceServices::ReadCookProfilerProvider(const IAnalysisSession & Session)
```

AST · строки 38–41

```
40 Возвращает Session.ReadProvider<ICookProfilerProvider>(GetCookProfilerProviderName())
```

<a id="sym-988180"></a>

## TraceServices::EditCookProfilerProvider

Source/Developer/TraceServices/Private/Modules/CookProfilerModule.cpp, строка 43 · function

```
IEditableCookProfilerProvider * TraceServices::EditCookProfilerProvider(IAnalysisSession & Session)
```

AST · строки 43–46

```
45 Возвращает Session.EditProvider<IEditableCookProfilerProvider>(GetCookProfilerProviderName())
```

<a id="sym-988181"></a>

## TraceServices::FCookProfilerModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/CookProfilerModule.h, строка 14 · prototype

```
void TraceServices::FCookProfilerModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0989.md#sym-988175)

<a id="sym-988182"></a>

## TraceServices::FCookProfilerModule::ShouldBeEnabledByDefault

Source/Developer/TraceServices/Private/Modules/CookProfilerModule.h, строка 16 · function

```
bool TraceServices::FCookProfilerModule::ShouldBeEnabledByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-988183"></a>

## TraceServices::FCookProfilerModule::GetLoggers

Source/Developer/TraceServices/Private/Modules/CookProfilerModule.h, строка 18 · prototype

```
void TraceServices::FCookProfilerModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0989.md#sym-988177)

<a id="sym-988184"></a>

## TraceServices::FCookProfilerModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/CookProfilerModule.h, строка 19 · prototype

```
void TraceServices::FCookProfilerModule::OnAnalysisBegin(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988176)

<a id="sym-988185"></a>

## TraceServices::FCountersModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/CountersModule.cpp, строка 13 · function

```
void TraceServices::FCountersModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

AST · строки 13–19

```
15 Объявляет — static const FName CountersModuleName("TraceModule_Counters");
17 Записывает в OutModuleInfo.Name значение CountersModuleName
18 Записывает в OutModuleInfo.DisplayName значение TEXT("Counters")
```

<a id="sym-988186"></a>

## TraceServices::FCountersModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/CountersModule.cpp, строка 21 · function

```
void TraceServices::FCountersModule::OnAnalysisBegin(IAnalysisSession & Session)
```

AST · строки 21–25

```
23 Объявляет — IEditableCounterProvider& EditableCounterProvider = EditCounterProvider(Session);
24 Вызывает Session.AddAnalyzer(new FCountersAnalyzer(Session, EditableCounterProvider))
```

<a id="sym-988187"></a>

## TraceServices::FCountersModule::GetLoggers

Source/Developer/TraceServices/Private/Modules/CountersModule.cpp, строка 27 · function

```
void TraceServices::FCountersModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 27–30

```
29 Вызывает OutLoggers.Add(TEXT("Counters"))
```

<a id="sym-988188"></a>

## TraceServices::FCountersModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/CountersModule.h, строка 14 · prototype

```
void TraceServices::FCountersModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0989.md#sym-988185)

<a id="sym-988189"></a>

## TraceServices::FCountersModule::GetLoggers

Source/Developer/TraceServices/Private/Modules/CountersModule.h, строка 15 · prototype

```
void TraceServices::FCountersModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0989.md#sym-988187)

<a id="sym-988190"></a>

## TraceServices::FCountersModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/CountersModule.h, строка 16 · prototype

```
void TraceServices::FCountersModule::OnAnalysisBegin(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988186)

<a id="sym-988191"></a>

## TraceServices::FCountersModule::GenerateReports

Source/Developer/TraceServices/Private/Modules/CountersModule.h, строка 17 · function

```
void TraceServices::FCountersModule::GenerateReports(const IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-988192"></a>

## TraceServices::FCsvProfilerModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/CsvProfilerModule.cpp, строка 13 · function

```
void TraceServices::FCsvProfilerModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

AST · строки 13–19

```
15 Объявляет — static const FName CsvProfilerModuleName("TraceModule_CsvProfiler");
17 Записывает в OutModuleInfo.Name значение CsvProfilerModuleName
18 Записывает в OutModuleInfo.DisplayName значение TEXT("CsvProfiler")
```

<a id="sym-988193"></a>

## TraceServices::FCsvProfilerModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/CsvProfilerModule.cpp, строка 21 · function

```
void TraceServices::FCsvProfilerModule::OnAnalysisBegin(IAnalysisSession & Session)
```

AST · строки 21–29

```
23 Объявляет — const IFrameProvider& FrameProvider = ReadFrameProvider(Session);
24 Объявляет — const IThreadProvider& ThreadProvider = ReadThreadProvider(Session);
25 Объявляет — IEditableCounterProvider& EditableCounterProvider = EditCounterProvider(Session);
26 Объявляет — TSharedPtr<FCsvProfilerProvider> CsvProfilerProvider = MakeShared<FCsvProfilerProvider>(Session);
27 Вызывает Session.AddProvider(GetCsvProfilerProviderName(), CsvProfilerProvider)
28 Вызывает Session.AddAnalyzer(new FCsvProfilerAnalyzer(Session, *CsvProfilerProvider, EditableCounterProvider, FrameProvider, ThreadProvider))
```

<a id="sym-988194"></a>

## TraceServices::FCsvProfilerModule::GenerateReports

Source/Developer/TraceServices/Private/Modules/CsvProfilerModule.cpp, строка 31 · function

```
void TraceServices::FCsvProfilerModule::GenerateReports(const IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 31–41

```
33 Объявляет — const ICsvProfilerProvider* CsvProfilerProvider = ReadCsvProfilerProvider(Session);
34 Если (CsvProfilerProvider)
36   Вызывает CsvProfilerProvider->EnumerateCaptures([CsvProfilerProvider, &OutputDirectory](const FCaptureInfo& CaptureInfo) { Table2Csv(CsvProfilerProvider->GetTable(CaptureInfo.Id), *(FString(OutputDirectory) / TEXT("CsvProfiler") / CaptureInfo.Filename)); })
```

<a id="sym-988195"></a>

## TraceServices::FCsvProfilerModule::GenerateReports::__anon582120f40102

Source/Developer/TraceServices/Private/Modules/CsvProfilerModule.cpp, строка 37 · function

```
TraceServices::FCsvProfilerModule::GenerateReports::__anon582120f40102(const FCaptureInfo& CaptureInfo)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [CsvProfilerProvider, &OutputDirectory]
38 Вызывает Table2Csv(CsvProfilerProvider->GetTable(CaptureInfo.Id), *(FString(OutputDirectory) / TEXT("CsvProfiler") / CaptureInfo.Filename))
```

<a id="sym-988196"></a>

## TraceServices::GetCsvProfilerProviderName

Source/Developer/TraceServices/Private/Modules/CsvProfilerModule.cpp, строка 43 · function

```
FName TraceServices::GetCsvProfilerProviderName()
```

AST · строки 43–47

```
45 Объявляет — static const FName Name("CsvProfilerProvider");
46 Возвращает Name
```

<a id="sym-988197"></a>

## TraceServices::ReadCsvProfilerProvider

Source/Developer/TraceServices/Private/Modules/CsvProfilerModule.cpp, строка 49 · function

```
const ICsvProfilerProvider * TraceServices::ReadCsvProfilerProvider(const IAnalysisSession & Session)
```

AST · строки 49–52

```
51 Возвращает Session.ReadProvider<ICsvProfilerProvider>(GetCsvProfilerProviderName())
```

<a id="sym-988198"></a>

## TraceServices::FCsvProfilerModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/CsvProfilerModule.h, строка 14 · prototype

```
void TraceServices::FCsvProfilerModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0989.md#sym-988192)

<a id="sym-988199"></a>

## TraceServices::FCsvProfilerModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/CsvProfilerModule.h, строка 15 · prototype

```
void TraceServices::FCsvProfilerModule::OnAnalysisBegin(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988193)

<a id="sym-988200"></a>

## TraceServices::FCsvProfilerModule::GenerateReports

Source/Developer/TraceServices/Private/Modules/CsvProfilerModule.h, строка 16 · prototype

```
void TraceServices::FCsvProfilerModule::GenerateReports(const IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0989.md#sym-988194)

<a id="sym-988201"></a>

## TraceServices::FDiagnosticsModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/DiagnosticsModule.cpp, строка 11 · function

```
void TraceServices::FDiagnosticsModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

AST · строки 11–17

```
13 Объявляет — static const FName DiagnosticsModuleName("TraceModule_Diagnostics");
15 Записывает в OutModuleInfo.Name значение DiagnosticsModuleName
16 Записывает в OutModuleInfo.DisplayName значение TEXT("Diagnostics")
```

<a id="sym-988202"></a>

## TraceServices::FDiagnosticsModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/DiagnosticsModule.cpp, строка 19 · function

```
void TraceServices::FDiagnosticsModule::OnAnalysisBegin(IAnalysisSession & Session)
```

AST · строки 19–25

```
21 Объявляет — TSharedPtr<FDiagnosticsProvider> DiagnosticsProvider = MakeShared<FDiagnosticsProvider>(Session);
22 Вызывает Session.AddProvider(GetDiagnosticsProviderName(), DiagnosticsProvider)
24 Вызывает Session.AddAnalyzer(new FDiagnosticsAnalyzer(Session, DiagnosticsProvider.Get()))
```

<a id="sym-988203"></a>

## TraceServices::FDiagnosticsModule::GetLoggers

Source/Developer/TraceServices/Private/Modules/DiagnosticsModule.cpp, строка 27 · function

```
void TraceServices::FDiagnosticsModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 27–30

```
29 Вызывает OutLoggers.Add(TEXT("Diagnostics"))
```

<a id="sym-988204"></a>

## TraceServices::FDiagnosticsModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/DiagnosticsModule.h, строка 14 · prototype

```
void TraceServices::FDiagnosticsModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0989.md#sym-988201)

<a id="sym-988205"></a>

## TraceServices::FDiagnosticsModule::GetLoggers

Source/Developer/TraceServices/Private/Modules/DiagnosticsModule.h, строка 15 · prototype

```
void TraceServices::FDiagnosticsModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0989.md#sym-988203)

<a id="sym-988206"></a>

## TraceServices::FDiagnosticsModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/DiagnosticsModule.h, строка 16 · prototype

```
void TraceServices::FDiagnosticsModule::OnAnalysisBegin(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988202)

<a id="sym-988207"></a>

## TraceServices::BookmarksToCsv

Source/Developer/TraceServices/Private/Modules/LoadTimeProfilerModule.cpp, строка 15 · function

```
void TraceServices::BookmarksToCsv(const IBookmarkProvider & BookmarkProvider,const TCHAR * Filename,double CaptureStartTime,double CaptureEndTime)
```

AST · строки 15–26

```
17 Объявляет — TSharedPtr<FArchive> BookmarksOutputFile = MakeShareable(IFileManager::Get().CreateFileWriter(Filename));
18 Объявляет — const char* Header = "Name, Timestamp\n";
19 Вызывает BookmarksOutputFile->Serialize((void*)Header, strlen(Header))
20 Вызывает BookmarkProvider.EnumerateBookmarks(CaptureStartTime, CaptureEndTime, [&BookmarksOutputFile](const FBookmark& Bookmark) { FString Line = FString::Printf(TEXT("%s,%.4f\n"), Bookmark.Text, Bookmark.Time); auto AnsiLine = StringCast<ANSICHAR>(*Line); BookmarksOutputFile->Serialize((void*)AnsiLine.Get(), AnsiLine.Length()); })
```

<a id="sym-988208"></a>

## TraceServices::BookmarksToCsv::__anon8f20fef70102

Source/Developer/TraceServices/Private/Modules/LoadTimeProfilerModule.cpp, строка 21 · function

```
TraceServices::BookmarksToCsv::__anon8f20fef70102(const FBookmark& Bookmark)
```

Лямбда AST · строки 21–25

```
20 Захват лямбды — [&BookmarksOutputFile]
22 Объявляет — FString Line = FString::Printf(TEXT("%s,%.4f\n"), Bookmark.Text, Bookmark.Time);
23 Объявляет — auto AnsiLine = StringCast<ANSICHAR>(*Line);
24 Вызывает BookmarksOutputFile->Serialize((void*)AnsiLine.Get(), AnsiLine.Length())
```

<a id="sym-988209"></a>

## TraceServices::FLoadTimeProfilerModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/LoadTimeProfilerModule.cpp, строка 28 · function

```
void TraceServices::FLoadTimeProfilerModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

AST · строки 28–34

```
30 Объявляет — static const FName LoadTimeProfilerModuleName("TraceModule_LoadTimeProfiler");
32 Записывает в OutModuleInfo.Name значение LoadTimeProfilerModuleName
33 Записывает в OutModuleInfo.DisplayName значение TEXT("Asset Loading")
```

<a id="sym-988210"></a>

## TraceServices::FLoadTimeProfilerModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/LoadTimeProfilerModule.cpp, строка 36 · function

```
void TraceServices::FLoadTimeProfilerModule::OnAnalysisBegin(IAnalysisSession & Session)
```

AST · строки 36–44

```
38 Объявляет — TSharedPtr<FLoadTimeProfilerProvider> LoadTimeProfilerProvider = MakeShared<FLoadTimeProfilerProvider>(Session, EditCounterProvider(Session));
39 Вызывает Session.AddProvider(GetLoadTimeProfilerProviderName(), LoadTimeProfilerProvider)
40 Вызывает Session.AddAnalyzer(new FAsyncLoadingTraceAnalyzer(Session, *LoadTimeProfilerProvider))
41 Объявляет — TSharedPtr<FFileActivityProvider> FileActivityProvider = MakeShared<FFileActivityProvider>(Session);
42 Вызывает Session.AddProvider(GetFileActivityProviderName(), FileActivityProvider)
43 Вызывает Session.AddAnalyzer(new FPlatformFileTraceAnalyzer(Session, *FileActivityProvider))
```

<a id="sym-988211"></a>

## TraceServices::FLoadTimeProfilerModule::GetLoggers

Source/Developer/TraceServices/Private/Modules/LoadTimeProfilerModule.cpp, строка 46 · function

```
void TraceServices::FLoadTimeProfilerModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 46–50

```
48 Вызывает OutLoggers.Add(TEXT("LoadTime"))
49 Вызывает OutLoggers.Add(TEXT("PlatformFile"))
```

<a id="sym-988212"></a>

## TraceServices::FLoadTimeProfilerModule::GenerateReports

Source/Developer/TraceServices/Private/Modules/LoadTimeProfilerModule.cpp, строка 52 · function

```
void TraceServices::FLoadTimeProfilerModule::GenerateReports(const IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 52–106

```
54 Объявляет — double CaptureStartTime = -DBL_MAX;
55 Объявляет — double CaptureEndTime = DBL_MAX;
56 Объявляет — const IBookmarkProvider& BookmarkProvider = ReadBookmarkProvider(Session);
57 Объявляет — FString BeginCaptureBookmarkName;
58 Вызывает FParse::Value(CmdLine, TEXT("-BeginCaptureBookmark="), BeginCaptureBookmarkName)
59 Объявляет — FString EndCaptureBookmarkName;
60 Вызывает FParse::Value(CmdLine, TEXT("-EndCaptureBookmark="), EndCaptureBookmarkName)
63 Вызывает BookmarkProvider.EnumerateBookmarks(0.0, DBL_MAX, [BeginCaptureBookmarkName, EndCaptureBookmarkName, &CaptureStartTime, &CaptureEndTime](const FBookmark& Bookmark) { if (CaptureStartTime == -DBL_MAX && !BeginCaptureBookmarkName.IsEmpty() && BeginCaptureBookmarkName == Bookmark.Text) { CaptureStartTime = Bookmark.Time; } if (CaptureEndTime == DBL_MAX && !EndCaptureBookmarkName.IsEmpty() && EndCaptureBookmarkName == Bookmark.Text) { CaptureEndTime = Bookmark.Time; } })
74 Если (CaptureStartTime == -DBL_MAX)
76   Записывает в CaptureStartTime значение 0.0
78 Если (CaptureEndTime == DBL_MAX)
80   Записывает в CaptureEndTime значение Session.GetDurationSeconds()
83 Объявляет — const ILoadTimeProfilerProvider* LoadTimeProfiler = ReadLoadTimeProfilerProvider(Session);
84 Объявляет — FString ReportDirectory = FString(OutputDirectory) / TEXT("LoadTimeProfiler");
85 Если (LoadTimeProfiler)
87   Объявляет — TUniquePtr<ITable<FPackagesTableRow>> PackagesTable(LoadTimeProfiler->CreatePackageDetailsTable(CaptureStartTime, CaptureEndTime));
88   Вызывает Table2Csv(*PackagesTable.Get(), *(ReportDirectory / TEXT("Packages.csv")))
89   Объявляет — TUniquePtr<ITable<FExportsTableRow>> ExportsTable(LoadTimeProfiler->CreateExportDetailsTable(CaptureStartTime, CaptureEndTime));
90   Вызывает Table2Csv(*ExportsTable.Get(), *(ReportDirectory / TEXT("Exports.csv")))
91   Объявляет — TUniquePtr<ITable<FRequestsTableRow>> RequestsTable(LoadTimeProfiler->CreateRequestsTable(CaptureStartTime, CaptureEndTime));
92   Вызывает Table2Csv(*RequestsTable.Get(), *(ReportDirectory / TEXT("Requests.csv")))
94 Объявляет — const IFileActivityProvider* FileActivityProvider = ReadFileActivityProvider(Session);
95 Если (FileActivityProvider)
97   Вызывает Table2Csv(FileActivityProvider->GetFileActivityTable(), *(FString(ReportDirectory) / TEXT("FileActivity.csv")))
99 Если (CaptureStartTime > 0.0 || CaptureEndTime < Session.GetDurationSeconds())
101   Объявляет — TSharedPtr<FArchive> CaptureSummaryOutputFile = MakeShareable(IFileManager::Get().CreateFileWriter(*(ReportDirectory / TEXT("CaptureSummary.txt"))));
102   Объявляет — FString SummaryLine = FString::Printf(TEXT("Capture start: %f\r\nCapture end: %f\r\nCapture duration: %f"), CaptureStartTime, CaptureEndTime, CaptureEndTime - CaptureStartTime);
103   Вызывает CaptureSummaryOutputFile->Serialize(TCHAR_TO_ANSI(*SummaryLine), SummaryLine.Len())
105 Вызывает BookmarksToCsv(BookmarkProvider, *(FString(ReportDirectory) / TEXT("Bookmarks.csv")), CaptureStartTime, CaptureEndTime)
```

<a id="sym-988213"></a>

## TraceServices::FLoadTimeProfilerModule::GenerateReports::__anon8f20fef70202

Source/Developer/TraceServices/Private/Modules/LoadTimeProfilerModule.cpp, строка 64 · function

```
TraceServices::FLoadTimeProfilerModule::GenerateReports::__anon8f20fef70202(const FBookmark& Bookmark)
```

Лямбда AST · строки 64–73

```
63 Захват лямбды — [BeginCaptureBookmarkName, EndCaptureBookmarkName, &CaptureStartTime, &CaptureEndTime]
65 Если (CaptureStartTime == -DBL_MAX && !BeginCaptureBookmarkName.IsEmpty() && BeginCaptureBookmarkName == Bookmark.Text)
67   Записывает в CaptureStartTime значение Bookmark.Time
69 Если (CaptureEndTime == DBL_MAX && !EndCaptureBookmarkName.IsEmpty() && EndCaptureBookmarkName == Bookmark.Text)
71   Записывает в CaptureEndTime значение Bookmark.Time
```

<a id="sym-988214"></a>

## TraceServices::GetLoadTimeProfilerProviderName

Source/Developer/TraceServices/Private/Modules/LoadTimeProfilerModule.cpp, строка 108 · function

```
FName TraceServices::GetLoadTimeProfilerProviderName()
```

AST · строки 108–112

```
110 Объявляет — static const FName Name("LoadTimeProfilerProvider");
111 Возвращает Name
```

<a id="sym-988215"></a>

## TraceServices::ReadLoadTimeProfilerProvider

Source/Developer/TraceServices/Private/Modules/LoadTimeProfilerModule.cpp, строка 114 · function

```
const ILoadTimeProfilerProvider * TraceServices::ReadLoadTimeProfilerProvider(const IAnalysisSession & Session)
```

AST · строки 114–117

```
116 Возвращает Session.ReadProvider<ILoadTimeProfilerProvider>(GetLoadTimeProfilerProviderName())
```

<a id="sym-988216"></a>

## TraceServices::GetFileActivityProviderName

Source/Developer/TraceServices/Private/Modules/LoadTimeProfilerModule.cpp, строка 119 · function

```
FName TraceServices::GetFileActivityProviderName()
```

AST · строки 119–123

```
121 Объявляет — static const FName Name("FileActivityProvider");
122 Возвращает Name
```

<a id="sym-988217"></a>

## TraceServices::ReadFileActivityProvider

Source/Developer/TraceServices/Private/Modules/LoadTimeProfilerModule.cpp, строка 125 · function

```
const IFileActivityProvider * TraceServices::ReadFileActivityProvider(const IAnalysisSession & Session)
```

AST · строки 125–128

```
127 Возвращает Session.ReadProvider<IFileActivityProvider>(GetFileActivityProviderName())
```

<a id="sym-988218"></a>

## TraceServices::FLoadTimeProfilerModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/LoadTimeProfilerModule.h, строка 14 · prototype

```
void TraceServices::FLoadTimeProfilerModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0989.md#sym-988209)

<a id="sym-988219"></a>

## TraceServices::FLoadTimeProfilerModule::ShouldBeEnabledByDefault

Source/Developer/TraceServices/Private/Modules/LoadTimeProfilerModule.h, строка 16 · function

```
bool TraceServices::FLoadTimeProfilerModule::ShouldBeEnabledByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-988220"></a>

## TraceServices::FLoadTimeProfilerModule::GetLoggers

Source/Developer/TraceServices/Private/Modules/LoadTimeProfilerModule.h, строка 18 · prototype

```
void TraceServices::FLoadTimeProfilerModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0989.md#sym-988211)

<a id="sym-988221"></a>

## TraceServices::FLoadTimeProfilerModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/LoadTimeProfilerModule.h, строка 19 · prototype

```
void TraceServices::FLoadTimeProfilerModule::OnAnalysisBegin(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988210)

<a id="sym-988222"></a>

## TraceServices::FLoadTimeProfilerModule::GenerateReports

Source/Developer/TraceServices/Private/Modules/LoadTimeProfilerModule.h, строка 20 · prototype

```
void TraceServices::FLoadTimeProfilerModule::GenerateReports(const IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0989.md#sym-988212)

<a id="sym-988223"></a>

## TraceServices::FMemoryModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/MemoryModule.cpp, строка 18 · function

```
void TraceServices::FMemoryModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

AST · строки 18–24

```
20 Объявляет — static const FName MemoryModuleName("TraceModule_Memory");
22 Записывает в OutModuleInfo.Name значение MemoryModuleName
23 Записывает в OutModuleInfo.DisplayName значение TEXT("Memory")
```

<a id="sym-988224"></a>

## TraceServices::FMemoryModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/MemoryModule.cpp, строка 26 · function

```
void TraceServices::FMemoryModule::OnAnalysisBegin(IAnalysisSession & Session)
```

AST · строки 26–51

```
29 Объявляет — TSharedPtr<FMemoryProvider> MemoryProvider = MakeShared<FMemoryProvider>(Session);
30 Вызывает Session.AddProvider(GetMemoryProviderName(), MemoryProvider)
31 Вызывает Session.AddAnalyzer(new FMemoryAnalyzer(Session, MemoryProvider.Get()))
35 Вызывает Session.AddAnalyzer(new FModuleAnalyzer(Session))
38 Объявляет — TSharedPtr<FCallstacksProvider> CallstacksProvider = MakeShared<FCallstacksProvider>(Session);
39 Вызывает Session.AddProvider(GetCallstacksProviderName(), CallstacksProvider)
40 Вызывает Session.AddAnalyzer(new FCallstacksAnalyzer(Session, CallstacksProvider.Get()))
43 Объявляет — TSharedPtr<FMetadataProvider> MetadataProvider = MakeShared<FMetadataProvider>(Session);
44 Вызывает Session.AddProvider(GetMetadataProviderName(), MetadataProvider, MetadataProvider)
45 Вызывает Session.AddAnalyzer(new FMetadataAnalysis(Session, MetadataProvider.Get()))
48 Объявляет — TSharedPtr<FAllocationsProvider> AllocationsProvider = MakeShared<FAllocationsProvider>(Session, *MetadataProvider);
49 Вызывает Session.AddProvider(GetAllocationsProviderName(), AllocationsProvider, AllocationsProvider)
50 Вызывает Session.AddAnalyzer(new FAllocationsAnalyzer(Session, *AllocationsProvider, *MetadataProvider))
```

<a id="sym-988225"></a>

## TraceServices::FMemoryModule::GetLoggers

Source/Developer/TraceServices/Private/Modules/MemoryModule.cpp, строка 53 · function

```
void TraceServices::FMemoryModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 53–56

```
55 Вызывает OutLoggers.Add(TEXT("Memory"))
```

<a id="sym-988226"></a>

## TraceServices::FMemoryModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/MemoryModule.h, строка 14 · prototype

```
void TraceServices::FMemoryModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0989.md#sym-988223)

<a id="sym-988227"></a>

## TraceServices::FMemoryModule::GetLoggers

Source/Developer/TraceServices/Private/Modules/MemoryModule.h, строка 15 · prototype

```
void TraceServices::FMemoryModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0989.md#sym-988225)

<a id="sym-988228"></a>

## TraceServices::FMemoryModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/MemoryModule.h, строка 16 · prototype

```
void TraceServices::FMemoryModule::OnAnalysisBegin(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988224)

<a id="sym-988229"></a>

## TraceServices::FNetProfilerModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/NetProfilerModule.cpp, строка 12 · function

```
void TraceServices::FNetProfilerModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

AST · строки 12–18

```
14 Объявляет — static const FName ModuleName("TraceModule_NetProfiler");
16 Записывает в OutModuleInfo.Name значение ModuleName
17 Записывает в OutModuleInfo.DisplayName значение TEXT("NetProfiler")
```

<a id="sym-988230"></a>

## TraceServices::FNetProfilerModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/NetProfilerModule.cpp, строка 20 · function

```
void TraceServices::FNetProfilerModule::OnAnalysisBegin(IAnalysisSession & Session)
```

AST · строки 20–26

```
22 Объявляет — TSharedPtr<FNetProfilerProvider> NetProfilerProvider = MakeShared<FNetProfilerProvider>(Session);
23 Вызывает Session.AddProvider(GetNetProfilerProviderName(), NetProfilerProvider)
25 Вызывает Session.AddAnalyzer(new FNetTraceAnalyzer(Session, *NetProfilerProvider))
```

<a id="sym-988231"></a>

## TraceServices::FNetProfilerModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/NetProfilerModule.h, строка 14 · prototype

```
void TraceServices::FNetProfilerModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0989.md#sym-988229)

<a id="sym-988232"></a>

## TraceServices::FNetProfilerModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/NetProfilerModule.h, строка 15 · prototype

```
void TraceServices::FNetProfilerModule::OnAnalysisBegin(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988230)

<a id="sym-988233"></a>

## TraceServices::FObjectModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/ObjectModule.cpp, строка 11 · function

```
void TraceServices::FObjectModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

AST · строки 11–17

```
13 Объявляет — static const FName ObjectModuleName("TraceModule_Object");
15 Записывает в OutModuleInfo.Name значение ObjectModuleName
16 Записывает в OutModuleInfo.DisplayName значение TEXT("Object")
```

<a id="sym-988234"></a>

## TraceServices::FObjectModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/ObjectModule.cpp, строка 19 · function

```
void TraceServices::FObjectModule::OnAnalysisBegin(IAnalysisSession & Session)
```

AST · строки 19–28

```
21 Объявляет — TSharedPtr<FObjectProvider> ObjectProvider = MakeShared<FObjectProvider>(Session);
22 Вызывает Session.AddProvider(GetObjectProviderName(), ObjectProvider, ObjectProvider)
23 Объявляет — IEditableObjectProvider* EditableObjectProvider = EditObjectProvider(Session);
24 Если (EditableObjectProvider)
26   Вызывает Session.AddAnalyzer(new FObjectAnalyzer(Session, *EditableObjectProvider))
```

<a id="sym-988235"></a>

## TraceServices::GetObjectProviderName

Source/Developer/TraceServices/Private/Modules/ObjectModule.cpp, строка 30 · function

```
FName TraceServices::GetObjectProviderName()
```

AST · строки 30–34

```
32 Объявляет — static const FName Name("ObjectProvider");
33 Возвращает Name
```

<a id="sym-988236"></a>

## TraceServices::ReadObjectProvider

Source/Developer/TraceServices/Private/Modules/ObjectModule.cpp, строка 36 · function

```
const IObjectProvider * TraceServices::ReadObjectProvider(const IAnalysisSession & Session)
```

AST · строки 36–39

```
38 Возвращает Session.ReadProvider<IObjectProvider>(GetObjectProviderName())
```

<a id="sym-988237"></a>

## TraceServices::EditObjectProvider

Source/Developer/TraceServices/Private/Modules/ObjectModule.cpp, строка 41 · function

```
IEditableObjectProvider * TraceServices::EditObjectProvider(IAnalysisSession & Session)
```

AST · строки 41–44

```
43 Возвращает Session.EditProvider<IEditableObjectProvider>(GetObjectProviderName())
```

<a id="sym-988238"></a>

## TraceServices::FObjectModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/ObjectModule.h, строка 13 · prototype

```
void TraceServices::FObjectModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0989.md#sym-988233)

<a id="sym-988239"></a>

## TraceServices::FObjectModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/ObjectModule.h, строка 14 · prototype

```
void TraceServices::FObjectModule::OnAnalysisBegin(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988234)

<a id="sym-988240"></a>

## TraceServices::FPlatformEventsModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/PlatformEventsModule.cpp, строка 13 · function

```
void TraceServices::FPlatformEventsModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

AST · строки 13–19

```
15 Объявляет — static const FName PlatformEventsModuleName("TraceModule_PlatformEvents");
17 Записывает в OutModuleInfo.Name значение PlatformEventsModuleName
18 Записывает в OutModuleInfo.DisplayName значение TEXT("PlatformEvents")
```

<a id="sym-988241"></a>

## TraceServices::FPlatformEventsModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/PlatformEventsModule.cpp, строка 21 · function

```
void TraceServices::FPlatformEventsModule::OnAnalysisBegin(IAnalysisSession & InSession)
```

AST · строки 21–31

```
23 Объявляет — FAnalysisSession& Session = static_cast<FAnalysisSession&>(InSession);
25 Объявляет — TSharedPtr<FContextSwitchesProvider> ContextSwitchesProvider = MakeShared<FContextSwitchesProvider>(Session);
26 Объявляет — TSharedPtr<FStackSamplesProvider> StackSamplesProvider = MakeShared<FStackSamplesProvider>(Session);
28 Вызывает Session.AddProvider(GetContextSwitchesProviderName(), ContextSwitchesProvider)
29 Вызывает Session.AddProvider(GetStackSamplesProviderName(), StackSamplesProvider)
30 Вызывает Session.AddAnalyzer(new FPlatformEventTraceAnalyzer(Session, *ContextSwitchesProvider, *StackSamplesProvider))
```

<a id="sym-988242"></a>

## TraceServices::FPlatformEventsModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/PlatformEventsModule.h, строка 14 · prototype

```
void TraceServices::FPlatformEventsModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0989.md#sym-988240)

<a id="sym-988243"></a>

## TraceServices::FPlatformEventsModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/PlatformEventsModule.h, строка 15 · prototype

```
void TraceServices::FPlatformEventsModule::OnAnalysisBegin(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988241)

<a id="sym-988244"></a>

## TraceServices::FStatsModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/StatsModule.cpp, строка 11 · function

```
void TraceServices::FStatsModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

AST · строки 11–17

```
13 Объявляет — static const FName StatsModuleName("TraceModule_Stats");
15 Записывает в OutModuleInfo.Name значение StatsModuleName
16 Записывает в OutModuleInfo.DisplayName значение TEXT("Stats")
```

<a id="sym-988245"></a>

## TraceServices::FStatsModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/StatsModule.cpp, строка 19 · function

```
void TraceServices::FStatsModule::OnAnalysisBegin(IAnalysisSession & Session)
```

AST · строки 19–23

```
21 Объявляет — IEditableCounterProvider& EditableCounterProvider = EditCounterProvider(Session);
22 Вызывает Session.AddAnalyzer(new FStatsAnalyzer(Session, EditableCounterProvider))
```

<a id="sym-988246"></a>

## TraceServices::FStatsModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/StatsModule.h, строка 14 · prototype

```
void TraceServices::FStatsModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0989.md#sym-988244)

<a id="sym-988247"></a>

## TraceServices::FStatsModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/StatsModule.h, строка 15 · prototype

```
void TraceServices::FStatsModule::OnAnalysisBegin(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988245)

<a id="sym-988248"></a>

## TraceServices::FTasksModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/TasksModule.cpp, строка 13 · function

```
void TraceServices::FTasksModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

AST · строки 13–19

```
15 Объявляет — static const FName TasksModuleName("TraceModule_TasksProfiler");
17 Записывает в OutModuleInfo.Name значение TasksModuleName
18 Записывает в OutModuleInfo.DisplayName значение TEXT("TasksProfiler")
```

<a id="sym-988249"></a>

## TraceServices::FTasksModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/TasksModule.cpp, строка 21 · function

```
void TraceServices::FTasksModule::OnAnalysisBegin(IAnalysisSession & Session)
```

AST · строки 21–26

```
23 Объявляет — TSharedPtr<FTasksProvider> TasksProvider = MakeShared<FTasksProvider>(Session);
24 Вызывает Session.AddProvider(GetTaskProviderName(), TasksProvider)
25 Вызывает Session.AddAnalyzer(new FTasksAnalyzer(Session, *TasksProvider))
```

<a id="sym-988250"></a>

## TraceServices::GetTaskProviderName

Source/Developer/TraceServices/Private/Modules/TasksModule.cpp, строка 28 · function

```
FName TraceServices::GetTaskProviderName()
```

AST · строки 28–32

```
30 Объявляет — static const FName Name("TasksProvider");
31 Возвращает Name
```

<a id="sym-988251"></a>

## TraceServices::ReadTasksProvider

Source/Developer/TraceServices/Private/Modules/TasksModule.cpp, строка 34 · function

```
const ITasksProvider * TraceServices::ReadTasksProvider(const IAnalysisSession & Session)
```

AST · строки 34–37

```
36 Возвращает Session.ReadProvider<ITasksProvider>(GetTaskProviderName())
```

<a id="sym-988252"></a>

## TraceServices::FTasksModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/TasksModule.h, строка 14 · prototype

```
void TraceServices::FTasksModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0989.md#sym-988248)

<a id="sym-988253"></a>

## TraceServices::FTasksModule::ShouldBeEnabledByDefault

Source/Developer/TraceServices/Private/Modules/TasksModule.h, строка 16 · function

```
bool TraceServices::FTasksModule::ShouldBeEnabledByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-988254"></a>

## TraceServices::FTasksModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/TasksModule.h, строка 18 · prototype

```
void TraceServices::FTasksModule::OnAnalysisBegin(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988249)

<a id="sym-988255"></a>

## TraceServices::FTimingProfilerModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/TimingProfilerModule.cpp, строка 17 · function

```
void TraceServices::FTimingProfilerModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

AST · строки 17–23

```
19 Объявляет — static const FName TimingProfilerModuleName("TraceModule_TimingProfiler");
21 Записывает в OutModuleInfo.Name значение TimingProfilerModuleName
22 Записывает в OutModuleInfo.DisplayName значение TEXT("Timing")
```

<a id="sym-988256"></a>

## TraceServices::FTimingProfilerModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/TimingProfilerModule.cpp, строка 25 · function

```
void TraceServices::FTimingProfilerModule::OnAnalysisBegin(IAnalysisSession & InSession)
```

AST · строки 25–46

```
27 Объявляет — FAnalysisSession& Session = static_cast<FAnalysisSession&>(InSession);
29 Объявляет — IEditableThreadProvider& EditableThreadProvider = EditThreadProvider(Session);
32 Объявляет — TSharedPtr<FTimingProfilerProvider> TimingProfilerProvider = MakeShared<FTimingProfilerProvider>(Session);
33 Вызывает Session.AddProvider(GetTimingProfilerProviderName(), TimingProfilerProvider, TimingProfilerProvider)
36 Вызывает Session.AddAnalyzer(new FCpuProfilerAnalyzer(Session, *TimingProfilerProvider, EditableThreadProvider))
39 Вызывает Session.AddAnalyzer(new FOldGpuProfilerAnalyzer(Session, *TimingProfilerProvider))
42 Вызывает Session.AddAnalyzer(new FGpuProfilerAnalyzer(Session, *TimingProfilerProvider, EditCounterProvider(Session)))
45 Вызывает Session.AddAnalyzer(new FVerseAnalyzer(Session, *TimingProfilerProvider))
```

<a id="sym-988257"></a>

## TraceServices::FTimingProfilerModule::GetLoggers

Source/Developer/TraceServices/Private/Modules/TimingProfilerModule.cpp, строка 48 · function

```
void TraceServices::FTimingProfilerModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 48–52

```
50 Вызывает OutLoggers.Add(TEXT("CpuProfiler"))
51 Вызывает OutLoggers.Add(TEXT("GpuProfiler"))
```

<a id="sym-988258"></a>

## TraceServices::GetTimingProfilerProviderName

Source/Developer/TraceServices/Private/Modules/TimingProfilerModule.cpp, строка 54 · function

```
FName TraceServices::GetTimingProfilerProviderName()
```

AST · строки 54–58

```
56 Объявляет — static const FName Name("TimingProfilerProvider");
57 Возвращает Name
```

<a id="sym-988259"></a>

## TraceServices::ReadTimingProfilerProvider

Source/Developer/TraceServices/Private/Modules/TimingProfilerModule.cpp, строка 60 · function

```
const ITimingProfilerProvider * TraceServices::ReadTimingProfilerProvider(const IAnalysisSession & Session)
```

AST · строки 60–63

```
62 Возвращает Session.ReadProvider<ITimingProfilerProvider>(GetTimingProfilerProviderName())
```

<a id="sym-988260"></a>

## TraceServices::EditTimingProfilerProvider

Source/Developer/TraceServices/Private/Modules/TimingProfilerModule.cpp, строка 65 · function

```
IEditableTimingProfilerProvider * TraceServices::EditTimingProfilerProvider(IAnalysisSession & Session)
```

AST · строки 65–68

```
67 Возвращает Session.EditProvider<IEditableTimingProfilerProvider>(GetTimingProfilerProviderName())
```

<a id="sym-988261"></a>

## TraceServices::FTimingProfilerModule::GetModuleInfo

Source/Developer/TraceServices/Private/Modules/TimingProfilerModule.h, строка 14 · prototype

```
void TraceServices::FTimingProfilerModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0989.md#sym-988255)

<a id="sym-988262"></a>

## TraceServices::FTimingProfilerModule::GetLoggers

Source/Developer/TraceServices/Private/Modules/TimingProfilerModule.h, строка 15 · prototype

```
void TraceServices::FTimingProfilerModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0989.md#sym-988257)

<a id="sym-988263"></a>

## TraceServices::FTimingProfilerModule::OnAnalysisBegin

Source/Developer/TraceServices/Private/Modules/TimingProfilerModule.h, строка 16 · prototype

```
void TraceServices::FTimingProfilerModule::OnAnalysisBegin(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988256)

<a id="sym-988264"></a>

## operator !=

Source/Developer/TraceServices/Private/Tests/UnitTests.cpp, строка 9 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPagedArrayFilteringTest,"System.Insights.Analysis.PagedArrayFiltering",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool operator !=(const FInt32Interval & lhs,const FInt32Interval & rhs)
```

AST · строки 9–12

```
11 Возвращает lhs.Min != rhs.Min || lhs.Max != rhs.Max
```

<a id="sym-988265"></a>

## FPagedArrayFilteringTest::RunTest

Source/Developer/TraceServices/Private/Tests/UnitTests.cpp, строка 14 · function

```
bool FPagedArrayFilteringTest::RunTest(const FString & Parameters)
```

AST · строки 14–82

```
16 Объявляет — using namespace TraceServices;
18 Объявляет — TArray<int32> Integers{ 0,1,2,3,4,5,6,7,8,9,10 };
19 Объявляет — TArray<int32> Integer{ 1 };
22 Вызывает TestEqual(TEXT("First index of element found in range"), Algo::LowerBound(Integers, 4), 4)
23 Вызывает TestEqual(TEXT("First index of element not in range"), Algo::LowerBound(Integers, 100), 11)
25 Вызывает TestEqual(TEXT("Upper bound value found in range"), Algo::UpperBound(Integers, 4), 5)
26 Вызывает TestEqual(TEXT("Upper bound value not found in range"), Algo::UpperBound(Integers, 100), 11)
28 Вызывает TestEqual(TEXT("Upper bound value found in single-item range"), Algo::UpperBound(Integer, 10), 1)
30 Объявляет — FSlabAllocator alloc(32 << 20);
31 Объявляет — int32 PageSize = 4;
33 Операция — struct FTimeRegion { double BeginTime; double EndTime; }
39 Объявляет — TPagedArray<FTimeRegion> EmptyLane(alloc, PageSize);
41 Объявляет — TPagedArray<FTimeRegion> OneItemLane(alloc, PageSize);
42 Вызывает OneItemLane.EmplaceBack(FTimeRegion{ 1.0, 2.0 })
44 Объявляет — TPagedArray<FTimeRegion> TestLane(alloc, PageSize);
45 Вызывает TestLane.EmplaceBack(FTimeRegion{ 1.0, 2.0 })
46 Вызывает TestLane.EmplaceBack(FTimeRegion{ 3.0, 4.0 })
47 Вызывает TestLane.EmplaceBack(FTimeRegion{ 5.0, 6.0 })
48 Вызывает TestLane.EmplaceBack(FTimeRegion{ 7.0, 8.0 })
49 Вызывает TestLane.EmplaceBack(FTimeRegion{ 9.0, 10.0 })
50 Вызывает TestLane.EmplaceBack(FTimeRegion{ 11.0, 12.0 })
51 Вызывает TestLane.EmplaceBack(FTimeRegion{ 13.0, 14.0 })
53 Объявляет — FInt32Interval Result;
54 Объявляет — auto BeginProj = [](const FTimeRegion& r) { return r.BeginTime; };
55 Объявляет — auto EndProj = [](const FTimeRegion& r) { return r.EndTime; };
57 Записывает в Result значение GetElementRangeOverlappingGivenRange<FTimeRegion>(EmptyLane, -10.0, 0.0, BeginProj, EndProj)
58 Вызывает TestEqual(TEXT("No overlaps for empty range"), Result, FInt32Interval{ -1,-1 })
60 Записывает в Result значение GetElementRangeOverlappingGivenRange<FTimeRegion>(OneItemLane, -10.0, 10.0, BeginProj, EndProj)
61 Вызывает TestEqual(TEXT("Overlap is interval is larger than element-range"), Result, { 0,0 })
63 Записывает в Result значение GetElementRangeOverlappingGivenRange<FTimeRegion>(TestLane, -10.0, 0.0, BeginProj, EndProj)
64 Вызывает TestEqual(TEXT("No overlaps for interval before element-range"), Result, { -1,-1 })
66 Записывает в Result значение GetElementRangeOverlappingGivenRange<FTimeRegion>(TestLane, 100.0, 200.0, BeginProj, EndProj)
67 Вызывает TestEqual(TEXT("No overlaps for interval after element-range"), Result, { -1,-1 })
70 Записывает в Result значение GetElementRangeOverlappingGivenRange<FTimeRegion>(TestLane, 0, 5, BeginProj, EndProj)
71 Вызывает TestEqual(TEXT("Overlaps for interval earlier to inside element-range"), Result, { 0,2 })
74 Записывает в Result значение GetElementRangeOverlappingGivenRange<FTimeRegion>(TestLane, 4, 8, BeginProj, EndProj)
75 Вызывает TestEqual(TEXT("Overlaps for interval inside element-range"), Result, { 2,3 })
78 Записывает в Result значение GetElementRangeOverlappingGivenRange<FTimeRegion>(TestLane, 11.3, 100, BeginProj, EndProj)
79 Вызывает TestEqual(TEXT("Overlaps for interval inside to after element-range"), Result, { 5,6 })
81 Возвращает !HasAnyErrors()
```

<a id="sym-988266"></a>

## FPagedArrayFilteringTest::RunTest::__anon52cc6b0c0102

Source/Developer/TraceServices/Private/Tests/UnitTests.cpp, строка 54 · function

```
FPagedArrayFilteringTest::RunTest::__anon52cc6b0c0102(const FTimeRegion& r)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — []
54 Возвращает r.BeginTime
```

<a id="sym-988267"></a>

## FPagedArrayFilteringTest::RunTest::__anon52cc6b0c0202

Source/Developer/TraceServices/Private/Tests/UnitTests.cpp, строка 55 · function

```
FPagedArrayFilteringTest::RunTest::__anon52cc6b0c0202(const FTimeRegion& r)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — []
55 Возвращает r.EndTime
```

<a id="sym-988268"></a>

## FTraceServicesModule::GetAnalysisService

Source/Developer/TraceServices/Private/TraceServicesModule.cpp, строка 30 · prototype

```
TSharedPtr<TraceServices::IAnalysisService> FTraceServicesModule::GetAnalysisService()
```

[Разбор связанной реализации](symbols-0989.md#sym-988274)

<a id="sym-988269"></a>

## FTraceServicesModule::GetModuleService

Source/Developer/TraceServices/Private/TraceServicesModule.cpp, строка 31 · prototype

```
TSharedPtr<TraceServices::IModuleService> FTraceServicesModule::GetModuleService()
```

[Разбор связанной реализации](symbols-0989.md#sym-988275)

<a id="sym-988270"></a>

## FTraceServicesModule::CreateAnalysisService

Source/Developer/TraceServices/Private/TraceServicesModule.cpp, строка 32 · prototype

```
TSharedPtr<TraceServices::IAnalysisService> FTraceServicesModule::CreateAnalysisService()
```

[Разбор связанной реализации](symbols-0989.md#sym-988276)

<a id="sym-988271"></a>

## FTraceServicesModule::CreateModuleService

Source/Developer/TraceServices/Private/TraceServicesModule.cpp, строка 33 · prototype

```
TSharedPtr<TraceServices::IModuleService> FTraceServicesModule::CreateModuleService()
```

[Разбор связанной реализации](symbols-0989.md#sym-988277)

<a id="sym-988272"></a>

## FTraceServicesModule::StartupModule

Source/Developer/TraceServices/Private/TraceServicesModule.cpp, строка 35 · prototype

```
void FTraceServicesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0989.md#sym-988278)

<a id="sym-988273"></a>

## FTraceServicesModule::ShutdownModule

Source/Developer/TraceServices/Private/TraceServicesModule.cpp, строка 36 · prototype

```
void FTraceServicesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0989.md#sym-988279)

<a id="sym-988274"></a>

## FTraceServicesModule::GetAnalysisService

Source/Developer/TraceServices/Private/TraceServicesModule.cpp, строка 56 · function

```
TSharedPtr<TraceServices::IAnalysisService> FTraceServicesModule::GetAnalysisService()
```

AST · строки 56–66

```
58 Если (!AnalysisService.IsValid())
60   Вызывает GetModuleService()
62   Вызывает LLM_SCOPE_BYTAG(Insights_TraceServices)
63   Записывает в AnalysisService значение MakeShared<TraceServices::FAnalysisService>(*ModuleService.Get())
65 Возвращает AnalysisService
```

<a id="sym-988275"></a>

## FTraceServicesModule::GetModuleService

Source/Developer/TraceServices/Private/TraceServicesModule.cpp, строка 68 · function

```
TSharedPtr<TraceServices::IModuleService> FTraceServicesModule::GetModuleService()
```

AST · строки 68–76

```
70 Если (!ModuleService.IsValid())
72   Вызывает LLM_SCOPE_BYTAG(Insights_TraceServices)
73   Записывает в ModuleService значение MakeShared<TraceServices::FModuleService>()
75 Возвращает ModuleService
```

<a id="sym-988276"></a>

## FTraceServicesModule::CreateAnalysisService

Source/Developer/TraceServices/Private/TraceServicesModule.cpp, строка 78 · function

```
TSharedPtr<TraceServices::IAnalysisService> FTraceServicesModule::CreateAnalysisService()
```

AST · строки 78–89

```
80 Вызывает checkf(!AnalysisService.IsValid(), TEXT("A AnalysisService already exists."))
81 Вызывает GetModuleService()
84 Вызывает LLM_SCOPE_BYTAG(Insights_TraceServices)
85 Записывает в AnalysisService значение MakeShared<TraceServices::FAnalysisService>(*ModuleService.Get())
88 Возвращает AnalysisService
```

<a id="sym-988277"></a>

## FTraceServicesModule::CreateModuleService

Source/Developer/TraceServices/Private/TraceServicesModule.cpp, строка 91 · function

```
TSharedPtr<TraceServices::IModuleService> FTraceServicesModule::CreateModuleService()
```

AST · строки 91–101

```
93 Вызывает checkf(!ModuleService.IsValid(), TEXT("A ModuleService already exists."))
96 Вызывает LLM_SCOPE_BYTAG(Insights_TraceServices)
97 Записывает в ModuleService значение MakeShared<TraceServices::FModuleService>()
100 Возвращает ModuleService
```

<a id="sym-988278"></a>

## FTraceServicesModule::StartupModule

Source/Developer/TraceServices/Private/TraceServicesModule.cpp, строка 103 · function

```
void FTraceServicesModule::StartupModule()
```

AST · строки 103–122

```
105 Вызывает LLM_SCOPE_BYTAG(Insights_TraceServices)
108 Объявляет — IModuleInterface& TraceAnalysisModule = FModuleManager::LoadModuleChecked<IModuleInterface>("TraceAnalysis");
110 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &TimingProfilerModule)
111 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &CsvProfilerModule)
112 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &CountersModule)
113 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &NetProfilerModule)
114 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &DiagnosticsModule)
115 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &PlatformEventsModule)
116 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &StatsModule)
117 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &LoadTimeProfilerModule)
118 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &MemoryModule)
119 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &TasksModule)
120 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &CookProfilingModule)
121 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &ObjectModule)
```

<a id="sym-988279"></a>

## FTraceServicesModule::ShutdownModule

Source/Developer/TraceServices/Private/TraceServicesModule.cpp, строка 124 · function

```
void FTraceServicesModule::ShutdownModule()
```

AST · строки 124–143

```
126 Вызывает LLM_SCOPE_BYTAG(Insights_TraceServices)
128 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &ObjectModule)
129 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &CookProfilingModule)
130 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &TasksModule)
131 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &MemoryModule)
132 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &LoadTimeProfilerModule)
133 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &StatsModule)
134 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &PlatformEventsModule)
135 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &DiagnosticsModule)
136 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &NetProfilerModule)
137 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &CountersModule)
138 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &CsvProfilerModule)
139 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &TimingProfilerModule)
141 Вызывает AnalysisService.Reset()
142 Вызывает ModuleService.Reset()
```

<a id="sym-988280"></a>

## TraceServices::TCachedPagedArray::TCachedPagedArray

Source/Developer/TraceServices/Public/Common/CachedPagedArray.h, строка 37 · function

```
TraceServices::TCachedPagedArray::TCachedPagedArray(const TCHAR * InCacheId,IAnalysisCache & InCache,uint32 InResidentPages=~0)
```

AST · строки 37–58

```
38 Инициализирует — : Cache(InCache) , CacheId(0) , ResidentPageCount(InResidentPages) , ElementCount(nullptr)
43 Записывает в CacheId значение Cache.GetCacheId(InCacheId)
44 Объявляет — const FMutableMemoryView UserData = Cache.GetUserData(CacheId);
45 Вызывает check(UserData.GetData() && UserData.GetSize() >= sizeof(uint64))
46 Записывает в ElementCount значение (uint64*) UserData.GetData()
48 Вызывает Pages.InsertZeroed(0, NumPages())
50 Если (ResidentPageCount == ~0)
52   Объявляет — const uint32 PageCount = NumPages();
53   Цикл — for(uint32 PageIndex = 0; PageIndex < PageCount; ++PageIndex)
55     Вызывает GetPage(PageIndex)
```

<a id="sym-988281"></a>

## TraceServices::TCachedPagedArray::EmplaceBack

Source/Developer/TraceServices/Public/Common/CachedPagedArray.h, строка 61 · function

```
ItemType & TraceServices::TCachedPagedArray::EmplaceBack(ArgsType &&...Args)
```

Границы Ctags · строки 61–70

```
63 Объявляет — ItemType* Page = GetPageForNextItem();
64 Объявляет — const uint32 IndexInPage = *ElementCount % PageSize;
66 Объявляет — ItemType* ItemPtr = Page + IndexInPage;
67 Операция — ++(*ElementCount)
68 Операция — new (ItemPtr) ItemType(Forward<ArgsType>(Args)...)
69 Возвращает *ItemPtr
```

<a id="sym-988282"></a>

## TraceServices::TCachedPagedArray::operator []

Source/Developer/TraceServices/Public/Common/CachedPagedArray.h, строка 72 · function

```
ItemType & TraceServices::TCachedPagedArray::operator [](uint64 Index)
```

Границы Ctags · строки 72–83

```
74 Вызывает check(Index < *ElementCount)
75 Объявляет — const uint32 PageIndex = static_cast<uint32>(Index / PageSize);
76 Объявляет — const uint32 IndexInPage = static_cast<uint32>(Index % PageSize);
77 Объявляет — ItemType* Page = Pages[PageIndex];
78 Если (!Page)
80   Записывает в Page значение GetPage(PageIndex)
82 Возвращает *(Page + IndexInPage)
```

<a id="sym-988283"></a>

## TraceServices::TCachedPagedArray::NumPages

Source/Developer/TraceServices/Public/Common/CachedPagedArray.h, строка 85 · function

```
uint32 TraceServices::TCachedPagedArray::NumPages() const
```

AST · строки 85–88

```
87 Возвращает static_cast<uint32>((*ElementCount + PageSize - 1) / PageSize)
```

<a id="sym-988284"></a>

## TraceServices::TCachedPagedArray::Num

Source/Developer/TraceServices/Public/Common/CachedPagedArray.h, строка 90 · function

```
uint64 TraceServices::TCachedPagedArray::Num() const
```

AST · строки 90–93

```
92 Возвращает *ElementCount
```

<a id="sym-988285"></a>

## TraceServices::TCachedPagedArray::GetPageForNextItem

Source/Developer/TraceServices/Public/Common/CachedPagedArray.h, строка 100 · function

```
ItemType * TraceServices::TCachedPagedArray::GetPageForNextItem()
```

AST · строки 100–109

```
102 Если (*ElementCount % PageSize == 0)
104   Объявляет — FSharedBuffer& NewPage = ResidentPages.Emplace_GetRef(Cache.CreateBlocks(CacheId, BlocksPerPage));
105   Вызывает Pages.Push((ItemType*)NewPage.GetData())
106   Вызывает EvictPages()
108 Возвращает Pages.Last()
```

<a id="sym-988286"></a>

## TraceServices::TCachedPagedArray::GetItemsFromPage

Source/Developer/TraceServices/Public/Common/CachedPagedArray.h, строка 111 · function

```
void TraceServices::TCachedPagedArray::GetItemsFromPage(uint64 PageIndex,ItemType ** OutFirstItem,ItemType ** OutLastItem) const
```

AST · строки 111–117

```
113 Объявляет — ItemType* Page = GetPage(PageIndex);
114 Объявляет — uint64 Count = PageIndex == Pages.Num() ? (*ElementCount % PageSize) : PageSize;
115 Записывает в *OutFirstItem значение Page
116 Записывает в *OutLastItem значение Page + Count - 1
```

<a id="sym-988287"></a>

## TraceServices::TCachedPagedArray::GetPage

Source/Developer/TraceServices/Public/Common/CachedPagedArray.h, строка 119 · function

```
ItemType * TraceServices::TCachedPagedArray::GetPage(uint32 InPageIndex)
```

AST · строки 119–130

```
121 Объявляет — ItemType* Page = Pages[InPageIndex];
122 Если (!Page)
124   Объявляет — const uint32 BlockIndex = InPageIndex * BlocksPerPage;
125   Объявляет — const FSharedBuffer& Block = ResidentPages.Emplace_GetRef(Cache.GetBlocks(CacheId, BlockIndex, BlocksPerPage));
126   Записывает в Page значение Pages[InPageIndex] = (ItemType*)Block.GetData()
127   Вызывает EvictPages()
129 Возвращает Page
```

<a id="sym-988288"></a>

## TraceServices::TCachedPagedArray::EvictPages

Source/Developer/TraceServices/Public/Common/CachedPagedArray.h, строка 132 · function

```
void TraceServices::TCachedPagedArray::EvictPages()
```

AST · строки 132–143

```
134 Если (uint32(ResidentPages.Num()) > ResidentPageCount)
138   Объявляет — const int32 Index = Pages.Find((ItemType*)ResidentPages[0].GetData());
139   Вызывает check(Index!=INDEX_NONE)
140   Записывает в Pages[Index] значение nullptr
141   Вызывает ResidentPages.RemoveAt(0)
```

<a id="sym-988289"></a>

## TraceServices::TCachedStringStore::TCachedStringStore

Source/Developer/TraceServices/Public/Common/CachedStringStore.h, строка 29 · function

```
TraceServices::TCachedStringStore::TCachedStringStore(const TCHAR * InCacheIdentifier,IAnalysisCache & InCache)
```

AST · строки 29–74

```
30 Инициализирует — : Cache(InCache) , CacheIndex(0)
33 Записывает в CacheIndex значение Cache.GetCacheId(InCacheIdentifier, ECacheFlags_NoGlobalCaching)
34 Объявляет — const FMutableMemoryView UserData = Cache.GetUserData(CacheIndex);
35 Вызывает check(UserData.GetData() && UserData.GetSize() >= sizeof(FPersistentState))
36 Записывает в State значение (FPersistentState*)UserData.GetData()
39 Если (State->BlockCount == 0)
41   Вызывает check(State->BufferLeftBytes == 0)
42   Записывает в BufferCursor значение nullptr
45 Иначе
47   Вызывает check(State->BufferLeftBytes <= BlockSize)
48   Цикл — for (uint32 BlockIndex = 0; BlockIndex < State->BlockCount; ++BlockIndex)
50     Объявляет — FSharedBuffer& Block = Blocks.Add_GetRef(Cache.GetBlocks(CacheIndex, BlockIndex, 1));
51     Вызывает check(!Block.IsNull())
52     Объявляет — CharType* Cursor = (CharType*)Block.GetData();
53     Объявляет — CharType* BlockEnd = (CharType*) ((uint8*) Block.GetData() + BlockSize);
55     Цикл с условием — while (Cursor < BlockEnd && TCString<CharType>::Strlen(Cursor) > 0)
57       Объявляет — const int32 Length = TCString<CharType>::Strlen(Cursor);
58       Если (Length <= 0)
60         Переходит к следующей итерации — continue;
62       Объявляет — const uint32 Hash = GetTypeHash(StringViewType(Cursor));
63       Объявляет — const uint64 Offset = BlockIndex * BlockSize + ((const uint8*)Cursor - (const uint8*)Block.GetData());
64       Вызывает StoredStrings.Add(Hash, TTuple<uint64,const CharType*>(Offset, Cursor))
65       Обновляет Cursor операцией += с Length + 1
68   Вызывает check(Blocks.Num() > 0)
69   Записывает в BufferCursor значение (CharType*) ((uint8*)Blocks.Last().GetData() + (BlockSize - State->BufferLeftBytes))
73 Вызывает check(Blocks.Num() == State->BlockCount)
```

<a id="sym-988290"></a>

## TraceServices::TCachedStringStore::~TCachedStringStore

Source/Developer/TraceServices/Public/Common/CachedStringStore.h, строка 76 · function

```
TraceServices::TCachedStringStore::~TCachedStringStore()
```

AST · строки 76–79

```
78 Вызывает check(Blocks.Num() == State->BlockCount)
```

<a id="sym-988291"></a>

## TraceServices::TCachedStringStore::GetStringAtOffset

Source/Developer/TraceServices/Public/Common/CachedStringStore.h, строка 86 · function

```
const CharType * TraceServices::TCachedStringStore::GetStringAtOffset(uint64 OffsetBytes) const
```

AST · строки 86–96

```
88 Объявляет — const int32 BlockIndex = static_cast<int32>(OffsetBytes / BlockSize);
89 Объявляет — const uint32 OffsetInBlockBytes = static_cast<uint32>(OffsetBytes % BlockSize);
90 Если (BlockIndex >= Blocks.Num())
92   Возвращает nullptr
94 Объявляет — const uint8* BlockStart = (uint8*) Blocks[BlockIndex].GetData();
95 Возвращает (CharType*)(BlockStart + OffsetInBlockBytes)
```

<a id="sym-988292"></a>

## TraceServices::TCachedStringStore::GetOffsetOfString

Source/Developer/TraceServices/Public/Common/CachedStringStore.h, строка 103 · function

```
uint64 TraceServices::TCachedStringStore::GetOffsetOfString(const TCHAR * String) const
```

AST · строки 103–117

```
105 Объявляет — const uint32 Length = FCString::Strlen(String);
106 Объявляет — const FMemoryView View = MakeMemoryView(String,Length);
107 Цикл — for (int32 BlockIndex = 0; BlockIndex < Blocks.Num(); ++BlockIndex)
109   Объявляет — const FSharedBuffer& Block = Blocks[BlockIndex];
110   Если (Block.GetView().Contains(View))
112     Объявляет — const uint32 OffsetInBlock = (UPTRINT)String - (UPTRINT)Block.GetData();
113     Возвращает (BlockIndex * BlockSize) + OffsetInBlock
116 Возвращает ~0
```

<a id="sym-988293"></a>

## TraceServices::TCachedStringStore::Store_GetOffset

Source/Developer/TraceServices/Public/Common/CachedStringStore.h, строка 124 · function

```
uint64 TraceServices::TCachedStringStore::Store_GetOffset(const CharType * String)
```

AST · строки 124–127

```
126 Возвращает StoreInternal(StringViewType(String)).template Get<0>()
```

<a id="sym-988294"></a>

## TraceServices::TCachedStringStore::Store_GetOffset

Source/Developer/TraceServices/Public/Common/CachedStringStore.h, строка 134 · function

```
uint64 TraceServices::TCachedStringStore::Store_GetOffset(const StringViewType String)
```

AST · строки 134–137

```
136 Возвращает StoreInternal(String).template Get<0>()
```

<a id="sym-988295"></a>

## TraceServices::TCachedStringStore::Store_GetString

Source/Developer/TraceServices/Public/Common/CachedStringStore.h, строка 144 · function

```
const CharType * TraceServices::TCachedStringStore::Store_GetString(const CharType * String)
```

AST · строки 144–147

```
146 Возвращает StoreInternal(StringViewType(String)).template Get<1>()
```

<a id="sym-988296"></a>

## TraceServices::TCachedStringStore::Store_GetString

Source/Developer/TraceServices/Public/Common/CachedStringStore.h, строка 154 · function

```
const CharType * TraceServices::TCachedStringStore::Store_GetString(const StringViewType String)
```

AST · строки 154–157

```
156 Возвращает StoreInternal(String).template Get<1>()
```

<a id="sym-988297"></a>

## TraceServices::TCachedStringStore::Num

Source/Developer/TraceServices/Public/Common/CachedStringStore.h, строка 163 · function

```
uint32 TraceServices::TCachedStringStore::Num() const
```

Возвращает результат StoredStrings.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает StoredStrings.Num()
```

<a id="sym-988298"></a>

## TraceServices::TCachedStringStore::AllocatedSize

Source/Developer/TraceServices/Public/Common/CachedStringStore.h, строка 172 · function

```
uint64 TraceServices::TCachedStringStore::AllocatedSize()
```

AST · строки 172–175

```
174 Возвращает (State->BlockCount * BlockSize) - State->BufferLeftBytes
```

<a id="sym-988299"></a>

## TraceServices::TCachedStringStore::StoreInternal

Source/Developer/TraceServices/Public/Common/CachedStringStore.h, строка 179 · function

```
const TTuple<uint64,const CharType * > & TraceServices::TCachedStringStore::StoreInternal(const StringViewType & String)
```

Границы Ctags · строки 179–212

```
181 Объявляет — const uint32 Hash = GetTypeHash(String);
183 Если (TTuple<uint64, const CharType*>* AlreadyStored = StoredStrings.Find(Hash))
185   Возвращает *AlreadyStored
188 Вызывает check(String.Len() > 0)
189 Объявляет — uint32 StringLength = String.Len() + 1;
190 Объявляет — uint32 StringLengthBytes = StringLength * sizeof(CharType);
191 Вызывает check(StringLengthBytes <= BlockSize)
192 Если (State->BufferLeftBytes < StringLengthBytes)
195   Объявляет — FSharedBuffer& Buffer = Blocks.Add_GetRef(Cache.CreateBlocks(CacheIndex, 1));
196   Записывает в BufferCursor значение (CharType*) Buffer.GetData()
197   Операция — ++State->BlockCount
198   Записывает в State->BufferLeftBytes значение BlockSize
201 Объявляет — const CharType* StoreString = BufferCursor;
202 Объявляет — const uint64 StoredOffset = ((Blocks.Num() - 1) * BlockSize) + (BlockSize - State->BufferLeftBytes);
203 Вызывает FMemory::Memcpy(BufferCursor, String.GetData(), (StringLength - 1) * sizeof(CharType))
204 Записывает в BufferCursor[StringLength - 1] значение TEXT('\0')
205 Обновляет State->BufferLeftBytes операцией -= с StringLengthBytes
206 Обновляет BufferCursor операцией += с StringLength
209 Вызывает check(GetStringAtOffset(StoredOffset) == StoreString)
211 Возвращает StoredStrings.Add(Hash, MakeTuple(StoredOffset, StoreString))
```

<a id="sym-988300"></a>

## TraceServices::GetData

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 32 · function

```
const ItemType * TraceServices::GetData(const TPagedArrayPage<ItemType> & Page)
```

AST · строки 32–35

```
34 Возвращает Page.Items
```

<a id="sym-988301"></a>

## TraceServices::GetNum

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 38 · function

```
SIZE_T TraceServices::GetNum(const TPagedArrayPage<ItemType> & Page)
```

AST · строки 38–41

```
40 Возвращает Page.Count
```

<a id="sym-988302"></a>

## TraceServices::GetFirstItem

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 44 · function

```
const ItemType * TraceServices::GetFirstItem(const TPagedArrayPage<ItemType> & Page)
```

AST · строки 44–47

```
46 Возвращает Page.Items
```

<a id="sym-988303"></a>

## TraceServices::GetLastItem

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 50 · function

```
const ItemType * TraceServices::GetLastItem(const TPagedArrayPage<ItemType> & Page)
```

AST · строки 50–60

```
52 Если (Page.Count)
54   Возвращает Page.Items + Page.Count - 1
56 Иначе
58   Возвращает nullptr
```

<a id="sym-988304"></a>

## TraceServices::TPagedArrayIterator::TPagedArrayIterator

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 71 · function

```
TraceServices::TPagedArrayIterator::TPagedArrayIterator()
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-988305"></a>

## TraceServices::TPagedArrayIterator::TPagedArrayIterator

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 75 · function

```
TraceServices::TPagedArrayIterator::TPagedArrayIterator(const TPagedArray<ItemType,PageType> & InOuter,uint64 InItemIndex)
```

AST · строки 75–85

```
76 Инициализирует — : Outer(&InOuter)
78 Ветка препроцессора — #if TRACESERVICES_PAGED_ARRAY_ITERATOR_DEBUG_ENABLED
79   Записывает в TotalItemCount значение Outer->Num()
80   Записывает в TotalPageCount значение Outer->PagesArray.Num()
83 Вызывает SetPositionInternal(InItemIndex)
84 Вызывает DebugCheckState()
```

<a id="sym-988306"></a>

## TraceServices::TPagedArrayIterator::GetCurrentPageIndex

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 90 · function

```
uint64 TraceServices::TPagedArrayIterator::GetCurrentPageIndex() const
```

AST · строки 90–93

```
92 Возвращает CurrentPageIndex
```

<a id="sym-988307"></a>

## TraceServices::TPagedArrayIterator::GetCurrentPage

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 95 · function

```
const PageType * TraceServices::TPagedArrayIterator::GetCurrentPage() const
```

AST · строки 95–98

```
97 Возвращает Outer->FirstPage + CurrentPageIndex
```

<a id="sym-988308"></a>

## TraceServices::TPagedArrayIterator::SetCurrentPage

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 100 · function

```
const PageType * TraceServices::TPagedArrayIterator::SetCurrentPage(uint64 PageIndex)
```

AST · строки 100–127

```
102 Вызывает DebugCheckState()
103 Объявляет — uint64 ItemIndex = PageIndex * Outer->PageSize;
104 Если (ItemIndex >= Outer->Num())
106   Записывает в ItemIndex значение Outer->Num()
107   Записывает в CurrentPageIndex значение ItemIndex / Outer->PageSize
108   Записывает в CurrentPageFirstItem значение nullptr
109   Записывает в CurrentPageLastItem значение nullptr
110   Записывает в CurrentItemIndex значение ItemIndex
111   Записывает в CurrentItem значение nullptr
112   Вызывает DebugCheckState()
113   Возвращает nullptr
115 Иначе
117   Вызывает check(PageIndex < Outer->PagesArray.Num())
118   Записывает в CurrentPageIndex значение PageIndex
119   Вызывает OnCurrentPageChanged()
120   Записывает в CurrentItemIndex значение ItemIndex
121   Объявляет — PageType* CurrentPage = Outer->FirstPage + CurrentPageIndex;
122   Вызывает check(CurrentPage->Count > 0)
123   Записывает в CurrentItem значение CurrentPage->Items
124   Вызывает DebugCheckState()
125   Возвращает CurrentPage
```

<a id="sym-988309"></a>

## TraceServices::TPagedArrayIterator::PrevPage

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 129 · function

```
const PageType * TraceServices::TPagedArrayIterator::PrevPage()
```

AST · строки 129–147

```
131 Вызывает DebugCheckState()
132 Если (CurrentPageIndex == 0)
134   Записывает в CurrentItem значение nullptr
135   Записывает в CurrentPageFirstItem значение nullptr
136   Записывает в CurrentPageLastItem значение nullptr
137   Записывает в CurrentItemIndex значение Outer->Num()
138   Вызывает DebugCheckState()
139   Возвращает nullptr
141 Операция — --CurrentPageIndex
142 Вызывает OnCurrentPageChanged()
143 Записывает в CurrentItemIndex значение CurrentPageIndex * Outer->PageSize + (CurrentPageLastItem - CurrentPageFirstItem)
144 Записывает в CurrentItem значение CurrentPageLastItem
145 Вызывает DebugCheckState()
146 Возвращает GetCurrentPage()
```

<a id="sym-988310"></a>

## TraceServices::TPagedArrayIterator::NextPage

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 149 · function

```
const PageType * TraceServices::TPagedArrayIterator::NextPage()
```

AST · строки 149–167

```
151 Вызывает DebugCheckState()
152 Если (CurrentPageIndex == Outer->PagesArray.Num() - 1)
154   Записывает в CurrentItem значение nullptr
155   Записывает в CurrentPageFirstItem значение nullptr
156   Записывает в CurrentPageLastItem значение nullptr
157   Записывает в CurrentItemIndex значение Outer->Num()
158   Вызывает DebugCheckState()
159   Возвращает nullptr
161 Операция — ++CurrentPageIndex
162 Вызывает OnCurrentPageChanged()
163 Записывает в CurrentItemIndex значение CurrentPageIndex * Outer->PageSize
164 Записывает в CurrentItem значение CurrentPageFirstItem
165 Вызывает DebugCheckState()
166 Возвращает GetCurrentPage()
```

<a id="sym-988311"></a>

## TraceServices::TPagedArrayIterator::GetCurrentItemIndex

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 172 · function

```
uint64 TraceServices::TPagedArrayIterator::GetCurrentItemIndex() const
```

AST · строки 172–175

```
174 Возвращает CurrentItemIndex
```

<a id="sym-988312"></a>

## TraceServices::TPagedArrayIterator::GetCurrentItem

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 177 · function

```
const ItemType * TraceServices::TPagedArrayIterator::GetCurrentItem() const
```

AST · строки 177–180

```
179 Возвращает CurrentItem
```

<a id="sym-988313"></a>

## TraceServices::TPagedArrayIterator::SetPosition

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 182 · function

```
const ItemType * TraceServices::TPagedArrayIterator::SetPosition(uint64 InItemIndex)
```

AST · строки 182–188

```
184 Вызывает DebugCheckState()
185 Вызывает SetPositionInternal(InItemIndex)
186 Вызывает DebugCheckState()
187 Возвращает CurrentItem
```

<a id="sym-988314"></a>

## TraceServices::TPagedArrayIterator::PrevItem

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 190 · function

```
const ItemType * TraceServices::TPagedArrayIterator::PrevItem()
```

AST · строки 190–208

```
192 Если (CurrentItem == CurrentPageFirstItem)
194   Если (!PrevPage())
196     Возвращает nullptr
198   Иначе
200     Возвращает CurrentItem
203 Вызывает DebugCheckState()
204 Операция — --CurrentItemIndex
205 Операция — --CurrentItem
206 Вызывает DebugCheckState()
207 Возвращает CurrentItem
```

<a id="sym-988315"></a>

## TraceServices::TPagedArrayIterator::NextItem

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 210 · function

```
const ItemType * TraceServices::TPagedArrayIterator::NextItem()
```

AST · строки 210–228

```
212 Если (CurrentItem == CurrentPageLastItem)
214   Если (!NextPage())
216     Возвращает nullptr
218   Иначе
220     Возвращает CurrentItem
223 Вызывает DebugCheckState()
224 Операция — ++CurrentItemIndex
225 Операция — ++CurrentItem
226 Вызывает DebugCheckState()
227 Возвращает CurrentItem
```

<a id="sym-988316"></a>

## TraceServices::TPagedArrayIterator::operator *

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 233 · function

```
const ItemType & TraceServices::TPagedArrayIterator::operator *() const
```

Границы Ctags · строки 233–236

```
235 Возвращает *CurrentItem
```

<a id="sym-988317"></a>

## TraceServices::TPagedArrayIterator::operator ->

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 238 · function

```
const ItemType * TraceServices::TPagedArrayIterator::operator ->() const
```

AST · строки 238–241

```
240 Возвращает CurrentItem
```

<a id="sym-988318"></a>

## TraceServices::TPagedArrayIterator::operator bool

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 243 · function

```
TraceServices::TPagedArrayIterator::operator bool() const
```

Результат определяет оператор != для левого операнда CurrentItem и правого операнда nullptr.

Границы Ctags · строки 243–246

```
245 Возвращает CurrentItem != nullptr
```

<a id="sym-988319"></a>

## TraceServices::TPagedArrayIterator::operator ++

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 248 · function

```
TPagedArrayIterator & TraceServices::TPagedArrayIterator::operator ++()
```

Границы Ctags · строки 248–252

```
250 Вызывает NextItem()
251 Возвращает *this
```

<a id="sym-988320"></a>

## TraceServices::TPagedArrayIterator::operator ++

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 254 · function

```
TPagedArrayIterator TraceServices::TPagedArrayIterator::operator ++(int)
```

AST · строки 254–259

```
256 Объявляет — TPagedArrayIterator Tmp(*this);
257 Вызывает NextItem()
258 Возвращает Tmp
```

<a id="sym-988321"></a>

## TraceServices::TPagedArrayIterator::operator --

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 261 · function

```
TPagedArrayIterator & TraceServices::TPagedArrayIterator::operator --()
```

Границы Ctags · строки 261–265

```
263 Вызывает PrevItem()
264 Возвращает *this
```

<a id="sym-988322"></a>

## TraceServices::TPagedArrayIterator::operator --

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 267 · function

```
TPagedArrayIterator TraceServices::TPagedArrayIterator::operator --(int)
```

AST · строки 267–272

```
269 Объявляет — TPagedArrayIterator Tmp(*this);
270 Вызывает PrevItem()
271 Возвращает Tmp
```

<a id="sym-988323"></a>

## TraceServices::TPagedArrayIterator::OnCurrentPageChanged

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 275 · function

```
void TraceServices::TPagedArrayIterator::OnCurrentPageChanged()
```

AST · строки 275–287

```
277 Объявляет — PageType* CurrentPage = Outer->FirstPage + CurrentPageIndex;
278 Записывает в CurrentPageFirstItem значение CurrentPage->Items
279 Если (CurrentPage->Items)
281   Записывает в CurrentPageLastItem значение CurrentPage->Items + CurrentPage->Count - 1
283 Иначе
285   Записывает в CurrentPageLastItem значение nullptr
```

<a id="sym-988324"></a>

## TraceServices::TPagedArrayIterator::SetPositionInternal

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 289 · function

```
void TraceServices::TPagedArrayIterator::SetPositionInternal(uint64 InItemIndex)
```

AST · строки 289–311

```
291 Записывает в CurrentPageIndex значение InItemIndex / Outer->PageSize
292 Записывает в CurrentItemIndex значение InItemIndex
294 Если (InItemIndex == Outer->Num())
296   Записывает в CurrentPageFirstItem значение nullptr
297   Записывает в CurrentPageLastItem значение nullptr
298   Записывает в CurrentItem значение nullptr
300 Иначе
302   Вызывает check(InItemIndex < Outer->Num())
303   Вызывает check(CurrentPageIndex < Outer->PagesArray.Num())
304   Вызывает OnCurrentPageChanged()
306   Объявляет — PageType* CurrentPage = Outer->FirstPage + CurrentPageIndex;
307   Объявляет — uint64 ItemIndexInPage = InItemIndex % Outer->PageSize;
308   Вызывает check(ItemIndexInPage < CurrentPage->Count)
309   Записывает в CurrentItem значение CurrentPage->Items + ItemIndexInPage
```

<a id="sym-988325"></a>

## TraceServices::operator !=

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 313 · function

```
bool TraceServices::operator !=(const TPagedArrayIterator & Lhs,const TPagedArrayIterator & Rhs)
```

AST · строки 313–317

```
315 Вызывает checkSlow(Lhs.Outer == Rhs.Outer)
316 Возвращает Lhs.CurrentItemIndex != Rhs.CurrentItemIndex
```

<a id="sym-988326"></a>

## TraceServices::TPagedArrayIterator::DebugCheckState

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 320 · function

```
void TraceServices::TPagedArrayIterator::DebugCheckState()
```

AST · строки 320–363

```
322 Если (Outer)
324   Вызывает check(TotalPageCount == Outer->PagesArray.Num())
325   Вызывает check(TotalItemCount == Outer->Num())
327   Если (CurrentItemIndex == TotalItemCount)
329     Вызывает check(CurrentItem == nullptr)
331     Вызывает check(CurrentPageIndex <= TotalPageCount)
332     Вызывает check(CurrentPageFirstItem == nullptr)
333     Вызывает check(CurrentPageLastItem == nullptr)
335   Иначе
337     Вызывает check(CurrentItemIndex < TotalItemCount)
338     Вызывает check(CurrentItem != nullptr)
340     Вызывает check(CurrentPageIndex < TotalPageCount)
341     Объявляет — PageType* CurrentPage = Outer->FirstPage + CurrentPageIndex;
342     Вызывает check(CurrentPage->Count > 0)
344     Объявляет — uint64 ItemIndexInPage = CurrentItemIndex % Outer->PageSize;
345     Вызывает check(ItemIndexInPage < CurrentPage->Count)
347     Вызывает check(CurrentPageFirstItem == CurrentPage->Items)
348     Вызывает check(CurrentPageLastItem == CurrentPage->Items + CurrentPage->Count - 1)
349     Вызывает check(CurrentItem == CurrentPage->Items + ItemIndexInPage)
352 Иначе
354   Вызывает check(TotalPageCount == 0)
355   Вызывает check(TotalItemCount == 0)
357   Вызывает check(CurrentPageIndex == 0)
358   Вызывает check(CurrentPageFirstItem == nullptr)
359   Вызывает check(CurrentPageLastItem == nullptr)
360   Вызывает check(CurrentItemIndex == 0)
361   Вызывает check(CurrentItem == nullptr)
```

<a id="sym-988327"></a>

## TraceServices::TPagedArrayIterator::DebugCheckState

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 365 · function

```
void TraceServices::TPagedArrayIterator::DebugCheckState()
```

AST · строки 365–367

```
366 Пустое тело функции.
```

<a id="sym-988328"></a>

## TraceServices::TPagedArrayIterator::TPagedArrayIterator

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 389 · function

```
TraceServices::TPagedArrayIterator::TPagedArrayIterator()
```

AST · строки 389–391

```
390 Пустое тело функции.
```

<a id="sym-988329"></a>

## TraceServices::TPagedArrayIterator::TPagedArrayIterator

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 393 · function

```
TraceServices::TPagedArrayIterator::TPagedArrayIterator(const TPagedArray<ItemType,PageType> & InOuter,uint64 InItemIndex)
```

AST · строки 393–397

```
394 Инициализирует — : Outer(&InOuter) , CurrentItemIndex(InItemIndex)
396 Пустое тело функции.
```

<a id="sym-988330"></a>

## TraceServices::TPagedArrayIterator::GetCurrentPageIndex

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 402 · function

```
uint64 TraceServices::TPagedArrayIterator::GetCurrentPageIndex() const
```

AST · строки 402–405

```
404 Возвращает CurrentItemIndex / Outer->PageSize
```

<a id="sym-988331"></a>

## TraceServices::TPagedArrayIterator::GetCurrentPage

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 407 · function

```
const PageType * TraceServices::TPagedArrayIterator::GetCurrentPage() const
```

AST · строки 407–410

```
409 Возвращает Outer->FirstPage + CurrentItemIndex / Outer->PageSize
```

<a id="sym-988332"></a>

## TraceServices::TPagedArrayIterator::SetCurrentPage

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 412 · function

```
const PageType * TraceServices::TPagedArrayIterator::SetCurrentPage(uint64 PageIndex)
```

AST · строки 412–416

```
414 Записывает в CurrentItemIndex значение PageIndex * Outer->PageSize
415 Возвращает Outer->FirstPage + PageIndex
```

<a id="sym-988333"></a>

## TraceServices::TPagedArrayIterator::PrevPage

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 418 · function

```
const PageType * TraceServices::TPagedArrayIterator::PrevPage()
```

AST · строки 418–432

```
420 Объявляет — uint64 PageIndex = CurrentItemIndex / Outer->PageSize;
421 Если (PageIndex > 0)
423   Операция — --PageIndex
424   Записывает в CurrentItemIndex значение PageIndex * Outer->PageSize
425   Возвращает Outer->FirstPage + PageIndex
427 Иначе
429   Записывает в CurrentItemIndex значение Outer->Num()
430   Возвращает nullptr
```

<a id="sym-988334"></a>

## TraceServices::TPagedArrayIterator::NextPage

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 434 · function

```
const PageType * TraceServices::TPagedArrayIterator::NextPage()
```

AST · строки 434–447

```
436 Объявляет — uint64 PageIndex = CurrentItemIndex / Outer->PageSize + 1;
437 Если (PageIndex < Outer->NumPages())
439   Записывает в CurrentItemIndex значение PageIndex * Outer->PageSize
440   Возвращает Outer->FirstPage + PageIndex
442 Иначе
444   Записывает в CurrentItemIndex значение Outer->Num()
445   Возвращает nullptr
```

<a id="sym-988335"></a>

## TraceServices::TPagedArrayIterator::GetCurrentItemIndex

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 452 · function

```
uint64 TraceServices::TPagedArrayIterator::GetCurrentItemIndex() const
```

AST · строки 452–455

```
454 Возвращает CurrentItemIndex
```

<a id="sym-988336"></a>

## TraceServices::TPagedArrayIterator::GetCurrentItem

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 457 · function

```
const ItemType * TraceServices::TPagedArrayIterator::GetCurrentItem() const
```

AST · строки 457–460

```
459 Возвращает &(*Outer)[CurrentItemIndex]
```

<a id="sym-988337"></a>

## TraceServices::TPagedArrayIterator::SetPosition

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 462 · function

```
const ItemType * TraceServices::TPagedArrayIterator::SetPosition(uint64 Index)
```

AST · строки 462–466

```
464 Записывает в CurrentItemIndex значение Index
465 Возвращает GetCurrentItem()
```

<a id="sym-988338"></a>

## TraceServices::TPagedArrayIterator::PrevItem

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 468 · function

```
const ItemType * TraceServices::TPagedArrayIterator::PrevItem()
```

AST · строки 468–479

```
470 Если (CurrentItemIndex > 0)
472   Операция — --CurrentItemIndex
473   Возвращает GetCurrentItem()
475 Иначе
477   Возвращает nullptr
```

<a id="sym-988339"></a>

## TraceServices::TPagedArrayIterator::NextItem

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 481 · function

```
const ItemType * TraceServices::TPagedArrayIterator::NextItem()
```

AST · строки 481–493

```
483 Если (CurrentItemIndex + 1 < Outer->Num())
485   Операция — ++CurrentItemIndex
486   Возвращает GetCurrentItem()
488 Иначе
490   Записывает в CurrentItemIndex значение Outer->Num()
491   Возвращает nullptr
```

<a id="sym-988340"></a>

## TraceServices::TPagedArrayIterator::operator *

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 498 · function

```
const ItemType & TraceServices::TPagedArrayIterator::operator *() const
```

Границы Ctags · строки 498–501

```
500 Возвращает (*Outer)[CurrentItemIndex]
```

<a id="sym-988341"></a>

## TraceServices::TPagedArrayIterator::operator ->

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 503 · function

```
const ItemType * TraceServices::TPagedArrayIterator::operator ->() const
```

AST · строки 503–506

```
505 Возвращает &(*Outer)[CurrentItemIndex]
```

<a id="sym-988342"></a>

## TraceServices::TPagedArrayIterator::operator bool

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 508 · function

```
TraceServices::TPagedArrayIterator::operator bool() const
```

Границы Ctags · строки 508–511

```
510 Возвращает CurrentItemIndex < Outer->Num()
```

<a id="sym-988343"></a>

## TraceServices::TPagedArrayIterator::operator ++

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 513 · function

```
TPagedArrayIterator & TraceServices::TPagedArrayIterator::operator ++()
```

Границы Ctags · строки 513–517

```
515 Операция — ++CurrentItemIndex
516 Возвращает *this
```

<a id="sym-988344"></a>

## TraceServices::TPagedArrayIterator::operator ++

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 519 · function

```
TPagedArrayIterator TraceServices::TPagedArrayIterator::operator ++(int)
```

AST · строки 519–524

```
521 Объявляет — TPagedArrayIterator Tmp(*this);
522 Операция — ++CurrentItemIndex
523 Возвращает Tmp
```

<a id="sym-988345"></a>

## TraceServices::TPagedArrayIterator::operator --

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 526 · function

```
TPagedArrayIterator & TraceServices::TPagedArrayIterator::operator --()
```

Границы Ctags · строки 526–530

```
528 Операция — --CurrentItemIndex
529 Возвращает *this
```

<a id="sym-988346"></a>

## TraceServices::TPagedArrayIterator::operator --

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 532 · function

```
TPagedArrayIterator TraceServices::TPagedArrayIterator::operator --(int)
```

AST · строки 532–537

```
534 Объявляет — TPagedArrayIterator Tmp(*this);
535 Операция — --CurrentItemIndex
536 Возвращает Tmp
```

<a id="sym-988347"></a>

## TraceServices::operator !=

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 540 · function

```
bool TraceServices::operator !=(const TPagedArrayIterator & Lhs,const TPagedArrayIterator & Rhs)
```

AST · строки 540–544

```
542 Вызывает checkSlow(Lhs.Outer == Rhs.Outer)
543 Возвращает Lhs.CurrentItemIndex != Rhs.CurrentItemIndex
```

<a id="sym-988348"></a>

## TraceServices::TPagedArray::TPagedArray

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 560 · function

```
TraceServices::TPagedArray::TPagedArray(ILinearAllocator & InAllocator,uint64 InPageSize)
```

AST · строки 560–565

```
561 Инициализирует — : Allocator(InAllocator) , PageSize(InPageSize)
563 Пустое тело функции.
```

<a id="sym-988349"></a>

## TraceServices::TPagedArray::~TPagedArray

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 567 · function

```
TraceServices::TPagedArray::~TPagedArray()
```

AST · строки 567–577

```
569 Перебор — for (PageType& Page : PagesArray)
571   Объявляет — ItemType* PageEnd = Page.Items + Page.Count;
572   Цикл — for (ItemType* Item = Page.Items; Item != PageEnd; ++Item)
574     Вызывает Item->~ItemType()
```

<a id="sym-988350"></a>

## TraceServices::TPagedArray::Num

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 579 · function

```
uint64 TraceServices::TPagedArray::Num() const
```

AST · строки 579–582

```
581 Возвращает TotalItemCount
```

<a id="sym-988351"></a>

## TraceServices::TPagedArray::GetPageSize

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 584 · function

```
uint64 TraceServices::TPagedArray::GetPageSize() const
```

AST · строки 584–587

```
586 Возвращает PageSize
```

<a id="sym-988352"></a>

## TraceServices::TPagedArray::NumPages

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 589 · function

```
uint64 TraceServices::TPagedArray::NumPages() const
```

Возвращает результат PagesArray.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–592

```
591 Возвращает PagesArray.Num()
```

<a id="sym-988353"></a>

## TraceServices::TPagedArray::PushBack

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 594 · function

```
ItemType & TraceServices::TPagedArray::PushBack()
```

Границы Ctags · строки 594–607

```
596 Если (!LastPage || LastPage->Count == PageSize)
598   Записывает в LastPage значение &PagesArray.AddDefaulted_GetRef()
599   Записывает в FirstPage значение PagesArray.GetData()
600   Записывает в LastPage->Items значение reinterpret_cast<ItemType*>(Allocator.Allocate(PageSize * sizeof(ItemType)))
602 Операция — ++TotalItemCount
603 Объявляет — ItemType* ItemPtr = LastPage->Items + LastPage->Count;
604 Операция — new (ItemPtr) ItemType()
605 Операция — ++LastPage->Count
606 Возвращает *ItemPtr
```

<a id="sym-988354"></a>

## TraceServices::TPagedArray::EmplaceBack

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 610 · function

```
ItemType & TraceServices::TPagedArray::EmplaceBack(ArgsType &&...Args)
```

Границы Ctags · строки 610–623

```
612 Если (!LastPage || LastPage->Count == PageSize)
614   Записывает в LastPage значение &PagesArray.AddDefaulted_GetRef()
615   Записывает в FirstPage значение PagesArray.GetData()
616   Записывает в LastPage->Items значение reinterpret_cast<ItemType*>(Allocator.Allocate(PageSize * sizeof(ItemType)))
618 Операция — ++TotalItemCount
619 Объявляет — ItemType* ItemPtr = LastPage->Items + LastPage->Count;
620 Операция — new (ItemPtr) ItemType(Forward<ArgsType>(Args)...)
621 Операция — ++LastPage->Count
622 Возвращает *ItemPtr
```

<a id="sym-988355"></a>

## TraceServices::TPagedArray::Insert

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 625 · function

```
ItemType & TraceServices::TPagedArray::Insert(uint64 Index)
```

Границы Ctags · строки 625–644

```
627 Если (Index >= TotalItemCount)
629   Возвращает PushBack()
631 Вызывает PushBack()
632 Объявляет — uint64 PageIndex = Index / PageSize;
633 Объявляет — uint64 PageItemIndex = Index % PageSize;
634 Цикл — for (uint64 CurrentPageIndex = PagesArray.Num() - 1; CurrentPageIndex > PageIndex; --CurrentPageIndex)
636   Объявляет — PageType* CurrentPage = FirstPage + CurrentPageIndex;
637   Вызывает memmove(CurrentPage->Items + 1, CurrentPage->Items, sizeof(ItemType) * (CurrentPage->Count - 1))
638   Объявляет — PageType* PrevPage = CurrentPage - 1;
639   Вызывает memcpy(CurrentPage->Items, PrevPage->Items + PrevPage->Count - 1, sizeof(ItemType))
641 Объявляет — PageType* Page = FirstPage + PageIndex;
642 Вызывает memmove(Page->Items + PageItemIndex + 1, Page->Items + PageItemIndex, sizeof(ItemType) * (Page->Count - PageItemIndex - 1))
643 Возвращает Page->Items[PageItemIndex]
```

<a id="sym-988356"></a>

## TraceServices::TPagedArray::GetLastPage

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 646 · function

```
PageType * TraceServices::TPagedArray::GetLastPage()
```

AST · строки 646–649

```
648 Возвращает LastPage
```

<a id="sym-988357"></a>

## TraceServices::TPagedArray::GetLastPage

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 651 · function

```
const PageType * TraceServices::TPagedArray::GetLastPage() const
```

AST · строки 651–654

```
653 Возвращает LastPage
```

<a id="sym-988358"></a>

## TraceServices::TPagedArray::GetPage

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 656 · function

```
PageType * TraceServices::TPagedArray::GetPage(uint64 PageIndex)
```

AST · строки 656–659

```
658 Возвращает FirstPage + PageIndex
```

<a id="sym-988359"></a>

## TraceServices::TPagedArray::GetPage

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 661 · function

```
const PageType * TraceServices::TPagedArray::GetPage(uint64 PageIndex) const
```

AST · строки 661–664

```
663 Возвращает FirstPage + PageIndex
```

<a id="sym-988360"></a>

## TraceServices::TPagedArray::GetItemPage

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 666 · function

```
PageType * TraceServices::TPagedArray::GetItemPage(uint64 ItemIndex)
```

AST · строки 666–670

```
668 Объявляет — uint64 PageIndex = ItemIndex / PageSize;
669 Возвращает FirstPage + PageIndex
```

<a id="sym-988361"></a>

## TraceServices::TPagedArray::GetItemPage

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 672 · function

```
const PageType * TraceServices::TPagedArray::GetItemPage(uint64 ItemIndex) const
```

AST · строки 672–676

```
674 Объявляет — uint64 PageIndex = ItemIndex / PageSize;
675 Возвращает FirstPage + PageIndex
```

<a id="sym-988362"></a>

## TraceServices::TPagedArray::GetIterator

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 678 · function

```
TIterator TraceServices::TPagedArray::GetIterator() const
```

Возвращает результат TIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 678–681

```
680 Возвращает TIterator(*this, 0)
```

<a id="sym-988363"></a>

## TraceServices::TPagedArray::GetIteratorFromPage

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 683 · function

```
TIterator TraceServices::TPagedArray::GetIteratorFromPage(uint64 PageIndex) const
```

Возвращает результат TIterator с аргументами *this, PageIndex * PageSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 683–686

```
685 Возвращает TIterator(*this, PageIndex * PageSize)
```

<a id="sym-988364"></a>

## TraceServices::TPagedArray::GetIteratorFromItem

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 688 · function

```
TIterator TraceServices::TPagedArray::GetIteratorFromItem(uint64 ItemIndex) const
```

Возвращает результат TIterator с аргументами *this, ItemIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–691

```
690 Возвращает TIterator(*this, ItemIndex)
```

<a id="sym-988365"></a>

## TraceServices::TPagedArray::GetPages

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 693 · function

```
const PageType * TraceServices::TPagedArray::GetPages() const
```

AST · строки 693–696

```
695 Возвращает FirstPage
```

<a id="sym-988366"></a>

## TraceServices::TPagedArray::operator []

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 698 · function

```
ItemType & TraceServices::TPagedArray::operator [](uint64 Index)
```

Границы Ctags · строки 698–705

```
700 Объявляет — uint64 PageIndex = Index / PageSize;
701 Объявляет — uint64 IndexInPage = Index % PageSize;
702 Объявляет — PageType* Page = FirstPage + PageIndex;
703 Объявляет — ItemType* Item = Page->Items + IndexInPage;
704 Возвращает *Item
```

<a id="sym-988367"></a>

## TraceServices::TPagedArray::operator []

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 707 · function

```
const ItemType & TraceServices::TPagedArray::operator [](uint64 Index) const
```

Границы Ctags · строки 707–710

```
709 Возвращает const_cast<TPagedArray&>(*this)[Index]
```

<a id="sym-988368"></a>

## TraceServices::TPagedArray::First

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 712 · function

```
ItemType & TraceServices::TPagedArray::First()
```

Границы Ctags · строки 712–716

```
714 Объявляет — ItemType* Item = FirstPage->Items;
715 Возвращает *Item
```

<a id="sym-988369"></a>

## TraceServices::TPagedArray::First

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 718 · function

```
const ItemType & TraceServices::TPagedArray::First() const
```

Границы Ctags · строки 718–722

```
720 Объявляет — const ItemType* Item = FirstPage->Items;
721 Возвращает *Item
```

<a id="sym-988370"></a>

## TraceServices::TPagedArray::Last

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 724 · function

```
ItemType & TraceServices::TPagedArray::Last()
```

Границы Ctags · строки 724–728

```
726 Объявляет — ItemType* Item = LastPage->Items + LastPage->Count - 1;
727 Возвращает *Item
```

<a id="sym-988371"></a>

## TraceServices::TPagedArray::Last

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 730 · function

```
const ItemType & TraceServices::TPagedArray::Last() const
```

Границы Ctags · строки 730–734

```
732 Объявляет — const ItemType* Item = LastPage->Items + LastPage->Count - 1;
733 Возвращает *Item
```

<a id="sym-988372"></a>

## TraceServices::TPagedArray::begin

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 736 · function

```
TIterator TraceServices::TPagedArray::begin()
```

Возвращает результат TIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 736–736

```
736 Возвращает TIterator(*this, 0)
```

<a id="sym-988373"></a>

## TraceServices::TPagedArray::begin

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 737 · function

```
TIterator TraceServices::TPagedArray::begin() const
```

Возвращает результат TIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 737–737

```
737 Возвращает TIterator(*this, 0)
```

<a id="sym-988374"></a>

## TraceServices::TPagedArray::end

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 738 · function

```
TIterator TraceServices::TPagedArray::end()
```

Возвращает результат TIterator с аргументами *this, TotalItemCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 738–738

```
738 Возвращает TIterator(*this, TotalItemCount)
```

<a id="sym-988375"></a>

## TraceServices::TPagedArray::end

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 739 · function

```
TIterator TraceServices::TPagedArray::end() const
```

Возвращает результат TIterator с аргументами *this, TotalItemCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–739

```
739 Возвращает TIterator(*this, TotalItemCount)
```

<a id="sym-988376"></a>

## TraceServices::GetData

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 754 · function

```
const PageType * TraceServices::GetData(const TPagedArray<ItemType,PageType> & PagedArray)
```

Возвращает результат PagedArray.GetPages без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–757

```
756 Возвращает PagedArray.GetPages()
```

<a id="sym-988377"></a>

## TraceServices::GetNum

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 760 · function

```
SIZE_T TraceServices::GetNum(const TPagedArray<ItemType,PageType> & PagedArray)
```

Возвращает результат PagedArray.NumPages без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 760–763

```
762 Возвращает PagedArray.NumPages()
```

<a id="sym-988378"></a>

## TraceServices::GetElementRangeOverlappingGivenRange

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 773 · function

```
FInt32Interval TraceServices::GetElementRangeOverlappingGivenRange(const TPagedArray<ItemType,PageType> & PagedArray,double StartTime,double EndTime,TFunctionRef<double (const ItemType &)> ItemStartProjection,TFunctionRef<double (const ItemType &)> ItemEndProjection)
```

AST с фрагментами · строки 773–857

```
779 Объявляет — FInt32Interval Result = { -1, -1 };
780 Вызывает check(EndTime >= StartTime)
782 Объявляет — const PageType* PageData = PagedArray.GetPages();
783 Если (!PageData)
785   Возвращает Result
788 Объявляет — const int32 NumPoints = static_cast<int32>(PagedArray.Num());
789 Объявляет — const int32 NumPages = static_cast<int32>(PagedArray.NumPages());
790 Объявляет — const int32 PageSize = static_cast<int32>(PagedArray.GetPageSize());
792 Если (ItemStartProjection(PagedArray.First()) > EndTime || ItemEndProjection(PagedArray.Last()) <= StartTime)
794   Возвращает Result
797 Объявляет — TArrayView<const PageType, int32> Pages = MakeArrayView(PageData, NumPages);
800 Объявляет — int32 StartPageIndex = Algo::UpperBoundBy(Pages, StartTime, [&ItemEndProjection](const PageType& Page) { return ItemEndProjection(Page.Items[0]); });
802 Обновляет StartPageIndex операцией -= с 1
804 Если (StartPageIndex < 0)
806   Записывает в Result.Min значение 0
807   Записывает в StartPageIndex значение 0
809 Иначе
812   Объявляет — const PageType& Page = PageData[StartPageIndex];
813   Объявляет — TArrayView<ItemType, int32> PageValues(Page.Items, static_cast<int32>(Page.Count));
814   Объявляет — const int32 Index = Algo::UpperBoundBy(PageValues, StartTime, ItemEndProjection);
815   Вызывает check(Index >= 0)
818   Если (Index >= Page.Count && StartPageIndex + 1 == NumPages )
820     Возвращает Result
823   Записывает в Result.Min значение StartPageIndex * PageSize + Index
824   Вызывает check(Index <= NumPoints)
827 Объявляет — TArrayView<const PageType, int32> RemainingPages = MakeArrayView(&PageData[StartPageIndex], NumPages - StartPageIndex);
829 Объявляет — int32 EndPageIndex = Algo::UpperBoundBy(RemainingPages, EndTime, [&ItemStartProjection](const PageType& Page) { return ItemStartProjection(Page.Items[0]); });
832 Обновляет EndPageIndex операцией += с StartPageIndex
835 Вызывает check(EndPageIndex > 0)
837 Обновляет EndPageIndex операцией -= с 1
840 Объявляет — const PageType& Page = PageData[EndPageIndex];
841 Объявляет — TArrayView<ItemType, int32> PageValues(Page.Items, static_cast<int32>(Page.Count));
842 Объявляет — int32 Index = Algo::UpperBoundBy(PageValues, EndTime, ItemStartProjection);
843 Вызывает check(Index >= 0)
845 Если (Index >= PageValues.Num())
847   Записывает в Index значение PageValues.Num() - 1
849 Иначе
851   Обновляет Index операцией -= с 1
853 Записывает в Result.Max значение EndPageIndex * PageSize + Index
856 Возвращает Result
```

<a id="sym-988379"></a>

## TraceServices::GetElementRangeOverlappingGivenRange::__anon4f506ef80102

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 801 · function

```
TraceServices::GetElementRangeOverlappingGivenRange::__anon4f506ef80102(const PageType& Page)
```

Лямбда AST · строки 801–801

```
801 Захват лямбды — [&ItemEndProjection]
801 Возвращает ItemEndProjection(Page.Items[0])
```

<a id="sym-988380"></a>

## TraceServices::GetElementRangeOverlappingGivenRange::__anon4f506ef80202

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 830 · function

```
TraceServices::GetElementRangeOverlappingGivenRange::__anon4f506ef80202(const PageType& Page)
```

Лямбда AST · строки 830–830

```
830 Захват лямбды — [&ItemStartProjection]
830 Возвращает ItemStartProjection(Page.Items[0])
```

<a id="sym-988381"></a>

## TraceServices::PagedArrayAlgoImpl::__anon4f506ef80302

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 878 · function

```
TraceServices::PagedArrayAlgoImpl::__anon4f506ef80302(const PageType& Page)
```

Лямбда AST · строки 878–878

```
878 Захват лямбды — [&Projection]
878 Возвращает Invoke(Projection, Page.Items[0])
```

<a id="sym-988382"></a>

## TraceServices::PagedArrayAlgoImpl::__anon4f506ef80402

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 919 · function

```
TraceServices::PagedArrayAlgoImpl::__anon4f506ef80402(const PageType& Page)
```

Лямбда AST · строки 919–919

```
919 Захват лямбды — [&Projection]
919 Возвращает Invoke(Projection, Page.Items[0])
```

<a id="sym-988383"></a>

## TraceServices::PagedArrayAlgoImpl::__anon4f506ef80502

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 965 · function

```
TraceServices::PagedArrayAlgoImpl::__anon4f506ef80502(const PageType& Page)
```

Лямбда AST · строки 965–965

```
965 Захват лямбды — [&Projection]
965 Возвращает Invoke(Projection, Page.Items[0])
```

<a id="sym-988384"></a>

## TraceServices::PagedArrayAlgo::LowerBound

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 1011 · function

```
decltype(GetNum (PagedArray)) TraceServices::PagedArrayAlgo::LowerBound(const TPagedArray<ItemType,PageType> & PagedArray,const ItemType & Value,SortPredicateType SortPredicate)
```

AST · строки 1011–1015

```
1013 Операция — using SizeType = decltype(GetNum(PagedArray));
1014 Возвращает PagedArrayAlgoImpl::LowerBoundInternal<SizeType>(PagedArray, Value, FIdentityFunctor(), SortPredicate)
```

<a id="sym-988385"></a>

## TraceServices::PagedArrayAlgo::LowerBound

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 1017 · function

```
decltype(GetNum (PagedArray)) TraceServices::PagedArrayAlgo::LowerBound(const TPagedArray<ItemType,PageType> & PagedArray,const ItemType & Value)
```

AST · строки 1017–1021

```
1019 Операция — using SizeType = decltype(GetNum(PagedArray));
1020 Возвращает PagedArrayAlgoImpl::LowerBoundInternal<SizeType>(PagedArray, Value, FIdentityFunctor(), TLess<>())
```

<a id="sym-988386"></a>

## TraceServices::PagedArrayAlgo::LowerBoundBy

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 1034 · function

```
decltype(GetNum (PagedArray)) TraceServices::PagedArrayAlgo::LowerBoundBy(const TPagedArray<ItemType,PageType> & PagedArray,const ValueType & Value,ProjectionType Projection,SortPredicateType SortPredicate)
```

AST · строки 1034–1038

```
1036 Операция — using SizeType = decltype(GetNum(PagedArray));
1037 Возвращает PagedArrayAlgoImpl::LowerBoundInternal<SizeType>(PagedArray, Value, Projection, SortPredicate)
```

<a id="sym-988387"></a>

## TraceServices::PagedArrayAlgo::LowerBoundBy

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 1040 · function

```
decltype(GetNum (PagedArray)) TraceServices::PagedArrayAlgo::LowerBoundBy(const TPagedArray<ItemType,PageType> & PagedArray,const ValueType & Value,ProjectionType Projection)
```

AST · строки 1040–1044

```
1042 Операция — using SizeType = decltype(GetNum(PagedArray));
1043 Возвращает PagedArrayAlgoImpl::LowerBoundInternal<SizeType>(PagedArray, Value, Projection, TLess<>())
```

<a id="sym-988388"></a>

## TraceServices::PagedArrayAlgo::UpperBound

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 1056 · function

```
decltype(GetNum (PagedArray)) TraceServices::PagedArrayAlgo::UpperBound(const TPagedArray<ItemType,PageType> & PagedArray,const ItemType & Value,SortPredicateType SortPredicate)
```

AST · строки 1056–1060

```
1058 Операция — using SizeType = decltype(GetNum(PagedArray));
1059 Возвращает PagedArrayAlgoImpl::UpperBoundInternal<SizeType>(PagedArray, Value, FIdentityFunctor(), SortPredicate)
```

<a id="sym-988389"></a>

## TraceServices::PagedArrayAlgo::UpperBound

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 1062 · function

```
decltype(GetNum (PagedArray)) TraceServices::PagedArrayAlgo::UpperBound(const TPagedArray<ItemType,PageType> & PagedArray,const ItemType & Value)
```

AST · строки 1062–1066

```
1064 Операция — using SizeType = decltype(GetNum(PagedArray));
1065 Возвращает PagedArrayAlgoImpl::UpperBoundInternal<SizeType>(PagedArray, Value, FIdentityFunctor(), TLess<>())
```

<a id="sym-988390"></a>

## TraceServices::PagedArrayAlgo::UpperBoundBy

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 1079 · function

```
decltype(GetNum (PagedArray)) TraceServices::PagedArrayAlgo::UpperBoundBy(const TPagedArray<ItemType,PageType> & PagedArray,const ValueType & Value,ProjectionType Projection,SortPredicateType SortPredicate)
```

AST · строки 1079–1083

```
1081 Операция — using SizeType = decltype(GetNum(PagedArray));
1082 Возвращает PagedArrayAlgoImpl::UpperBoundInternal<SizeType>(PagedArray, Value, Projection, SortPredicate)
```

<a id="sym-988391"></a>

## TraceServices::PagedArrayAlgo::UpperBoundBy

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 1085 · function

```
decltype(GetNum (PagedArray)) TraceServices::PagedArrayAlgo::UpperBoundBy(const TPagedArray<ItemType,PageType> & PagedArray,const ValueType & Value,ProjectionType Projection)
```

AST · строки 1085–1089

```
1087 Операция — using SizeType = decltype(GetNum(PagedArray));
1088 Возвращает PagedArrayAlgoImpl::UpperBoundInternal<SizeType>(PagedArray, Value, Projection, TLess<>())
```

<a id="sym-988392"></a>

## TraceServices::PagedArrayAlgo::BinarySearchClosest

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 1101 · function

```
decltype(GetNum (PagedArray)) TraceServices::PagedArrayAlgo::BinarySearchClosest(const TPagedArray<ItemType,PageType> & PagedArray,const ItemType & Value,SortPredicateType SortPredicate)
```

AST · строки 1101–1105

```
1103 Операция — using SizeType = decltype(GetNum(PagedArray));
1104 Возвращает PagedArrayAlgoImpl::BinarySearchClosestInternal<SizeType>(PagedArray, Value, FIdentityFunctor(), SortPredicate)
```

<a id="sym-988393"></a>

## TraceServices::PagedArrayAlgo::BinarySearchClosest

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 1107 · function

```
decltype(GetNum (PagedArray)) TraceServices::PagedArrayAlgo::BinarySearchClosest(const TPagedArray<ItemType,PageType> & PagedArray,const ItemType & Value)
```

AST · строки 1107–1111

```
1109 Операция — using SizeType = decltype(GetNum(PagedArray));
1110 Возвращает PagedArrayAlgoImpl::BinarySearchClosestInternal<SizeType>(PagedArray, Value, FIdentityFunctor(), TLess<>())
```

<a id="sym-988394"></a>

## TraceServices::PagedArrayAlgo::BinarySearchClosestBy

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 1124 · function

```
decltype(GetNum (PagedArray)) TraceServices::PagedArrayAlgo::BinarySearchClosestBy(const TPagedArray<ItemType,PageType> & PagedArray,const ValueType & Value,ProjectionType Projection,SortPredicateType SortPredicate)
```

AST · строки 1124–1128

```
1126 Операция — using SizeType = decltype(GetNum(PagedArray));
1127 Возвращает PagedArrayAlgoImpl::BinarySearchClosestInternal<SizeType>(PagedArray, Value, Projection, SortPredicate)
```

<a id="sym-988395"></a>

## TraceServices::PagedArrayAlgo::BinarySearchClosestBy

Source/Developer/TraceServices/Public/Common/PagedArray.h, строка 1130 · function

```
decltype(GetNum (PagedArray)) TraceServices::PagedArrayAlgo::BinarySearchClosestBy(const TPagedArray<ItemType,PageType> & PagedArray,const ValueType & Value,ProjectionType Projection)
```

AST · строки 1130–1134

```
1132 Операция — using SizeType = decltype(GetNum(PagedArray));
1133 Возвращает PagedArrayAlgoImpl::BinarySearchClosestInternal<SizeType>(PagedArray, Value, Projection, TLess<>())
```

<a id="sym-988396"></a>

## TraceServices::FProviderEditScopeLock::FProviderEditScopeLock

Source/Developer/TraceServices/Public/Common/ProviderLock.h, строка 14 · function

```
TraceServices::FProviderEditScopeLock::FProviderEditScopeLock(const IEditableProvider & InProvider)
```

AST · строки 14–18

```
15 Инициализирует — : Provider(InProvider)
17 Вызывает Provider.BeginEdit()
```

<a id="sym-988397"></a>

## TraceServices::FProviderEditScopeLock::~FProviderEditScopeLock

Source/Developer/TraceServices/Public/Common/ProviderLock.h, строка 20 · function

```
TraceServices::FProviderEditScopeLock::~FProviderEditScopeLock()
```

Передаёт управление Provider.EndEdit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Provider.EndEdit()
```

<a id="sym-988398"></a>

## TraceServices::FProviderReadScopeLock::FProviderReadScopeLock

Source/Developer/TraceServices/Public/Common/ProviderLock.h, строка 30 · function

```
TraceServices::FProviderReadScopeLock::FProviderReadScopeLock(const IProvider & InProvider)
```

AST · строки 30–34

```
31 Инициализирует — : Provider(InProvider)
33 Вызывает Provider.BeginRead()
```

<a id="sym-988399"></a>

## TraceServices::FProviderReadScopeLock::~FProviderReadScopeLock

Source/Developer/TraceServices/Public/Common/ProviderLock.h, строка 36 · function

```
TraceServices::FProviderReadScopeLock::~FProviderReadScopeLock()
```

Передаёт управление Provider.EndRead без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Provider.EndRead()
```

<a id="sym-988400"></a>

## TraceServices::FProviderLock::ReadAccessCheck

Source/Developer/TraceServices/Public/Common/ProviderLock.h, строка 62 · prototype

```
void TraceServices::FProviderLock::ReadAccessCheck(FThreadLocalState & State) const
```

Реализация для этой записи пока не установлена.

<a id="sym-988401"></a>

## TraceServices::FProviderLock::WriteAccessCheck

Source/Developer/TraceServices/Public/Common/ProviderLock.h, строка 63 · prototype

```
void TraceServices::FProviderLock::WriteAccessCheck(FThreadLocalState & State) const
```

Реализация для этой записи пока не установлена.

<a id="sym-988402"></a>

## TraceServices::FProviderLock::BeginRead

Source/Developer/TraceServices/Public/Common/ProviderLock.h, строка 65 · prototype

```
void TraceServices::FProviderLock::BeginRead(FThreadLocalState & State)
```

Реализация для этой записи пока не установлена.

<a id="sym-988403"></a>

## TraceServices::FProviderLock::EndRead

Source/Developer/TraceServices/Public/Common/ProviderLock.h, строка 66 · prototype

```
void TraceServices::FProviderLock::EndRead(FThreadLocalState & State)
```

Реализация для этой записи пока не установлена.

<a id="sym-988404"></a>

## TraceServices::FProviderLock::BeginWrite

Source/Developer/TraceServices/Public/Common/ProviderLock.h, строка 68 · prototype

```
void TraceServices::FProviderLock::BeginWrite(FThreadLocalState & State)
```

Реализация для этой записи пока не установлена.

<a id="sym-988405"></a>

## TraceServices::FProviderLock::EndWrite

Source/Developer/TraceServices/Public/Common/ProviderLock.h, строка 69 · prototype

```
void TraceServices::FProviderLock::EndWrite(FThreadLocalState & State)
```

Реализация для этой записи пока не установлена.

<a id="sym-988406"></a>

## TraceServices::GetData

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 70 · function

```
const ItemType * TraceServices::GetData(const TVariablePagedArrayPage<ItemType> & Page)
```

AST · строки 70–73

```
72 Возвращает Page.Items + Page.ItemOffset
```

<a id="sym-988407"></a>

## TraceServices::GetNum

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 76 · function

```
SIZE_T TraceServices::GetNum(const TVariablePagedArrayPage<ItemType> & Page)
```

AST · строки 76–79

```
78 Возвращает Page.ItemCount
```

<a id="sym-988408"></a>

## TraceServices::GetFirstItem

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 82 · function

```
const ItemType * TraceServices::GetFirstItem(const TVariablePagedArrayPage<ItemType> & Page)
```

AST · строки 82–85

```
84 Возвращает Page.Items + Page.ItemOffset
```

<a id="sym-988409"></a>

## TraceServices::GetLastItem

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 88 · function

```
const ItemType * TraceServices::GetLastItem(const TVariablePagedArrayPage<ItemType> & Page)
```

AST · строки 88–98

```
90 Если (Page.ItemCount)
92   Возвращает Page.Items + Page.ItemOffset + Page.ItemCount - 1
94 Иначе
96   Возвращает nullptr
```

<a id="sym-988410"></a>

## TraceServices::TVariablePagedArrayIterator::TVariablePagedArrayIterator

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 125 · function

```
TraceServices::TVariablePagedArrayIterator::TVariablePagedArrayIterator(const ArrayType & InOuter)
```

AST · строки 125–132

```
126 Инициализирует — : Outer(&InOuter)
128 Ветка препроцессора — #if DEBUG_VARIABLE_PAGED_ARRAY
129   Вызывает Outer->CheckIntegrity()
131 Вызывает SetPositionAtFirstItem()
```

<a id="sym-988411"></a>

## TraceServices::TVariablePagedArrayIterator::TVariablePagedArrayIterator

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 134 · function

```
TraceServices::TVariablePagedArrayIterator::TVariablePagedArrayIterator(const ArrayType & InOuter,const uint64 ItemIndex)
```

AST · строки 134–155

```
135 Инициализирует — : Outer(&InOuter)
137 Ветка препроцессора — #if DEBUG_VARIABLE_PAGED_ARRAY
138   Вызывает Outer->CheckIntegrity()
142 Вызывает check(ItemIndex < Outer->TotalItemCount)
144 Объявляет — const PageType* Page;
145 Объявляет — uint64 ItemIndexInPage;
146 Вызывает Outer->FindItemChecked(ItemIndex, Page, ItemIndexInPage)
148 Записывает в CurrentPage значение Page
149 Вызывает OnCurrentPageChanged()
151 Записывает в CurrentItemIndex значение ItemIndex
153 Вызывает VARIABLE_PAGED_ARRAY_CHECK(ItemIndexInPage < CurrentPage->ItemCount)
154 Записывает в CurrentItem значение CurrentPage->Items + CurrentPage->ItemOffset + ItemIndexInPage
```

<a id="sym-988412"></a>

## TraceServices::TVariablePagedArrayIterator::GetCurrentPage

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 157 · function

```
const PageType * TraceServices::TVariablePagedArrayIterator::GetCurrentPage()
```

AST · строки 157–160

```
159 Возвращает CurrentPage
```

<a id="sym-988413"></a>

## TraceServices::TVariablePagedArrayIterator::GetCurrentItem

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 162 · function

```
const ItemType * TraceServices::TVariablePagedArrayIterator::GetCurrentItem()
```

AST · строки 162–165

```
164 Возвращает CurrentItem
```

<a id="sym-988414"></a>

## TraceServices::TVariablePagedArrayIterator::GetCurrentItemIndex

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 167 · function

```
const uint64 TraceServices::TVariablePagedArrayIterator::GetCurrentItemIndex()
```

AST · строки 167–170

```
169 Возвращает CurrentItemIndex
```

<a id="sym-988415"></a>

## TraceServices::TVariablePagedArrayIterator::operator *

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 172 · function

```
const ItemType & TraceServices::TVariablePagedArrayIterator::operator *() const
```

Границы Ctags · строки 172–175

```
174 Возвращает *CurrentItem
```

<a id="sym-988416"></a>

## TraceServices::TVariablePagedArrayIterator::operator ->

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 177 · function

```
const ItemType * TraceServices::TVariablePagedArrayIterator::operator ->() const
```

AST · строки 177–180

```
179 Возвращает CurrentItem
```

<a id="sym-988417"></a>

## TraceServices::TVariablePagedArrayIterator::operator bool

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 182 · function

```
TraceServices::TVariablePagedArrayIterator::operator bool() const
```

Результат определяет оператор != для левого операнда CurrentItem и правого операнда nullptr.

Границы Ctags · строки 182–185

```
184 Возвращает CurrentItem != nullptr
```

<a id="sym-988418"></a>

## TraceServices::TVariablePagedArrayIterator::PrevPage

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 187 · function

```
const PageType * TraceServices::TVariablePagedArrayIterator::PrevPage()
```

AST · строки 187–205

```
189 Обновляет CurrentItemIndex операцией -= с static_cast<uint64>(CurrentItem - CurrentPageFirstItem) + 1
190 Если (CurrentPage != Outer->FirstPage)
192   Операция — --CurrentPage
193   Вызывает OnCurrentPageChanged()
194   Записывает в CurrentItem значение CurrentPageLastItem
196 Иначе
198   Записывает в CurrentPage значение nullptr
199   Записывает в CurrentItemIndex значение 0
200   Записывает в CurrentItem значение nullptr
201   Записывает в CurrentPageFirstItem значение nullptr
202   Записывает в CurrentPageLastItem значение nullptr
204 Возвращает CurrentPage
```

<a id="sym-988419"></a>

## TraceServices::TVariablePagedArrayIterator::NextPage

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 207 · function

```
const PageType * TraceServices::TVariablePagedArrayIterator::NextPage()
```

AST · строки 207–225

```
209 Обновляет CurrentItemIndex операцией += с static_cast<uint64>(CurrentPageLastItem - CurrentItem) + 1
210 Если (CurrentPage != Outer->LastPage)
212   Операция — ++CurrentPage
213   Вызывает OnCurrentPageChanged()
214   Записывает в CurrentItem значение CurrentPageFirstItem
216 Иначе
218   Записывает в CurrentPage значение nullptr
219   Записывает в CurrentItemIndex значение 0
220   Записывает в CurrentItem значение nullptr
221   Записывает в CurrentPageFirstItem значение nullptr
222   Записывает в CurrentPageLastItem значение nullptr
224 Возвращает CurrentPage
```

<a id="sym-988420"></a>

## TraceServices::TVariablePagedArrayIterator::PrevItem

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 227 · function

```
const ItemType * TraceServices::TVariablePagedArrayIterator::PrevItem()
```

AST · строки 227–239

```
229 Если (CurrentItem == CurrentPageFirstItem)
231   Вызывает PrevPage()
233 Иначе
235   Операция — --CurrentItemIndex
236   Операция — --CurrentItem
238 Возвращает CurrentItem
```

<a id="sym-988421"></a>

## TraceServices::TVariablePagedArrayIterator::operator --

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 241 · function

```
TVariablePagedArrayIterator & TraceServices::TVariablePagedArrayIterator::operator --()
```

Границы Ctags · строки 241–245

```
243 Вызывает PrevItem()
244 Возвращает *this
```

<a id="sym-988422"></a>

## TraceServices::TVariablePagedArrayIterator::operator --

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 247 · function

```
TVariablePagedArrayIterator TraceServices::TVariablePagedArrayIterator::operator --(int)
```

AST · строки 247–252

```
249 Объявляет — TVariablePagedArrayIterator Tmp(*this);
250 Вызывает PrevItem()
251 Возвращает Tmp
```

<a id="sym-988423"></a>

## TraceServices::TVariablePagedArrayIterator::NextItem

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 254 · function

```
const ItemType * TraceServices::TVariablePagedArrayIterator::NextItem()
```

AST · строки 254–266

```
256 Если (CurrentItem == CurrentPageLastItem)
258   Вызывает NextPage()
260 Иначе
262   Операция — ++CurrentItemIndex
263   Операция — ++CurrentItem
265 Возвращает CurrentItem
```

<a id="sym-988424"></a>

## TraceServices::TVariablePagedArrayIterator::operator ++

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 268 · function

```
TVariablePagedArrayIterator & TraceServices::TVariablePagedArrayIterator::operator ++()
```

Границы Ctags · строки 268–272

```
270 Вызывает NextItem()
271 Возвращает *this
```

<a id="sym-988425"></a>

## TraceServices::TVariablePagedArrayIterator::operator ++

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 274 · function

```
TVariablePagedArrayIterator TraceServices::TVariablePagedArrayIterator::operator ++(int)
```

AST · строки 274–279

```
276 Объявляет — TVariablePagedArrayIterator Tmp(*this);
277 Вызывает NextItem()
278 Возвращает Tmp
```

<a id="sym-988426"></a>

## TraceServices::TVariablePagedArrayIterator::SetPositionAtFirstItem

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 281 · function

```
const ItemType * TraceServices::TVariablePagedArrayIterator::SetPositionAtFirstItem()
```

AST · строки 281–291

```
284 Вызывает check(Outer->TotalItemCount > 0)
286 Записывает в CurrentPage значение Outer->FirstPage
287 Вызывает OnCurrentPageChanged()
288 Записывает в CurrentItemIndex значение 0
289 Записывает в CurrentItem значение CurrentPageFirstItem
290 Возвращает CurrentItem
```

<a id="sym-988427"></a>

## TraceServices::TVariablePagedArrayIterator::SetPositionAtLastItem

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 293 · function

```
const ItemType * TraceServices::TVariablePagedArrayIterator::SetPositionAtLastItem()
```

AST · строки 293–303

```
296 Вызывает check(Outer->TotalItemCount > 0)
298 Записывает в CurrentPage значение Outer->LastPage
299 Вызывает OnCurrentPageChanged()
300 Записывает в CurrentItemIndex значение Outer->TotalItemCount - 1
301 Записывает в CurrentItem значение CurrentPageLastItem
302 Возвращает CurrentItem
```

<a id="sym-988428"></a>

## TraceServices::TVariablePagedArrayIterator::SetPosition

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 305 · function

```
const ItemType * TraceServices::TVariablePagedArrayIterator::SetPosition(uint64 Index)
```

AST · строки 305–319

```
308 Вызывает check(Index < Outer->TotalItemCount)
310 Объявляет — PageType* Page;
311 Объявляет — uint64 ItemIndexInPage;
312 Вызывает Outer->FindItemChecked(Index, Page, ItemIndexInPage)
314 Записывает в CurrentPage значение Page
315 Вызывает OnCurrentPageChanged()
316 Записывает в CurrentItemIndex значение Index
317 Записывает в CurrentItem значение CurrentPageFirstItem + ItemIndexInPage
318 Возвращает CurrentItem
```

<a id="sym-988429"></a>

## TraceServices::TVariablePagedArrayIterator::OnCurrentPageChanged

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 322 · function

```
void TraceServices::TVariablePagedArrayIterator::OnCurrentPageChanged()
```

AST · строки 322–326

```
324 Записывает в CurrentPageFirstItem значение CurrentPage->Items + CurrentPage->ItemOffset
325 Записывает в CurrentPageLastItem значение CurrentPageFirstItem + CurrentPage->ItemCount - 1
```

<a id="sym-988430"></a>

## TraceServices::TVariablePagedArray::TVariablePagedArray

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 347 · function

```
TraceServices::TVariablePagedArray::TVariablePagedArray(ILinearAllocator & InAllocator,uint64 InPageSize)
```

AST · строки 347–358

```
348 Инициализирует — : Allocator(InAllocator) , Pages() , FirstPage(nullptr) , LastPage(nullptr) , PageGroups() , FirstPageGroup(nullptr) , LastPageGroup(nullptr) , PageSize(InPageSize) , TotalItemCount(0)
357 Пустое тело функции.
```

<a id="sym-988431"></a>

## TraceServices::TVariablePagedArray::~TVariablePagedArray

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 360 · function

```
TraceServices::TVariablePagedArray::~TVariablePagedArray()
```

AST · строки 360–371

```
362 Перебор — for (PageType& Page : Pages)
364   Объявляет — const ItemType* const PageStart = Page.Items + Page.ItemOffset;
365   Объявляет — const ItemType* const PageEnd = PageStart + Page.ItemCount;
366   Цикл — for (const ItemType* Item = PageStart; Item != PageEnd; ++Item)
368     Вызывает Item->~ItemType()
```

<a id="sym-988432"></a>

## TraceServices::TVariablePagedArray::Num

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 373 · function

```
uint64 TraceServices::TVariablePagedArray::Num() const
```

AST · строки 373–376

```
375 Возвращает TotalItemCount
```

<a id="sym-988433"></a>

## TraceServices::TVariablePagedArray::GetPageSize

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 378 · function

```
uint64 TraceServices::TVariablePagedArray::GetPageSize() const
```

AST · строки 378–381

```
380 Возвращает PageSize
```

<a id="sym-988434"></a>

## TraceServices::TVariablePagedArray::NumPages

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 383 · function

```
uint64 TraceServices::TVariablePagedArray::NumPages() const
```

Возвращает результат Pages.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает Pages.Num()
```

<a id="sym-988435"></a>

## TraceServices::TVariablePagedArray::NumItemsWasted

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 388 · function

```
uint64 TraceServices::TVariablePagedArray::NumItemsWasted() const
```

AST · строки 388–392

```
390 Объявляет — const uint64 AllocatedItemCount = Pages.Num() * PageSize;
391 Возвращает AllocatedItemCount - TotalItemCount
```

<a id="sym-988436"></a>

## TraceServices::TVariablePagedArray::WastedPercent

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 394 · function

```
double TraceServices::TVariablePagedArray::WastedPercent() const
```

AST · строки 394–398

```
396 Объявляет — const uint64 AllocatedItemCount = Pages.Num() * PageSize;
397 Возвращает (AllocatedItemCount == 0) ? 0.0 : static_cast<double>(AllocatedItemCount - TotalItemCount) / static_cast<double>(AllocatedItemCount)
```

<a id="sym-988437"></a>

## TraceServices::TVariablePagedArray::PushBack

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 400 · function

```
ItemType & TraceServices::TVariablePagedArray::PushBack()
```

Границы Ctags · строки 400–425

```
402 Если (!LastPage)
404   Вызывает CreateInitialPage()
407 Если (LastPage->ItemOffset + LastPage->ItemCount == PageSize)
410   Объявляет — PageType& NewPage = Pages.AddDefaulted_GetRef();
411   Записывает в NewPage.Items значение reinterpret_cast<ItemType*>(Allocator.Allocate(PageSize * sizeof(ItemType)))
412   Записывает в FirstPage значение Pages.GetData()
413   Записывает в LastPage значение &NewPage
414   Операция — ++LastPageGroup->PageCount
417 Объявляет — ItemType* ItemPtr = LastPage->Items + LastPage->ItemOffset + LastPage->ItemCount;
418 Операция — new (ItemPtr) ItemType()
420 Операция — ++LastPage->ItemCount
421 Операция — ++LastPageGroup->ItemCount
422 Операция — ++TotalItemCount
424 Возвращает *ItemPtr
```

<a id="sym-988438"></a>

## TraceServices::TVariablePagedArray::Insert

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 427 · function

```
ItemType & TraceServices::TVariablePagedArray::Insert(uint64 Index)
```

Границы Ctags · строки 427–558

```
429 Если (Index >= TotalItemCount)
431   Возвращает PushBack()
434 Объявляет — uint64 PageGroupIndex = Algo::UpperBoundBy(PageGroups, Index, &PageGroupType::FirstItemIndex);
435 Вызывает VARIABLE_PAGED_ARRAY_CHECK(PageGroupIndex > 0 && PageGroupIndex <= PageGroups.Num())
436 Операция — --PageGroupIndex
438 Объявляет — PageGroupType* PageGroup = PageGroups.GetData() + PageGroupIndex;
439 Вызывает VARIABLE_PAGED_ARRAY_CHECK(Index >= PageGroup->FirstItemIndex)
440 Вызывает VARIABLE_PAGED_ARRAY_CHECK(Index < PageGroup->FirstItemIndex + PageGroup->ItemCount)
442 Если (Index == PageGroup->FirstItemIndex && PageGroupIndex > 0)
444   Возвращает PushBackItemInPageGroup(PageGroupIndex - 1)
448 Объявляет — uint64 ItemIndex = Index - PageGroup->FirstItemIndex;
449 Объявляет — PageType* Page = Pages.GetData() + PageGroup->FirstPageIndex;
451 Если (ItemIndex >= Page->ItemCount)
454   Обновляет ItemIndex операцией -= с Page->ItemCount
455   Операция — ++Page
457 Обновляет Page операцией += с ItemIndex / PageSize
458 Записывает в ItemIndex значение ItemIndex % PageSize
459 Вызывает VARIABLE_PAGED_ARRAY_CHECK(ItemIndex < Page->ItemCount)
462 Если (Page->ItemCount < PageSize)
465   Если (Page->ItemOffset + Page->ItemCount < PageSize)
468     Объявляет — ItemType* ItemPtr = Page->Items + Page->ItemOffset + ItemIndex;
469     Вызывает memmove(ItemPtr + 1, ItemPtr, sizeof(ItemType) * (Page->ItemCount - ItemIndex))
470     Операция — ++Page->ItemCount
471     Вызывает OnInsertedItem(PageGroupIndex)
472     Возвращает *ItemPtr
474   Иначе
477     Вызывает VARIABLE_PAGED_ARRAY_CHECK(Page->ItemOffset > 0)
480     Если (ItemIndex > 0)
482       Объявляет — ItemType* const FirstItemPtr = Page->Items + Page->ItemOffset;
483       Вызывает memmove(FirstItemPtr - 1, FirstItemPtr, sizeof(ItemType) * ItemIndex)
485     Операция — --Page->ItemOffset
486     Операция — ++Page->ItemCount
487     Вызывает OnInsertedItem(PageGroupIndex)
488     Объявляет — ItemType* ItemPtr = Page->Items + Page->ItemOffset + ItemIndex;
489     Возвращает *ItemPtr
494 Вызывает VARIABLE_PAGED_ARRAY_CHECK(Page->ItemCount == PageSize)
496 Объявляет — ItemType* ItemPtr;
499 Объявляет — uint64 LeftPageIndex = Page - Pages.GetData();
500 Объявляет — PageType* LeftPage;
501 Объявляет — PageType* RightPage;
502 Если (ItemIndex == 0)
505   Записывает в LeftPage значение &Pages.InsertDefaulted_GetRef(static_cast<uint32>(LeftPageIndex))
506   Записывает в RightPage значение LeftPage + 1
508   Записывает в LeftPage->Items значение reinterpret_cast<ItemType*>(Allocator.Allocate(PageSize * sizeof(ItemType)))
509   Записывает в LeftPage->ItemCount значение 1
512   Записывает в ItemPtr значение LeftPage->Items
514 Иначе
517   Записывает в RightPage значение &Pages.InsertDefaulted_GetRef(static_cast<uint32>(LeftPageIndex) + 1)
518   Записывает в LeftPage значение RightPage - 1
520   Записывает в RightPage->Items значение reinterpret_cast<ItemType*>(Allocator.Allocate(PageSize * sizeof(ItemType)))
521   Записывает в RightPage->ItemCount значение LeftPage->ItemCount - ItemIndex
522   Записывает в RightPage->ItemOffset значение PageSize - RightPage->ItemCount
523   Записывает в LeftPage->ItemCount значение ItemIndex + 1
526   Записывает в ItemPtr значение LeftPage->Items + LeftPage->ItemOffset + ItemIndex
529   Вызывает memcpy(RightPage->Items + RightPage->ItemOffset, ItemPtr, sizeof(ItemType) * RightPage->ItemCount)
531 Вызывает OnInsertedPage(PageGroupIndex)
532 Вызывает OnInsertedItem(PageGroupIndex)
535 Объявляет — PageGroupType* RightPageGroup = &PageGroups.InsertDefaulted_GetRef(static_cast<uint32>(PageGroupIndex) + 1);
536 Записывает в FirstPageGroup значение PageGroups.GetData()
537 Записывает в LastPageGroup значение PageGroups.GetData() + PageGroups.Num() - 1
538 Объявляет — PageGroupType* LeftPageGroup = RightPageGroup - 1;
540 Объявляет — const uint64 DuoItemCount = LeftPageGroup->ItemCount;
541 Объявляет — const uint64 DuoPageCount = LeftPageGroup->PageCount;
544 Записывает в LeftPageGroup->ItemCount значение Index - LeftPageGroup->FirstItemIndex + 1
546 Записывает в LeftPageGroup->PageCount значение LeftPageIndex - LeftPageGroup->FirstPageIndex + 1
548 Записывает в RightPageGroup->FirstItemIndex значение LeftPageGroup->FirstItemIndex + LeftPageGroup->ItemCount
549 Записывает в RightPageGroup->ItemCount значение DuoItemCount - LeftPageGroup->ItemCount
550 Записывает в RightPageGroup->FirstPageIndex значение LeftPageGroup->FirstPageIndex + LeftPageGroup->PageCount
551 Записывает в RightPageGroup->PageCount значение DuoPageCount - LeftPageGroup->PageCount
553 Ветка препроцессора — #if DEBUG_VARIABLE_PAGED_ARRAY
554   Вызывает CheckIntegrity()
557 Возвращает *ItemPtr
```

<a id="sym-988439"></a>

## TraceServices::TVariablePagedArray::GetIterator

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 560 · function

```
TIterator TraceServices::TVariablePagedArray::GetIterator() const
```

Возвращает результат TIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–563

```
562 Возвращает TIterator(*this, 0)
```

<a id="sym-988440"></a>

## TraceServices::TVariablePagedArray::GetIteratorFromItem

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 565 · function

```
TIterator TraceServices::TVariablePagedArray::GetIteratorFromItem(uint64 ItemIndex) const
```

Возвращает результат TIterator с аргументами *this, ItemIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–568

```
567 Возвращает TIterator(*this, ItemIndex)
```

<a id="sym-988441"></a>

## TraceServices::TVariablePagedArray::operator []

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 570 · function

```
ItemType & TraceServices::TVariablePagedArray::operator [](uint64 Index)
```

Границы Ctags · строки 570–577

```
572 Объявляет — PageType* Page;
573 Объявляет — uint64 ItemIndexInPage;
574 Вызывает FindItemChecked(Index, Page, ItemIndexInPage)
575 Объявляет — ItemType* Item = Page->Items + Page->ItemOffset + ItemIndexInPage;
576 Возвращает *Item
```

<a id="sym-988442"></a>

## TraceServices::TVariablePagedArray::operator []

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 579 · function

```
const ItemType & TraceServices::TVariablePagedArray::operator [](uint64 Index) const
```

Границы Ctags · строки 579–582

```
581 Возвращает const_cast<TVariablePagedArray&>(*this)[Index]
```

<a id="sym-988443"></a>

## TraceServices::TVariablePagedArray::First

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 584 · function

```
ItemType & TraceServices::TVariablePagedArray::First()
```

Границы Ctags · строки 584–588

```
586 Объявляет — ItemType* Item = FirstPage->Items + FirstPage->ItemOffset;
587 Возвращает *Item
```

<a id="sym-988444"></a>

## TraceServices::TVariablePagedArray::First

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 590 · function

```
const ItemType & TraceServices::TVariablePagedArray::First() const
```

Границы Ctags · строки 590–594

```
592 Объявляет — const ItemType* Item = FirstPage->Items + FirstPage->ItemOffset;
593 Возвращает *Item
```

<a id="sym-988445"></a>

## TraceServices::TVariablePagedArray::Last

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 596 · function

```
ItemType & TraceServices::TVariablePagedArray::Last()
```

Границы Ctags · строки 596–600

```
598 Объявляет — ItemType* Item = LastPage->Items + LastPage->ItemOffset + LastPage->ItemCount - 1;
599 Возвращает *Item
```

<a id="sym-988446"></a>

## TraceServices::TVariablePagedArray::Last

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 602 · function

```
const ItemType & TraceServices::TVariablePagedArray::Last() const
```

Границы Ctags · строки 602–606

```
604 Объявляет — const ItemType* Item = LastPage->Items + LastPage->ItemOffset + LastPage->ItemCount - 1;
605 Возвращает *Item
```

<a id="sym-988447"></a>

## TraceServices::TVariablePagedArray::FindItemChecked

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 609 · function

```
void TraceServices::TVariablePagedArray::FindItemChecked(const uint64 Index,const PageType * & OutPage,uint64 & OutItemIndexInPage) const
```

AST · строки 609–638

```
611 Вызывает VARIABLE_PAGED_ARRAY_CHECK(Index < TotalItemCount)
614 Объявляет — uint64 PageGroupIndex = Algo::UpperBoundBy(PageGroups, Index, &PageGroupType::FirstItemIndex);
615 Вызывает VARIABLE_PAGED_ARRAY_CHECK(PageGroupIndex > 0 && PageGroupIndex <= PageGroups.Num())
616 Операция — --PageGroupIndex
618 Объявляет — const PageGroupType* PageGroup = PageGroups.GetData() + PageGroupIndex;
619 Вызывает VARIABLE_PAGED_ARRAY_CHECK(Index >= PageGroup->FirstItemIndex)
620 Вызывает VARIABLE_PAGED_ARRAY_CHECK(Index < PageGroup->FirstItemIndex + PageGroup->ItemCount)
623 Объявляет — uint64 ItemIndex = Index - PageGroup->FirstItemIndex;
624 Объявляет — const PageType* Page = Pages.GetData() + PageGroup->FirstPageIndex;
626 Если (ItemIndex >= Page->ItemCount)
629   Обновляет ItemIndex операцией -= с Page->ItemCount
630   Операция — ++Page
632 Обновляет Page операцией += с ItemIndex / PageSize
633 Записывает в ItemIndex значение ItemIndex % PageSize
634 Вызывает VARIABLE_PAGED_ARRAY_CHECK(ItemIndex < Page->ItemCount)
636 Записывает в OutPage значение Page
637 Записывает в OutItemIndexInPage значение ItemIndex
```

<a id="sym-988448"></a>

## TraceServices::TVariablePagedArray::CreateInitialPage

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 640 · function

```
void TraceServices::TVariablePagedArray::CreateInitialPage()
```

AST · строки 640–655

```
643 Вызывает VARIABLE_PAGED_ARRAY_CHECK(Pages.Num() == 0)
644 Объявляет — PageType* Page = &Pages.AddDefaulted_GetRef();
645 Записывает в Page->Items значение reinterpret_cast<ItemType*>(Allocator.Allocate(PageSize * sizeof(ItemType)))
646 Записывает в FirstPage значение Page
647 Записывает в LastPage значение Page
650 Вызывает VARIABLE_PAGED_ARRAY_CHECK(PageGroups.Num() == 0)
651 Объявляет — PageGroupType* PageGroup = &PageGroups.AddDefaulted_GetRef();
652 Записывает в PageGroup->PageCount значение 1
653 Записывает в FirstPageGroup значение PageGroup
654 Записывает в LastPageGroup значение PageGroup
```

<a id="sym-988449"></a>

## TraceServices::TVariablePagedArray::PushBackItemInPageGroup

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 657 · function

```
ItemType & TraceServices::TVariablePagedArray::PushBackItemInPageGroup(const uint64 PageGroupIndex)
```

Границы Ctags · строки 657–679

```
659 Объявляет — PageGroupType& PageGroup = PageGroups[static_cast<uint32>(PageGroupIndex)];
660 Объявляет — uint64 PageIndex = PageGroup.FirstPageIndex + PageGroup.PageCount - 1;
661 Объявляет — PageType* Page = &Pages[static_cast<uint32>(PageIndex)];
663 Если (Page->ItemOffset + Page->ItemCount == PageSize)
666   Операция — ++PageIndex
667   Записывает в Page значение &Pages.InsertDefaulted_GetRef(static_cast<uint32>(PageIndex))
668   Записывает в Page->Items значение reinterpret_cast<ItemType*>(Allocator.Allocate(PageSize * sizeof(ItemType)))
669   Вызывает OnInsertedPage(PageGroupIndex)
673 Объявляет — ItemType* ItemPtr = Page->Items + Page->ItemOffset + Page->ItemCount;
674 Операция — new (ItemPtr) ItemType()
675 Операция — ++Page->ItemCount
676 Вызывает OnInsertedItem(PageGroupIndex)
678 Возвращает *ItemPtr
```

<a id="sym-988450"></a>

## TraceServices::TVariablePagedArray::OnInsertedPage

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 681 · function

```
void TraceServices::TVariablePagedArray::OnInsertedPage(const uint64 PageGroupIndex)
```

AST · строки 681–697

```
683 Записывает в FirstPage значение Pages.GetData()
684 Записывает в LastPage значение Pages.GetData() + Pages.Num() - 1
686 Объявляет — PageGroupType* const PageGroup = PageGroups.GetData() + PageGroupIndex;
688 Операция — ++PageGroup->PageCount
691 Объявляет — PageGroupType* const StartPageGroup = PageGroup + 1;
692 Объявляет — PageGroupType* const EndPageGroup = PageGroups.GetData() + PageGroups.Num();
693 Цикл — for (PageGroupType* CurrentPageGroup = StartPageGroup; CurrentPageGroup != EndPageGroup; ++CurrentPageGroup)
695   Операция — ++CurrentPageGroup->FirstPageIndex
```

<a id="sym-988451"></a>

## TraceServices::TVariablePagedArray::OnInsertedItem

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 699 · function

```
void TraceServices::TVariablePagedArray::OnInsertedItem(const uint64 PageGroupIndex)
```

AST · строки 699–713

```
701 Объявляет — PageGroupType* const PageGroup = PageGroups.GetData() + PageGroupIndex;
703 Операция — ++PageGroup->ItemCount
704 Операция — ++TotalItemCount
707 Объявляет — PageGroupType* const StartPageGroup = PageGroup + 1;
708 Объявляет — PageGroupType* const EndPageGroup = PageGroups.GetData() + PageGroups.Num();
709 Цикл — for (PageGroupType* CurrentPageGroup = StartPageGroup; CurrentPageGroup != EndPageGroup; ++CurrentPageGroup)
711   Операция — ++CurrentPageGroup->FirstItemIndex
```

<a id="sym-988452"></a>

## TraceServices::TVariablePagedArray::CheckIntegrity

Source/Developer/TraceServices/Public/Common/VariablePagedArray.h, строка 715 · function

```
void TraceServices::TVariablePagedArray::CheckIntegrity() const
```

AST · строки 715–773

```
717 Вызывает check(PageSize > 0)
719 Если (TotalItemCount == 0)
721   Вызывает check(Pages.Num() == 0)
722   Вызывает check(FirstPage == nullptr)
723   Вызывает check(LastPage == nullptr)
724   Вызывает check(PageGroups.Num() == 0)
725   Вызывает check(FirstPageGroup == nullptr)
726   Вызывает check(LastPageGroup == nullptr)
728 Иначе
730   Вызывает check(Pages.Num() > 0)
731   Вызывает check(FirstPage == Pages.GetData())
732   Вызывает check(LastPage == Pages.GetData() + Pages.Num() - 1)
734   Вызывает check(PageGroups.Num() > 0)
735   Вызывает check(FirstPageGroup == PageGroups.GetData())
736   Вызывает check(LastPageGroup == PageGroups.GetData() + PageGroups.Num() - 1)
741 Объявляет — uint64 ItemCount = 0;
742 Перебор — for (const PageType& Page : Pages)
744   Вызывает check(Page.Items != nullptr)
745   Вызывает check(Page.ItemCount > 0)
746   Вызывает check(Page.ItemOffset + Page.ItemCount <= PageSize)
747   Обновляет ItemCount операцией += с Page.ItemCount
749 Вызывает check(ItemCount == TotalItemCount)
754 Объявляет — uint64 ItemCount = 0;
755 Объявляет — uint64 PageCount = 0;
756 Объявляет — uint64 ItemIndex = 0;
757 Объявляет — uint64 PageIndex = 0;
758 Перебор — for (const PageGroupType& PageGroup : PageGroups)
760   Вызывает check(PageGroup.ItemCount > 0)
761   Обновляет ItemCount операцией += с PageGroup.ItemCount
762   Вызывает check(PageGroup.FirstItemIndex == ItemIndex)
763   Обновляет ItemIndex операцией += с PageGroup.ItemCount
765   Вызывает check(PageGroup.PageCount > 0)
766   Обновляет PageCount операцией += с PageGroup.PageCount
767   Вызывает check(PageGroup.FirstPageIndex == PageIndex)
768   Обновляет PageIndex операцией += с PageGroup.PageCount
770 Вызывает check(ItemCount == TotalItemCount)
771 Вызывает check(PageCount == Pages.Num())
```

<a id="sym-988453"></a>

## TraceServices::EnumerateAsyncAlgoritm::EnumerateEventsDownSampled

Source/Developer/TraceServices/Public/Model/AsyncEnumerateTask.h, строка 41 · function

```
void TraceServices::EnumerateAsyncAlgoritm::EnumerateEventsDownSampled(FAsyncEnumerateTaskData<InEventType,SettingsType> & Data,InitialStackCallback InitCallback,typename ITimeline<InEventType>::EventCallback Callback)
```

AST · строки 41–170

```
43 Объявляет — const FDetailLevel<InEventType, SettingsType>& DetailLevel = *Data.DetailLevel;
45 Объявляет — auto ScopeEntryIterator = DetailLevel.ScopeEntries.GetIteratorFromPage(Data.StartPageIndex);
46 Объявляет — const FEventScopeEntryPage* ScopePage = ScopeEntryIterator.GetCurrentPage();
47 Объявляет — const FEventScopeEntryPage* InitialPage = ScopePage;
49 Объявляет — auto EventsIterator = DetailLevel.Events.GetIteratorFromItem(ScopePage->BeginEventIndex);
50 Объявляет — FEnumerationStackEntry EventStack[SettingsType::MaxDepth];
51 Объявляет — int32 CurrentStackDepth = ScopePage->InitialStackCount;
54 Цикл — for (int32 InitialStackIndex = 0; InitialStackIndex < CurrentStackDepth; ++InitialStackIndex)
56   Объявляет — FEnumerationStackEntry& EnumerationStackEntry = EventStack[InitialStackIndex];
57   Объявляет — const FEventStackEntry& EventStackEntry = ScopePage->InitialStack[InitialStackIndex];
58   Записывает в EnumerationStackEntry.StartTime значение DetailLevel.GetScopeEntryTime(EventStackEntry.EnterScopeIndex)
59   Записывает в EnumerationStackEntry.Event значение DetailLevel.GetEvent(EventStackEntry.EventIndex)
63 Если ((Data.SortOrder == EEventSortOrder::ByEndTime) || (Data.TaskIndex == 0 && Data.SortOrder == EEventSortOrder::ByStartTime))
66   Вызывает InitCallback(0)
68   Цикл — for (int32 StackIndex = 0; StackIndex < CurrentStackDepth; ++StackIndex)
70     Объявляет — FEnumerationStackEntry& StackEntry = EventStack[StackIndex];
71     Если (Callback(true, StackEntry.StartTime, StackEntry.Event) == EEventEnumerate::Stop)
73       Завершает вызов без значения
77 Иначе
79   Вызывает InitCallback(CurrentStackDepth)
82 Объявляет — const FEventScopeEntry* ScopeEntry = ScopeEntryIterator.GetCurrentItem();
83 Объявляет — const InEventType* Event = EventsIterator.GetCurrentItem();
84 Объявляет — uint64 CurrentPageIndex = Data.StartPageIndex;
87 Цикл с условием — while (ScopeEntry && CurrentPageIndex < Data.EndPageIndex)
89   Если (ScopeEntry->Time < 0.0)
91     Вызывает check(CurrentStackDepth < SettingsType::MaxDepth)
92     Объявляет — FEnumerationStackEntry& StackEntry = EventStack[CurrentStackDepth++];
93     Записывает в StackEntry.Event значение *Event
94     Записывает в StackEntry.StartTime значение -ScopeEntry->Time
96     Если (Callback(true, -ScopeEntry->Time, StackEntry.Event) == EEventEnumerate::Stop)
98       Завершает вызов без значения
101     Записывает в Event значение EventsIterator.NextItem()
103   Иначе
105     Вызывает check(CurrentStackDepth > 0)
106     Операция — --CurrentStackDepth
108     Объявляет — FEnumerationStackEntry& StackEntry = EventStack[CurrentStackDepth];
109     Если (Callback(false, ScopeEntry->Time, StackEntry.Event) == EEventEnumerate::Stop)
111       Завершает вызов без значения
115   Записывает в ScopeEntry значение ScopeEntryIterator.NextItem()
116   Записывает в CurrentPageIndex значение ScopeEntryIterator.GetCurrentPageIndex()
121 Если (Data.TaskIndex != Data.NumTasks - 1 && Data.SortOrder == EEventSortOrder::ByEndTime)
123   Завершает вызов без значения
126 Если (ShouldStopSearchingForEndEvents(Data, EventStack, InitialPage, CurrentStackDepth, DetailLevel))
128   Завершает вызов без значения
131 Если (ScopeEntry)
133   Тело цикла — do
135     Объявляет — const FEventScopeEntryPage* CurrentScopePage = ScopeEntryIterator.GetCurrentPage();
136     Вызывает check(CurrentStackDepth <= CurrentScopePage->InitialStackCount)
138     Цикл с условием — while (CurrentStackDepth > 0 && CurrentScopePage->InitialStack[CurrentStackDepth - 1].EndTime > 0)
140       Операция — --CurrentStackDepth
141       Объявляет — InEventType CurrentEvent = DetailLevel.GetEvent(CurrentScopePage->InitialStack[CurrentStackDepth].EventIndex);
142       Если (Callback(false, CurrentScopePage->InitialStack[CurrentStackDepth].EndTime, CurrentEvent) == EEventEnumerate::Stop)
144         Завершает вызов без значения
147       Если (ShouldStopSearchingForEndEvents(Data, EventStack, InitialPage, CurrentStackDepth, DetailLevel))
149         Завершает вызов без значения
133   Условие продолжения — (ScopeEntryIterator.NextPage())
157 Цикл с условием — while (CurrentStackDepth > 0)
159   Объявляет — FEnumerationStackEntry& StackEntry = EventStack[--CurrentStackDepth];
160   Если (Callback(false, DetailLevel.InsertionState.LastTime, StackEntry.Event) == EEventEnumerate::Stop)
162     Завершает вызов без значения
165   Если (ShouldStopSearchingForEndEvents(Data, EventStack, InitialPage, CurrentStackDepth, DetailLevel))
167     Завершает вызов без значения
```

<a id="sym-988454"></a>

## TraceServices::EnumerateAsyncAlgoritm::ShouldStopSearchingForEndEvents

Source/Developer/TraceServices/Public/Model/AsyncEnumerateTask.h, строка 173 · function

```
bool TraceServices::EnumerateAsyncAlgoritm::ShouldStopSearchingForEndEvents(FAsyncEnumerateTaskData<InEventType,SettingsType> & Data,FEnumerationStackEntry * EventStack,const FEventScopeEntryPage * InitialPage,int32 CurrentStackDepth,const FDetailLevel<InEventType,SettingsType> & DetailLevel)
```

AST · строки 173–189

```
175 Если (Data.SortOrder == EEventSortOrder::ByStartTime && Data.TaskIndex > 0 && CurrentStackDepth > 0 && CurrentStackDepth <= InitialPage->InitialStackCount)
180   Объявляет — double InitialStartTime = DetailLevel.GetScopeEntryTime(InitialPage->InitialStack[CurrentStackDepth - 1].EnterScopeIndex);
182   Если (EventStack[CurrentStackDepth - 1].StartTime == InitialStartTime)
184     Возвращает true
188 Возвращает false
```

<a id="sym-988455"></a>

## TraceServices::FEnumerateAsyncTask::FEnumerateAsyncTask

Source/Developer/TraceServices/Public/Model/AsyncEnumerateTask.h, строка 201 · function

```
TraceServices::FEnumerateAsyncTask::FEnumerateAsyncTask(const FAsyncEnumerateTaskData<InEventType,SettingsType> & InData)
```

AST · строки 201–204

```
202 Инициализирует — : Data(InData)
203 Пустое тело функции.
```

<a id="sym-988456"></a>

## TraceServices::FEnumerateAsyncTask::EnumerateOrderedByStartTime

Source/Developer/TraceServices/Public/Model/AsyncEnumerateTask.h, строка 206 · function

```
void TraceServices::FEnumerateAsyncTask::EnumerateOrderedByStartTime()
```

AST · строки 206–279

```
208 Операция — struct FStackEntry { uint64 OutputEventIndex; }
213 Объявляет — FStackEntry EventStack[SettingsType::MaxDepth];
214 Объявляет — uint32 CurrentDepth = 0;
215 Объявляет — uint32 MinimumDepth = 0;
217 Операция — struct FOutputEvent { double StartTime; double EndTime; uint32 Depth; EventType Event; }
225 Объявляет — TArray<FOutputEvent> OutputEvents;
227 Вызывает EnumerateAsyncAlgoritm<InEventType, SettingsType>::EnumerateEventsDownSampled(Data, [&CurrentDepth, &MinimumDepth] (int32 InInitialDepth) { MinimumDepth = InInitialDepth; CurrentDepth = InInitialDepth; }, [this, &EventStack, &OutputEvents, &CurrentDepth, &MinimumDepth] (bool IsEnter, double Time, const EventType& Event) { if (IsEnter) { FStackEntry& StackEntry = EventStack[CurrentDepth]; StackEntry.OutputEventIndex = OutputEvents.Num(); FOutputEvent& OutputEvent = OutputEvents.AddDefaulted_GetRef(); OutputEvent.StartTime = Time; OutputEvent.EndTime = Time; OutputEvent.Depth = CurrentDepth; OutputEvent.Event = Event; ++CurrentDepth; } else { { FStackEntry& StackEntry = EventStack[--CurrentDepth]; if (CurrentDepth >= MinimumDepth) { FOutputEvent* OutputEvent = OutputEvents.GetData() + StackEntry.OutputEventIndex; OutputEvent->EndTime = Time; } } if (CurrentDepth <= MinimumDepth) { MinimumDepth = CurrentDepth; for (FOutputEvent& OutputEvent : OutputEvents) { if (OutputEvent.EndTime >= Data.StartTime && OutputEvent.StartTime <= Data.EndTime) { if (Data.EventRangeCallback(OutputEvent.StartTime, OutputEvent.EndTime, OutputEvent.Depth, OutputEvent.Event, Data.TaskIndex) == EEventEnumerate::Stop) { return EEventEnumerate::Stop; } } } OutputEvents.Empty(OutputEvents.Num()); } } return EEventEnumerate::Continue; })
278 Вызывает check(OutputEvents.Num() == 0)
```

<a id="sym-988457"></a>

## TraceServices::FEnumerateAsyncTask::EnumerateOrderedByStartTime::__anonf2dd7f170102

Source/Developer/TraceServices/Public/Model/AsyncEnumerateTask.h, строка 230 · function

```
TraceServices::FEnumerateAsyncTask::EnumerateOrderedByStartTime::__anonf2dd7f170102(int32 InInitialDepth)
```

Лямбда AST · строки 230–233

```
228 Захват лямбды — [&CurrentDepth, &MinimumDepth]
231 Записывает в MinimumDepth значение InInitialDepth
232 Записывает в CurrentDepth значение InInitialDepth
```

<a id="sym-988458"></a>

## TraceServices::FEnumerateAsyncTask::EnumerateOrderedByStartTime::__anonf2dd7f170202

Source/Developer/TraceServices/Public/Model/AsyncEnumerateTask.h, строка 236 · function

```
TraceServices::FEnumerateAsyncTask::EnumerateOrderedByStartTime::__anonf2dd7f170202(bool IsEnter, double Time, const EventType& Event)
```

Лямбда AST · строки 236–276

```
234 Захват лямбды — [this, &EventStack, &OutputEvents, &CurrentDepth, &MinimumDepth]
237 Если (IsEnter)
239   Объявляет — FStackEntry& StackEntry = EventStack[CurrentDepth];
240   Записывает в StackEntry.OutputEventIndex значение OutputEvents.Num()
241   Объявляет — FOutputEvent& OutputEvent = OutputEvents.AddDefaulted_GetRef();
242   Записывает в OutputEvent.StartTime значение Time
243   Записывает в OutputEvent.EndTime значение Time
244   Записывает в OutputEvent.Depth значение CurrentDepth
245   Записывает в OutputEvent.Event значение Event
246   Операция — ++CurrentDepth
248 Иначе
251   Объявляет — FStackEntry& StackEntry = EventStack[--CurrentDepth];
252   Если (CurrentDepth >= MinimumDepth)
254     Объявляет — FOutputEvent* OutputEvent = OutputEvents.GetData() + StackEntry.OutputEventIndex;
255     Записывает в OutputEvent->EndTime значение Time
258   Если (CurrentDepth <= MinimumDepth)
260     Записывает в MinimumDepth значение CurrentDepth
261     Перебор — for (FOutputEvent& OutputEvent : OutputEvents)
263       Если (OutputEvent.EndTime >= Data.StartTime && OutputEvent.StartTime <= Data.EndTime)
265         Если (Data.EventRangeCallback(OutputEvent.StartTime, OutputEvent.EndTime, OutputEvent.Depth, OutputEvent.Event, Data.TaskIndex) == EEventEnumerate::Stop)
267           Возвращает EEventEnumerate::Stop
271     Вызывает OutputEvents.Empty(OutputEvents.Num())
275 Возвращает EEventEnumerate::Continue
```

<a id="sym-988459"></a>

## TraceServices::FEnumerateAsyncTask::EnumerateOrderedByEndTime

Source/Developer/TraceServices/Public/Model/AsyncEnumerateTask.h, строка 281 · function

```
void TraceServices::FEnumerateAsyncTask::EnumerateOrderedByEndTime()
```

AST · строки 281–321

```
283 Операция — struct FStackEntry { double StartTime; }
288 Объявляет — FStackEntry EventStack[SettingsType::MaxDepth];
289 Объявляет — uint32 CurrentDepth = 0;
291 Вызывает EnumerateAsyncAlgoritm<InEventType, SettingsType>::EnumerateEventsDownSampled(Data, [&CurrentDepth] (int32 InInitialDepth) { CurrentDepth = InInitialDepth; }, [this, &EventStack, &CurrentDepth] (bool IsEnter, double Time, const EventType& Event) { if (IsEnter) { FStackEntry& StackEntry = EventStack[CurrentDepth]; StackEntry.StartTime = Time; ++CurrentDepth; } else { FStackEntry& StackEntry = EventStack[--CurrentDepth]; if (Time >= Data.StartTime && StackEntry.StartTime <= Data.EndTime) { if (Data.EventRangeCallback(StackEntry.StartTime, Time, CurrentDepth, Event, Data.TaskIndex) == EEventEnumerate::Stop) { return EEventEnumerate::Stop; } } } return EEventEnumerate::Continue; })
```

<a id="sym-988460"></a>

## TraceServices::FEnumerateAsyncTask::EnumerateOrderedByEndTime::__anonf2dd7f170302

Source/Developer/TraceServices/Public/Model/AsyncEnumerateTask.h, строка 294 · function

```
TraceServices::FEnumerateAsyncTask::EnumerateOrderedByEndTime::__anonf2dd7f170302(int32 InInitialDepth)
```

Лямбда AST · строки 294–296

```
292 Захват лямбды — [&CurrentDepth]
295 Записывает в CurrentDepth значение InInitialDepth
```

<a id="sym-988461"></a>

## TraceServices::FEnumerateAsyncTask::EnumerateOrderedByEndTime::__anonf2dd7f170402

Source/Developer/TraceServices/Public/Model/AsyncEnumerateTask.h, строка 299 · function

```
TraceServices::FEnumerateAsyncTask::EnumerateOrderedByEndTime::__anonf2dd7f170402(bool IsEnter, double Time, const EventType& Event)
```

Лямбда AST · строки 299–320

```
297 Захват лямбды — [this, &EventStack, &CurrentDepth]
300 Если (IsEnter)
302   Объявляет — FStackEntry& StackEntry = EventStack[CurrentDepth];
303   Записывает в StackEntry.StartTime значение Time
304   Операция — ++CurrentDepth
306 Иначе
308   Объявляет — FStackEntry& StackEntry = EventStack[--CurrentDepth];
310   Если (Time >= Data.StartTime && StackEntry.StartTime <= Data.EndTime)
312     Если (Data.EventRangeCallback(StackEntry.StartTime, Time, CurrentDepth, Event, Data.TaskIndex) == EEventEnumerate::Stop)
314       Возвращает EEventEnumerate::Stop
319 Возвращает EEventEnumerate::Continue
```

<a id="sym-988462"></a>

## TraceServices::FEnumerateAsyncTask::DoWork

Source/Developer/TraceServices/Public/Model/AsyncEnumerateTask.h, строка 323 · function

```
void TraceServices::FEnumerateAsyncTask::DoWork()
```

AST · строки 323–347

```
325 Если (Data.EventRangeCallback != nullptr)
327   Если (Data.SortOrder == EEventSortOrder::ByEndTime)
329     Вызывает EnumerateOrderedByEndTime()
331   Иначе
331     Если (Data.SortOrder == EEventSortOrder::ByStartTime)
333       Вызывает EnumerateOrderedByStartTime()
336 Иначе
338   Вызывает EnumerateAsyncAlgoritm<InEventType, SettingsType>::EnumerateEventsDownSampled(Data, [](int32 InInitialDepth) { }, [this](bool IsEnter, double Time, const EventType& Event) { return this->Data.EventCallback(IsEnter, Time, Event, Data.TaskIndex); })
```

<a id="sym-988463"></a>

## TraceServices::FEnumerateAsyncTask::DoWork::__anonf2dd7f170502

Source/Developer/TraceServices/Public/Model/AsyncEnumerateTask.h, строка 340 · function

```
TraceServices::FEnumerateAsyncTask::DoWork::__anonf2dd7f170502(int32 InInitialDepth)
```

Лямбда AST · строки 340–341

```
339 Захват лямбды — []
340 Пустое тело функции.
```

<a id="sym-988464"></a>

## TraceServices::FEnumerateAsyncTask::DoWork::__anonf2dd7f170602

Source/Developer/TraceServices/Public/Model/AsyncEnumerateTask.h, строка 343 · function

```
TraceServices::FEnumerateAsyncTask::DoWork::__anonf2dd7f170602(bool IsEnter, double Time, const EventType& Event)
```

Лямбда AST · строки 343–345

```
342 Захват лямбды — [this]
344 Возвращает this->Data.EventCallback(IsEnter, Time, Event, Data.TaskIndex)
```

<a id="sym-988465"></a>

## TraceServices::FEnumerateAsyncTask::GetStatId

Source/Developer/TraceServices/Public/Model/AsyncEnumerateTask.h, строка 349 · function

```
TStatId TraceServices::FEnumerateAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами EnumerateAsyncTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 349–352

```
351 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(EnumerateAsyncTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-988466"></a>

## TraceServices::TIntervalTimeline::TIntervalTimeline

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 26 · function

```
TraceServices::TIntervalTimeline::TIntervalTimeline(ILinearAllocator & Allocator)
```

AST · строки 26–29

```
27 Инициализирует — : Events(Allocator, SettingsType::EventsPerPage)
28 Пустое тело функции.
```

<a id="sym-988467"></a>

## TraceServices::TIntervalTimeline::~TIntervalTimeline

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 31 · prototype

```
TraceServices::TIntervalTimeline::~TIntervalTimeline()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988468"></a>

## TraceServices::TIntervalTimeline::GetModCount

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 32 · function

```
uint64 TraceServices::TIntervalTimeline::GetModCount() const
```

AST · строки 32–32

```
32 Возвращает ModCount
```

<a id="sym-988469"></a>

## TraceServices::TIntervalTimeline::GetEventCount

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 33 · function

```
uint64 TraceServices::TIntervalTimeline::GetEventCount() const
```

Возвращает результат Events.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает Events.Num()
```

<a id="sym-988470"></a>

## TraceServices::TIntervalTimeline::GetEvent

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 34 · function

```
const EventType & TraceServices::TIntervalTimeline::GetEvent(uint64 InIndex) const
```

Границы Ctags · строки 34–34

```
34 Возвращает Events[InIndex].Event
```

<a id="sym-988471"></a>

## TraceServices::TIntervalTimeline::GetEventStartTime

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 35 · function

```
double TraceServices::TIntervalTimeline::GetEventStartTime(uint64 InIndex) const
```

AST · строки 35–35

```
35 Возвращает Events[InIndex].StartTime
```

<a id="sym-988472"></a>

## TraceServices::TIntervalTimeline::GetEventEndTime

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 36 · function

```
double TraceServices::TIntervalTimeline::GetEventEndTime(uint64 InIndex) const
```

AST · строки 36–36

```
36 Возвращает Events[InIndex].EndTime
```

<a id="sym-988473"></a>

## TraceServices::TIntervalTimeline::GetStartTime

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 37 · function

```
double TraceServices::TIntervalTimeline::GetStartTime() const
```

AST · строки 37–37

```
37 Возвращает Events.Num() > 0 ? Events[0].StartTime : 0.0
```

<a id="sym-988474"></a>

## TraceServices::TIntervalTimeline::GetEndTime

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 38 · function

```
double TraceServices::TIntervalTimeline::GetEndTime() const
```

AST · строки 38–38

```
38 Возвращает Events.Num() > 0 ? Events[Events.Num() - 1].EndTime : 0.0
```

<a id="sym-988475"></a>

## TraceServices::TIntervalTimeline::EnumerateEventsDownSampled

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 39 · function

```
void TraceServices::TIntervalTimeline::EnumerateEventsDownSampled(double IntervalStart,double IntervalEnd,double Resolution,typename ITimeline<EventType>::EventCallback Callback) const
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает check(false)
```

<a id="sym-988476"></a>

## TraceServices::TIntervalTimeline::EnumerateEventsDownSampled

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 40 · function

```
void TraceServices::TIntervalTimeline::EnumerateEventsDownSampled(double IntervalStart,double IntervalEnd,double Resolution,typename ITimeline<EventType>::EventRangeCallback Callback) const
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает check(false)
```

<a id="sym-988477"></a>

## TraceServices::TIntervalTimeline::EnumerateEvents

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 41 · function

```
void TraceServices::TIntervalTimeline::EnumerateEvents(double IntervalStart,double IntervalEnd,typename ITimeline<EventType>::EventCallback Callback) const
```

AST · строки 41–49

```
43 Вызывает EnumerateEvents(IntervalStart, IntervalEnd, [&Callback](double InStartTime, double InEndTime, uint32 InDepth, const EventType& InEvent) { Callback(true, InStartTime, InEvent); Callback(false, InEndTime, InEvent); return EEventEnumerate::Continue; })
```

<a id="sym-988478"></a>

## TraceServices::TIntervalTimeline::EnumerateEvents::__anon2266409c0202

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 44 · function

```
TraceServices::TIntervalTimeline::EnumerateEvents::__anon2266409c0202(double InStartTime, double InEndTime, uint32 InDepth, const EventType& InEvent)
```

Лямбда AST · строки 44–48

```
43 Захват лямбды — [&Callback]
45 Вызывает Callback(true, InStartTime, InEvent)
46 Вызывает Callback(false, InEndTime, InEvent)
47 Возвращает EEventEnumerate::Continue
```

<a id="sym-988479"></a>

## TraceServices::TIntervalTimeline::EnumerateEvents

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 51 · function

```
void TraceServices::TIntervalTimeline::EnumerateEvents(double IntervalStart,double IntervalEnd,typename ITimeline<EventType>::EventRangeCallback Callback) const
```

AST · строки 51–78

```
53 Объявляет — auto EventIterator = Events.GetIteratorFromPage(0);
54 Объявляет — const FEventInternal* Event = EventIterator.GetCurrentItem();
55 Цикл с условием — while (Event)
57   Объявляет — const FEventPage* Page = EventIterator.GetCurrentPage();
58   Если ((Page->OpenEvents == 0 && Page->EndTime < IntervalStart) || IntervalEnd < Page->BeginTime)
60     Если (!EventIterator.NextPage())
62       Завершает вызов без значения
64     Записывает в Event значение EventIterator.GetCurrentItem()
66   Иначе
68     Если (!(Event->EndTime < IntervalStart || IntervalEnd < Event->StartTime))
70       Если (Callback(Event->StartTime, Event->EndTime, 0, Event->Event) == EEventEnumerate::Stop)
72         Завершает вызов без значения
75     Записывает в Event значение EventIterator.NextItem()
```

<a id="sym-988480"></a>

## TraceServices::TIntervalTimeline::AppendBeginEvent

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 80 · function

```
uint64 TraceServices::TIntervalTimeline::AppendBeginEvent(double StartTime,const EventType & Event)
```

Возвращает результат EmplaceBeginEvent с аргументами StartTime, Event. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает EmplaceBeginEvent(StartTime, Event)
```

<a id="sym-988481"></a>

## TraceServices::TIntervalTimeline::EmplaceBeginEvent

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 86 · function

```
uint64 TraceServices::TIntervalTimeline::EmplaceBeginEvent(double StartTime,ArgsType &&...Args)
```

AST · строки 86–114

```
91 Объявляет — uint64 Index = Events.Num();
92 Вызывает Events.EmplaceBack(StartTime, std::numeric_limits<double>::infinity(), Forward<ArgsType>(Args)...)
94 Объявляет — FEventPage* LastPage = Events.GetLastPage();
95 Если (LastPage != CurrentPage)
97   Записывает в CurrentPage значение LastPage
98   Записывает в LastPage->BeginTime значение StartTime
99   Записывает в LastPage->EndTime значение StartTime
100   Записывает в LastPage->BeginEventIndex значение Index
102 Иначе
104   Записывает в LastPage->BeginTime значение FMath::Min(LastPage->BeginTime, StartTime)
105   Записывает в LastPage->EndTime значение FMath::Max(LastPage->EndTime, StartTime)
108 Записывает в LastPage->EndEventIndex значение Index + 1
110 Операция — ++ModCount
111 Операция — ++LastPage->OpenEvents
113 Возвращает Index
```

<a id="sym-988482"></a>

## TraceServices::TIntervalTimeline::EndEvent

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 116 · function

```
EventType & TraceServices::TIntervalTimeline::EndEvent(uint64 EventIndex,double EndTime)
```

Границы Ctags · строки 116–131

```
120 Объявляет — FEventInternal& EventInternal = Events[EventIndex];
121 Вызывает check(EventIndex < Events.Num())
122 Записывает в EventInternal.EndTime значение EndTime
123 Объявляет — FEventPage* Page = Events.GetItemPage(EventIndex);
124 Записывает в Page->EndTime значение FMath::Max(Page->EndTime, EndTime)
126 Операция — ++ModCount
127 Вызывает check(Page->OpenEvents>0)
128 Операция — --Page->OpenEvents
130 Возвращает EventInternal.Event
```

<a id="sym-988483"></a>

## TraceServices::TIntervalTimeline::GetEventInfo

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 133 · function

```
bool TraceServices::TIntervalTimeline::GetEventInfo(double InTime,double DeltaTime,int32 Depth,typename ITimeline<EventType>::FTimelineEventInfo & EventInfo) const
```

AST · строки 133–138

```
136 Вызывает check(false)
137 Возвращает false
```

<a id="sym-988484"></a>

## TraceServices::TIntervalTimeline::FEventInternal::FEventInternal

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 147 · prototype

```
TraceServices::TIntervalTimeline::FEventInternal::FEventInternal()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988485"></a>

## TraceServices::TIntervalTimeline::FEventInternal::FEventInternal

Source/Developer/TraceServices/Public/Model/IntervalTimeline.h, строка 148 · function

```
TraceServices::TIntervalTimeline::FEventInternal::FEventInternal(double InStartTime,double InEndTime,EventType InEvent)
```

AST · строки 148–152

```
149 Инициализирует — : StartTime(InStartTime) , EndTime(InEndTime) , Event(MoveTempIfPossible(InEvent))
152 Пустое тело функции.
```

<a id="sym-988486"></a>

## TraceServices::FMonotonicTimelineDefaultSettings::DetailLevelResolution

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 26 · function

```
double TraceServices::FMonotonicTimelineDefaultSettings::DetailLevelResolution(int32 Index)
```

AST · строки 26–30

```
28 Объявляет — const double DetailLevels[DetailLevelsCount] = { 0.0, 0.0001, 0.001, 0.008, 0.04, 0.2 };
29 Возвращает DetailLevels[Index]
```

<a id="sym-988487"></a>

## TraceServices::IEditableTimeline::~IEditableTimeline

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 40 · prototype

```
TraceServices::IEditableTimeline::~IEditableTimeline()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988488"></a>

## TraceServices::IEditableTimeline::AppendBeginEvent

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 48 · prototype

```
void TraceServices::IEditableTimeline::AppendBeginEvent(double StartTime,const InEventType & Event)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988489"></a>

## TraceServices::IEditableTimeline::AppendEndEvent

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 55 · prototype

```
void TraceServices::IEditableTimeline::AppendEndEvent(double EndTime)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988490"></a>

## TraceServices::IEditableTimeline::GetLastTimestamp

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 62 · function

```
double TraceServices::IEditableTimeline::GetLastTimestamp() const
```

AST · строки 62–62

```
62 Возвращает 0.0
```

<a id="sym-988491"></a>

## TraceServices::TMonotonicTimeline::TMonotonicTimeline

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 80 · function

```
TraceServices::TMonotonicTimeline::TMonotonicTimeline(ILinearAllocator & InAllocator)
```

AST · строки 80–88

```
81 Инициализирует — : Allocator(InAllocator)
83 Цикл — for (int32 DetailLevelIndex = 0; DetailLevelIndex < SettingsType::DetailLevelsCount; ++DetailLevelIndex)
85   Объявляет — double Resolution = SettingsType::DetailLevelResolution(DetailLevelIndex);
86   Вызывает DetailLevels.Emplace(Allocator, Resolution)
```

<a id="sym-988492"></a>

## TraceServices::TMonotonicTimeline::~TMonotonicTimeline

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 90 · prototype

```
TraceServices::TMonotonicTimeline::~TMonotonicTimeline()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988493"></a>

## TraceServices::TMonotonicTimeline::AppendBeginEvent

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 92 · function

```
void TraceServices::TMonotonicTimeline::AppendBeginEvent(double StartTime,const EventType & Event)
```

AST · строки 92–157

```
94 Объявляет — int32 CurrentDepth = DetailLevels[0].InsertionState.CurrentDepth;
95 Если (CurrentDepth >= SettingsType::MaxDepth)
97   Операция — ++ExtraDepthEvents
98   Завершает вызов без значения
101 Вызывает AddScopeEntry(DetailLevels[0], StartTime, true)
102 Вызывает AddEvent(DetailLevels[0], Event)
104 Вызывает check(CurrentDepth < SettingsType::MaxDepth)
106 Объявляет — FDetailLevelDepthState& Lod0DepthState = DetailLevels[0].InsertionState.DepthStates[CurrentDepth];
107 Записывает в Lod0DepthState.EnterTime значение StartTime
108 Записывает в Lod0DepthState.DominatingEvent значение Event
111 Цикл — for (int32 DetailLevelIndex = 1; DetailLevelIndex < SettingsType::DetailLevelsCount; ++DetailLevelIndex)
113   Объявляет — FDetailLevel& DetailLevel = DetailLevels[DetailLevelIndex];
114   Объявляет — FDetailLevelInsertionState<EventType, SettingsType>& InsertionState = DetailLevel.InsertionState;
115   Объявляет — FDetailLevelDepthState& CurrentDepthState = InsertionState.DepthStates[CurrentDepth];
117   Если (CurrentDepthState.PendingScopeEnterIndex < 0 || StartTime >= CurrentDepthState.EnterTime + DetailLevel.Resolution)
119     Если (CurrentDepthState.PendingEventIndex >= 0)
121       Вызывает check(InsertionState.PendingDepth < SettingsType::MaxDepth)
122       Цикл — for (int32 Depth = InsertionState.PendingDepth; Depth >= CurrentDepth; --Depth)
124         Объявляет — FDetailLevelDepthState& DepthState = InsertionState.DepthStates[Depth];
125         Вызывает check(DepthState.PendingScopeEnterIndex >= 0)
126         Вызывает AddScopeEntry(DetailLevel, DepthState.ExitTime, false)
128         Записывает в DepthState.PendingScopeEnterIndex значение -1
129         Записывает в DepthState.PendingEventIndex значение -1
132     Записывает в InsertionState.PendingDepth значение CurrentDepth
134     Объявляет — uint64 EnterScopeIndex = DetailLevel.ScopeEntries.Num();
135     Объявляет — uint64 EventIndex = DetailLevel.Events.Num();
137     Вызывает AddScopeEntry(DetailLevel, StartTime, true)
138     Вызывает AddEvent(DetailLevel, Event)
140     Записывает в CurrentDepthState.DominatingEventStartTime значение StartTime
141     Записывает в CurrentDepthState.DominatingEventEndTime значение StartTime
142     Записывает в CurrentDepthState.DominatingEventDuration значение 0.0
143     Записывает в CurrentDepthState.PendingScopeEnterIndex значение EnterScopeIndex
144     Записывает в CurrentDepthState.PendingEventIndex значение EventIndex
145     Записывает в CurrentDepthState.EnterTime значение StartTime
146     Записывает в CurrentDepthState.DominatingEvent значение Event
149   Иначе
149     Если (CurrentDepth > InsertionState.PendingDepth)
151       Записывает в InsertionState.PendingDepth значение CurrentDepth
153   Вызывает DetailLevel.SetEvent(CurrentDepthState.PendingEventIndex, Event)
156 Операция — ++ModCount
```

<a id="sym-988494"></a>

## TraceServices::TMonotonicTimeline::AppendEndEvent

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 159 · function

```
void TraceServices::TMonotonicTimeline::AppendEndEvent(double EndTime)
```

AST · строки 159–202

```
161 Если (ExtraDepthEvents > 0)
163   Операция — --ExtraDepthEvents
164   Завершает вызов без значения
167 Вызывает check(DetailLevels[0].InsertionState.CurrentDepth <= SettingsType::MaxDepth)
169 Вызывает AddScopeEntry(DetailLevels[0], EndTime, false)
171 Объявляет — int32 CurrentDepth = DetailLevels[0].InsertionState.CurrentDepth;
172 Вызывает check(CurrentDepth < SettingsType::MaxDepth)
174 Цикл — for (int32 DetailLevelIndex = 1; DetailLevelIndex < SettingsType::DetailLevelsCount; ++DetailLevelIndex)
176   Объявляет — FDetailLevel& DetailLevel = DetailLevels[DetailLevelIndex];
177   Объявляет — FDetailLevelInsertionState<EventType, SettingsType>& InsertionState = DetailLevel.InsertionState;
179   Записывает в InsertionState.DepthStates[CurrentDepth].ExitTime значение EndTime
181   Вызывает UpdateDominatingEvent(DetailLevel, CurrentDepth, EndTime)
183   Объявляет — FDetailLevelDepthState& CurrentDepthState = InsertionState.DepthStates[CurrentDepth];
184   Вызывает check(CurrentDepthState.PendingScopeEnterIndex >= 0)
185   Если (EndTime >= CurrentDepthState.EnterTime + DetailLevel.Resolution)
187     Вызывает check(InsertionState.PendingDepth < SettingsType::MaxDepth)
188     Цикл — for (int32 Depth = InsertionState.PendingDepth; Depth >= CurrentDepth; --Depth)
190       Объявляет — FDetailLevelDepthState& DepthState = InsertionState.DepthStates[Depth];
191       Вызывает check(DepthState.PendingScopeEnterIndex >= 0)
192       Вызывает AddScopeEntry(DetailLevel, DepthState.ExitTime, false)
194       Записывает в DepthState.PendingScopeEnterIndex значение -1
195       Записывает в DepthState.PendingEventIndex значение -1
197     Записывает в InsertionState.PendingDepth значение CurrentDepth - 1
201 Операция — ++ModCount
```

<a id="sym-988495"></a>

## TraceServices::TMonotonicTimeline::GetModCount

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 204 · function

```
uint64 TraceServices::TMonotonicTimeline::GetModCount() const
```

AST · строки 204–207

```
206 Возвращает ModCount
```

<a id="sym-988496"></a>

## TraceServices::TMonotonicTimeline::GetEventCount

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 209 · function

```
uint64 TraceServices::TMonotonicTimeline::GetEventCount() const
```

AST · строки 209–212

```
211 Возвращает DetailLevels[0].Events.Num()
```

<a id="sym-988497"></a>

## TraceServices::TMonotonicTimeline::GetEvent

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 214 · function

```
const EventType & TraceServices::TMonotonicTimeline::GetEvent(uint64 InIndex) const
```

Границы Ctags · строки 214–217

```
216 Возвращает DetailLevels[0].Events[InIndex]
```

<a id="sym-988498"></a>

## TraceServices::TMonotonicTimeline::GetStartTime

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 219 · function

```
double TraceServices::TMonotonicTimeline::GetStartTime() const
```

AST · строки 219–222

```
221 Возвращает DetailLevels[0].ScopeEntries.Num() > 0 ? FMath::Abs(DetailLevels[0].ScopeEntries[0].Time) : 0.0
```

<a id="sym-988499"></a>

## TraceServices::TMonotonicTimeline::GetEndTime

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 224 · function

```
double TraceServices::TMonotonicTimeline::GetEndTime() const
```

AST · строки 224–228

```
226 Объявляет — uint64 NumScopeEntries = DetailLevels[0].ScopeEntries.Num();
227 Возвращает NumScopeEntries > 0 ? FMath::Abs(DetailLevels[0].ScopeEntries[NumScopeEntries - 1].Time) : 0.0
```

<a id="sym-988500"></a>

## TraceServices::TMonotonicTimeline::GetLastTimestamp

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 230 · function

```
double TraceServices::TMonotonicTimeline::GetLastTimestamp() const
```

AST · строки 230–233

```
232 Возвращает DetailLevels[0].InsertionState.LastTime
```

<a id="sym-988501"></a>

## TraceServices::TMonotonicTimeline::EnumerateEventsDownSampled

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 235 · function

```
void TraceServices::TMonotonicTimeline::EnumerateEventsDownSampled(double IntervalStart,double IntervalEnd,double Resolution,typename ITimeline<EventType>::EventCallback Callback) const
```

AST · строки 235–417

```
237 Объявляет — int32 DetailLevelIndex = SettingsType::DetailLevelsCount - 1;
238 Цикл — for (; DetailLevelIndex > 0; --DetailLevelIndex)
240   Если (DetailLevels[DetailLevelIndex].Resolution <= Resolution)
242     Выходит из ближайшего цикла или switch — break;
246 Объявляет — const FDetailLevel& DetailLevel = DetailLevels[DetailLevelIndex];
247 Если (DetailLevel.ScopeEntries.Num() == 0)
249   Завершает вызов без значения
254 Объявляет — uint64 FirstScopePageIndex = Algo::UpperBoundBy(DetailLevel.ScopeEntries, IntervalStart, [](const FEventScopeEntryPage& Page) { return Page.BeginTime; });
259 Если (FirstScopePageIndex > 0)
261   Операция — --FirstScopePageIndex
263 Объявляет — const FEventScopeEntryPage* ScopePage = DetailLevel.ScopeEntries.GetPage(FirstScopePageIndex);
264 Если (ScopePage->BeginTime > IntervalEnd)
266   Завершает вызов без значения
268 Если (ScopePage->EndTime < IntervalStart)
270   Завершает вызов без значения
273 Операция — struct FEnumerationStackEntry { double StartTime; EventType Event; }
278 Объявляет — FEnumerationStackEntry EventStack[SettingsType::MaxDepth];
279 Объявляет — int32 CurrentStackDepth;
282 Записывает в CurrentStackDepth значение ScopePage->InitialStackCount
283 Цикл — for (int32 InitialStackIndex = 0; InitialStackIndex < CurrentStackDepth; ++InitialStackIndex)
285   Объявляет — FEnumerationStackEntry& EnumerationStackEntry = EventStack[InitialStackIndex];
286   Объявляет — const FEventStackEntry& EventStackEntry = ScopePage->InitialStack[InitialStackIndex];
287   Записывает в EnumerationStackEntry.StartTime значение DetailLevel.GetScopeEntryTime(EventStackEntry.EnterScopeIndex)
288   Записывает в EnumerationStackEntry.Event значение DetailLevel.GetEvent(EventStackEntry.EventIndex)
291 Объявляет — auto ScopeEntryIterator = DetailLevel.ScopeEntries.GetIteratorFromPage(FirstScopePageIndex);
292 Объявляет — const FEventScopeEntry* ScopeEntry = ScopeEntryIterator.GetCurrentItem();
294 Объявляет — auto EventsIterator = DetailLevel.Events.GetIteratorFromItem(ScopePage->BeginEventIndex);
295 Объявляет — const EventType* Event = EventsIterator.GetCurrentItem();
297 Цикл с условием — while (ScopeEntry && FMath::Abs(ScopeEntry->Time) < IntervalStart)
299   Если (ScopeEntry->Time < 0.0)
301     Вызывает check(CurrentStackDepth < SettingsType::MaxDepth)
302     Объявляет — FEnumerationStackEntry& StackEntry = EventStack[CurrentStackDepth++];
303     Записывает в StackEntry.Event значение *Event
304     Записывает в StackEntry.StartTime значение -ScopeEntry->Time
305     Записывает в Event значение EventsIterator.NextItem()
307   Иначе
309     Вызывает check(CurrentStackDepth > 0)
310     Операция — --CurrentStackDepth
313   Записывает в ScopeEntry значение ScopeEntryIterator.NextItem()
315 Если (CurrentStackDepth == 1 && EventStack[0].StartTime > IntervalEnd)
317   Завершает вызов без значения
320 Цикл — for (int32 StackIndex = 0; StackIndex < CurrentStackDepth; ++StackIndex)
322   Объявляет — FEnumerationStackEntry& StackEntry = EventStack[StackIndex];
323   Если (Callback(true, StackEntry.StartTime, StackEntry.Event) == EEventEnumerate::Stop)
325     Завершает вызов без значения
328 Цикл с условием — while (ScopeEntry && FMath::Abs(ScopeEntry->Time) <= IntervalEnd)
330   Если (ScopeEntry->Time < 0.0)
332     Вызывает check(CurrentStackDepth < SettingsType::MaxDepth)
333     Объявляет — FEnumerationStackEntry& StackEntry = EventStack[CurrentStackDepth++];
334     Записывает в StackEntry.Event значение *Event
335     Если (Callback(true, -ScopeEntry->Time, StackEntry.Event) == EEventEnumerate::Stop)
337       Завершает вызов без значения
339     Записывает в Event значение EventsIterator.NextItem()
341   Иначе
343     Вызывает check(CurrentStackDepth > 0)
344     Объявляет — FEnumerationStackEntry& StackEntry = EventStack[--CurrentStackDepth];
345     Если (Callback(false, ScopeEntry->Time, StackEntry.Event) == EEventEnumerate::Stop)
347       Завершает вызов без значения
351   Записывает в ScopeEntry значение ScopeEntryIterator.NextItem()
354 Объявляет — bool bSearchEndTimeUsingPages = false;
355 Объявляет — uint64 LastPageIndex = ScopeEntryIterator.GetCurrentPageIndex();
356 Объявляет — uint32 ExitDepth = 0;
357 Цикл с условием — while (CurrentStackDepth > 0 && ScopeEntry)
359   Если (ScopeEntryIterator.GetCurrentPageIndex() != LastPageIndex)
361     Записывает в bSearchEndTimeUsingPages значение true
362     Выходит из ближайшего цикла или switch — break;
365   Если (ScopeEntry->Time < 0.0)
367     Операция — ++ExitDepth
369   Иначе
371     Если (ExitDepth == 0)
373       Объявляет — FEnumerationStackEntry& StackEntry = EventStack[--CurrentStackDepth];
374       Если (Callback(false, ScopeEntry->Time, StackEntry.Event) == EEventEnumerate::Stop)
376         Завершает вызов без значения
379     Иначе
381       Операция — --ExitDepth
385   Записывает в LastPageIndex значение ScopeEntryIterator.GetCurrentPageIndex()
386   Записывает в ScopeEntry значение ScopeEntryIterator.NextItem()
389 Если (bSearchEndTimeUsingPages)
391   Объявляет — const FEventScopeEntryPage* CurrentScopePage = ScopeEntryIterator.GetCurrentPage();
392   Тело цикла — do
394     Вызывает check(CurrentStackDepth <= CurrentScopePage->InitialStackCount)
395     Цикл с условием — while (CurrentStackDepth > 0 && CurrentScopePage->InitialStack[CurrentStackDepth - 1].EndTime > 0.0)
397       Операция — --CurrentStackDepth
398       Объявляет — EventType CurrentEvent = DetailLevel.GetEvent(CurrentScopePage->InitialStack[CurrentStackDepth].EventIndex);
399       Если (Callback(false, CurrentScopePage->InitialStack[CurrentStackDepth].EndTime, CurrentEvent) == EEventEnumerate::Stop)
401         Завершает вызов без значения
404     Записывает в CurrentScopePage значение ScopeEntryIterator.NextPage()
392   Условие продолжения — (CurrentScopePage != nullptr)
409 Цикл с условием — while (CurrentStackDepth > 0)
411   Объявляет — FEnumerationStackEntry& StackEntry = EventStack[--CurrentStackDepth];
412   Если (Callback(false, DetailLevel.InsertionState.LastTime, StackEntry.Event) == EEventEnumerate::Stop)
414     Завершает вызов без значения
```

<a id="sym-988502"></a>

## TraceServices::TMonotonicTimeline::EnumerateEventsDownSampled::__anon3dedac0d0202

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 256 · function

```
TraceServices::TMonotonicTimeline::EnumerateEventsDownSampled::__anon3dedac0d0202(const FEventScopeEntryPage& Page)
```

Лямбда AST · строки 256–258

```
255 Захват лямбды — []
257 Возвращает Page.BeginTime
```

<a id="sym-988503"></a>

## TraceServices::TMonotonicTimeline::EnumerateEventsDownSampled

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 419 · function

```
void TraceServices::TMonotonicTimeline::EnumerateEventsDownSampled(double IntervalStart,double IntervalEnd,double Resolution,typename ITimeline<EventType>::EventRangeCallback Callback) const
```

AST · строки 419–477

```
421 Операция — struct FStackEntry { uint64 LocalEventIndex; }
425 Объявляет — FStackEntry EventStack[SettingsType::MaxDepth];
426 Объявляет — uint32 CurrentDepth = 0;
428 Операция — struct FOutputEvent { double StartTime; double EndTime; uint32 Depth; EventType Event; }
435 Объявляет — TArray<FOutputEvent> OutputEvents;
437 Вызывает EnumerateEventsDownSampled(IntervalStart, IntervalEnd, Resolution, [&EventStack, &OutputEvents, &CurrentDepth, Callback] (bool IsEnter, double Time, const EventType& Event) { if (IsEnter) { check(CurrentDepth < SettingsType::MaxDepth); FStackEntry& StackEntry = EventStack[CurrentDepth]; StackEntry.LocalEventIndex = OutputEvents.Num(); FOutputEvent& OutputEvent = OutputEvents.AddDefaulted_GetRef(); OutputEvent.StartTime = Time; OutputEvent.EndTime = Time; OutputEvent.Depth = CurrentDepth; OutputEvent.Event = Event; ++CurrentDepth; } else { { check(CurrentDepth > 0); FStackEntry& StackEntry = EventStack[--CurrentDepth]; FOutputEvent* OutputEvent = OutputEvents.GetData() + StackEntry.LocalEventIndex; OutputEvent->EndTime = Time; } if (CurrentDepth == 0) { for (FOutputEvent& OutputEvent : OutputEvents) { EEventEnumerate Ret = Callback(OutputEvent.StartTime, OutputEvent.EndTime, OutputEvent.Depth, OutputEvent.Event); if (Ret != EEventEnumerate::Continue) { return Ret; } } OutputEvents.Empty(OutputEvents.Num()); } } return EEventEnumerate::Continue; })
```

<a id="sym-988504"></a>

## TraceServices::TMonotonicTimeline::EnumerateEventsDownSampled::__anon3dedac0d0302

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 440 · function

```
TraceServices::TMonotonicTimeline::EnumerateEventsDownSampled::__anon3dedac0d0302(bool IsEnter, double Time, const EventType& Event)
```

Лямбда AST · строки 440–476

```
438 Захват лямбды — [&EventStack, &OutputEvents, &CurrentDepth, Callback]
441 Если (IsEnter)
443   Вызывает check(CurrentDepth < SettingsType::MaxDepth)
444   Объявляет — FStackEntry& StackEntry = EventStack[CurrentDepth];
445   Записывает в StackEntry.LocalEventIndex значение OutputEvents.Num()
446   Объявляет — FOutputEvent& OutputEvent = OutputEvents.AddDefaulted_GetRef();
447   Записывает в OutputEvent.StartTime значение Time
448   Записывает в OutputEvent.EndTime значение Time
449   Записывает в OutputEvent.Depth значение CurrentDepth
450   Записывает в OutputEvent.Event значение Event
451   Операция — ++CurrentDepth
453 Иначе
456   Вызывает check(CurrentDepth > 0)
457   Объявляет — FStackEntry& StackEntry = EventStack[--CurrentDepth];
458   Объявляет — FOutputEvent* OutputEvent = OutputEvents.GetData() + StackEntry.LocalEventIndex;
459   Записывает в OutputEvent->EndTime значение Time
461   Если (CurrentDepth == 0)
463     Перебор — for (FOutputEvent& OutputEvent : OutputEvents)
465       Объявляет — EEventEnumerate Ret = Callback(OutputEvent.StartTime, OutputEvent.EndTime, OutputEvent.Depth, OutputEvent.Event);
466       Если (Ret != EEventEnumerate::Continue)
468         Возвращает Ret
471     Вызывает OutputEvents.Empty(OutputEvents.Num())
475 Возвращает EEventEnumerate::Continue
```

<a id="sym-988505"></a>

## TraceServices::TMonotonicTimeline::EnumerateEventsBackwardsDownSampled

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 479 · function

```
void TraceServices::TMonotonicTimeline::EnumerateEventsBackwardsDownSampled(double IntervalEnd,double IntervalStart,double Resolution,typename ITimeline<EventType>::EventCallback Callback) const
```

AST · строки 479–681

```
481 Объявляет — int32 DetailLevelIndex = SettingsType::DetailLevelsCount - 1;
482 Цикл — for (; DetailLevelIndex > 0; --DetailLevelIndex)
484   Если (DetailLevels[DetailLevelIndex].Resolution <= Resolution)
486     Выходит из ближайшего цикла или switch — break;
490 Объявляет — const FDetailLevel& DetailLevel = DetailLevels[DetailLevelIndex];
491 Если (DetailLevel.ScopeEntries.Num() == 0)
493   Завершает вызов без значения
498 Объявляет — uint64 LastScopePageIndex = Algo::UpperBoundBy(DetailLevel.ScopeEntries, IntervalEnd, [](const FEventScopeEntryPage& Page) { return Page.BeginTime; });
504 Операция — struct FEnumerationStackEntry { double EndTime; EventType Event; }
509 Объявляет — FEnumerationStackEntry EventStack[SettingsType::MaxDepth];
510 Объявляет — int32 CurrentStackDepth = 0;
512 Объявляет — const FEventScopeEntry* ScopeEntry = nullptr;
515 Объявляет — auto ScopeEntryIterator = DetailLevel.ScopeEntries.GetIteratorFromItem(DetailLevel.ScopeEntries.Num() - 1);
516 Объявляет — auto EventsIterator = DetailLevel.Events.GetIteratorFromItem(DetailLevel.Events.Num() - 1);
518 Если (LastScopePageIndex > 0 && LastScopePageIndex < DetailLevel.ScopeEntries.NumPages())
521   Записывает в ScopeEntryIterator значение DetailLevel.ScopeEntries.GetIteratorFromPage(LastScopePageIndex)
522   Объявляет — const FEventScopeEntryPage* ScopePage = DetailLevel.ScopeEntries.GetPage(LastScopePageIndex);
524   Записывает в EventsIterator значение DetailLevel.Events.GetIteratorFromItem(ScopePage->BeginEventIndex)
525   Записывает в CurrentStackDepth значение ScopePage->InitialStackCount
526   Цикл — for (int32 InitialStackIndex = 0; InitialStackIndex < CurrentStackDepth; ++InitialStackIndex)
528     Объявляет — FEnumerationStackEntry& EnumerationStackEntry = EventStack[InitialStackIndex];
529     Объявляет — const FEventStackEntry& EventStackEntry = ScopePage->InitialStack[InitialStackIndex];
530     Записывает в EnumerationStackEntry.EndTime значение EventStackEntry.EndTime
531     Если (EnumerationStackEntry.EndTime < 0.0)
534       Объявляет — auto PageIterator = ScopeEntryIterator;
535       Цикл с условием — while (const FEventScopeEntryPage* Page = PageIterator.NextPage())
537         Если (Page->InitialStack[InitialStackIndex].EndTime > 0.0)
539           Записывает в EnumerationStackEntry.EndTime значение Page->InitialStack[InitialStackIndex].EndTime
540           Выходит из ближайшего цикла или switch — break;
543       Если (EnumerationStackEntry.EndTime < 0.0)
545         Записывает в EnumerationStackEntry.EndTime значение DetailLevel.InsertionState.LastTime
548     Записывает в EnumerationStackEntry.Event значение DetailLevel.GetEvent(EventStackEntry.EventIndex)
551   Записывает в ScopeEntry значение ScopeEntryIterator.PrevItem()
552   Вызывает EventsIterator.PrevItem()
554 Иначе
557   Объявляет — const FDetailLevelInsertionState<EventType, SettingsType>& InsertionState = DetailLevel.InsertionState;
558   Записывает в CurrentStackDepth значение InsertionState.CurrentDepth
559   Цикл — for (int32 InitialStackIndex = 0; InitialStackIndex < CurrentStackDepth; ++InitialStackIndex)
561     Объявляет — FEnumerationStackEntry& EnumerationStackEntry = EventStack[InitialStackIndex];
562     Объявляет — const FEventStackEntry& EventStackEntry = InsertionState.EventStack[InitialStackIndex];
563     Записывает в EnumerationStackEntry.EndTime значение InsertionState.LastTime
564     Записывает в EnumerationStackEntry.Event значение DetailLevel.GetEvent(EventStackEntry.EventIndex)
566   Записывает в ScopeEntry значение ScopeEntryIterator.GetCurrentItem()
570 Объявляет — const EventType* Event = EventsIterator.GetCurrentItem();
571 Цикл с условием — while (ScopeEntry && FMath::Abs(ScopeEntry->Time) > IntervalEnd)
573   Если (ScopeEntry->Time < 0.0)
575     Вызывает check(CurrentStackDepth > 0)
576     Операция — --CurrentStackDepth
577     Записывает в Event значение EventsIterator.PrevItem()
579   Иначе
581     Вызывает check(CurrentStackDepth < SettingsType::MaxDepth)
582     Объявляет — FEnumerationStackEntry& StackEntry = EventStack[CurrentStackDepth++];
583     Записывает в StackEntry.EndTime значение ScopeEntry->Time
586   Записывает в ScopeEntry значение ScopeEntryIterator.PrevItem()
590 Цикл — for (int32 StackIndex = 0; StackIndex < CurrentStackDepth; ++StackIndex)
592   Объявляет — FEnumerationStackEntry& StackEntry = EventStack[StackIndex];
593   Если (Callback(true, StackEntry.EndTime, StackEntry.Event) == EEventEnumerate::Stop)
595     Завершает вызов без значения
600 Цикл с условием — while (ScopeEntry && FMath::Abs(ScopeEntry->Time) >= IntervalStart)
602   Если (ScopeEntry->Time < 0.0)
604     Вызывает check(CurrentStackDepth > 0)
605     Объявляет — FEnumerationStackEntry& StackEntry = EventStack[--CurrentStackDepth];
606     Записывает в StackEntry.Event значение *Event
607     Если (Callback(false, -ScopeEntry->Time, StackEntry.Event) == EEventEnumerate::Stop)
609       Завершает вызов без значения
611     Записывает в Event значение EventsIterator.PrevItem()
613   Иначе
615     Вызывает check(CurrentStackDepth < SettingsType::MaxDepth)
616     Объявляет — FEnumerationStackEntry& StackEntry = EventStack[CurrentStackDepth++];
617     Записывает в StackEntry.EndTime значение ScopeEntry->Time
619     Если (Callback(true, ScopeEntry->Time, StackEntry.Event) == EEventEnumerate::Stop)
621       Завершает вызов без значения
625   Записывает в ScopeEntry значение ScopeEntryIterator.PrevItem()
629 Объявляет — bool bSearchStartTimeUsingPages = false;
630 Объявляет — uint64 LastPageIndex = ScopeEntryIterator.GetCurrentPageIndex();
631 Объявляет — uint32 ExitDepth = 0;
632 Цикл с условием — while (CurrentStackDepth > 0 && ScopeEntry)
634   Если (ScopeEntryIterator.GetCurrentPageIndex() != LastPageIndex)
636     Записывает в bSearchStartTimeUsingPages значение true
637     Выходит из ближайшего цикла или switch — break;
639   Если (ScopeEntry->Time < 0.0)
641     Если (ExitDepth == 0)
643       Объявляет — FEnumerationStackEntry& StackEntry = EventStack[--CurrentStackDepth];
644       Если (Callback(false, -ScopeEntry->Time, *EventsIterator.GetCurrentItem()) == EEventEnumerate::Stop)
646         Завершает вызов без значения
649     Иначе
651       Операция — --ExitDepth
653     Вызывает EventsIterator.PrevItem()
655   Иначе
657     Операция — ++ExitDepth
660   Записывает в LastPageIndex значение ScopeEntryIterator.GetCurrentPageIndex()
661   Записывает в ScopeEntry значение ScopeEntryIterator.PrevItem()
664 Если (bSearchStartTimeUsingPages)
666   Вызывает ScopeEntryIterator.NextPage()
667   Объявляет — const FEventScopeEntryPage* CurrentScopePage = ScopeEntryIterator.GetCurrentPage();
668   Вызывает check(CurrentStackDepth <= CurrentScopePage->InitialStackCount)
670   Цикл с условием — while (CurrentStackDepth > 0)
672     Операция — --CurrentStackDepth
673     Объявляет — EventType CurrentEvent = DetailLevel.GetEvent(CurrentScopePage->InitialStack[CurrentStackDepth].EventIndex);
674     Объявляет — double StartTime = DetailLevel.ScopeEntries[CurrentScopePage->InitialStack[CurrentStackDepth].EnterScopeIndex].Time;
675     Если (Callback(false, StartTime, CurrentEvent) == EEventEnumerate::Stop)
677       Завершает вызов без значения
```

<a id="sym-988506"></a>

## TraceServices::TMonotonicTimeline::EnumerateEventsBackwardsDownSampled::__anon3dedac0d0402

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 500 · function

```
TraceServices::TMonotonicTimeline::EnumerateEventsBackwardsDownSampled::__anon3dedac0d0402(const FEventScopeEntryPage& Page)
```

Лямбда AST · строки 500–502

```
499 Захват лямбды — []
501 Возвращает Page.BeginTime
```

<a id="sym-988507"></a>

## TraceServices::TMonotonicTimeline::EnumerateEventsBackwardsDownSampled

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 683 · function

```
void TraceServices::TMonotonicTimeline::EnumerateEventsBackwardsDownSampled(double IntervalEnd,double IntervalStart,double Resolution,typename ITimeline<EventType>::EventRangeCallback Callback) const
```

AST · строки 683–716

```
685 Операция — struct FStackEntry { double EndTime; EventType Event; }
690 Объявляет — FStackEntry EventStack[SettingsType::MaxDepth];
691 Объявляет — uint32 CurrentDepth = 0;
693 Вызывает EnumerateEventsBackwardsDownSampled(IntervalEnd, IntervalStart, Resolution, [&EventStack, &CurrentDepth, Callback] (bool IsEnter, double Time, const EventType& Event) { if (IsEnter) { FStackEntry& StackEntry = EventStack[CurrentDepth]; StackEntry.Event = Event; StackEntry.EndTime = Time; ++CurrentDepth; } else { FStackEntry& StackEntry = EventStack[--CurrentDepth]; EEventEnumerate Ret = Callback(Time, StackEntry.EndTime, CurrentDepth, Event); if (Ret != EEventEnumerate::Continue) { return Ret; } } return EEventEnumerate::Continue; })
```

<a id="sym-988508"></a>

## TraceServices::TMonotonicTimeline::EnumerateEventsBackwardsDownSampled::__anon3dedac0d0502

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 696 · function

```
TraceServices::TMonotonicTimeline::EnumerateEventsBackwardsDownSampled::__anon3dedac0d0502(bool IsEnter, double Time, const EventType& Event)
```

Лямбда AST · строки 696–715

```
694 Захват лямбды — [&EventStack, &CurrentDepth, Callback]
697 Если (IsEnter)
699   Объявляет — FStackEntry& StackEntry = EventStack[CurrentDepth];
700   Записывает в StackEntry.Event значение Event
701   Записывает в StackEntry.EndTime значение Time
702   Операция — ++CurrentDepth
704 Иначе
706   Объявляет — FStackEntry& StackEntry = EventStack[--CurrentDepth];
707   Объявляет — EEventEnumerate Ret = Callback(Time, StackEntry.EndTime, CurrentDepth, Event);
708   Если (Ret != EEventEnumerate::Continue)
710     Возвращает Ret
714 Возвращает EEventEnumerate::Continue
```

<a id="sym-988509"></a>

## TraceServices::TMonotonicTimeline::EnumerateEventsDownSampledAsync

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 718 · function

```
void TraceServices::TMonotonicTimeline::EnumerateEventsDownSampledAsync(const typename ITimeline<EventType>::EnumerateAsyncParams & EnumerateAsyncParams) const
```

AST · строки 718–808

```
721 Вызывает check((EnumerateAsyncParams.EventRangeCallback == nullptr) ^ (EnumerateAsyncParams.EventCallback == nullptr))
723 Если (EnumerateAsyncParams.IntervalEnd < EnumerateAsyncParams.IntervalStart)
725   Завершает вызов без значения
728 Объявляет — int32 DetailLevelIndex = SettingsType::DetailLevelsCount - 1;
729 Цикл — for (; DetailLevelIndex > 0; --DetailLevelIndex)
731   Если (DetailLevels[DetailLevelIndex].Resolution <= EnumerateAsyncParams.Resolution)
733     Выходит из ближайшего цикла или switch — break;
737 Объявляет — const FDetailLevel& DetailLevel = DetailLevels[DetailLevelIndex];
738 Если (DetailLevel.ScopeEntries.Num() == 0)
740   Завершает вызов без значения
745 Объявляет — uint64 FirstScopePageIndex = Algo::UpperBoundBy(DetailLevel.ScopeEntries, EnumerateAsyncParams.IntervalStart, [](const FEventScopeEntryPage& Page) { return Page.BeginTime; });
750 Если (FirstScopePageIndex > 0)
752   Операция — --FirstScopePageIndex
757 Объявляет — uint64 LastScopePageIndex = Algo::UpperBoundBy(DetailLevel.ScopeEntries, EnumerateAsyncParams.IntervalEnd, [](const FEventScopeEntryPage& Page) { return Page.BeginTime; });
763 Объявляет — TArray<TSharedRef<FAsyncTask<FEnumerateAsyncTask>>> WorkerTasks;
765 Вызывает check(LastScopePageIndex >= FirstScopePageIndex)
766 Объявляет — uint32 NumPages = FMath::Max(static_cast<uint32>(LastScopePageIndex - FirstScopePageIndex), 1u);
767 Объявляет — uint32 NumThreads = GThreadPool->GetNumThreads();
769 Если (EnumerateAsyncParams.MaxOccupancy > 0.0)
771   Записывает в NumThreads значение FMath::Max(static_cast<uint32>(NumThreads * EnumerateAsyncParams.MaxOccupancy), 1u)
774 Объявляет — uint32 NumTasks = FMath::Min(NumThreads, NumPages);
776 Объявляет — uint32 PagesPerTask = NumPages / NumTasks;
777 Объявляет — uint32 RemainingPages = NumPages % NumTasks;
779 Вызывает EnumerateAsyncParams.SetupCallback(NumTasks)
781 Цикл — for (uint32 TaskIndex = 0; TaskIndex < NumTasks; ++TaskIndex)
783   Объявляет — uint32 NrPagesToProcess = TaskIndex < RemainingPages ? PagesPerTask + 1 : PagesPerTask;
785   Объявляет — FAsyncEnumerateTaskData<EventType, SettingsType> TaskData;
786   Записывает в TaskData.TaskIndex значение TaskIndex
787   Записывает в TaskData.NumTasks значение NumTasks
788   Записывает в TaskData.StartPageIndex значение FirstScopePageIndex
789   Записывает в TaskData.EndPageIndex значение FMath::Min(LastScopePageIndex, FirstScopePageIndex + NrPagesToProcess)
790   Записывает в TaskData.StartTime значение EnumerateAsyncParams.IntervalStart
791   Записывает в TaskData.EndTime значение EnumerateAsyncParams.IntervalEnd
792   Записывает в TaskData.SortOrder значение EnumerateAsyncParams.SortOrder
793   Записывает в TaskData.DetailLevel значение &DetailLevel
794   Записывает в TaskData.EventCallback значение EnumerateAsyncParams.EventCallback
795   Записывает в TaskData.EventRangeCallback значение EnumerateAsyncParams.EventRangeCallback
797   Объявляет — TSharedRef<FAsyncTask<FEnumerateAsyncTask>> AsyncTask = MakeShared<FAsyncTask<FEnumerateAsyncTask>>(TaskData);
798   Вызывает WorkerTasks.Add(AsyncTask)
799   Вызывает AsyncTask->StartBackgroundTask()
801   Обновляет FirstScopePageIndex операцией += с NrPagesToProcess
804 Цикл — for (uint32 TaskIndex = 0; TaskIndex < NumTasks; ++TaskIndex)
806   Вызывает WorkerTasks[TaskIndex]->EnsureCompletion()
```

<a id="sym-988510"></a>

## TraceServices::TMonotonicTimeline::EnumerateEventsDownSampledAsync::__anon3dedac0d0602

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 747 · function

```
TraceServices::TMonotonicTimeline::EnumerateEventsDownSampledAsync::__anon3dedac0d0602(const FEventScopeEntryPage& Page)
```

Лямбда AST · строки 747–749

```
746 Захват лямбды — []
748 Возвращает Page.BeginTime
```

<a id="sym-988511"></a>

## TraceServices::TMonotonicTimeline::EnumerateEventsDownSampledAsync::__anon3dedac0d0702

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 759 · function

```
TraceServices::TMonotonicTimeline::EnumerateEventsDownSampledAsync::__anon3dedac0d0702(const FEventScopeEntryPage& Page)
```

Лямбда AST · строки 759–761

```
758 Захват лямбды — []
760 Возвращает Page.BeginTime
```

<a id="sym-988512"></a>

## TraceServices::TMonotonicTimeline::EnumerateEvents

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 810 · function

```
void TraceServices::TMonotonicTimeline::EnumerateEvents(double IntervalStart,double IntervalEnd,typename ITimeline<EventType>::EventCallback Callback) const
```

Передаёт управление EnumerateEventsDownSampled с аргументами IntervalStart, IntervalEnd, 0.0, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 810–813

```
812 Вызывает EnumerateEventsDownSampled(IntervalStart, IntervalEnd, 0.0, Callback)
```

<a id="sym-988513"></a>

## TraceServices::TMonotonicTimeline::EnumerateEvents

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 815 · function

```
void TraceServices::TMonotonicTimeline::EnumerateEvents(double IntervalStart,double IntervalEnd,typename ITimeline<EventType>::EventRangeCallback Callback) const
```

Передаёт управление EnumerateEventsDownSampled с аргументами IntervalStart, IntervalEnd, 0.0, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 815–818

```
817 Вызывает EnumerateEventsDownSampled(IntervalStart, IntervalEnd, 0.0, Callback)
```

<a id="sym-988514"></a>

## TraceServices::TMonotonicTimeline::EnumerateEventsBackwards

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 820 · function

```
void TraceServices::TMonotonicTimeline::EnumerateEventsBackwards(double IntervalEnd,double IntervalStart,typename ITimeline<EventType>::EventCallback Callback) const
```

Передаёт управление EnumerateEventsBackwardsDownSampled с аргументами IntervalEnd, IntervalStart, 0.0, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 820–823

```
822 Вызывает EnumerateEventsBackwardsDownSampled(IntervalEnd, IntervalStart, 0.0, Callback)
```

<a id="sym-988515"></a>

## TraceServices::TMonotonicTimeline::EnumerateEventsBackwards

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 825 · function

```
void TraceServices::TMonotonicTimeline::EnumerateEventsBackwards(double IntervalEnd,double IntervalStart,typename ITimeline<EventType>::EventRangeCallback Callback) const
```

Передаёт управление EnumerateEventsBackwardsDownSampled с аргументами IntervalEnd, IntervalStart, 0.0, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 825–828

```
827 Вызывает EnumerateEventsBackwardsDownSampled(IntervalEnd, IntervalStart, 0.0, Callback)
```

<a id="sym-988516"></a>

## TraceServices::TMonotonicTimeline::GetEventInfo

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 830 · function

```
bool TraceServices::TMonotonicTimeline::GetEventInfo(double InTime,double DeltaTime,int32 Depth,typename ITimeline<InEventType>::FTimelineEventInfo & EventInfo) const
```

AST · строки 830–1093

```
832 Если (Depth >= SettingsType::MaxDepth || Depth < 0)
834   Возвращает false
837 Объявляет — const FDetailLevel& DetailLevel = DetailLevels[0];
838 Если (DetailLevel.ScopeEntries.Num() == 0)
840   Возвращает false
843 Если (DetailLevel.InsertionState.LastTime < InTime - DeltaTime)
845   Возвращает false
850 Объявляет — uint64 FirstScopePageIndex = Algo::UpperBoundBy(DetailLevel.ScopeEntries, InTime, [](const FEventScopeEntryPage& Page) { return Page.BeginTime; });
855 Если (FirstScopePageIndex > 0)
857   Операция — --FirstScopePageIndex
860 Объявляет — auto ScopeEntryIterator = DetailLevel.ScopeEntries.GetIteratorFromPage(FirstScopePageIndex);
862 Объявляет — FEventStackEntry OutScopeEntry;
863 Объявляет — bool bIsFound = FindEventUsingPageInitialStack(ScopeEntryIterator, InTime, DeltaTime, Depth, DetailLevel, OutScopeEntry);
864 Если (bIsFound)
866   Записывает в EventInfo.StartTime значение DetailLevel.GetScopeEntryTime(OutScopeEntry.EnterScopeIndex)
867   Записывает в EventInfo.ExclTime значение OutScopeEntry.ExclTime
868   Записывает в EventInfo.EndTime значение OutScopeEntry.EndTime
869   Записывает в EventInfo.Event значение DetailLevel.GetEvent(OutScopeEntry.EventIndex)
871   Если (EventInfo.EndTime < 0.0)
874     Записывает в EventInfo.EndTime значение DetailLevel.InsertionState.LastTime
877   Возвращает true
880 Объявляет — const FEventScopeEntryPage* ScopePage = ScopeEntryIterator.GetCurrentPage();
881 Объявляет — double IntervalStart = FMath::Max(InTime - DeltaTime, 0.0);
883 Цикл с условием — while (ScopePage->BeginTime > IntervalStart && FirstScopePageIndex > 0)
885   Операция — --FirstScopePageIndex
886   Записывает в ScopeEntryIterator значение DetailLevel.ScopeEntries.GetIteratorFromPage(FirstScopePageIndex)
887   Записывает в ScopePage значение DetailLevel.ScopeEntries.GetPage(FirstScopePageIndex)
890 Объявляет — auto EventsIterator = DetailLevel.Events.GetIteratorFromItem(ScopePage->BeginEventIndex);
891 Объявляет — FEventInfoStackEntry EventStack[SettingsType::MaxDepth];
893 Объявляет — int32 CurrentStackDepth = ScopePage->InitialStackCount;
894 Цикл — for (int32 InitialStackIndex = 0; InitialStackIndex < CurrentStackDepth; ++InitialStackIndex)
896   Записывает в EventStack[InitialStackIndex] значение FEventInfoStackEntry(ScopePage->InitialStack[InitialStackIndex], DetailLevel)
899 Объявляет — const FEventScopeEntry* ScopeEntry = ScopeEntryIterator.GetCurrentItem();
900 Объявляет — const EventType* Event = EventsIterator.GetCurrentItem();
901 Объявляет — double LastTime = 0.0;
902 Объявляет — auto LastTimeIterator = ScopeEntryIterator;
903 Если (LastTimeIterator.PrevItem())
905   Записывает в LastTime значение abs(LastTimeIterator.GetCurrentItem()->Time)
909 Цикл с условием — while (ScopeEntry && FMath::Abs(ScopeEntry->Time) <= IntervalStart)
911   Если (ScopeEntry->Time < 0.0)
913     Вызывает check(CurrentStackDepth < SettingsType::MaxDepth)
914     Объявляет — FEventInfoStackEntry& StackEntry = EventStack[CurrentStackDepth++];
915     Записывает в StackEntry.Event значение *Event
916     Записывает в StackEntry.StartTime значение -ScopeEntry->Time
917     Записывает в StackEntry.ExclTime значение 0.0
919     Если (CurrentStackDepth > 1)
921       Объявляет — FEventInfoStackEntry& ParentStackEntry = EventStack[CurrentStackDepth - 2];
922       Обновляет ParentStackEntry.ExclTime операцией += с StackEntry.StartTime - LastTime
925     Записывает в Event значение EventsIterator.NextItem()
926     Записывает в LastTime значение -ScopeEntry->Time
928   Иначе
930     Вызывает check(CurrentStackDepth > 0)
931     Операция — --CurrentStackDepth
933     Если (CurrentStackDepth == Depth)
935       Объявляет — FEventInfoStackEntry& StackEntry = EventStack[CurrentStackDepth];
936       Обновляет StackEntry.ExclTime операцией += с ScopeEntry->Time - LastTime
939     Записывает в LastTime значение ScopeEntry->Time
942   Записывает в ScopeEntry значение ScopeEntryIterator.NextItem()
946 Объявляет — FFindBestMatchEventInParams InParams;
947 Записывает в InParams.IterationState.ScopeIterator значение ScopeEntryIterator
948 Записывает в InParams.IterationState.EventsIterator значение EventsIterator
949 Записывает в InParams.IterationState.EventStack значение EventStack
950 Записывает в InParams.IterationState.StackDepth значение CurrentStackDepth
951 Записывает в InParams.IterationState.LastIterationTime значение LastTime
953 Записывает в InParams.TargetExactTime значение InTime
954 Записывает в InParams.TargetEndTime значение InTime + DeltaTime
955 Записывает в InParams.TargetDepth значение Depth
957 Объявляет — FFindBestMatchEventOutParams OutParams;
959 Объявляет — bool bMatchFound = FindBestMatchEvent(InParams, OutParams);
960 Если (!bMatchFound)
962   Возвращает false
965 Объявляет — bool bMatchEventStartsInsidePage = true;
966 Если (ScopePage->InitialStackCount > Depth)
968   Объявляет — double StartTime = DetailLevel.GetScopeEntryTime(ScopePage->InitialStack[Depth].EnterScopeIndex);
969   Если (StartTime == OutParams.EventInfo.StartTime)
971     Записывает в bMatchEventStartsInsidePage значение false
976 Если (OutParams.bHasEndTime && bMatchEventStartsInsidePage)
978   Записывает в EventInfo.StartTime значение OutParams.EventInfo.StartTime
979   Записывает в EventInfo.EndTime значение OutParams.EndTime
980   Записывает в EventInfo.ExclTime значение OutParams.EventInfo.ExclTime
981   Записывает в EventInfo.Event значение OutParams.EventInfo.Event
983   Если (EventInfo.EndTime < 0.0)
986     Записывает в EventInfo.EndTime значение DetailLevel.InsertionState.LastTime
989   Возвращает true
993 Записывает в ScopeEntryIterator значение OutParams.IterationState.ScopeIterator
994 Записывает в EventsIterator значение OutParams.IterationState.EventsIterator
995 Записывает в CurrentStackDepth значение OutParams.IterationState.StackDepth
996 Записывает в LastTime значение OutParams.IterationState.LastIterationTime
998 Объявляет — FEventInfoStackEntry TargetEntry = OutParams.EventInfo;
1000 Объявляет — auto ScopeEntryIteratorAtEvent = ScopeEntryIterator;
1003 Записывает в ScopeEntryIterator значение DetailLevel.ScopeEntries.GetIteratorFromPage(FirstScopePageIndex)
1004 Объявляет — auto EventLastPageIterator = ScopeEntryIterator;
1006 Цикл с условием — while (const FEventScopeEntryPage* CurrentScopePage = ScopeEntryIterator.NextPage())
1008   Если (CurrentScopePage->InitialStackCount <= Depth)
1010     Выходит из ближайшего цикла или switch — break;
1013   Объявляет — double StartTime = DetailLevel.GetScopeEntryTime(CurrentScopePage->InitialStack[Depth].EnterScopeIndex);
1014   Если (StartTime != TargetEntry.StartTime)
1016     Выходит из ближайшего цикла или switch — break;
1019   Записывает в EventLastPageIterator значение ScopeEntryIterator
1022 Если (EventLastPageIterator.GetCurrentPageIndex() != FirstScopePageIndex || !bMatchEventStartsInsidePage)
1025   Записывает в ScopeEntryIterator значение EventLastPageIterator
1026   Записывает в ScopePage значение ScopeEntryIterator.GetCurrentPage()
1028   Вызывает check(ScopePage->InitialStackCount > Depth)
1029   Объявляет — FEventStackEntry& TargetStackEntry = ScopePage->InitialStack[Depth];
1030   Записывает в EventInfo.StartTime значение DetailLevel.GetScopeEntryTime(TargetStackEntry.EnterScopeIndex)
1031   Записывает в EventInfo.EndTime значение TargetStackEntry.EndTime
1032   Записывает в EventInfo.ExclTime значение TargetStackEntry.ExclTime
1033   Записывает в EventInfo.Event значение DetailLevel.GetEvent(TargetStackEntry.EventIndex)
1035   Если (EventInfo.EndTime < 0.0)
1038     Записывает в EventInfo.EndTime значение DetailLevel.InsertionState.LastTime
1041   Возвращает true
1043 Иначе
1046   Записывает в ScopeEntryIterator значение ScopeEntryIteratorAtEvent
1047   Записывает в ScopeEntry значение ScopeEntryIterator.GetCurrentItem()
1050 Цикл с условием — while (ScopeEntry && Depth < CurrentStackDepth)
1052   Если (ScopeEntry->Time < 0.0)
1054     Вызывает check(CurrentStackDepth < SettingsType::MaxDepth)
1055     Объявляет — FEventInfoStackEntry& StackEntry = EventStack[CurrentStackDepth++];
1056     Записывает в StackEntry.Event значение *Event
1057     Записывает в StackEntry.StartTime значение -ScopeEntry->Time
1061     Объявляет — FEventInfoStackEntry& ParentStackEntry = EventStack[CurrentStackDepth - 2];
1062     Обновляет ParentStackEntry.ExclTime операцией += с StackEntry.StartTime - LastTime
1065     Записывает в Event значение EventsIterator.NextItem()
1066     Записывает в LastTime значение -ScopeEntry->Time
1068   Иначе
1070     Вызывает check(CurrentStackDepth > 0)
1071     Операция — --CurrentStackDepth
1073     Если (CurrentStackDepth == Depth)
1075       Объявляет — FEventInfoStackEntry& StackEntry = EventStack[CurrentStackDepth];
1076       Обновляет StackEntry.ExclTime операцией += с ScopeEntry->Time - LastTime
1079     Записывает в LastTime значение ScopeEntry->Time
1082   Записывает в ScopeEntry значение ScopeEntryIterator.NextItem()
1085 Записывает в TargetEntry значение EventStack[Depth]
1087 Записывает в EventInfo.StartTime значение TargetEntry.StartTime
1088 Записывает в EventInfo.EndTime значение LastTime
1089 Записывает в EventInfo.ExclTime значение TargetEntry.ExclTime
1090 Записывает в EventInfo.Event значение TargetEntry.Event
1092 Возвращает true
```

<a id="sym-988517"></a>

## TraceServices::TMonotonicTimeline::GetEventInfo::__anon3dedac0d0802

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 852 · function

```
TraceServices::TMonotonicTimeline::GetEventInfo::__anon3dedac0d0802(const FEventScopeEntryPage& Page)
```

Лямбда AST · строки 852–854

```
851 Захват лямбды — []
853 Возвращает Page.BeginTime
```

<a id="sym-988518"></a>

## TraceServices::TMonotonicTimeline::GetDepthAt

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 1095 · function

```
int32 TraceServices::TMonotonicTimeline::GetDepthAt(double Time) const
```

AST · строки 1095–1141

```
1097 Объявляет — const FDetailLevel& DetailLevel = DetailLevels[0];
1098 Если (DetailLevel.ScopeEntries.Num() == 0)
1100   Возвращает 0
1105 Объявляет — uint64 FirstScopePageIndex = Algo::UpperBoundBy(DetailLevel.ScopeEntries, Time, [](const FEventScopeEntryPage& Page) { return Page.BeginTime; });
1110 Если (FirstScopePageIndex > 0)
1112   Операция — --FirstScopePageIndex
1115 Иначе
1117   Возвращает 0
1119 Объявляет — const FEventScopeEntryPage* ScopePage = DetailLevel.ScopeEntries.GetPage(FirstScopePageIndex);
1120 Вызывает check(ScopePage->BeginTime <= Time)
1122 Объявляет — int32 CurrentStackDepth = ScopePage->InitialStackCount;
1124 Объявляет — auto ScopeEntryIterator = DetailLevel.ScopeEntries.GetIteratorFromPage(FirstScopePageIndex);
1125 Объявляет — const FEventScopeEntry* ScopeEntry = ScopeEntryIterator.GetCurrentItem();
1126 Цикл с условием — while (ScopeEntry && FMath::Abs(ScopeEntry->Time) < Time)
1128   Если (ScopeEntry->Time < 0.0)
1130     Операция — CurrentStackDepth++
1132   Иначе
1134     Вызывает check(CurrentStackDepth > 0)
1135     Операция — --CurrentStackDepth
1137   Записывает в ScopeEntry значение ScopeEntryIterator.NextItem()
1140 Возвращает CurrentStackDepth
```

<a id="sym-988519"></a>

## TraceServices::TMonotonicTimeline::GetDepthAt::__anon3dedac0d0902

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 1107 · function

```
TraceServices::TMonotonicTimeline::GetDepthAt::__anon3dedac0d0902(const FEventScopeEntryPage& Page)
```

Лямбда AST · строки 1107–1109

```
1106 Захват лямбды — []
1108 Возвращает Page.BeginTime
```

<a id="sym-988520"></a>

## TraceServices::TMonotonicTimeline::UpdateDominatingEvent

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 1172 · function

```
void TraceServices::TMonotonicTimeline::UpdateDominatingEvent(FDetailLevel & DetailLevel,int32 Depth,double CurrentTime)
```

AST · строки 1172–1191

```
1174 Объявляет — FDetailLevelDepthState& Lod0DepthState = DetailLevels[0].InsertionState.DepthStates[Depth];
1175 Объявляет — double Lod0EventDuration = CurrentTime - Lod0DepthState.EnterTime;
1176 Объявляет — FDetailLevelDepthState& CurrentDepthState = DetailLevel.InsertionState.DepthStates[Depth];
1177 Если (Lod0EventDuration > CurrentDepthState.DominatingEventDuration)
1179   Вызывает check(CurrentDepthState.PendingScopeEnterIndex >= 0)
1180   Вызывает check(CurrentDepthState.PendingEventIndex >= 0)
1182   Записывает в CurrentDepthState.DominatingEvent значение Lod0DepthState.DominatingEvent
1183   Записывает в CurrentDepthState.DominatingEventStartTime значение Lod0DepthState.EnterTime
1184   Записывает в CurrentDepthState.DominatingEventEndTime значение CurrentTime
1185   Записывает в CurrentDepthState.DominatingEventDuration значение Lod0EventDuration
1187   Вызывает DetailLevel.SetEvent(CurrentDepthState.PendingEventIndex, CurrentDepthState.DominatingEvent)
```

<a id="sym-988521"></a>

## TraceServices::TMonotonicTimeline::AddScopeEntry

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 1193 · function

```
void TraceServices::TMonotonicTimeline::AddScopeEntry(FDetailLevel & DetailLevel,double Time,bool IsEnter)
```

AST · строки 1193–1287

```
1195 Объявляет — FDetailLevelInsertionState<EventType, SettingsType>& InsertionState = DetailLevel.InsertionState;
1196 Вызывает checkf(Time >= InsertionState.LastTime, TEXT("Time=%.9f LastTime=%.9f"), Time, InsertionState.LastTime)
1198 Объявляет — uint64 EventIndex = DetailLevel.Events.Num();
1199 Объявляет — uint64 ScopeIndex = DetailLevel.ScopeEntries.Num();
1201 Объявляет — FEventScopeEntry& ScopeEntry = DetailLevel.ScopeEntries.PushBack();
1202 Записывает в ScopeEntry.Time значение IsEnter ? -Time : Time
1203 Объявляет — FEventScopeEntryPage* LastPage = DetailLevel.ScopeEntries.GetLastPage();
1204 Объявляет — uint64 LastPageIndex = DetailLevel.ScopeEntries.NumPages() - 1;
1205 Если (LastPageIndex != InsertionState.CurrentScopeEntryPageIndex)
1208   Если (InsertionState.CurrentScopeEntryPageIndex != (uint64) -1)
1210     Вызывает check(InsertionState.CurrentDepth <= SettingsType::MaxDepth)
1212     Объявляет — FEventScopeEntryPage* CurrentScopeEntryPage = DetailLevel.ScopeEntries.GetPage(InsertionState.CurrentScopeEntryPageIndex);
1213     Объявляет — const int32 MaxEntryIndex = FMath::Min(CurrentScopeEntryPage->InitialStackCount, InsertionState.CurrentDepth);
1217     Цикл — for (int32 EntryIndex = 0; EntryIndex < MaxEntryIndex; ++EntryIndex)
1219       Объявляет — FEventStackEntry& InsertionStateStackEntry = InsertionState.EventStack[EntryIndex];
1220       Объявляет — FEventStackEntry& PreviousPageStackEntry = CurrentScopeEntryPage->InitialStack[EntryIndex];
1222       Если (InsertionStateStackEntry.EnterScopeIndex == PreviousPageStackEntry.EnterScopeIndex && InsertionStateStackEntry.EventIndex == PreviousPageStackEntry.EventIndex)
1225         Записывает в PreviousPageStackEntry.ExclTime значение InsertionStateStackEntry.ExclTime
1227       Иначе
1229         Выходит из ближайшего цикла или switch — break;
1234   Записывает в InsertionState.CurrentScopeEntryPageIndex значение LastPageIndex
1235   Записывает в LastPage->BeginTime значение Time
1236   Записывает в LastPage->BeginEventIndex значение DetailLevel.Events.Num()
1237   Записывает в LastPage->EndEventIndex значение LastPage->BeginEventIndex
1238   Записывает в LastPage->InitialStackCount значение InsertionState.CurrentDepth
1239   Если (LastPage->InitialStackCount)
1241     Записывает в LastPage->InitialStack значение reinterpret_cast<FEventStackEntry*>(Allocator.Allocate(LastPage->InitialStackCount * sizeof(FEventStackEntry)))
1242     Вызывает memcpy(LastPage->InitialStack, InsertionState.EventStack, LastPage->InitialStackCount * sizeof(FEventStackEntry))
1245 Записывает в LastPage->EndTime значение Time
1247 Если (IsEnter)
1249   Вызывает check(InsertionState.CurrentDepth < SettingsType::MaxDepth)
1250   Объявляет — FEventStackEntry& StackEntry = InsertionState.EventStack[InsertionState.CurrentDepth++];
1251   Записывает в StackEntry.EventIndex значение EventIndex
1252   Записывает в StackEntry.EnterScopeIndex значение ScopeIndex
1253   Записывает в StackEntry.ExclTime значение 0.0
1254   Записывает в StackEntry.EndTime значение -1.0
1256   Если (InsertionState.CurrentDepth > 1)
1258     Объявляет — FEventStackEntry& ParentStackEntry = InsertionState.EventStack[InsertionState.CurrentDepth - 2];
1259     Обновляет ParentStackEntry.ExclTime операцией += с Time - InsertionState.LastTime
1262 Иначе
1264   Вызывает check(InsertionState.CurrentDepth > 0)
1265   Операция — --InsertionState.CurrentDepth
1267   Объявляет — FEventStackEntry& StackEntry = InsertionState.EventStack[InsertionState.CurrentDepth];
1268   Обновляет StackEntry.ExclTime операцией += с Time - InsertionState.LastTime
1270   Объявляет — FEventScopeEntryPage* CurrentScopeEntryPage = DetailLevel.ScopeEntries.GetPage(InsertionState.CurrentScopeEntryPageIndex);
1271   Если (InsertionState.CurrentDepth < CurrentScopeEntryPage->InitialStackCount)
1273     Объявляет — FEventStackEntry& PreviousPageStackEntry = CurrentScopeEntryPage->InitialStack[InsertionState.CurrentDepth];
1275     Если (StackEntry.EnterScopeIndex == PreviousPageStackEntry.EnterScopeIndex && StackEntry.EventIndex == PreviousPageStackEntry.EventIndex)
1278       Записывает в PreviousPageStackEntry.ExclTime значение StackEntry.ExclTime
1279       Записывает в PreviousPageStackEntry.EndTime значение Time
1284 Записывает в InsertionState.LastTime значение Time
```

<a id="sym-988522"></a>

## TraceServices::TMonotonicTimeline::AddEvent

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 1289 · function

```
void TraceServices::TMonotonicTimeline::AddEvent(FDetailLevel & DetailLevel,const EventType & Event)
```

AST · строки 1289–1296

```
1291 Объявляет — FEventScopeEntryPage* CurrentScopeEntryPage = DetailLevel.ScopeEntries.GetPage(DetailLevel.InsertionState.CurrentScopeEntryPageIndex);
1292 Операция — ++CurrentScopeEntryPage->EndEventIndex
1293 Записывает в DetailLevel.Events.PushBack() значение Event
```

<a id="sym-988523"></a>

## TraceServices::TMonotonicTimeline::FindEventUsingPageInitialStack

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 1298 · function

```
bool TraceServices::TMonotonicTimeline::FindEventUsingPageInitialStack(typename TPagedArray<FEventScopeEntry,FEventScopeEntryPage>::TIterator ScopeEntryIterator,double Time,double DeltaTime,int32 Depth,const FDetailLevel & DetailLevel,FEventStackEntry & OutPageStackEntry) const
```

AST · строки 1298–1351

```
1305 Объявляет — const FEventScopeEntryPage* CurrentScopePage = ScopeEntryIterator.GetCurrentPage();
1306 Объявляет — bool bIsInCurrentPageInitStack = false;
1308 Если (CurrentScopePage->InitialStackCount > Depth)
1310   Объявляет — FEventStackEntry& CurrentPageStackEntry = CurrentScopePage->InitialStack[Depth];
1311   Если (CurrentPageStackEntry.EndTime < 0.0 || CurrentPageStackEntry.EndTime > Time)
1313     Записывает в bIsInCurrentPageInitStack значение true
1317 Если (!bIsInCurrentPageInitStack)
1319   Объявляет — const FEventScopeEntryPage* NextScopePage = ScopeEntryIterator.NextPage();
1320   Если (NextScopePage != nullptr && NextScopePage->InitialStackCount > Depth)
1323     Объявляет — FEventStackEntry& NextPageStackEntry = NextScopePage->InitialStack[Depth];
1324     Объявляет — double StartTime = DetailLevel.GetScopeEntryTime(NextPageStackEntry.EnterScopeIndex);
1325     Если (StartTime < Time)
1327       Записывает в CurrentScopePage значение NextScopePage
1328       Записывает в bIsInCurrentPageInitStack значение true
1333 Если (!bIsInCurrentPageInitStack)
1335   Возвращает false
1338 Цикл с условием — while (CurrentScopePage->InitialStack[Depth].EndTime < 0.0)
1340   Объявляет — const FEventScopeEntryPage* NextScopePage = ScopeEntryIterator.NextPage();
1341   Если (NextScopePage == nullptr)
1343     Выходит из ближайшего цикла или switch — break;
1345   Записывает в CurrentScopePage значение NextScopePage
1348 Записывает в OutPageStackEntry значение CurrentScopePage->InitialStack[Depth]
1350 Возвращает true
```

<a id="sym-988524"></a>

## TraceServices::TMonotonicTimeline::FindBestMatchEvent

Source/Developer/TraceServices/Public/Model/MonotonicTimeline.h, строка 1353 · function

```
bool TraceServices::TMonotonicTimeline::FindBestMatchEvent(const FFindBestMatchEventInParams & InParams,FFindBestMatchEventOutParams & OutParams) const
```

AST · строки 1353–1490

```
1355 Объявляет — FIterationState IterationState = InParams.IterationState;
1356 Объявляет — const FEventScopeEntry* ScopeEntry = IterationState.ScopeIterator.GetCurrentItem();
1357 Объявляет — const EventType* Event = IterationState.EventsIterator.GetCurrentItem();
1359 Объявляет — FEventInfoStackEntry BestMatchEntry;
1360 Объявляет — double BestMatchEndTime = 0.0;
1361 Объявляет — bool bHasEndEvent = false;
1365 Цикл с условием — while (ScopeEntry && FMath::Abs(ScopeEntry->Time) <= InParams.TargetExactTime)
1367   Если (ScopeEntry->Time < 0.0)
1369     Вызывает check(IterationState.StackDepth < SettingsType::MaxDepth)
1370     Объявляет — FEventInfoStackEntry& StackEntry = IterationState.EventStack[IterationState.StackDepth++];
1371     Записывает в StackEntry.Event значение *Event
1372     Записывает в StackEntry.StartTime значение -ScopeEntry->Time
1373     Записывает в StackEntry.ExclTime значение 0.0
1375     Если (IterationState.StackDepth > 1)
1377       Объявляет — FEventInfoStackEntry& ParentStackEntry = IterationState.EventStack[IterationState.StackDepth - 2];
1378       Обновляет ParentStackEntry.ExclTime операцией += с StackEntry.StartTime - IterationState.LastIterationTime
1381     Записывает в Event значение IterationState.EventsIterator.NextItem()
1382     Записывает в IterationState.LastIterationTime значение -ScopeEntry->Time
1384   Иначе
1386     Вызывает check(IterationState.StackDepth > 0)
1387     Операция — --IterationState.StackDepth
1389     Если (IterationState.StackDepth == InParams.TargetDepth)
1391       Объявляет — FEventInfoStackEntry& StackEntry = IterationState.EventStack[IterationState.StackDepth];
1392       Обновляет StackEntry.ExclTime операцией += с ScopeEntry->Time - IterationState.LastIterationTime
1393       Записывает в BestMatchEndTime значение ScopeEntry->Time
1394       Записывает в BestMatchEntry значение StackEntry
1395       Записывает в bHasEndEvent значение true
1398     Записывает в IterationState.LastIterationTime значение ScopeEntry->Time
1401   Записывает в ScopeEntry значение IterationState.ScopeIterator.NextItem()
1408 Если (IterationState.StackDepth > InParams.TargetDepth)
1410   Записывает в OutParams.EventInfo значение IterationState.EventStack[InParams.TargetDepth]
1411   Записывает в OutParams.bHasEndTime значение false
1412   Записывает в OutParams.IterationState значение IterationState
1414   Возвращает true
1419 Объявляет — bool bHasStartEvent = false;
1420 Цикл с условием — while (ScopeEntry && FMath::Abs(ScopeEntry->Time) <= InParams.TargetEndTime)
1422   Если (ScopeEntry->Time < 0.0)
1424     Вызывает check(IterationState.StackDepth < SettingsType::MaxDepth)
1425     Объявляет — FEventInfoStackEntry& StackEntry = IterationState.EventStack[IterationState.StackDepth++];
1426     Записывает в StackEntry.Event значение *Event
1427     Записывает в StackEntry.StartTime значение -ScopeEntry->Time
1428     Записывает в StackEntry.ExclTime значение 0.0
1430     Если (IterationState.StackDepth > 1)
1432       Объявляет — FEventInfoStackEntry& ParentStackEntry = IterationState.EventStack[IterationState.StackDepth - 2];
1433       Обновляет ParentStackEntry.ExclTime операцией += с StackEntry.StartTime - IterationState.LastIterationTime
1436     Записывает в Event значение IterationState.EventsIterator.NextItem()
1437     Записывает в IterationState.LastIterationTime значение -ScopeEntry->Time
1439     Если (IterationState.StackDepth == InParams.TargetDepth + 1)
1441       Записывает в bHasStartEvent значение true
1442       Записывает в ScopeEntry значение IterationState.ScopeIterator.NextItem()
1443       Выходит из ближайшего цикла или switch — break;
1446   Иначе
1448     Вызывает check(IterationState.StackDepth > 0)
1449     Операция — --IterationState.StackDepth
1451     Если (IterationState.StackDepth == InParams.TargetDepth)
1453       Объявляет — FEventInfoStackEntry& StackEntry = IterationState.EventStack[IterationState.StackDepth];
1454       Обновляет StackEntry.ExclTime операцией += с ScopeEntry->Time - IterationState.LastIterationTime
1457     Записывает в IterationState.LastIterationTime значение ScopeEntry->Time
1460   Записывает в ScopeEntry значение IterationState.ScopeIterator.NextItem()
1463 Если (bHasStartEvent == false && bHasEndEvent == false)
1465   Возвращает false
1469 Если (bHasStartEvent)
1471   Объявляет — double EndTimeDelta = InParams.TargetExactTime - BestMatchEndTime;
1472   Объявляет — double StartTimeDelta = IterationState.LastIterationTime - InParams.TargetExactTime;
1473   Если (!bHasEndEvent || StartTimeDelta < EndTimeDelta)
1476     Записывает в bHasEndEvent значение false
1477     Записывает в BestMatchEntry значение IterationState.EventStack[InParams.TargetDepth]
1481 Записывает в OutParams.EventInfo значение BestMatchEntry
1482 Записывает в OutParams.bHasEndTime значение bHasEndEvent
1483 Если (bHasEndEvent)
1485   Записывает в OutParams.EndTime значение BestMatchEndTime
1488 Записывает в OutParams.IterationState значение IterationState
1489 Возвращает true
```

<a id="sym-988525"></a>

## TraceServices::FDetailLevel::FDetailLevel

Source/Developer/TraceServices/Public/Model/MonotonicTimelineData.h, строка 64 · function

```
TraceServices::FDetailLevel::FDetailLevel(ILinearAllocator & Allocator,double InResolution)
```

AST · строки 64–70

```
65 Инициализирует — : Resolution(InResolution) , ScopeEntries(Allocator, SettingsType::ScopeEntriesPageSize) , Events(Allocator, SettingsType::EventsPageSize)
68 Пустое тело функции.
```

<a id="sym-988526"></a>

## TraceServices::FDetailLevel::GetScopeEntryTime

Source/Developer/TraceServices/Public/Model/MonotonicTimelineData.h, строка 72 · function

```
double TraceServices::FDetailLevel::GetScopeEntryTime(uint64 Index) const
```

AST · строки 72–76

```
74 Объявляет — const FEventScopeEntry& ScopeEntry = ScopeEntries[Index];
75 Возвращает ScopeEntry.Time < 0 ? -ScopeEntry.Time : ScopeEntry.Time
```

<a id="sym-988527"></a>

## TraceServices::FDetailLevel::SetEvent

Source/Developer/TraceServices/Public/Model/MonotonicTimelineData.h, строка 78 · function

```
void TraceServices::FDetailLevel::SetEvent(uint64 Index,const EventType & Event)
```

AST · строки 78–81

```
80 Записывает в Events[Index] значение Event
```

<a id="sym-988528"></a>

## TraceServices::FDetailLevel::GetEvent

Source/Developer/TraceServices/Public/Model/MonotonicTimelineData.h, строка 83 · function

```
EventType TraceServices::FDetailLevel::GetEvent(uint64 Index) const
```

Возвращает результат индексирования Events значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Events.

AST · строки 83–86

```
85 Возвращает Events[Index]
```

<a id="sym-988529"></a>

## TraceServices::FEventInfoStackEntry::FEventInfoStackEntry

Source/Developer/TraceServices/Public/Model/MonotonicTimelineData.h, строка 98 · prototype

```
TraceServices::FEventInfoStackEntry::FEventInfoStackEntry()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988530"></a>

## TraceServices::FEventInfoStackEntry::FEventInfoStackEntry

Source/Developer/TraceServices/Public/Model/MonotonicTimelineData.h, строка 99 · function

```
TraceServices::FEventInfoStackEntry::FEventInfoStackEntry(const FEventStackEntry & EventStackEntry,const FDetailLevel<EventType,SettingsType> & DetailLevel)
```

AST · строки 99–104

```
101 Записывает в StartTime значение DetailLevel.GetScopeEntryTime(EventStackEntry.EnterScopeIndex)
102 Записывает в Event значение DetailLevel.GetEvent(EventStackEntry.EventIndex)
103 Записывает в ExclTime значение EventStackEntry.ExclTime
```

<a id="sym-988531"></a>

## TraceServices::TPointTimeline::TPointTimeline

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 26 · function

```
TraceServices::TPointTimeline::TPointTimeline(ILinearAllocator & Allocator)
```

AST · строки 26–29

```
27 Инициализирует — : Events(Allocator, SettingsType::EventsPerPage)
28 Пустое тело функции.
```

<a id="sym-988532"></a>

## TraceServices::TPointTimeline::~TPointTimeline

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 31 · prototype

```
TraceServices::TPointTimeline::~TPointTimeline()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988533"></a>

## TraceServices::TPointTimeline::GetModCount

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 32 · function

```
uint64 TraceServices::TPointTimeline::GetModCount() const
```

AST · строки 32–32

```
32 Возвращает ModCount
```

<a id="sym-988534"></a>

## TraceServices::TPointTimeline::GetEventCount

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 33 · function

```
uint64 TraceServices::TPointTimeline::GetEventCount() const
```

Возвращает результат Events.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает Events.Num()
```

<a id="sym-988535"></a>

## TraceServices::TPointTimeline::GetEvent

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 34 · function

```
const EventType & TraceServices::TPointTimeline::GetEvent(uint64 InIndex) const
```

Границы Ctags · строки 34–34

```
34 Возвращает Events[InIndex].Event
```

<a id="sym-988536"></a>

## TraceServices::TPointTimeline::GetStartTime

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 35 · function

```
double TraceServices::TPointTimeline::GetStartTime() const
```

AST · строки 35–35

```
35 Возвращает Events.Num() > 0 ? Events[0].Time : 0.0
```

<a id="sym-988537"></a>

## TraceServices::TPointTimeline::GetEndTime

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 36 · function

```
double TraceServices::TPointTimeline::GetEndTime() const
```

AST · строки 36–36

```
36 Возвращает Events.Num() > 0 ? Events[Events.Num() - 1].Time : 0.0
```

<a id="sym-988538"></a>

## TraceServices::TPointTimeline::EnumerateEventsDownSampled

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 37 · function

```
void TraceServices::TPointTimeline::EnumerateEventsDownSampled(double IntervalStart,double IntervalEnd,double Resolution,typename ITimeline<EventType>::EventCallback Callback) const
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает check(false)
```

<a id="sym-988539"></a>

## TraceServices::TPointTimeline::EnumerateEventsDownSampled

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 38 · function

```
void TraceServices::TPointTimeline::EnumerateEventsDownSampled(double IntervalStart,double IntervalEnd,double Resolution,typename ITimeline<EventType>::EventRangeCallback Callback) const
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает check(false)
```

<a id="sym-988540"></a>

## TraceServices::TPointTimeline::EnumerateEvents

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 39 · function

```
void TraceServices::TPointTimeline::EnumerateEvents(double IntervalStart,double IntervalEnd,typename ITimeline<EventType>::EventCallback Callback) const
```

AST · строки 39–47

```
41 Вызывает EnumerateEvents(IntervalStart, IntervalEnd, [&Callback](double InStartTime, double InEndTime, uint32 InDepth, const EventType& InEvent) { Callback(true, InStartTime, InEvent); Callback(false, InEndTime, InEvent); return EEventEnumerate::Continue; })
```

<a id="sym-988541"></a>

## TraceServices::TPointTimeline::EnumerateEvents::__anon8e286dc10202

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 42 · function

```
TraceServices::TPointTimeline::EnumerateEvents::__anon8e286dc10202(double InStartTime, double InEndTime, uint32 InDepth, const EventType& InEvent)
```

Лямбда AST · строки 42–46

```
41 Захват лямбды — [&Callback]
43 Вызывает Callback(true, InStartTime, InEvent)
44 Вызывает Callback(false, InEndTime, InEvent)
45 Возвращает EEventEnumerate::Continue
```

<a id="sym-988542"></a>

## TraceServices::TPointTimeline::EnumerateEvents

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 49 · function

```
void TraceServices::TPointTimeline::EnumerateEvents(double IntervalStart,double IntervalEnd,typename ITimeline<EventType>::EventRangeCallback Callback) const
```

AST · строки 49–98

```
51 Объявляет — bool bIntersected = false;
52 Объявляет — auto EventIterator = Events.GetIteratorFromPage(0);
53 Объявляет — const FEventInternal* Event = EventIterator.GetCurrentItem();
54 Объявляет — const FEventInternal* PreviousEvent = Event;
55 Цикл с условием — while (Event)
57   Объявляет — const FEventPage* Page = EventIterator.GetCurrentPage();
58   Если (Page->EndTime < IntervalStart || IntervalEnd < Page->BeginTime)
60     Если (!EventIterator.NextPage())
62       Завершает вызов без значения
65     Записывает в PreviousEvent значение Event
66     Записывает в Event значение EventIterator.GetCurrentItem()
68   Иначе
70     Если (!(Event->Time < IntervalStart || IntervalEnd < Event->Time))
72       Если (!bIntersected && bEnumerateOutsideRange && PreviousEvent != Event)
74         Если (Callback(PreviousEvent->Time, PreviousEvent->Time, 0, PreviousEvent->Event) == EEventEnumerate::Stop)
76           Завершает вызов без значения
80       Если (Callback(Event->Time, Event->Time, 0, Event->Event) == EEventEnumerate::Stop)
82         Завершает вызов без значения
84       Записывает в bIntersected значение true
86     Иначе
86       Если (bEnumerateOutsideRange && bIntersected)
88         Если (Callback(Event->Time, Event->Time, 0, Event->Event) == EEventEnumerate::Stop)
90           Завершает вызов без значения
94     Записывает в PreviousEvent значение Event
95     Записывает в Event значение EventIterator.NextItem()
```

<a id="sym-988543"></a>

## TraceServices::TPointTimeline::AppendEvent

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 100 · function

```
uint64 TraceServices::TPointTimeline::AppendEvent(double Time,const EventType & Event)
```

Возвращает результат EmplaceEvent с аргументами Time, Event. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает EmplaceEvent(Time, Event)
```

<a id="sym-988544"></a>

## TraceServices::TPointTimeline::EmplaceEvent

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 106 · function

```
uint64 TraceServices::TPointTimeline::EmplaceEvent(double Time,ArgsType &&...Args)
```

AST · строки 106–130

```
108 Объявляет — uint64 Index = Events.Num();
109 Вызывает Events.EmplaceBack(Time, Forward<ArgsType>(Args)...)
111 Объявляет — FEventPage* LastPage = Events.GetLastPage();
112 Если (LastPage != CurrentPage)
114   Записывает в CurrentPage значение LastPage
115   Записывает в LastPage->BeginTime значение Time
116   Записывает в LastPage->EndTime значение Time
117   Записывает в LastPage->BeginEventIndex значение Index
119 Иначе
121   Записывает в LastPage->BeginTime значение FMath::Min(LastPage->BeginTime, Time)
122   Записывает в LastPage->EndTime значение FMath::Max(LastPage->EndTime, Time)
125 Записывает в LastPage->EndEventIndex значение Index + 1
127 Операция — ++ModCount
129 Возвращает Index
```

<a id="sym-988545"></a>

## TraceServices::TPointTimeline::SetEnumerateOutsideRange

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 135 · function

```
void TraceServices::TPointTimeline::SetEnumerateOutsideRange(bool bInEnumerateOutsideRange)
```

Выполняет присваивание bEnumerateOutsideRange из bInEnumerateOutsideRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–138

```
137 Записывает в bEnumerateOutsideRange значение bInEnumerateOutsideRange
```

<a id="sym-988546"></a>

## TraceServices::TPointTimeline::GetEventInfo

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 140 · function

```
bool TraceServices::TPointTimeline::GetEventInfo(double InTime,double DeltaTime,int32 Depth,typename ITimeline<EventType>::FTimelineEventInfo & EventInfo) const
```

AST · строки 140–145

```
143 Вызывает check(false)
144 Возвращает false
```

<a id="sym-988547"></a>

## TraceServices::TPointTimeline::FEventInternal::FEventInternal

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 153 · prototype

```
TraceServices::TPointTimeline::FEventInternal::FEventInternal()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988548"></a>

## TraceServices::TPointTimeline::FEventInternal::FEventInternal

Source/Developer/TraceServices/Public/Model/PointTimeline.h, строка 154 · function

```
TraceServices::TPointTimeline::FEventInternal::FEventInternal(double InTime,EventType InEvent)
```

AST · строки 154–157

```
155 Инициализирует — : Time(InTime) , Event(MoveTempIfPossible(InEvent))
157 Пустое тело функции.
```

<a id="sym-988549"></a>

## TraceServices::IAnalysisService::Analyze

Source/Developer/TraceServices/Public/TraceServices/AnalysisService.h, строка 32 · prototype

```
TSharedPtr<const IAnalysisSession> TraceServices::IAnalysisService::Analyze(const TCHAR * SessionUri)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988550"></a>

## TraceServices::IAnalysisService::StartAnalysis

Source/Developer/TraceServices/Public/TraceServices/AnalysisService.h, строка 39 · prototype

```
TSharedPtr<const IAnalysisSession> TraceServices::IAnalysisService::StartAnalysis(const TCHAR * SessionUri)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988551"></a>

## TraceServices::IAnalysisService::StartAnalysis

Source/Developer/TraceServices/Public/TraceServices/AnalysisService.h, строка 48 · prototype

```
TSharedPtr<const IAnalysisSession> TraceServices::IAnalysisService::StartAnalysis(uint32 TraceId,const TCHAR * SessionName,TUniquePtr<UE::Trace::IInDataStream> && DataStream)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988552"></a>

## TraceServices::CreateAnalysisSession

Source/Developer/TraceServices/Public/TraceServices/AnalyzerFactories.h, строка 36 · prototype

```
TSharedPtr<IAnalysisSession> TraceServices::CreateAnalysisSession(uint32 InTraceId,const TCHAR * InSessionName,TUniquePtr<UE::Trace::IInDataStream> && InDataStream)
```

Комментарий исходника

```
Create an IAnalysisSession object for external analysis.

@param InTraceId		A user defined identifier for this session.
@param InSessionName	A user defined string to present to the user for this session.
@param InDataStream	The data stream interface for this analysis session.
```

<a id="sym-988553"></a>

## TraceServices::CreateBookmarksAnalyzer

Source/Developer/TraceServices/Public/TraceServices/AnalyzerFactories.h, строка 44 · prototype

```
TSharedPtr<UE::Trace::IAnalyzer> TraceServices::CreateBookmarksAnalyzer(IAnalysisSession & InSession,IEditableBookmarkProvider & InEditableBookmarkProvider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985726)

Комментарий исходника

```
Create an IAnalyzer object for analyzing bookmark events.

@param InSession					The session object to interact with.
@param InEditableBookmarkProvider	The bookmark provider interface to receive the event callbacks.
```

<a id="sym-988554"></a>

## TraceServices::CreateCountersAnalyzer

Source/Developer/TraceServices/Public/TraceServices/AnalyzerFactories.h, строка 52 · prototype

```
TSharedPtr<UE::Trace::IAnalyzer> TraceServices::CreateCountersAnalyzer(IAnalysisSession & InSession,IEditableCounterProvider & InEditableCounterProvider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985727)

Комментарий исходника

```
Create an IAnalyzer object for analyzing counter events.

@param InSession					The session object to interact with.
@param InEditableCounterProvider	The counter provider interface to receive the event callbacks.
```

<a id="sym-988555"></a>

## TraceServices::CreateCpuProfilerAnalyzer

Source/Developer/TraceServices/Public/TraceServices/AnalyzerFactories.h, строка 61 · prototype

```
TSharedPtr<UE::Trace::IAnalyzer> TraceServices::CreateCpuProfilerAnalyzer(IAnalysisSession & InSession,IEditableTimingProfilerProvider & InEditableTimingProfilerProvider,IEditableThreadProvider & InEditableThreadProvider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985728)

Комментарий исходника

```
Create an IAnalyzer object for external analysis.

@param InSession							The session object to interact with.
@param InEditableTimingProfilerProvider	The timing profiler provider interface to receive the cpu timing event callbacks.
@param InEditableThreadProvider			The thread provider interface to receive the thread event callbacks.
```

<a id="sym-988556"></a>

## TraceServices::FCancellationToken::FCancellationToken

Source/Developer/TraceServices/Public/TraceServices/Common/CancellationToken.h, строка 13 · function

```
TraceServices::FCancellationToken::FCancellationToken()
```

AST · строки 13–15

```
14 Инициализирует — : bCancel(false)
15 Пустое тело функции.
```

<a id="sym-988557"></a>

## TraceServices::FCancellationToken::ShouldCancel

Source/Developer/TraceServices/Public/TraceServices/Common/CancellationToken.h, строка 17 · function

```
bool TraceServices::FCancellationToken::ShouldCancel()
```

Возвращает результат bCancel.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает bCancel.load()
```

<a id="sym-988558"></a>

## TraceServices::FCancellationToken::Cancel

Source/Developer/TraceServices/Public/TraceServices/Common/CancellationToken.h, строка 18 · function

```
void TraceServices::FCancellationToken::Cancel()
```

Передаёт управление bCancel.store с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 18–18

```
18 Вызывает bCancel.store(true)
```

<a id="sym-988559"></a>

## TraceServices::FCancellationToken::Reset

Source/Developer/TraceServices/Public/TraceServices/Common/CancellationToken.h, строка 19 · function

```
void TraceServices::FCancellationToken::Reset()
```

Передаёт управление bCancel.store с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 19–19

```
19 Вызывает bCancel.store(false)
```

<a id="sym-988560"></a>

## TraceServices::ILinearAllocator::~ILinearAllocator

Source/Developer/TraceServices/Public/TraceServices/Containers/Allocators.h, строка 14 · prototype

```
TraceServices::ILinearAllocator::~ILinearAllocator()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988561"></a>

## TraceServices::ILinearAllocator::Allocate

Source/Developer/TraceServices/Public/TraceServices/Containers/Allocators.h, строка 15 · prototype

```
void * TraceServices::ILinearAllocator::Allocate(uint64 Size)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988562"></a>

## TraceServices::IStringStore::~IStringStore

Source/Developer/TraceServices/Public/TraceServices/Containers/Allocators.h, строка 21 · prototype

```
TraceServices::IStringStore::~IStringStore()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988563"></a>

## TraceServices::IStringStore::Find

Source/Developer/TraceServices/Public/TraceServices/Containers/Allocators.h, строка 22 · prototype

```
const TCHAR * TraceServices::IStringStore::Find(const TCHAR * String) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988564"></a>

## TraceServices::IStringStore::Find

Source/Developer/TraceServices/Public/TraceServices/Containers/Allocators.h, строка 23 · prototype

```
const TCHAR * TraceServices::IStringStore::Find(const FStringView & String) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988565"></a>

## TraceServices::IStringStore::Store

Source/Developer/TraceServices/Public/TraceServices/Containers/Allocators.h, строка 24 · prototype

```
const TCHAR * TraceServices::IStringStore::Store(const TCHAR * String)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988566"></a>

## TraceServices::IStringStore::Store

Source/Developer/TraceServices/Public/TraceServices/Containers/Allocators.h, строка 25 · prototype

```
const TCHAR * TraceServices::IStringStore::Store(const FStringView & String)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988567"></a>

## TraceServices::FSlabAllocator::FSlabAllocator

Source/Developer/TraceServices/Public/TraceServices/Containers/SlabAllocator.h, строка 18 · function

```
TraceServices::FSlabAllocator::FSlabAllocator(uint64 InSlabSize)
```

AST · строки 18–21

```
19 Инициализирует — : SlabSize(InSlabSize)
20 Пустое тело функции.
```

<a id="sym-988568"></a>

## TraceServices::FSlabAllocator::~FSlabAllocator

Source/Developer/TraceServices/Public/TraceServices/Containers/SlabAllocator.h, строка 23 · function

```
TraceServices::FSlabAllocator::~FSlabAllocator()
```

AST · строки 23–30

```
25 Объявляет — FScopeLock _(&Cs);
26 Перебор — for (void* Slab : Slabs)
28   Вызывает FMemory::Free(Slab)
```

<a id="sym-988569"></a>

## TraceServices::FSlabAllocator::Allocate

Source/Developer/TraceServices/Public/TraceServices/Containers/SlabAllocator.h, строка 32 · function

```
void * TraceServices::FSlabAllocator::Allocate(uint64 Size)
```

AST · строки 32–57

```
34 Объявляет — FScopeLock _(&Cs);
35 Обновляет TotalUsedSize операцией += с Size
36 Объявляет — uint64 AllocationSize = Size + (-int64(Size) & 15);
37 Если (AllocationSize <= SlabSize)
39   Если (!CurrentSlab || CurrentSlabAllocatedSize + AllocationSize > SlabSize)
41     Обновляет TotalAllocatedSize операцией += с SlabSize
42     Записывает в CurrentSlab значение reinterpret_cast<uint8*>(FMemory::Malloc(SlabSize, 16))
43     Записывает в CurrentSlabAllocatedSize значение 0
44     Вызывает Slabs.Add(CurrentSlab)
46   Объявляет — void* Allocation = CurrentSlab + CurrentSlabAllocatedSize;
47   Обновляет CurrentSlabAllocatedSize операцией += с AllocationSize
48   Возвращает Allocation
50 Иначе
52   Обновляет TotalAllocatedSize операцией += с AllocationSize
53   Объявляет — void* Allocation = FMemory::Malloc(AllocationSize, 16);
54   Вызывает Slabs.Add(Allocation)
55   Возвращает Allocation
```

<a id="sym-988570"></a>

## TraceServices::FSlabAllocator::GetUsedSize

Source/Developer/TraceServices/Public/TraceServices/Containers/SlabAllocator.h, строка 59 · function

```
uint64 TraceServices::FSlabAllocator::GetUsedSize() const
```

AST · строки 59–63

```
61 Объявляет — FScopeLock _(&Cs);
62 Возвращает TotalUsedSize
```

<a id="sym-988571"></a>

## TraceServices::FSlabAllocator::GetAllocatedSize

Source/Developer/TraceServices/Public/TraceServices/Containers/SlabAllocator.h, строка 65 · function

```
uint64 TraceServices::FSlabAllocator::GetAllocatedSize() const
```

AST · строки 65–69

```
67 Объявляет — FScopeLock _(&Cs);
68 Возвращает TotalAllocatedSize + Slabs.GetAllocatedSize()
```

<a id="sym-988572"></a>

## TraceServices::ITableLayout::~ITableLayout

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 30 · prototype

```
TraceServices::ITableLayout::~ITableLayout()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988573"></a>

## TraceServices::ITableLayout::GetColumnCount

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 31 · prototype

```
uint64 TraceServices::ITableLayout::GetColumnCount() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988574"></a>

## TraceServices::ITableLayout::GetColumnName

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 32 · prototype

```
const TCHAR * TraceServices::ITableLayout::GetColumnName(uint64 ColumnIndex) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988575"></a>

## TraceServices::ITableLayout::GetColumnType

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 33 · prototype

```
ETableColumnType TraceServices::ITableLayout::GetColumnType(uint64 ColumnIndex) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988576"></a>

## TraceServices::ITableLayout::GetColumnDisplayHintFlags

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 34 · prototype

```
uint32 TraceServices::ITableLayout::GetColumnDisplayHintFlags(uint64 ColumnIndex) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988577"></a>

## TraceServices::IUntypedTableReader::~IUntypedTableReader

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 40 · prototype

```
TraceServices::IUntypedTableReader::~IUntypedTableReader()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988578"></a>

## TraceServices::IUntypedTableReader::IsValid

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 41 · prototype

```
bool TraceServices::IUntypedTableReader::IsValid() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988579"></a>

## TraceServices::IUntypedTableReader::NextRow

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 42 · prototype

```
void TraceServices::IUntypedTableReader::NextRow()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988580"></a>

## TraceServices::IUntypedTableReader::SetRowIndex

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 43 · prototype

```
void TraceServices::IUntypedTableReader::SetRowIndex(uint64 RowIndex)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988581"></a>

## TraceServices::IUntypedTableReader::GetValueBool

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 44 · prototype

```
bool TraceServices::IUntypedTableReader::GetValueBool(uint64 ColumnIndex) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988582"></a>

## TraceServices::IUntypedTableReader::GetValueInt

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 45 · prototype

```
int64 TraceServices::IUntypedTableReader::GetValueInt(uint64 ColumnIndex) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988583"></a>

## TraceServices::IUntypedTableReader::GetValueFloat

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 46 · prototype

```
float TraceServices::IUntypedTableReader::GetValueFloat(uint64 ColumnIndex) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988584"></a>

## TraceServices::IUntypedTableReader::GetValueDouble

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 47 · prototype

```
double TraceServices::IUntypedTableReader::GetValueDouble(uint64 ColumnIndex) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988585"></a>

## TraceServices::IUntypedTableReader::GetValueCString

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 48 · prototype

```
const TCHAR * TraceServices::IUntypedTableReader::GetValueCString(uint64 ColumnIndex) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988586"></a>

## TraceServices::ITableReader::GetCurrentRow

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 56 · prototype

```
const RowType * TraceServices::ITableReader::GetCurrentRow() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988587"></a>

## TraceServices::IUntypedTable::~IUntypedTable

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 62 · prototype

```
TraceServices::IUntypedTable::~IUntypedTable()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988588"></a>

## TraceServices::IUntypedTable::GetLayout

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 63 · prototype

```
const ITableLayout & TraceServices::IUntypedTable::GetLayout() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988589"></a>

## TraceServices::IUntypedTable::GetRowCount

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 64 · prototype

```
uint64 TraceServices::IUntypedTable::GetRowCount() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988590"></a>

## TraceServices::IUntypedTable::CreateReader

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 65 · prototype

```
IUntypedTableReader * TraceServices::IUntypedTable::CreateReader() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988591"></a>

## TraceServices::ITable::~ITable

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 73 · prototype

```
TraceServices::ITable::~ITable()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988592"></a>

## TraceServices::ITable::CreateReader

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 74 · prototype

```
ITableReader<RowType> * TraceServices::ITable::CreateReader() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988593"></a>

## TraceServices::Table2Csv

Source/Developer/TraceServices/Public/TraceServices/Containers/Tables.h, строка 77 · prototype

```
bool TraceServices::Table2Csv(const IUntypedTable & Table,const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0987.md#sym-986298)

<a id="sym-988594"></a>

## TraceServices::ITimeline::~ITimeline

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 56 · prototype

```
TraceServices::ITimeline::~ITimeline()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988595"></a>

## TraceServices::ITimeline::GetModCount

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 58 · prototype

```
uint64 TraceServices::ITimeline::GetModCount() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988596"></a>

## TraceServices::ITimeline::GetEventCount

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 60 · prototype

```
uint64 TraceServices::ITimeline::GetEventCount() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988597"></a>

## TraceServices::ITimeline::GetEvent

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 61 · prototype

```
const InEventType & TraceServices::ITimeline::GetEvent(uint64 InIndex) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988598"></a>

## TraceServices::ITimeline::GetStartTime

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 63 · prototype

```
double TraceServices::ITimeline::GetStartTime() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988599"></a>

## TraceServices::ITimeline::GetEndTime

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 64 · prototype

```
double TraceServices::ITimeline::GetEndTime() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988600"></a>

## TraceServices::ITimeline::EnumerateEventsDownSampled

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 66 · prototype

```
void TraceServices::ITimeline::EnumerateEventsDownSampled(double IntervalStart,double IntervalEnd,double Resolution,EventCallback Callback) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988601"></a>

## TraceServices::ITimeline::EnumerateEventsDownSampled

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 67 · prototype

```
void TraceServices::ITimeline::EnumerateEventsDownSampled(double IntervalStart,double IntervalEnd,double Resolution,EventRangeCallback Callback) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988602"></a>

## TraceServices::ITimeline::EnumerateEventsBackwardsDownSampled

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 69 · function

```
void TraceServices::ITimeline::EnumerateEventsBackwardsDownSampled(double IntervalEnd,double IntervalStart,double Resolution,EventCallback Callback) const
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-988603"></a>

## TraceServices::ITimeline::EnumerateEventsBackwardsDownSampled

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 70 · function

```
void TraceServices::ITimeline::EnumerateEventsBackwardsDownSampled(double IntervalEnd,double IntervalStart,double Resolution,EventRangeCallback Callback) const
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-988604"></a>

## TraceServices::ITimeline::EnumerateEventsDownSampledAsync

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 72 · function

```
void TraceServices::ITimeline::EnumerateEventsDownSampledAsync(const EnumerateAsyncParams & EnumerateAsyncParams) const
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-988605"></a>

## TraceServices::ITimeline::EnumerateEvents

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 74 · prototype

```
void TraceServices::ITimeline::EnumerateEvents(double IntervalStart,double IntervalEnd,EventCallback Callback) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988606"></a>

## TraceServices::ITimeline::EnumerateEvents

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 75 · prototype

```
void TraceServices::ITimeline::EnumerateEvents(double IntervalStart,double IntervalEnd,EventRangeCallback Callback) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988607"></a>

## TraceServices::ITimeline::EnumerateEventsBackwards

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 77 · function

```
void TraceServices::ITimeline::EnumerateEventsBackwards(double IntervalEnd,double IntervalStart,EventCallback Callback) const
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-988608"></a>

## TraceServices::ITimeline::EnumerateEventsBackwards

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 78 · function

```
void TraceServices::ITimeline::EnumerateEventsBackwards(double IntervalEnd,double IntervalStart,EventRangeCallback Callback) const
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-988609"></a>

## TraceServices::ITimeline::GetDepthAt

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 80 · function

```
int32 TraceServices::ITimeline::GetDepthAt(double Time) const
```

AST · строки 80–80

```
80 Возвращает 0
```

<a id="sym-988610"></a>

## TraceServices::ITimeline::GetEventInfo

Source/Developer/TraceServices/Public/TraceServices/Containers/Timelines.h, строка 89 · prototype

```
bool TraceServices::ITimeline::GetEventInfo(double InTime,double DeltaTime,int32 Depth,FTimelineEventInfo & EventInfo) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988611"></a>

## ITraceServicesModule::GetAnalysisService

Source/Developer/TraceServices/Public/TraceServices/ITraceServicesModule.h, строка 20 · prototype

```
TSharedPtr<TraceServices::IAnalysisService> ITraceServicesModule::GetAnalysisService()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988612"></a>

## ITraceServicesModule::GetModuleService

Source/Developer/TraceServices/Public/TraceServices/ITraceServicesModule.h, строка 21 · prototype

```
TSharedPtr<TraceServices::IModuleService> ITraceServicesModule::GetModuleService()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988613"></a>

## ITraceServicesModule::CreateAnalysisService

Source/Developer/TraceServices/Public/TraceServices/ITraceServicesModule.h, строка 22 · prototype

```
TSharedPtr<TraceServices::IAnalysisService> ITraceServicesModule::CreateAnalysisService()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988614"></a>

## ITraceServicesModule::CreateModuleService

Source/Developer/TraceServices/Public/TraceServices/ITraceServicesModule.h, строка 23 · prototype

```
TSharedPtr<TraceServices::IModuleService> ITraceServicesModule::CreateModuleService()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988615"></a>

## ITraceServicesModule::~ITraceServicesModule

Source/Developer/TraceServices/Public/TraceServices/ITraceServicesModule.h, строка 25 · prototype

```
ITraceServicesModule::~ITraceServicesModule()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988616"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetStartEventIndex

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 114 · prototype

```
UE_API uint32 TraceServices::IAllocationsProvider::FAllocation::GetStartEventIndex() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986355)

<a id="sym-988617"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetEndEventIndex

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 115 · prototype

```
UE_API uint32 TraceServices::IAllocationsProvider::FAllocation::GetEndEventIndex() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986356)

<a id="sym-988618"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetStartTime

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 116 · prototype

```
UE_API double TraceServices::IAllocationsProvider::FAllocation::GetStartTime() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986357)

<a id="sym-988619"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetEndTime

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 117 · prototype

```
UE_API double TraceServices::IAllocationsProvider::FAllocation::GetEndTime() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986358)

<a id="sym-988620"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetAddress

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 118 · prototype

```
UE_API uint64 TraceServices::IAllocationsProvider::FAllocation::GetAddress() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986359)

<a id="sym-988621"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetSize

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 119 · prototype

```
UE_API uint64 TraceServices::IAllocationsProvider::FAllocation::GetSize() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986360)

<a id="sym-988622"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetAlignment

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 120 · prototype

```
UE_API uint32 TraceServices::IAllocationsProvider::FAllocation::GetAlignment() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986361)

<a id="sym-988623"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetAllocThreadId

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 121 · prototype

```
UE_API uint32 TraceServices::IAllocationsProvider::FAllocation::GetAllocThreadId() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986362)

<a id="sym-988624"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetFreeThreadId

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 122 · prototype

```
UE_API uint32 TraceServices::IAllocationsProvider::FAllocation::GetFreeThreadId() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986363)

<a id="sym-988625"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetAllocCallstackId

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 123 · prototype

```
UE_API uint32 TraceServices::IAllocationsProvider::FAllocation::GetAllocCallstackId() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986364)

<a id="sym-988626"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetFreeCallstackId

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 124 · prototype

```
UE_API uint32 TraceServices::IAllocationsProvider::FAllocation::GetFreeCallstackId() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986365)

<a id="sym-988627"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetMetadataId

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 125 · prototype

```
UE_API uint32 TraceServices::IAllocationsProvider::FAllocation::GetMetadataId() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986366)

<a id="sym-988628"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetTag

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 126 · prototype

```
UE_API TagIdType TraceServices::IAllocationsProvider::FAllocation::GetTag() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986367)

<a id="sym-988629"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetRootHeap

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 127 · prototype

```
UE_API HeapId TraceServices::IAllocationsProvider::FAllocation::GetRootHeap() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986368)

<a id="sym-988630"></a>

## TraceServices::IAllocationsProvider::FAllocation::IsHeap

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 128 · prototype

```
UE_API bool TraceServices::IAllocationsProvider::FAllocation::IsHeap() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986369)

<a id="sym-988631"></a>

## TraceServices::IAllocationsProvider::FAllocation::IsSwap

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 129 · prototype

```
UE_API bool TraceServices::IAllocationsProvider::FAllocation::IsSwap() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986370)

<a id="sym-988632"></a>

## TraceServices::IAllocationsProvider::FAllocations::operator delete

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 135 · prototype

```
UE_API void TraceServices::IAllocationsProvider::FAllocations::operator delete(void * Address)
```

[Разбор связанной реализации](symbols-0987.md#sym-986371)

<a id="sym-988633"></a>

## TraceServices::IAllocationsProvider::FAllocations::Num

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 136 · prototype

```
UE_API uint32 TraceServices::IAllocationsProvider::FAllocations::Num() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986372)

<a id="sym-988634"></a>

## TraceServices::IAllocationsProvider::FAllocations::Get

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 137 · prototype

```
UE_API const FAllocation * TraceServices::IAllocationsProvider::FAllocations::Get(uint32 Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-988635"></a>

## TraceServices::IAllocationsProvider::FQueryStatus::NextResult

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 152 · prototype

```
UE_API FQueryResult TraceServices::IAllocationsProvider::FQueryStatus::NextResult() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986374)

<a id="sym-988636"></a>

## TraceServices::IAllocationsProvider::~IAllocationsProvider

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 170 · prototype

```
TraceServices::IAllocationsProvider::~IAllocationsProvider()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988637"></a>

## TraceServices::IAllocationsProvider::BeginRead

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 172 · prototype

```
void TraceServices::IAllocationsProvider::BeginRead() const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988638"></a>

## TraceServices::IAllocationsProvider::EndRead

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 173 · prototype

```
void TraceServices::IAllocationsProvider::EndRead() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988639"></a>

## TraceServices::IAllocationsProvider::ReadAccessCheck

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 174 · prototype

```
void TraceServices::IAllocationsProvider::ReadAccessCheck() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988640"></a>

## TraceServices::IAllocationsProvider::IsInitialized

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 176 · prototype

```
bool TraceServices::IAllocationsProvider::IsInitialized() const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988641"></a>

## TraceServices::IAllocationsProvider::HasAllocationEvents

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 179 · prototype

```
bool TraceServices::IAllocationsProvider::HasAllocationEvents() const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988642"></a>

## TraceServices::IAllocationsProvider::HasSwapOpEvents

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 182 · prototype

```
bool TraceServices::IAllocationsProvider::HasSwapOpEvents() const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988643"></a>

## TraceServices::IAllocationsProvider::EnumerateTags

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 185 · prototype

```
void TraceServices::IAllocationsProvider::EnumerateTags(TFunctionRef<void (const TCHAR *,const TCHAR *,TagIdType,TagIdType)> Callback) const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988644"></a>

## TraceServices::IAllocationsProvider::GetTagName

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 189 · prototype

```
const TCHAR * TraceServices::IAllocationsProvider::GetTagName(TagIdType Tag) const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988645"></a>

## TraceServices::IAllocationsProvider::GetTagFullPath

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 190 · prototype

```
const TCHAR * TraceServices::IAllocationsProvider::GetTagFullPath(TagIdType Tag) const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988646"></a>

## TraceServices::IAllocationsProvider::EnumerateRootHeaps

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 192 · prototype

```
void TraceServices::IAllocationsProvider::EnumerateRootHeaps(TFunctionRef<void (HeapId Id,const FHeapSpec &)> Callback) const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988647"></a>

## TraceServices::IAllocationsProvider::EnumerateHeaps

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 193 · prototype

```
void TraceServices::IAllocationsProvider::EnumerateHeaps(TFunctionRef<void (HeapId Id,const FHeapSpec &)> Callback) const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988648"></a>

## TraceServices::IAllocationsProvider::GetTimelineNumPoints

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 196 · prototype

```
int32 TraceServices::IAllocationsProvider::GetTimelineNumPoints() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988649"></a>

## TraceServices::IAllocationsProvider::GetTimelineIndexRange

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 200 · prototype

```
void TraceServices::IAllocationsProvider::GetTimelineIndexRange(double StartTime,double EndTime,int32 & StartIndex,int32 & EndIndex) const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988650"></a>

## TraceServices::IAllocationsProvider::EnumerateMinTotalAllocatedMemoryTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 204 · function

```
void TraceServices::IAllocationsProvider::EnumerateMinTotalAllocatedMemoryTimeline(int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint64 Value)> Callback) const
```

Передаёт управление EnumerateTimeline с аргументами ETimelineU64::MinTotalAllocatedMemory, StartIndex, EndIndex, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает EnumerateTimeline(ETimelineU64::MinTotalAllocatedMemory, StartIndex, EndIndex, Callback)
```

<a id="sym-988651"></a>

## TraceServices::IAllocationsProvider::EnumerateMaxTotalAllocatedMemoryTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 210 · function

```
void TraceServices::IAllocationsProvider::EnumerateMaxTotalAllocatedMemoryTimeline(int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint64 Value)> Callback) const
```

Передаёт управление EnumerateTimeline с аргументами ETimelineU64::MaxTotalAllocatedMemory, StartIndex, EndIndex, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает EnumerateTimeline(ETimelineU64::MaxTotalAllocatedMemory, StartIndex, EndIndex, Callback)
```

<a id="sym-988652"></a>

## TraceServices::IAllocationsProvider::EnumerateMinLiveAllocationsTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 216 · function

```
void TraceServices::IAllocationsProvider::EnumerateMinLiveAllocationsTimeline(int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint32 Value)> Callback) const
```

Передаёт управление EnumerateTimeline с аргументами ETimelineU32::MinLiveAllocations, StartIndex, EndIndex, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает EnumerateTimeline(ETimelineU32::MinLiveAllocations, StartIndex, EndIndex, Callback)
```

<a id="sym-988653"></a>

## TraceServices::IAllocationsProvider::EnumerateMaxLiveAllocationsTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 222 · function

```
void TraceServices::IAllocationsProvider::EnumerateMaxLiveAllocationsTimeline(int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint32 Value)> Callback) const
```

Передаёт управление EnumerateTimeline с аргументами ETimelineU32::MaxLiveAllocations, StartIndex, EndIndex, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает EnumerateTimeline(ETimelineU32::MaxLiveAllocations, StartIndex, EndIndex, Callback)
```

<a id="sym-988654"></a>

## TraceServices::IAllocationsProvider::EnumerateMinTotalSwapMemoryTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 228 · function

```
void TraceServices::IAllocationsProvider::EnumerateMinTotalSwapMemoryTimeline(int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint64 Value)> Callback) const
```

Передаёт управление EnumerateTimeline с аргументами ETimelineU64::MinTotalSwapMemory, StartIndex, EndIndex, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает EnumerateTimeline(ETimelineU64::MinTotalSwapMemory, StartIndex, EndIndex, Callback)
```

<a id="sym-988655"></a>

## TraceServices::IAllocationsProvider::EnumerateMaxTotalSwapMemoryTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 234 · function

```
void TraceServices::IAllocationsProvider::EnumerateMaxTotalSwapMemoryTimeline(int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint64 Value)> Callback) const
```

Передаёт управление EnumerateTimeline с аргументами ETimelineU64::MaxTotalSwapMemory, StartIndex, EndIndex, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает EnumerateTimeline(ETimelineU64::MaxTotalSwapMemory, StartIndex, EndIndex, Callback)
```

<a id="sym-988656"></a>

## TraceServices::IAllocationsProvider::EnumerateMinTotalCompressedSwapMemoryTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 240 · function

```
void TraceServices::IAllocationsProvider::EnumerateMinTotalCompressedSwapMemoryTimeline(int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint64 Value)> Callback) const
```

Передаёт управление EnumerateTimeline с аргументами ETimelineU64::MinTotalCompressedSwapMemory, StartIndex, EndIndex, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает EnumerateTimeline(ETimelineU64::MinTotalCompressedSwapMemory, StartIndex, EndIndex, Callback)
```

<a id="sym-988657"></a>

## TraceServices::IAllocationsProvider::EnumerateMaxTotalCompressedSwapMemoryTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 246 · function

```
void TraceServices::IAllocationsProvider::EnumerateMaxTotalCompressedSwapMemoryTimeline(int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint64 Value)> Callback) const
```

Передаёт управление EnumerateTimeline с аргументами ETimelineU64::MaxTotalCompressedSwapMemory, StartIndex, EndIndex, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает EnumerateTimeline(ETimelineU64::MaxTotalCompressedSwapMemory, StartIndex, EndIndex, Callback)
```

<a id="sym-988658"></a>

## TraceServices::IAllocationsProvider::EnumerateAllocEventsTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 252 · function

```
void TraceServices::IAllocationsProvider::EnumerateAllocEventsTimeline(int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint32 Value)> Callback) const
```

Передаёт управление EnumerateTimeline с аргументами ETimelineU32::AllocEvents, StartIndex, EndIndex, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает EnumerateTimeline(ETimelineU32::AllocEvents, StartIndex, EndIndex, Callback)
```

<a id="sym-988659"></a>

## TraceServices::IAllocationsProvider::EnumerateFreeEventsTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 258 · function

```
void TraceServices::IAllocationsProvider::EnumerateFreeEventsTimeline(int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint32 Value)> Callback) const
```

Передаёт управление EnumerateTimeline с аргументами ETimelineU32::FreeEvents, StartIndex, EndIndex, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает EnumerateTimeline(ETimelineU32::FreeEvents, StartIndex, EndIndex, Callback)
```

<a id="sym-988660"></a>

## TraceServices::IAllocationsProvider::EnumeratePageInEventsTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 264 · function

```
void TraceServices::IAllocationsProvider::EnumeratePageInEventsTimeline(int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint32 Value)> Callback) const
```

Передаёт управление EnumerateTimeline с аргументами ETimelineU32::PageInEvents, StartIndex, EndIndex, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает EnumerateTimeline(ETimelineU32::PageInEvents, StartIndex, EndIndex, Callback)
```

<a id="sym-988661"></a>

## TraceServices::IAllocationsProvider::EnumeratePageOutEventsTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 270 · function

```
void TraceServices::IAllocationsProvider::EnumeratePageOutEventsTimeline(int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint32 Value)> Callback) const
```

Передаёт управление EnumerateTimeline с аргументами ETimelineU32::PageOutEvents, StartIndex, EndIndex, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает EnumerateTimeline(ETimelineU32::PageOutEvents, StartIndex, EndIndex, Callback)
```

<a id="sym-988662"></a>

## TraceServices::IAllocationsProvider::EnumerateSwapFreeEventsTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 276 · function

```
void TraceServices::IAllocationsProvider::EnumerateSwapFreeEventsTimeline(int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint32 Value)> Callback) const
```

Передаёт управление EnumerateTimeline с аргументами ETimelineU32::SwapFreeEvents, StartIndex, EndIndex, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает EnumerateTimeline(ETimelineU32::SwapFreeEvents, StartIndex, EndIndex, Callback)
```

<a id="sym-988663"></a>

## TraceServices::IAllocationsProvider::EnumerateTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 283 · prototype

```
void TraceServices::IAllocationsProvider::EnumerateTimeline(ETimelineU64 Timeline,int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint64 Value)> Callback) const
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988664"></a>

## TraceServices::IAllocationsProvider::EnumerateTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 286 · prototype

```
void TraceServices::IAllocationsProvider::EnumerateTimeline(ETimelineU32 Timeline,int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint32 Value)> Callback) const
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988665"></a>

## TraceServices::IAllocationsProvider::StartQuery

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 288 · prototype

```
FQueryHandle TraceServices::IAllocationsProvider::StartQuery(const FQueryParams & Params) const
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988666"></a>

## TraceServices::IAllocationsProvider::CancelQuery

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 289 · prototype

```
void TraceServices::IAllocationsProvider::CancelQuery(FQueryHandle Query) const
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988667"></a>

## TraceServices::IAllocationsProvider::PollQuery

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 290 · prototype

```
const FQueryStatus TraceServices::IAllocationsProvider::PollQuery(FQueryHandle Query) const
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988668"></a>

## TraceServices::IAllocationsProvider::GetPlatformPageSize

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 292 · prototype

```
uint64 TraceServices::IAllocationsProvider::GetPlatformPageSize() const
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988669"></a>

## TraceServices::GetAllocationsProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 295 · prototype

```
FName TraceServices::GetAllocationsProviderName()
```

[Разбор связанной реализации](symbols-0987.md#sym-986460)

<a id="sym-988670"></a>

## TraceServices::ReadAllocationsProvider

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 296 · prototype

```
const IAllocationsProvider * TraceServices::ReadAllocationsProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986461)

<a id="sym-988671"></a>

## LexToString

Source/Developer/TraceServices/Public/TraceServices/Model/AllocationsProvider.h, строка 300 · function

```
const TCHAR * LexToString(const TraceServices::IAllocationsProvider::EQueryRule Rule)
```

AST · строки 300–326

```
302 Операция — using EQueryRule = TraceServices::IAllocationsProvider::EQueryRule;
303 Выбор ветви — switch (Rule)
305   Ветка EQueryRule::aAf
305     Возвращает TEXT("aAf")
306   Ветка EQueryRule::afA
306     Возвращает TEXT("afA")
307   Ветка EQueryRule::Aaf
307     Возвращает TEXT("Aaf")
308   Ветка EQueryRule::aAfB
308     Возвращает TEXT("aAfB")
309   Ветка EQueryRule::AaBf
309     Возвращает TEXT("AaBf")
310   Ветка EQueryRule::aAfaBf
310     Возвращает TEXT("aAfaBf")
311   Ветка EQueryRule::AfB
311     Возвращает TEXT("AfB")
312   Ветка EQueryRule::AaB
312     Возвращает TEXT("AaB")
313   Ветка EQueryRule::AafB
313     Возвращает TEXT("AafB")
314   Ветка EQueryRule::aABf
314     Возвращает TEXT("aABf")
315   Ветка EQueryRule::AaBCf
315     Возвращает TEXT("AaBCf")
316   Ветка EQueryRule::AaBfC
316     Возвращает TEXT("AaBfC")
317   Ветка EQueryRule::aABfC
317     Возвращает TEXT("aABfC")
318   Ветка EQueryRule::AaBCfD
318     Возвращает TEXT("AaBCfD")
319   Ветка EQueryRule::AoB
319     Возвращает TEXT("AoB")
320   Ветка EQueryRule::AiB
320     Возвращает TEXT("AiB")
324   Ветка default
324     Возвращает TEXT("")
```

<a id="sym-988672"></a>

## TraceServices::IAnalysisCache::~IAnalysisCache

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisCache.h, строка 48 · prototype

```
TraceServices::IAnalysisCache::~IAnalysisCache()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988673"></a>

## TraceServices::IAnalysisCache::GetCacheId

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisCache.h, строка 61 · prototype

```
FCacheId TraceServices::IAnalysisCache::GetCacheId(const TCHAR * Name,uint16 Flags=0)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988674"></a>

## TraceServices::IAnalysisCache::GetUserData

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisCache.h, строка 70 · prototype

```
FMutableMemoryView TraceServices::IAnalysisCache::GetUserData(FCacheId CacheId)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988675"></a>

## TraceServices::IAnalysisCache::CreateBlocks

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisCache.h, строка 79 · prototype

```
FSharedBuffer TraceServices::IAnalysisCache::CreateBlocks(FCacheId CacheId,uint32 Count)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988676"></a>

## TraceServices::IAnalysisCache::GetBlocks

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisCache.h, строка 88 · prototype

```
FSharedBuffer TraceServices::IAnalysisCache::GetBlocks(FCacheId CacheId,uint32 BlockIndexStart,uint32 BlockCount=1)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988677"></a>

## TraceServices::IProvider::~IProvider

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 31 · prototype

```
TraceServices::IProvider::~IProvider()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988678"></a>

## TraceServices::IProvider::BeginRead

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 33 · function

```
void TraceServices::IProvider::BeginRead() const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает unimplemented()
```

<a id="sym-988679"></a>

## TraceServices::IProvider::EndRead

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 34 · function

```
void TraceServices::IProvider::EndRead() const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает unimplemented()
```

<a id="sym-988680"></a>

## TraceServices::IProvider::ReadAccessCheck

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 35 · function

```
void TraceServices::IProvider::ReadAccessCheck() const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает unimplemented()
```

<a id="sym-988681"></a>

## TraceServices::IEditableProvider::~IEditableProvider

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 41 · prototype

```
TraceServices::IEditableProvider::~IEditableProvider()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988682"></a>

## TraceServices::IEditableProvider::BeginEdit

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 43 · function

```
void TraceServices::IEditableProvider::BeginEdit() const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает unimplemented()
```

<a id="sym-988683"></a>

## TraceServices::IEditableProvider::EndEdit

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 44 · function

```
void TraceServices::IEditableProvider::EndEdit() const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает unimplemented()
```

<a id="sym-988684"></a>

## TraceServices::IEditableProvider::EditAccessCheck

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 45 · function

```
void TraceServices::IEditableProvider::EditAccessCheck() const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает unimplemented()
```

<a id="sym-988685"></a>

## TraceServices::IAnalysisSession::~IAnalysisSession

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 76 · prototype

```
TraceServices::IAnalysisSession::~IAnalysisSession()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988686"></a>

## TraceServices::IAnalysisSession::Stop

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 77 · prototype

```
void TraceServices::IAnalysisSession::Stop(bool bAndWait=false) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988687"></a>

## TraceServices::IAnalysisSession::Wait

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 78 · prototype

```
void TraceServices::IAnalysisSession::Wait() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988688"></a>

## TraceServices::IAnalysisSession::GetName

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 80 · prototype

```
const TCHAR * TraceServices::IAnalysisSession::GetName() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988689"></a>

## TraceServices::IAnalysisSession::GetTraceId

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 81 · prototype

```
uint32 TraceServices::IAnalysisSession::GetTraceId() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988690"></a>

## TraceServices::IAnalysisSession::IsAnalysisComplete

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 82 · prototype

```
bool TraceServices::IAnalysisSession::IsAnalysisComplete() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988691"></a>

## TraceServices::IAnalysisSession::GetDurationSeconds

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 84 · prototype

```
double TraceServices::IAnalysisSession::GetDurationSeconds() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988692"></a>

## TraceServices::IAnalysisSession::UpdateDurationSeconds

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 90 · prototype

```
void TraceServices::IAnalysisSession::UpdateDurationSeconds(double Duration)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988693"></a>

## TraceServices::IAnalysisSession::GetBaseDateTime

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 97 · prototype

```
double TraceServices::IAnalysisSession::GetBaseDateTime() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988694"></a>

## TraceServices::IAnalysisSession::SetBaseDateTime

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 98 · prototype

```
void TraceServices::IAnalysisSession::SetBaseDateTime(double InBaseDateTime)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988695"></a>

## TraceServices::IAnalysisSession::GetMetadataCount

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 100 · prototype

```
uint32 TraceServices::IAnalysisSession::GetMetadataCount() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988696"></a>

## TraceServices::IAnalysisSession::EnumerateMetadata

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 101 · prototype

```
void TraceServices::IAnalysisSession::EnumerateMetadata(TFunctionRef<void (const FTraceSessionMetadata & Metadata)> Callback) const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988697"></a>

## TraceServices::IAnalysisSession::AddMetadata

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 102 · prototype

```
void TraceServices::IAnalysisSession::AddMetadata(FName InName,int64 InValue)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988698"></a>

## TraceServices::IAnalysisSession::AddMetadata

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 103 · prototype

```
void TraceServices::IAnalysisSession::AddMetadata(FName InName,double InValue)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988699"></a>

## TraceServices::IAnalysisSession::AddMetadata

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 104 · prototype

```
void TraceServices::IAnalysisSession::AddMetadata(FName InName,FString InValue)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988700"></a>

## TraceServices::IAnalysisSession::GetNumPendingMessages

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 107 · prototype

```
uint32 TraceServices::IAnalysisSession::GetNumPendingMessages() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988701"></a>

## TraceServices::IAnalysisSession::DrainPendingMessages

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 109 · prototype

```
TArray<FAnalysisMessage> TraceServices::IAnalysisSession::DrainPendingMessages()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988702"></a>

## TraceServices::IAnalysisSession::BeginRead

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 111 · prototype

```
void TraceServices::IAnalysisSession::BeginRead() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988703"></a>

## TraceServices::IAnalysisSession::EndRead

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 112 · prototype

```
void TraceServices::IAnalysisSession::EndRead() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988704"></a>

## TraceServices::IAnalysisSession::ReadAccessCheck

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 113 · prototype

```
void TraceServices::IAnalysisSession::ReadAccessCheck() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988705"></a>

## TraceServices::IAnalysisSession::BeginEdit

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 115 · prototype

```
void TraceServices::IAnalysisSession::BeginEdit()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988706"></a>

## TraceServices::IAnalysisSession::EndEdit

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 116 · prototype

```
void TraceServices::IAnalysisSession::EndEdit()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988707"></a>

## TraceServices::IAnalysisSession::WriteAccessCheck

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 117 · prototype

```
void TraceServices::IAnalysisSession::WriteAccessCheck()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988708"></a>

## TraceServices::IAnalysisSession::GetLinearAllocator

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 119 · prototype

```
ILinearAllocator & TraceServices::IAnalysisSession::GetLinearAllocator()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988709"></a>

## TraceServices::IAnalysisSession::GetStringStore

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 120 · prototype

```
IStringStore & TraceServices::IAnalysisSession::GetStringStore()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988710"></a>

## TraceServices::IAnalysisSession::StoreString

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 121 · prototype

```
const TCHAR * TraceServices::IAnalysisSession::StoreString(const TCHAR * String)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988711"></a>

## TraceServices::IAnalysisSession::StoreString

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 122 · prototype

```
const TCHAR * TraceServices::IAnalysisSession::StoreString(const FStringView & String)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988712"></a>

## TraceServices::IAnalysisSession::GetCache

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 124 · prototype

```
IAnalysisCache & TraceServices::IAnalysisSession::GetCache()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988713"></a>

## TraceServices::IAnalysisSession::AddAnalyzer

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 126 · prototype

```
void TraceServices::IAnalysisSession::AddAnalyzer(UE::Trace::IAnalyzer * Analyzer)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988714"></a>

## TraceServices::IAnalysisSession::AddAnalyzer

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 127 · prototype

```
void TraceServices::IAnalysisSession::AddAnalyzer(TSharedRef<UE::Trace::IAnalyzer> Analyzer)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988715"></a>

## TraceServices::IAnalysisSession::AddProvider

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 128 · prototype

```
void TraceServices::IAnalysisSession::AddProvider(const FName & Name,TSharedPtr<IProvider> Provider,TSharedPtr<IEditableProvider> EditableProvider=nullptr)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988716"></a>

## TraceServices::IAnalysisSession::ReadProvider

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 131 · function

```
const ProviderType * TraceServices::IAnalysisSession::ReadProvider(const FName & Name) const
```

AST · строки 131–134

```
133 Возвращает static_cast<const ProviderType*>(ReadProviderPrivate(Name))
```

<a id="sym-988717"></a>

## TraceServices::IAnalysisSession::EditProvider

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 137 · function

```
ProviderType * TraceServices::IAnalysisSession::EditProvider(const FName & Name)
```

AST · строки 137–140

```
139 Возвращает static_cast<ProviderType*>(EditProviderPrivate(Name))
```

<a id="sym-988718"></a>

## TraceServices::IAnalysisSession::ReadProviderPrivate

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 143 · prototype

```
const IProvider * TraceServices::IAnalysisSession::ReadProviderPrivate(const FName & Name) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988719"></a>

## TraceServices::IAnalysisSession::EditProviderPrivate

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 144 · prototype

```
IEditableProvider * TraceServices::IAnalysisSession::EditProviderPrivate(const FName & Name)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988720"></a>

## TraceServices::FAnalysisSessionReadScope::FAnalysisSessionReadScope

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 149 · function

```
TraceServices::FAnalysisSessionReadScope::FAnalysisSessionReadScope(const IAnalysisSession & InAnalysisSession)
```

AST · строки 149–153

```
150 Инициализирует — : AnalysisSession(InAnalysisSession)
152 Вызывает AnalysisSession.BeginRead()
```

<a id="sym-988721"></a>

## TraceServices::FAnalysisSessionReadScope::~FAnalysisSessionReadScope

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 155 · function

```
TraceServices::FAnalysisSessionReadScope::~FAnalysisSessionReadScope()
```

Передаёт управление AnalysisSession.EndRead без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает AnalysisSession.EndRead()
```

<a id="sym-988722"></a>

## TraceServices::FAnalysisSessionEditScope::FAnalysisSessionEditScope

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 166 · function

```
TraceServices::FAnalysisSessionEditScope::FAnalysisSessionEditScope(IAnalysisSession & InAnalysisSession)
```

AST · строки 166–170

```
167 Инициализирует — : AnalysisSession(InAnalysisSession)
169 Вызывает AnalysisSession.BeginEdit()
```

<a id="sym-988723"></a>

## TraceServices::FAnalysisSessionEditScope::~FAnalysisSessionEditScope

Source/Developer/TraceServices/Public/TraceServices/Model/AnalysisSession.h, строка 172 · function

```
TraceServices::FAnalysisSessionEditScope::~FAnalysisSessionEditScope()
```

Передаёт управление AnalysisSession.EndEdit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает AnalysisSession.EndEdit()
```

<a id="sym-988724"></a>

## TraceServices::IBookmarkProvider::~IBookmarkProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Bookmarks.h, строка 24 · prototype

```
TraceServices::IBookmarkProvider::~IBookmarkProvider()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988725"></a>

## TraceServices::IBookmarkProvider::GetBookmarkCount

Source/Developer/TraceServices/Public/TraceServices/Model/Bookmarks.h, строка 25 · prototype

```
uint64 TraceServices::IBookmarkProvider::GetBookmarkCount() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988726"></a>

## TraceServices::IBookmarkProvider::EnumerateBookmarks

Source/Developer/TraceServices/Public/TraceServices/Model/Bookmarks.h, строка 26 · prototype

```
void TraceServices::IBookmarkProvider::EnumerateBookmarks(double IntervalStart,double IntervalEnd,TFunctionRef<void (const FBookmark &)> Callback) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988727"></a>

## TraceServices::IEditableBookmarkProvider::~IEditableBookmarkProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Bookmarks.h, строка 36 · prototype

```
TraceServices::IEditableBookmarkProvider::~IEditableBookmarkProvider()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988728"></a>

## TraceServices::IEditableBookmarkProvider::UpdateBookmarkSpec

Source/Developer/TraceServices/Public/TraceServices/Model/Bookmarks.h, строка 46 · prototype

```
void TraceServices::IEditableBookmarkProvider::UpdateBookmarkSpec(uint64 BookmarkPoint,const TCHAR * FormatString,const TCHAR * File,int32 Line)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988729"></a>

## TraceServices::IEditableBookmarkProvider::AppendBookmark

Source/Developer/TraceServices/Public/TraceServices/Model/Bookmarks.h, строка 55 · prototype

```
void TraceServices::IEditableBookmarkProvider::AppendBookmark(uint64 BookmarkPoint,double Time,uint32 CallstackId,const uint8 * FormatArgs)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988730"></a>

## TraceServices::IEditableBookmarkProvider::AppendBookmark

Source/Developer/TraceServices/Public/TraceServices/Model/Bookmarks.h, строка 65 · prototype

```
void TraceServices::IEditableBookmarkProvider::AppendBookmark(uint64 BookmarkPoint,double Time,uint32 CallstackId,const TCHAR * Text)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988731"></a>

## TraceServices::IEditableBookmarkProvider::AppendBookmark

Source/Developer/TraceServices/Public/TraceServices/Model/Bookmarks.h, строка 68 · function

```
void TraceServices::IEditableBookmarkProvider::AppendBookmark(uint64 BookmarkPoint,double Time,const uint8 * FormatArgs)
```

Передаёт управление AppendBookmark с аргументами BookmarkPoint, Time, 0, FormatArgs. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает AppendBookmark(BookmarkPoint, Time, 0, FormatArgs)
```

<a id="sym-988732"></a>

## TraceServices::IEditableBookmarkProvider::AppendBookmark

Source/Developer/TraceServices/Public/TraceServices/Model/Bookmarks.h, строка 70 · function

```
void TraceServices::IEditableBookmarkProvider::AppendBookmark(uint64 BookmarkPoint,double Time,const TCHAR * Text)
```

Передаёт управление AppendBookmark с аргументами BookmarkPoint, Time, 0, Text. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает AppendBookmark(BookmarkPoint, Time, 0, Text)
```

<a id="sym-988733"></a>

## TraceServices::GetBookmarkProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/Bookmarks.h, строка 73 · prototype

```
FName TraceServices::GetBookmarkProviderName()
```

[Разбор связанной реализации](symbols-0987.md#sym-986627)

<a id="sym-988734"></a>

## TraceServices::ReadBookmarkProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Bookmarks.h, строка 74 · prototype

```
const IBookmarkProvider & TraceServices::ReadBookmarkProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986628)

<a id="sym-988735"></a>

## TraceServices::EditBookmarkProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Bookmarks.h, строка 75 · prototype

```
IEditableBookmarkProvider & TraceServices::EditBookmarkProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986629)

<a id="sym-988736"></a>

## TraceServices::FCallstack::FCallstack

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 27 · prototype

```
TraceServices::FCallstack::FCallstack()
```

[Разбор связанной реализации](symbols-0989.md#sym-988753)

Комментарий исходника

```
Creates the default empty callstack (id 0).
```

<a id="sym-988737"></a>

## TraceServices::FCallstack::FCallstack

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 30 · prototype

```
TraceServices::FCallstack::FCallstack(uint64 Id)
```

[Разбор связанной реализации](symbols-0989.md#sym-988754)

Комментарий исходника

```
Creates an empty callstack but with a non-zero id.
```

<a id="sym-988738"></a>

## TraceServices::FCallstack::FCallstack

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 33 · prototype

```
UE_API TraceServices::FCallstack::FCallstack(const FStackFrame * FirstEntry,uint8 FrameCount)
```

[Разбор связанной реализации](symbols-0989.md#sym-988755)

Комментарий исходника

```
Creates an callstack initialized with a certain number of stack frames.
```

<a id="sym-988739"></a>

## TraceServices::FCallstack::Init

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 36 · prototype

```
UE_API void TraceServices::FCallstack::Init(const FStackFrame * FirstEntry,uint8 FrameCount)
```

[Разбор связанной реализации](symbols-0989.md#sym-988756)

Комментарий исходника

```
Initializes the callstack with a certain number of stack frames.
```

<a id="sym-988740"></a>

## TraceServices::FCallstack::InitEmpty

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 39 · prototype

```
void TraceServices::FCallstack::InitEmpty(uint64 Id)
```

[Разбор связанной реализации](symbols-0989.md#sym-988757)

Комментарий исходника

```
Initializes an empty callstack but with a non-zero id.
```

<a id="sym-988741"></a>

## TraceServices::FCallstack::GetEmptyId

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 42 · prototype

```
uint64 TraceServices::FCallstack::GetEmptyId() const
```

[Разбор связанной реализации](symbols-0989.md#sym-988758)

Комментарий исходника

```
Gets the callstack id of an empty callstack.
```

<a id="sym-988742"></a>

## TraceServices::FCallstack::IsEmpty

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 45 · prototype

```
bool TraceServices::FCallstack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0989.md#sym-988759)

Комментарий исходника

```
Return true if the number of stack frames is zero.
```

<a id="sym-988743"></a>

## TraceServices::FCallstack::Num

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 48 · prototype

```
uint32 TraceServices::FCallstack::Num() const
```

[Разбор связанной реализации](symbols-0989.md#sym-988760)

Комментарий исходника

```
Gets the number of stack frames in callstack.
```

<a id="sym-988744"></a>

## TraceServices::FCallstack::Addr

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 51 · prototype

```
uint64 TraceServices::FCallstack::Addr(uint8 Depth) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988761)

Комментарий исходника

```
Gets the address at a given stack depth.
```

<a id="sym-988745"></a>

## TraceServices::FCallstack::Name

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 54 · prototype

```
const TCHAR * TraceServices::FCallstack::Name(uint8 Depth) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988762)

Комментарий исходника

```
Gets the cached symbol name at a given stack depth.
```

<a id="sym-988746"></a>

## TraceServices::FCallstack::Frame

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 57 · prototype

```
const FStackFrame * TraceServices::FCallstack::Frame(uint8 Depth) const
```

[Разбор связанной реализации](symbols-0989.md#sym-988763)

Комментарий исходника

```
Gets the entire frame at given depth.
```

<a id="sym-988747"></a>

## TraceServices::ICallstacksProvider::~ICallstacksProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 76 · prototype

```
TraceServices::ICallstacksProvider::~ICallstacksProvider()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988748"></a>

## TraceServices::ICallstacksProvider::GetCallstack

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 83 · prototype

```
const FCallstack * TraceServices::ICallstacksProvider::GetCallstack(uint32 CallstackId) const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988749"></a>

## TraceServices::ICallstacksProvider::GetCallstacks

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 90 · prototype

```
void TraceServices::ICallstacksProvider::GetCallstacks(const TArrayView<uint32> & CallstackIds,FCallstack const ** OutCallstacks) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988750"></a>

## TraceServices::ICallstacksProvider::GetCallstackIdForHash

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 97 · prototype

```
uint32 TraceServices::ICallstacksProvider::GetCallstackIdForHash(uint64 CallstackHash) const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988751"></a>

## TraceServices::GetCallstacksProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 102 · prototype

```
FName TraceServices::GetCallstacksProviderName()
```

[Разбор связанной реализации](symbols-0987.md#sym-986645)

<a id="sym-988752"></a>

## TraceServices::ReadCallstacksProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 103 · prototype

```
const ICallstacksProvider * TraceServices::ReadCallstacksProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986646)

<a id="sym-988753"></a>

## TraceServices::FCallstack::FCallstack

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 106 · function

```
TraceServices::FCallstack::FCallstack()
```

AST · строки 106–109

```
107 Инициализирует — : CallstackLenIndex(0)
108 Пустое тело функции.
```

<a id="sym-988754"></a>

## TraceServices::FCallstack::FCallstack

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 112 · function

```
TraceServices::FCallstack::FCallstack(uint64 Id)
```

Передаёт управление InitEmpty с аргументами Id. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает InitEmpty(Id)
```

<a id="sym-988755"></a>

## TraceServices::FCallstack::FCallstack

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 118 · function

```
TraceServices::FCallstack::FCallstack(const FStackFrame * InFirstFrame,uint8 InFrameCount)
```

Передаёт управление Init с аргументами InFirstFrame, InFrameCount. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает Init(InFirstFrame, InFrameCount)
```

<a id="sym-988756"></a>

## TraceServices::FCallstack::Init

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 124 · function

```
void TraceServices::FCallstack::Init(const FStackFrame * InFirstFrame,uint8 InFrameCount)
```

AST · строки 124–128

```
126 Вызывает check((uint64(InFirstFrame) & EntryLenMask) == 0)
127 Записывает в CallstackLenIndex значение (uint64(InFrameCount) << EntryLenShift) | (~EntryLenMask & uint64(InFirstFrame))
```

<a id="sym-988757"></a>

## TraceServices::FCallstack::InitEmpty

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 131 · function

```
void TraceServices::FCallstack::InitEmpty(uint64 Id)
```

AST · строки 131–135

```
133 Вызывает check((Id & EntryLenMask) == 0)
134 Записывает в CallstackLenIndex значение Id & ~EntryLenMask
```

<a id="sym-988758"></a>

## TraceServices::FCallstack::GetEmptyId

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 138 · function

```
uint64 TraceServices::FCallstack::GetEmptyId() const
```

AST · строки 138–141

```
140 Возвращает CallstackLenIndex & ~EntryLenMask
```

<a id="sym-988759"></a>

## TraceServices::FCallstack::IsEmpty

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 144 · function

```
bool TraceServices::FCallstack::IsEmpty() const
```

AST · строки 144–147

```
146 Возвращает (CallstackLenIndex >> EntryLenShift) == 0
```

<a id="sym-988760"></a>

## TraceServices::FCallstack::Num

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 150 · function

```
uint32 TraceServices::FCallstack::Num() const
```

AST · строки 150–153

```
152 Возвращает CallstackLenIndex >> EntryLenShift
```

<a id="sym-988761"></a>

## TraceServices::FCallstack::Addr

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 156 · function

```
uint64 TraceServices::FCallstack::Addr(uint8 Depth) const
```

AST · строки 156–161

```
158 Объявляет — const FStackFrame* FirstFrame = (const FStackFrame *) (~EntryLenMask & CallstackLenIndex);
159 Объявляет — const uint32 FrameCount = Num();
160 Возвращает (Depth < FrameCount) ? (FirstFrame + Depth)->Addr : 0
```

<a id="sym-988762"></a>

## TraceServices::FCallstack::Name

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 164 · function

```
const TCHAR * TraceServices::FCallstack::Name(uint8 Depth) const
```

AST · строки 164–169

```
166 Объявляет — const FStackFrame* FirstFrame = (const FStackFrame*)(~EntryLenMask & CallstackLenIndex);
167 Объявляет — const uint32 FrameCount = Num();
168 Возвращает (Depth < FrameCount) ? (FirstFrame + Depth)->Symbol->Name : 0
```

<a id="sym-988763"></a>

## TraceServices::FCallstack::Frame

Source/Developer/TraceServices/Public/TraceServices/Model/Callstack.h, строка 172 · function

```
const FStackFrame * TraceServices::FCallstack::Frame(uint8 Depth) const
```

AST · строки 172–177

```
174 Объявляет — const FStackFrame* FirstFrame = (const FStackFrame*)(~EntryLenMask & CallstackLenIndex);
175 Объявляет — const uint32 FrameCount = Num();
176 Возвращает (Depth < FrameCount) ? (FirstFrame + Depth) : nullptr
```

<a id="sym-988764"></a>

## TraceServices::IChannelProvider::~IChannelProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Channel.h, строка 26 · prototype

```
TraceServices::IChannelProvider::~IChannelProvider()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988765"></a>

## TraceServices::IChannelProvider::GetChannelCount

Source/Developer/TraceServices/Public/TraceServices/Model/Channel.h, строка 27 · prototype

```
uint64 TraceServices::IChannelProvider::GetChannelCount() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988766"></a>

## TraceServices::IChannelProvider::GetChannels

Source/Developer/TraceServices/Public/TraceServices/Model/Channel.h, строка 28 · prototype

```
const TArray<FChannelEntry> & TraceServices::IChannelProvider::GetChannels() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988767"></a>

## TraceServices::IChannelProvider::GetTimeStamp

Source/Developer/TraceServices/Public/TraceServices/Model/Channel.h, строка 29 · prototype

```
FDateTime TraceServices::IChannelProvider::GetTimeStamp() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988768"></a>

## TraceServices::GetChannelProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/Channel.h, строка 32 · prototype

```
FName TraceServices::GetChannelProviderName()
```

[Разбор связанной реализации](symbols-0987.md#sym-986661)

<a id="sym-988769"></a>

## TraceServices::ReadChannelProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Channel.h, строка 33 · prototype

```
const IChannelProvider * TraceServices::ReadChannelProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986662)

<a id="sym-988770"></a>

## TraceServices::IContextSwitchesProvider::~IContextSwitchesProvider

Source/Developer/TraceServices/Public/TraceServices/Model/ContextSwitches.h, строка 46 · prototype

```
TraceServices::IContextSwitchesProvider::~IContextSwitchesProvider()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988771"></a>

## TraceServices::IContextSwitchesProvider::HasData

Source/Developer/TraceServices/Public/TraceServices/Model/ContextSwitches.h, строка 47 · prototype

```
bool TraceServices::IContextSwitchesProvider::HasData() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988772"></a>

## TraceServices::IContextSwitchesProvider::GetSystemThreadId

Source/Developer/TraceServices/Public/TraceServices/Model/ContextSwitches.h, строка 48 · prototype

```
bool TraceServices::IContextSwitchesProvider::GetSystemThreadId(uint32 ThreadId,uint32 & OutSystemThreadId) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988773"></a>

## TraceServices::IContextSwitchesProvider::GetThreadId

Source/Developer/TraceServices/Public/TraceServices/Model/ContextSwitches.h, строка 49 · prototype

```
bool TraceServices::IContextSwitchesProvider::GetThreadId(uint32 SystemThreadId,uint32 & OutThreadId) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988774"></a>

## TraceServices::IContextSwitchesProvider::GetSystemThreadId

Source/Developer/TraceServices/Public/TraceServices/Model/ContextSwitches.h, строка 50 · prototype

```
bool TraceServices::IContextSwitchesProvider::GetSystemThreadId(uint32 CoreNumber,double Time,uint32 & OutSystemThreadId) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988775"></a>

## TraceServices::IContextSwitchesProvider::GetThreadId

Source/Developer/TraceServices/Public/TraceServices/Model/ContextSwitches.h, строка 51 · prototype

```
bool TraceServices::IContextSwitchesProvider::GetThreadId(uint32 CoreNumber,double Time,uint32 & OutThreadId) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988776"></a>

## TraceServices::IContextSwitchesProvider::GetCoreNumber

Source/Developer/TraceServices/Public/TraceServices/Model/ContextSwitches.h, строка 52 · prototype

```
bool TraceServices::IContextSwitchesProvider::GetCoreNumber(uint32 ThreadId,double Time,uint32 & OutCoreNumber) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988777"></a>

## TraceServices::IContextSwitchesProvider::GetThreadsSerial

Source/Developer/TraceServices/Public/TraceServices/Model/ContextSwitches.h, строка 53 · prototype

```
uint64 TraceServices::IContextSwitchesProvider::GetThreadsSerial() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988778"></a>

## TraceServices::IContextSwitchesProvider::GetCpuCoresSerial

Source/Developer/TraceServices/Public/TraceServices/Model/ContextSwitches.h, строка 54 · prototype

```
uint64 TraceServices::IContextSwitchesProvider::GetCpuCoresSerial() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988779"></a>

## TraceServices::IContextSwitchesProvider::EnumerateCpuCores

Source/Developer/TraceServices/Public/TraceServices/Model/ContextSwitches.h, строка 55 · prototype

```
void TraceServices::IContextSwitchesProvider::EnumerateCpuCores(CpuCoreCallback Callback) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988780"></a>

## TraceServices::IContextSwitchesProvider::EnumerateCpuCoreEvents

Source/Developer/TraceServices/Public/TraceServices/Model/ContextSwitches.h, строка 56 · prototype

```
void TraceServices::IContextSwitchesProvider::EnumerateCpuCoreEvents(uint32 CoreNumber,double StartTime,double EndTime,CpuCoreEventCallback Callback) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988781"></a>

## TraceServices::IContextSwitchesProvider::EnumerateCpuCoreEventsBackwards

Source/Developer/TraceServices/Public/TraceServices/Model/ContextSwitches.h, строка 57 · prototype

```
void TraceServices::IContextSwitchesProvider::EnumerateCpuCoreEventsBackwards(uint32 CoreNumber,double EndTime,double StartTime,CpuCoreEventCallback Callback) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988782"></a>

## TraceServices::IContextSwitchesProvider::EnumerateContextSwitches

Source/Developer/TraceServices/Public/TraceServices/Model/ContextSwitches.h, строка 58 · prototype

```
void TraceServices::IContextSwitchesProvider::EnumerateContextSwitches(uint32 ThreadId,double StartTime,double EndTime,ContextSwitchCallback Callback) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988783"></a>

## TraceServices::GetContextSwitchesProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/ContextSwitches.h, строка 61 · prototype

```
FName TraceServices::GetContextSwitchesProviderName()
```

[Разбор связанной реализации](symbols-0987.md#sym-986693)

<a id="sym-988784"></a>

## TraceServices::ReadContextSwitchesProvider

Source/Developer/TraceServices/Public/TraceServices/Model/ContextSwitches.h, строка 62 · prototype

```
const IContextSwitchesProvider * TraceServices::ReadContextSwitchesProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986694)

<a id="sym-988785"></a>

## TraceServices::FPackageData::FPackageData

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 16 · prototype

```
TraceServices::FPackageData::FPackageData(uint64 InId)
```

[Разбор связанной реализации](symbols-0987.md#sym-986721)

<a id="sym-988786"></a>

## TraceServices::ICookProfilerProvider::~ICookProfilerProvider

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 40 · prototype

```
TraceServices::ICookProfilerProvider::~ICookProfilerProvider()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988787"></a>

## TraceServices::ICookProfilerProvider::BeginRead

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 42 · prototype

```
void TraceServices::ICookProfilerProvider::BeginRead() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988788"></a>

## TraceServices::ICookProfilerProvider::EndRead

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 43 · prototype

```
void TraceServices::ICookProfilerProvider::EndRead() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988789"></a>

## TraceServices::ICookProfilerProvider::ReadAccessCheck

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 44 · prototype

```
void TraceServices::ICookProfilerProvider::ReadAccessCheck() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988790"></a>

## TraceServices::ICookProfilerProvider::GetNumPackages

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 46 · prototype

```
uint32 TraceServices::ICookProfilerProvider::GetNumPackages() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988791"></a>

## TraceServices::ICookProfilerProvider::EnumeratePackages

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 47 · prototype

```
void TraceServices::ICookProfilerProvider::EnumeratePackages(double StartTime,double EndTime,EnumeratePackagesCallback Callback) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988792"></a>

## TraceServices::ICookProfilerProvider::CreateAggregation

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 49 · prototype

```
void TraceServices::ICookProfilerProvider::CreateAggregation(TArray64<FPackageData> & OutPackages) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988793"></a>

## TraceServices::IEditableCookProfilerProvider::~IEditableCookProfilerProvider

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 55 · prototype

```
TraceServices::IEditableCookProfilerProvider::~IEditableCookProfilerProvider()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988794"></a>

## TraceServices::IEditableCookProfilerProvider::BeginEdit

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 57 · prototype

```
void TraceServices::IEditableCookProfilerProvider::BeginEdit() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988795"></a>

## TraceServices::IEditableCookProfilerProvider::EndEdit

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 58 · prototype

```
void TraceServices::IEditableCookProfilerProvider::EndEdit() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988796"></a>

## TraceServices::IEditableCookProfilerProvider::EditAccessCheck

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 59 · prototype

```
void TraceServices::IEditableCookProfilerProvider::EditAccessCheck() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988797"></a>

## TraceServices::IEditableCookProfilerProvider::EditPackage

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 61 · prototype

```
FPackageData * TraceServices::IEditableCookProfilerProvider::EditPackage(uint64 Id)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988798"></a>

## TraceServices::IEditableCookProfilerProvider::AddScopeEntry

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 63 · prototype

```
void TraceServices::IEditableCookProfilerProvider::AddScopeEntry(uint32 ThreadId,uint64 InPackageId,double Timestamp,EPackageEventStatType InType,bool InIsEnterScope)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988799"></a>

## TraceServices::GetCookProfilerProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 66 · prototype

```
FName TraceServices::GetCookProfilerProviderName()
```

[Разбор связанной реализации](symbols-0989.md#sym-988178)

<a id="sym-988800"></a>

## TraceServices::ReadCookProfilerProvider

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 67 · prototype

```
const ICookProfilerProvider * TraceServices::ReadCookProfilerProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988179)

<a id="sym-988801"></a>

## TraceServices::EditCookProfilerProvider

Source/Developer/TraceServices/Public/TraceServices/Model/CookProfilerProvider.h, строка 68 · prototype

```
IEditableCookProfilerProvider * TraceServices::EditCookProfilerProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988180)

<a id="sym-988802"></a>

## TraceServices::ICounter::~ICounter

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 30 · prototype

```
TraceServices::ICounter::~ICounter()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988803"></a>

## TraceServices::ICounter::GetName

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 32 · prototype

```
const TCHAR * TraceServices::ICounter::GetName() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988804"></a>

## TraceServices::ICounter::GetGroup

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 33 · prototype

```
const TCHAR * TraceServices::ICounter::GetGroup() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988805"></a>

## TraceServices::ICounter::GetDescription

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 34 · prototype

```
const TCHAR * TraceServices::ICounter::GetDescription() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988806"></a>

## TraceServices::ICounter::IsFloatingPoint

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 35 · prototype

```
bool TraceServices::ICounter::IsFloatingPoint() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988807"></a>

## TraceServices::ICounter::IsResetEveryFrame

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 36 · function

```
bool TraceServices::ICounter::IsResetEveryFrame() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-988808"></a>

## TraceServices::ICounter::GetDisplayHint

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 37 · prototype

```
ECounterDisplayHint TraceServices::ICounter::GetDisplayHint() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988809"></a>

## TraceServices::ICounter::EnumerateValues

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 38 · prototype

```
void TraceServices::ICounter::EnumerateValues(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,int64)> Callback) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988810"></a>

## TraceServices::ICounter::EnumerateFloatValues

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 39 · prototype

```
void TraceServices::ICounter::EnumerateFloatValues(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,double)> Callback) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988811"></a>

## TraceServices::ICounter::EnumerateOps

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 40 · prototype

```
void TraceServices::ICounter::EnumerateOps(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,ECounterOpType,int64)> Callback) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988812"></a>

## TraceServices::ICounter::EnumerateFloatOps

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 41 · prototype

```
void TraceServices::ICounter::EnumerateFloatOps(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,ECounterOpType,double)> Callback) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988813"></a>

## TraceServices::IEditableCounter::~IEditableCounter

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 52 · prototype

```
TraceServices::IEditableCounter::~IEditableCounter()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988814"></a>

## TraceServices::IEditableCounter::SetName

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 59 · prototype

```
void TraceServices::IEditableCounter::SetName(const TCHAR * Name)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988815"></a>

## TraceServices::IEditableCounter::SetGroup

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 66 · prototype

```
void TraceServices::IEditableCounter::SetGroup(const TCHAR * Group)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988816"></a>

## TraceServices::IEditableCounter::SetDescription

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 73 · prototype

```
void TraceServices::IEditableCounter::SetDescription(const TCHAR * Description)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988817"></a>

## TraceServices::IEditableCounter::SetIsFloatingPoint

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 80 · prototype

```
void TraceServices::IEditableCounter::SetIsFloatingPoint(bool bIsFloatingPoint)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988818"></a>

## TraceServices::IEditableCounter::SetIsResetEveryFrame

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 87 · prototype

```
void TraceServices::IEditableCounter::SetIsResetEveryFrame(bool bInIsResetEveryFrame)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988819"></a>

## TraceServices::IEditableCounter::SetDisplayHint

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 94 · prototype

```
void TraceServices::IEditableCounter::SetDisplayHint(ECounterDisplayHint DisplayHint)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988820"></a>

## TraceServices::IEditableCounter::AddValue

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 102 · prototype

```
void TraceServices::IEditableCounter::AddValue(double Time,int64 Value)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988821"></a>

## TraceServices::IEditableCounter::AddValue

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 110 · prototype

```
void TraceServices::IEditableCounter::AddValue(double Time,double Value)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988822"></a>

## TraceServices::IEditableCounter::SetValue

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 118 · prototype

```
void TraceServices::IEditableCounter::SetValue(double Time,int64 Value)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988823"></a>

## TraceServices::IEditableCounter::SetValue

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 126 · prototype

```
void TraceServices::IEditableCounter::SetValue(double Time,double Value)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988824"></a>

## TraceServices::ICounterProvider::~ICounterProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 133 · prototype

```
TraceServices::ICounterProvider::~ICounterProvider()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988825"></a>

## TraceServices::ICounterProvider::GetCounterCount

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 134 · prototype

```
uint64 TraceServices::ICounterProvider::GetCounterCount() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988826"></a>

## TraceServices::ICounterProvider::ReadCounter

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 135 · prototype

```
bool TraceServices::ICounterProvider::ReadCounter(uint32 CounterId,TFunctionRef<void (const ICounter &)> Callback) const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988827"></a>

## TraceServices::ICounterProvider::EnumerateCounters

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 136 · prototype

```
void TraceServices::ICounterProvider::EnumerateCounters(TFunctionRef<void (uint32,const ICounter &)> Callback) const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988828"></a>

## TraceServices::IEditableCounterProvider::~IEditableCounterProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 146 · prototype

```
TraceServices::IEditableCounterProvider::~IEditableCounterProvider()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988829"></a>

## TraceServices::IEditableCounterProvider::GetCounter

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 154 · prototype

```
const ICounter * TraceServices::IEditableCounterProvider::GetCounter(IEditableCounter * EditableCounter)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988830"></a>

## TraceServices::IEditableCounterProvider::CreateEditableCounter

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 161 · prototype

```
IEditableCounter * TraceServices::IEditableCounterProvider::CreateEditableCounter()
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988831"></a>

## TraceServices::IEditableCounterProvider::AddCounter

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 166 · prototype

```
void TraceServices::IEditableCounterProvider::AddCounter(const ICounter * Counter)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988832"></a>

## TraceServices::GetCounterProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 169 · prototype

```
FName TraceServices::GetCounterProviderName()
```

[Разбор связанной реализации](symbols-0987.md#sym-986767)

<a id="sym-988833"></a>

## TraceServices::ReadCounterProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 170 · prototype

```
const ICounterProvider & TraceServices::ReadCounterProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986768)

<a id="sym-988834"></a>

## TraceServices::EditCounterProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Counters.h, строка 171 · prototype

```
IEditableCounterProvider & TraceServices::EditCounterProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986769)

<a id="sym-988835"></a>

## TraceServices::ICsvProfilerProvider::~ICsvProfilerProvider

Source/Developer/TraceServices/Public/TraceServices/Model/CsvProfilerProvider.h, строка 28 · prototype

```
TraceServices::ICsvProfilerProvider::~ICsvProfilerProvider()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988836"></a>

## TraceServices::ICsvProfilerProvider::EnumerateCaptures

Source/Developer/TraceServices/Public/TraceServices/Model/CsvProfilerProvider.h, строка 29 · prototype

```
void TraceServices::ICsvProfilerProvider::EnumerateCaptures(TFunctionRef<void (const FCaptureInfo &)> Callback) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988837"></a>

## TraceServices::ICsvProfilerProvider::GetTable

Source/Developer/TraceServices/Public/TraceServices/Model/CsvProfilerProvider.h, строка 30 · prototype

```
const IUntypedTable & TraceServices::ICsvProfilerProvider::GetTable(uint32 CaptureId) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988838"></a>

## TraceServices::GetCsvProfilerProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/CsvProfilerProvider.h, строка 33 · prototype

```
FName TraceServices::GetCsvProfilerProviderName()
```

[Разбор связанной реализации](symbols-0989.md#sym-988196)

<a id="sym-988839"></a>

## TraceServices::ReadCsvProfilerProvider

Source/Developer/TraceServices/Public/TraceServices/Model/CsvProfilerProvider.h, строка 34 · prototype

```
const ICsvProfilerProvider * TraceServices::ReadCsvProfilerProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988197)

<a id="sym-988840"></a>

## TraceServices::IDefinitionProvider::~IDefinitionProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Definitions.h, строка 40 · prototype

```
TraceServices::IDefinitionProvider::~IDefinitionProvider()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988841"></a>

## TraceServices::IDefinitionProvider::Create

Source/Developer/TraceServices/Public/TraceServices/Model/Definitions.h, строка 51 · function

```
T * TraceServices::IDefinitionProvider::Create()
```

AST · строки 51–57

```
53 Объявляет — const uint32 Size = sizeof(T);
54 Объявляет — const uint32 Alignment = alignof(T);
55 Объявляет — T* Allocated = (T*) Allocate(Size, Alignment);
56 Возвращает Allocated
```

<a id="sym-988842"></a>

## TraceServices::IDefinitionProvider::Register

Source/Developer/TraceServices/Public/TraceServices/Model/Definitions.h, строка 65 · function

```
void TraceServices::IDefinitionProvider::Register(const T * Instance,const UE::Trace::TEventRef<DefinitionType> & Id)
```

AST · строки 65–69

```
67 Вызывает Stringifiers.FindOrAdd(Id.RefTypeId, &T::ToString)
68 Вызывает AddEntry(Id.GetHash(), Instance)
```

<a id="sym-988843"></a>

## TraceServices::IDefinitionProvider::Get

Source/Developer/TraceServices/Public/TraceServices/Model/Definitions.h, строка 80 · function

```
const T * TraceServices::IDefinitionProvider::Get(const UE::Trace::TEventRef<DefinitionType> & Reference) const
```

AST · строки 80–84

```
82 Объявляет — const void* Value = FindEntry(Reference.GetHash());
83 Возвращает (T*) Value
```

<a id="sym-988844"></a>

## TraceServices::IDefinitionProvider::GetAsString

Source/Developer/TraceServices/Public/TraceServices/Model/Definitions.h, строка 92 · function

```
FString TraceServices::IDefinitionProvider::GetAsString(const UE::Trace::TEventRef<DefinitionType> & Reference) const
```

AST · строки 92–101

```
94 Объявляет — const void* Entry = FindEntry(Reference.GetHash());
95 Объявляет — auto Stringifier = Stringifiers.Find(Reference.RefTypeId);
96 Если (Entry && Stringifier)
98   Возвращает (*Stringifier)(Entry)
100 Возвращает FString()
```

<a id="sym-988845"></a>

## TraceServices::IDefinitionProvider::Allocate

Source/Developer/TraceServices/Public/TraceServices/Model/Definitions.h, строка 104 · prototype

```
void * TraceServices::IDefinitionProvider::Allocate(uint32 Size,uint32 Alignment)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988846"></a>

## TraceServices::IDefinitionProvider::AddEntry

Source/Developer/TraceServices/Public/TraceServices/Model/Definitions.h, строка 105 · prototype

```
void TraceServices::IDefinitionProvider::AddEntry(uint64 Hash,const void * Ptr)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988847"></a>

## TraceServices::IDefinitionProvider::FindEntry

Source/Developer/TraceServices/Public/TraceServices/Model/Definitions.h, строка 106 · prototype

```
const void * TraceServices::IDefinitionProvider::FindEntry(uint64 Hash) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988848"></a>

## TraceServices::GetDefinitionProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/Definitions.h, строка 113 · prototype

```
FName TraceServices::GetDefinitionProviderName()
```

[Разбор связанной реализации](symbols-0987.md#sym-986922)

<a id="sym-988849"></a>

## TraceServices::ReadDefinitionProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Definitions.h, строка 114 · prototype

```
const IDefinitionProvider * TraceServices::ReadDefinitionProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986923)

<a id="sym-988850"></a>

## TraceServices::EditDefinitionProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Definitions.h, строка 115 · prototype

```
IDefinitionProvider * TraceServices::EditDefinitionProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986924)

<a id="sym-988851"></a>

## TraceServices::IDiagnosticsProvider::~IDiagnosticsProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Diagnostics.h, строка 33 · prototype

```
TraceServices::IDiagnosticsProvider::~IDiagnosticsProvider()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988852"></a>

## TraceServices::IDiagnosticsProvider::IsSessionInfoAvailable

Source/Developer/TraceServices/Public/TraceServices/Model/Diagnostics.h, строка 35 · prototype

```
bool TraceServices::IDiagnosticsProvider::IsSessionInfoAvailable() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988853"></a>

## TraceServices::IDiagnosticsProvider::GetSessionInfo

Source/Developer/TraceServices/Public/TraceServices/Model/Diagnostics.h, строка 37 · prototype

```
const FSessionInfo & TraceServices::IDiagnosticsProvider::GetSessionInfo() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988854"></a>

## TraceServices::GetDiagnosticsProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/Diagnostics.h, строка 40 · prototype

```
FName TraceServices::GetDiagnosticsProviderName()
```

[Разбор связанной реализации](symbols-0987.md#sym-986940)

<a id="sym-988855"></a>

## TraceServices::ReadDiagnosticsProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Diagnostics.h, строка 41 · prototype

```
const IDiagnosticsProvider * TraceServices::ReadDiagnosticsProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986941)

<a id="sym-988856"></a>

## TraceServices::IFrameProvider::~IFrameProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Frames.h, строка 28 · prototype

```
TraceServices::IFrameProvider::~IFrameProvider()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988857"></a>

## TraceServices::IFrameProvider::GetFrameCount

Source/Developer/TraceServices/Public/TraceServices/Model/Frames.h, строка 35 · prototype

```
uint64 TraceServices::IFrameProvider::GetFrameCount(ETraceFrameType FrameType) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988858"></a>

## TraceServices::IFrameProvider::EnumerateFrames

Source/Developer/TraceServices/Public/TraceServices/Model/Frames.h, строка 44 · prototype

```
void TraceServices::IFrameProvider::EnumerateFrames(ETraceFrameType FrameType,uint64 Start,uint64 End,TFunctionRef<void (const FFrame &)> Callback) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988859"></a>

## TraceServices::IFrameProvider::EnumerateFrames

Source/Developer/TraceServices/Public/TraceServices/Model/Frames.h, строка 53 · prototype

```
void TraceServices::IFrameProvider::EnumerateFrames(ETraceFrameType FrameType,double StartTime,double EndTime,TFunctionRef<void (const FFrame &)> Callback) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988860"></a>

## TraceServices::IFrameProvider::GetFrameStartTimes

Source/Developer/TraceServices/Public/TraceServices/Model/Frames.h, строка 60 · prototype

```
const TArray64<double> & TraceServices::IFrameProvider::GetFrameStartTimes(ETraceFrameType FrameType) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988861"></a>

## TraceServices::IFrameProvider::GetFrameFromTime

Source/Developer/TraceServices/Public/TraceServices/Model/Frames.h, строка 70 · prototype

```
bool TraceServices::IFrameProvider::GetFrameFromTime(ETraceFrameType FrameType,double Time,FFrame & OutFrame) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988862"></a>

## TraceServices::IFrameProvider::GetFrame

Source/Developer/TraceServices/Public/TraceServices/Model/Frames.h, строка 78 · prototype

```
const FFrame * TraceServices::IFrameProvider::GetFrame(ETraceFrameType FrameType,uint64 Index) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988863"></a>

## TraceServices::IFrameProvider::GetFrameNumberForTimestamp

Source/Developer/TraceServices/Public/TraceServices/Model/Frames.h, строка 87 · prototype

```
uint32 TraceServices::IFrameProvider::GetFrameNumberForTimestamp(ETraceFrameType FrameType,double Time) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988864"></a>

## TraceServices::GetFrameProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/Frames.h, строка 90 · prototype

```
FName TraceServices::GetFrameProviderName()
```

[Разбор связанной реализации](symbols-0987.md#sym-986982)

<a id="sym-988865"></a>

## TraceServices::ReadFrameProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Frames.h, строка 91 · prototype

```
const IFrameProvider & TraceServices::ReadFrameProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986983)

<a id="sym-988866"></a>

## TraceServices::GetFileActivityTypeString

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 37 · prototype

```
const TCHAR * TraceServices::GetFileActivityTypeString(EFileActivityType ActivityType)
```

[Разбор связанной реализации](symbols-0987.md#sym-986960)

<a id="sym-988867"></a>

## TraceServices::IFileActivityProvider::~IFileActivityProvider

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 60 · prototype

```
TraceServices::IFileActivityProvider::~IFileActivityProvider()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988868"></a>

## TraceServices::IFileActivityProvider::EnumerateFileActivity

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 61 · prototype

```
void TraceServices::IFileActivityProvider::EnumerateFileActivity(TFunctionRef<bool (const FFileInfo &,const Timeline &)> Callback) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988869"></a>

## TraceServices::IFileActivityProvider::GetFileActivityTable

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 62 · prototype

```
const ITable<FFileActivity> & TraceServices::IFileActivityProvider::GetFileActivityTable() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988870"></a>

## TraceServices::GetLoadTimeProfilerObjectEventTypeString

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 164 · prototype

```
const TCHAR * TraceServices::GetLoadTimeProfilerObjectEventTypeString(ELoadTimeProfilerObjectEventType EventType)
```

[Разбор связанной реализации](symbols-0988.md#sym-987041)

<a id="sym-988871"></a>

## TraceServices::ILoadTimeProfilerProvider::~ILoadTimeProfilerProvider

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 172 · prototype

```
TraceServices::ILoadTimeProfilerProvider::~ILoadTimeProfilerProvider()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988872"></a>

## TraceServices::ILoadTimeProfilerProvider::GetTimelineCount

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 173 · prototype

```
uint32 TraceServices::ILoadTimeProfilerProvider::GetTimelineCount() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988873"></a>

## TraceServices::ILoadTimeProfilerProvider::GetCpuThreadTimelineIndex

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 174 · prototype

```
bool TraceServices::ILoadTimeProfilerProvider::GetCpuThreadTimelineIndex(uint32 ThreadId,uint32 & OutTimelineIndex) const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988874"></a>

## TraceServices::ILoadTimeProfilerProvider::ReadTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 175 · prototype

```
bool TraceServices::ILoadTimeProfilerProvider::ReadTimeline(uint32 Index,TFunctionRef<void (const CpuTimeline &)> Callback) const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988875"></a>

## TraceServices::ILoadTimeProfilerProvider::CreateEventAggregation

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 176 · prototype

```
ITable<FLoadTimeProfilerAggregatedStats> * TraceServices::ILoadTimeProfilerProvider::CreateEventAggregation(double IntervalStart,double IntervalEnd) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988876"></a>

## TraceServices::ILoadTimeProfilerProvider::CreateObjectTypeAggregation

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 177 · prototype

```
ITable<FLoadTimeProfilerAggregatedStats> * TraceServices::ILoadTimeProfilerProvider::CreateObjectTypeAggregation(double IntervalStart,double IntervalEnd) const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988877"></a>

## TraceServices::ILoadTimeProfilerProvider::CreatePackageDetailsTable

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 178 · prototype

```
ITable<FPackagesTableRow> * TraceServices::ILoadTimeProfilerProvider::CreatePackageDetailsTable(double IntervalStart,double IntervalEnd) const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988878"></a>

## TraceServices::ILoadTimeProfilerProvider::CreateExportDetailsTable

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 179 · prototype

```
ITable<FExportsTableRow> * TraceServices::ILoadTimeProfilerProvider::CreateExportDetailsTable(double IntervalStart,double IntervalEnd) const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988879"></a>

## TraceServices::ILoadTimeProfilerProvider::CreateRequestsTable

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 180 · prototype

```
ITable<FRequestsTableRow> * TraceServices::ILoadTimeProfilerProvider::CreateRequestsTable(double IntervalStart,double IntervalEnd) const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988880"></a>

## TraceServices::ILoadTimeProfilerProvider::GetRequestsTable

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 181 · prototype

```
const ITable<FLoadRequest> & TraceServices::ILoadTimeProfilerProvider::GetRequestsTable() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988881"></a>

## TraceServices::GetLoadTimeProfilerProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 184 · prototype

```
FName TraceServices::GetLoadTimeProfilerProviderName()
```

[Разбор связанной реализации](symbols-0989.md#sym-988214)

<a id="sym-988882"></a>

## TraceServices::ReadLoadTimeProfilerProvider

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 185 · prototype

```
const ILoadTimeProfilerProvider * TraceServices::ReadLoadTimeProfilerProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988215)

<a id="sym-988883"></a>

## TraceServices::GetFileActivityProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 187 · prototype

```
FName TraceServices::GetFileActivityProviderName()
```

[Разбор связанной реализации](symbols-0989.md#sym-988216)

<a id="sym-988884"></a>

## TraceServices::ReadFileActivityProvider

Source/Developer/TraceServices/Public/TraceServices/Model/LoadTimeProfiler.h, строка 188 · prototype

```
const IFileActivityProvider * TraceServices::ReadFileActivityProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988217)

<a id="sym-988885"></a>

## TraceServices::ILogProvider::~ILogProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 37 · prototype

```
TraceServices::ILogProvider::~ILogProvider()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988886"></a>

## TraceServices::ILogProvider::GetMessageCount

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 44 · prototype

```
uint64 TraceServices::ILogProvider::GetMessageCount() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988887"></a>

## TraceServices::ILogProvider::ReadMessage

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 55 · prototype

```
bool TraceServices::ILogProvider::ReadMessage(uint64 Index,TFunctionRef<void (const FLogMessageInfo &)> Callback) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988888"></a>

## TraceServices::ILogProvider::EnumerateMessagesByIndex

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 66 · prototype

```
void TraceServices::ILogProvider::EnumerateMessagesByIndex(uint64 StartIndex,uint64 EndIndex,TFunctionRef<void (const FLogMessageInfo &)> Callback) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988889"></a>

## TraceServices::ILogProvider::EnumerateMessages

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 77 · prototype

```
void TraceServices::ILogProvider::EnumerateMessages(double StartTime,double EndTime,TFunctionRef<void (const FLogMessageInfo &)> Callback) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988890"></a>

## TraceServices::ILogProvider::ReverseEnumerateMessages

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 89 · prototype

```
void TraceServices::ILogProvider::ReverseEnumerateMessages(double StartTime,double EndTime,TFunctionRef<bool (const FLogMessageInfo &)> Callback) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988891"></a>

## TraceServices::ILogProvider::LowerBoundByTime

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 99 · function

```
uint64 TraceServices::ILogProvider::LowerBoundByTime(double Time) const
```

AST · строки 99–99

```
99 Возвращает ~0ull
```

<a id="sym-988892"></a>

## TraceServices::ILogProvider::UpperBoundByTime

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 109 · function

```
uint64 TraceServices::ILogProvider::UpperBoundByTime(double Time) const
```

AST · строки 109–109

```
109 Возвращает ~0ull
```

<a id="sym-988893"></a>

## TraceServices::ILogProvider::BinarySearchClosestByTime

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 120 · function

```
uint64 TraceServices::ILogProvider::BinarySearchClosestByTime(double Time) const
```

AST · строки 120–120

```
120 Возвращает ~0ull
```

<a id="sym-988894"></a>

## TraceServices::ILogProvider::GetMessageSpecCount

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 127 · function

```
uint64 TraceServices::ILogProvider::GetMessageSpecCount() const
```

AST · строки 127–127

```
127 Возвращает 0
```

<a id="sym-988895"></a>

## TraceServices::ILogProvider::GetCategoryCount

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 134 · prototype

```
uint64 TraceServices::ILogProvider::GetCategoryCount() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988896"></a>

## TraceServices::ILogProvider::EnumerateCategories

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 143 · prototype

```
void TraceServices::ILogProvider::EnumerateCategories(TFunctionRef<void (const FLogCategoryInfo &)> Callback) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988897"></a>

## TraceServices::ILogProvider::GetMessagesTable

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 150 · prototype

```
const IUntypedTable & TraceServices::ILogProvider::GetMessagesTable() const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988898"></a>

## TraceServices::ILogProvider::GetInsertCount

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 157 · function

```
uint64 TraceServices::ILogProvider::GetInsertCount() const
```

AST · строки 157–157

```
157 Возвращает 0
```

<a id="sym-988899"></a>

## TraceServices::ILogProvider::GetUnknownSpecTotalCount

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 164 · function

```
uint64 TraceServices::ILogProvider::GetUnknownSpecTotalCount() const
```

AST · строки 164–164

```
164 Возвращает 0
```

<a id="sym-988900"></a>

## TraceServices::ILogProvider::GetUnresolvedSpecCount

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 171 · function

```
uint64 TraceServices::ILogProvider::GetUnresolvedSpecCount() const
```

AST · строки 171–171

```
171 Возвращает 0
```

<a id="sym-988901"></a>

## TraceServices::IEditableLogProvider::~IEditableLogProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 178 · prototype

```
TraceServices::IEditableLogProvider::~IEditableLogProvider()
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988902"></a>

## TraceServices::IEditableLogProvider::RegisterCategory

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 185 · prototype

```
uint64 TraceServices::IEditableLogProvider::RegisterCategory()
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988903"></a>

## TraceServices::IEditableLogProvider::GetCategory

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 193 · prototype

```
FLogCategoryInfo & TraceServices::IEditableLogProvider::GetCategory(uint64 CategoryPointer)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988904"></a>

## TraceServices::IEditableLogProvider::UpdateMessageCategory

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 201 · prototype

```
void TraceServices::IEditableLogProvider::UpdateMessageCategory(uint64 LogPoint,uint64 InCategoryPointer)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988905"></a>

## TraceServices::IEditableLogProvider::UpdateMessageFormatString

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 209 · prototype

```
void TraceServices::IEditableLogProvider::UpdateMessageFormatString(uint64 LogPoint,const TCHAR * InFormatString)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988906"></a>

## TraceServices::IEditableLogProvider::UpdateMessageFile

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 218 · prototype

```
void TraceServices::IEditableLogProvider::UpdateMessageFile(uint64 LogPoint,const TCHAR * InFile,int32 InLine)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988907"></a>

## TraceServices::IEditableLogProvider::UpdateMessageVerbosity

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 226 · prototype

```
void TraceServices::IEditableLogProvider::UpdateMessageVerbosity(uint64 LogPoint,ELogVerbosity::Type InVerbosity)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988908"></a>

## TraceServices::IEditableLogProvider::UpdateMessageSpec

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 238 · prototype

```
void TraceServices::IEditableLogProvider::UpdateMessageSpec(uint64 LogPoint,uint64 InCategoryPointer,const TCHAR * InFormatString,const TCHAR * InFile,int32 InLine,ELogVerbosity::Type InVerbosity)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988909"></a>

## TraceServices::IEditableLogProvider::UpdateMessageSpec

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 243 · function

```
void TraceServices::IEditableLogProvider::UpdateMessageSpec(uint64 LogPoint)
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-988910"></a>

## TraceServices::IEditableLogProvider::AppendMessage

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 253 · function

```
void TraceServices::IEditableLogProvider::AppendMessage(uint64 LogPoint,double Time,const uint8 * FormatArgs)
```

AST · строки 253–253

```
253 Пустое тело функции.
```

<a id="sym-988911"></a>

## TraceServices::IEditableLogProvider::AppendMessage

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 262 · function

```
void TraceServices::IEditableLogProvider::AppendMessage(uint64 LogPoint,double Time,TArrayView<const uint8> FormatArgsView)
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-988912"></a>

## TraceServices::IEditableLogProvider::AppendMessage

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 271 · prototype

```
void TraceServices::IEditableLogProvider::AppendMessage(uint64 LogPoint,double Time,const TCHAR * StoredText)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988913"></a>

## TraceServices::GetLogProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 274 · prototype

```
FName TraceServices::GetLogProviderName()
```

[Разбор связанной реализации](symbols-0988.md#sym-987111)

<a id="sym-988914"></a>

## TraceServices::ReadLogProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 275 · prototype

```
const ILogProvider & TraceServices::ReadLogProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987112)

<a id="sym-988915"></a>

## TraceServices::EditLogProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 276 · prototype

```
IEditableLogProvider & TraceServices::EditLogProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987113)

<a id="sym-988916"></a>

## TraceServices::FormatString

Source/Developer/TraceServices/Public/TraceServices/Model/Log.h, строка 277 · prototype

```
void TraceServices::FormatString(TCHAR * OutputString,uint32 OutputStringCount,const TCHAR * FormatString,const uint8 * FormatArgs)
```

[Разбор связанной реализации](symbols-0988.md#sym-987114)

<a id="sym-988917"></a>

## TraceServices::IMemoryProvider::~IMemoryProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 73 · prototype

```
TraceServices::IMemoryProvider::~IMemoryProvider()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988918"></a>

## TraceServices::IMemoryProvider::BeginRead

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 75 · prototype

```
void TraceServices::IMemoryProvider::BeginRead() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988919"></a>

## TraceServices::IMemoryProvider::EndRead

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 76 · prototype

```
void TraceServices::IMemoryProvider::EndRead() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988920"></a>

## TraceServices::IMemoryProvider::ReadAccessCheck

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 77 · prototype

```
void TraceServices::IMemoryProvider::ReadAccessCheck() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988921"></a>

## TraceServices::IMemoryProvider::IsInitialized

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 82 · prototype

```
bool TraceServices::IMemoryProvider::IsInitialized() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988922"></a>

## TraceServices::IMemoryProvider::IsCompleted

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 88 · prototype

```
bool TraceServices::IMemoryProvider::IsCompleted() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988923"></a>

## TraceServices::IMemoryProvider::GetTagSerial

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 94 · prototype

```
uint32 TraceServices::IMemoryProvider::GetTagSerial() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988924"></a>

## TraceServices::IMemoryProvider::GetTagCount

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 100 · prototype

```
uint32 TraceServices::IMemoryProvider::GetTagCount() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988925"></a>

## TraceServices::IMemoryProvider::EnumerateTags

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 106 · prototype

```
void TraceServices::IMemoryProvider::EnumerateTags(TFunctionRef<void (const FMemoryTagInfo &)> Callback) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988926"></a>

## TraceServices::IMemoryProvider::EnumerateTags

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 112 · prototype

```
void TraceServices::IMemoryProvider::EnumerateTags(FMemoryTagSetId TagSetId,TFunctionRef<void (const FMemoryTagInfo &)> Callback) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988927"></a>

## TraceServices::IMemoryProvider::GetTag

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 119 · prototype

```
const FMemoryTagInfo * TraceServices::IMemoryProvider::GetTag(FMemoryTagId TagId) const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988928"></a>

## TraceServices::IMemoryProvider::GetTagSampleCount

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 127 · prototype

```
uint64 TraceServices::IMemoryProvider::GetTagSampleCount(FMemoryTrackerId Tracker,FMemoryTagId TagId) const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988929"></a>

## TraceServices::IMemoryProvider::GetTrackerCount

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 133 · prototype

```
uint32 TraceServices::IMemoryProvider::GetTrackerCount() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988930"></a>

## TraceServices::IMemoryProvider::EnumerateTrackers

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 139 · prototype

```
void TraceServices::IMemoryProvider::EnumerateTrackers(TFunctionRef<void (const FMemoryTrackerInfo &)> Callback) const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988931"></a>

## TraceServices::IMemoryProvider::GetTagSetCount

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 145 · prototype

```
uint32 TraceServices::IMemoryProvider::GetTagSetCount() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988932"></a>

## TraceServices::IMemoryProvider::EnumerateTagSets

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 151 · prototype

```
void TraceServices::IMemoryProvider::EnumerateTagSets(TFunctionRef<void (const FMemoryTagSetInfo &)> Callback) const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988933"></a>

## TraceServices::IMemoryProvider::EnumerateTagSamples

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 161 · prototype

```
void TraceServices::IMemoryProvider::EnumerateTagSamples(FMemoryTrackerId Tracker,FMemoryTagId TagId,double StartTime,double EndTime,bool bIncludeRangeNeighbors,TFunctionRef<void (double Time,double Duration,const FMemoryTagSample &)> Callback) const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988934"></a>

## TraceServices::GetMemoryProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 164 · prototype

```
FName TraceServices::GetMemoryProviderName()
```

[Разбор связанной реализации](symbols-0988.md#sym-987174)

<a id="sym-988935"></a>

## TraceServices::ReadMemoryProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Memory.h, строка 165 · prototype

```
const IMemoryProvider * TraceServices::ReadMemoryProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987175)

<a id="sym-988936"></a>

## TraceServices::FMetadataSchema::FBuilder::FBuilder

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 40 · function

```
TraceServices::FMetadataSchema::FBuilder::FBuilder(FField * InBuffer,uint8 InMaxFieldCount)
```

AST · строки 40–43

```
41 Инициализирует — : Buffer(InBuffer), MaxFieldCount(InMaxFieldCount), CurrentFieldCount(0), CurrentOffset(0)
42 Пустое тело функции.
```

<a id="sym-988937"></a>

## TraceServices::FMetadataSchema::FBuilder::AddField

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 46 · function

```
FBuilder & TraceServices::FMetadataSchema::FBuilder::AddField(FName FieldName,EFieldType Type)
```

Границы Ctags · строки 46–56

```
48 Вызывает check(CurrentFieldCount < MaxFieldCount)
49 Объявляет — FField* Field = &Buffer[CurrentFieldCount++];
50 Записывает в Field->Name значение FieldName
51 Записывает в Field->Type значение Type
52 Записывает в Field->Offset значение CurrentOffset
53 Записывает в Field->Size значение sizeof(T)
54 Обновляет CurrentOffset операцией += с sizeof(T)
55 Возвращает *this
```

<a id="sym-988938"></a>

## TraceServices::FMetadataSchema::FBuilder::Finish

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 58 · function

```
void TraceServices::FMetadataSchema::FBuilder::Finish()
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-988939"></a>

## TraceServices::FMetadataSchema::FWriter::FWriter

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 74 · function

```
TraceServices::FMetadataSchema::FWriter::FWriter(const FField * InBuffer,uint8 InFieldCount)
```

AST · строки 74–77

```
75 Инициализирует — : Buffer(InBuffer), FieldCount(InFieldCount), Offset(0)
76 Пустое тело функции.
```

<a id="sym-988940"></a>

## TraceServices::FMetadataSchema::FWriter::WriteField

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 80 · function

```
void TraceServices::FMetadataSchema::FWriter::WriteField(uint8 Index,const void * Src,uint8 Size,ArrayType & Dst)
```

AST · строки 80–89

```
82 Объявляет — const FField& Field = Buffer[Index];
83 Если (Dst.Num() < Field.Offset + Size)
85   Вызывает Dst.AddZeroed(Size)
87 Объявляет — void* Dest = Dst.GetData() + Field.Offset;
88 Вызывает FMemory::Memcpy(Dest, Src, Size)
```

<a id="sym-988941"></a>

## TraceServices::FMetadataSchema::FReader::FReader

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 102 · function

```
TraceServices::FMetadataSchema::FReader::FReader(const FField * InBuffer,uint8 InFieldCount)
```

AST · строки 102–104

```
103 Инициализирует — : Buffer(InBuffer), FieldCount(InFieldCount)
104 Пустое тело функции.
```

<a id="sym-988942"></a>

## TraceServices::FMetadataSchema::FReader::GetFieldCount

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 106 · function

```
uint8 TraceServices::FMetadataSchema::FReader::GetFieldCount() const
```

AST · строки 106–106

```
106 Возвращает FieldCount
```

<a id="sym-988943"></a>

## TraceServices::FMetadataSchema::FReader::GetFieldDesc

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 107 · function

```
const FField & TraceServices::FMetadataSchema::FReader::GetFieldDesc(uint8 Index) const
```

Возвращает результат индексирования Buffer значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Buffer.

Границы Ctags · строки 107–107

```
107 Возвращает Buffer[Index]
```

<a id="sym-988944"></a>

## TraceServices::FMetadataSchema::FReader::GetString

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 109 · function

```
FString TraceServices::FMetadataSchema::FReader::GetString(uint8 * MetaData,uint8 Index) const
```

AST · строки 109–160

```
111 Объявляет — const FField& Field = Buffer[Index];
112 Выбор ветви — switch (Field.Type)
114   Ветка EFieldType::Integer
116     Выбор ветви — switch (Field.Size)
118       Ветка 1
118         Возвращает FString::FromInt(*GetValue<uint8>(MetaData, Index))
119       Ветка 2
119         Возвращает FString::FromInt(*GetValue<uint16>(MetaData, Index))
120       Ветка 4
120         Возвращает FString::FromInt(*GetValue<uint32>(MetaData, Index))
121       Ветка default
121         Возвращает FString::Printf(TEXT("%llu"), *GetValue<uint64>(MetaData, Index))
124   Ветка EFieldType::SignedInteger
126     Выбор ветви — switch (Field.Size)
128       Ветка 1
128         Возвращает FString::FromInt(*GetValue<int8>(MetaData, Index))
129       Ветка 2
129         Возвращает FString::FromInt(*GetValue<int16>(MetaData, Index))
130       Ветка 4
130         Возвращает FString::FromInt(*GetValue<int32>(MetaData, Index))
131       Ветка default
131         Возвращает FString::Printf(TEXT("%lli"), *GetValue<int64>(MetaData, Index))
134   Ветка EFieldType::FloatingPoint
136     Выбор ветви — switch (Field.Size)
138       Ветка 4
138         Возвращает FString::Format(TEXT("{0}"), {*GetValue<float>(MetaData, Index)})
139       Ветка default
139         Возвращает FString::Format(TEXT("{0}"), {*GetValue<double>(MetaData, Index)})
142   Ветка EFieldType::WideStringPtr
144     Объявляет — const TCHAR* String = *GetValue<TCHAR*>(MetaData, Index);
145     Возвращает FString(String)
147   Ветка EFieldType::Reference
149     Выбор ветви — switch (Field.Size)
151       Ветка 1
151         Объявляет — const auto* Ref = GetValueAs<UE::Trace::FEventRef8>(MetaData, Index);
151         Возвращает FString::Format(TEXT("Ref({0},{1})"), {Ref->RefTypeId, Ref->Id})
152       Ветка 2
152         Объявляет — const auto* Ref = GetValueAs<UE::Trace::FEventRef16>(MetaData, Index);
152         Возвращает FString::Format(TEXT("Ref({0},{1})"), {Ref->RefTypeId, Ref->Id})
153       Ветка 4
153         Объявляет — const auto* Ref = GetValueAs<UE::Trace::FEventRef32>(MetaData, Index);
153         Возвращает FString::Format(TEXT("Ref({0},{1})"), {Ref->RefTypeId, Ref->Id})
154       Ветка default
154         Объявляет — const auto* Ref = GetValueAs<UE::Trace::FEventRef64>(MetaData, Index);
154         Возвращает FString::Format(TEXT("Ref({0},{1})"), {Ref->RefTypeId, Ref->Id})
158 Вызывает checkNoEntry()
159 Возвращает FString()
```

<a id="sym-988945"></a>

## TraceServices::FMetadataSchema::FReader::GetText

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 162 · function

```
FText TraceServices::FMetadataSchema::FReader::GetText(uint8 * MetaData,uint8 Index) const
```

AST · строки 162–216

```
164 Объявляет — const FField& Field = Buffer[Index];
165 Выбор ветви — switch (Field.Type)
167   Ветка EFieldType::Integer
169     Выбор ветви — switch (Field.Size)
171       Ветка 1
171         Возвращает FText::AsNumber(*GetValue<uint8>(MetaData, Index))
172       Ветка 2
172         Возвращает FText::AsNumber(*GetValue<uint16>(MetaData, Index))
173       Ветка 4
173         Возвращает FText::AsNumber(*GetValue<uint32>(MetaData, Index))
174       Ветка default
174         Возвращает FText::AsNumber(*GetValue<uint64>(MetaData, Index))
177     Выходит из ближайшего цикла или switch — break;
178   Ветка EFieldType::SignedInteger
180     Выбор ветви — switch (Field.Size)
182       Ветка 1
182         Возвращает FText::AsNumber(*GetValue<int8>(MetaData, Index))
183       Ветка 2
183         Возвращает FText::AsNumber(*GetValue<int16>(MetaData, Index))
184       Ветка 4
184         Возвращает FText::AsNumber(*GetValue<int32>(MetaData, Index))
185       Ветка default
185         Возвращает FText::AsNumber(*GetValue<int64>(MetaData, Index))
188   Ветка EFieldType::FloatingPoint
190     Выбор ветви — switch (Field.Size)
192       Ветка 4
192         Возвращает FText::AsNumber(*GetValue<float>(MetaData, Index))
193       Ветка default
193         Возвращает FText::AsNumber(*GetValue<double>(MetaData, Index))
196   Ветка EFieldType::WideStringPtr
198     Объявляет — const TCHAR* String = *GetValue<TCHAR*>(MetaData, Index);
199     Возвращает FText::FromString(FString(String))
201     Выходит из ближайшего цикла или switch — break;
202   Ветка EFieldType::Reference
204     Объявляет — static const FTextFormat Fmt = FTextFormat::FromString(TEXT("Ref({0},{1})"));
205     Выбор ветви — switch (Field.Size)
207       Ветка 1
207         Объявляет — const auto* Ref = GetValueAs<UE::Trace::FEventRef8>(MetaData, Index);
207         Возвращает FText::Format(Fmt, Ref->RefTypeId, Ref->Id)
208       Ветка 2
208         Объявляет — const auto* Ref = GetValueAs<UE::Trace::FEventRef16>(MetaData, Index);
208         Возвращает FText::Format(Fmt, Ref->RefTypeId, Ref->Id)
209       Ветка 4
209         Объявляет — const auto* Ref = GetValueAs<UE::Trace::FEventRef32>(MetaData, Index);
209         Возвращает FText::Format(Fmt, Ref->RefTypeId, Ref->Id)
210       Ветка default
210         Объявляет — const auto* Ref = GetValueAs<UE::Trace::FEventRef64>(MetaData, Index);
210         Возвращает FText::Format(Fmt, Ref->RefTypeId, Ref->Id)
214 Вызывает checkNoEntry()
215 Возвращает FText()
```

<a id="sym-988946"></a>

## TraceServices::FMetadataSchema::FReader::GetValueAs

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 219 · function

```
const T * TraceServices::FMetadataSchema::FReader::GetValueAs(const uint8 * Metadata,uint8 Index) const
```

AST · строки 219–222

```
221 Возвращает GetValue<T>(Metadata, Index)
```

<a id="sym-988947"></a>

## TraceServices::FMetadataSchema::FReader::GetValue

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 226 · function

```
const T * TraceServices::FMetadataSchema::FReader::GetValue(const uint8 * Metadata,uint8 Index) const
```

AST · строки 226–230

```
228 Объявляет — const FField& Field = Buffer[Index];
229 Возвращает (T*)(Metadata + Field.Offset)
```

<a id="sym-988948"></a>

## TraceServices::FMetadataSchema::FMetadataSchema

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 237 · function

```
TraceServices::FMetadataSchema::FMetadataSchema(uint8 InFieldCount)
```

Передаёт управление Fields.AddZeroed с аргументами InFieldCount. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает Fields.AddZeroed(InFieldCount)
```

<a id="sym-988949"></a>

## TraceServices::FMetadataSchema::FMetadataSchema

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 242 · function

```
TraceServices::FMetadataSchema::FMetadataSchema(const FMetadataSchema & InSchema)
```

AST · строки 242–246

```
243 Инициализирует — : Fields(InSchema.Fields)
245 Вызывает check(Fields.Num() < 256)
```

<a id="sym-988950"></a>

## TraceServices::FMetadataSchema::Builder

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 248 · function

```
FBuilder TraceServices::FMetadataSchema::Builder()
```

AST · строки 248–251

```
250 Возвращает FBuilder(Fields.GetData(), static_cast<uint8>(Fields.Num()))
```

<a id="sym-988951"></a>

## TraceServices::FMetadataSchema::Writer

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 253 · function

```
FWriter TraceServices::FMetadataSchema::Writer() const
```

AST · строки 253–256

```
255 Возвращает FWriter(Fields.GetData(), static_cast<uint8>(Fields.Num()))
```

<a id="sym-988952"></a>

## TraceServices::FMetadataSchema::Reader

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 258 · function

```
FReader TraceServices::FMetadataSchema::Reader() const
```

AST · строки 258–261

```
260 Возвращает FReader(Fields.GetData(), static_cast<uint8>(Fields.Num()))
```

<a id="sym-988953"></a>

## TraceServices::FMetadataSchema::FMetadataSchema

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 264 · prototype

```
TraceServices::FMetadataSchema::FMetadataSchema()
```

Явное объявление · строки 264–264

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-988954"></a>

## TraceServices::IMetadataProvider::~IMetadataProvider

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 275 · prototype

```
TraceServices::IMetadataProvider::~IMetadataProvider()
```

Явное объявление · строки 275–275

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988955"></a>

## TraceServices::IMetadataProvider::BeginRead

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 277 · prototype

```
void TraceServices::IMetadataProvider::BeginRead() const
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988956"></a>

## TraceServices::IMetadataProvider::EndRead

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 278 · prototype

```
void TraceServices::IMetadataProvider::EndRead() const
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988957"></a>

## TraceServices::IMetadataProvider::ReadAccessCheck

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 279 · prototype

```
void TraceServices::IMetadataProvider::ReadAccessCheck() const
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988958"></a>

## TraceServices::IMetadataProvider::GetRegisteredMetadataType

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 281 · prototype

```
uint16 TraceServices::IMetadataProvider::GetRegisteredMetadataType(FName Name) const
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988959"></a>

## TraceServices::IMetadataProvider::GetRegisteredMetadataName

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 282 · prototype

```
FName TraceServices::IMetadataProvider::GetRegisteredMetadataName(uint16 Type) const
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988960"></a>

## TraceServices::IMetadataProvider::GetRegisteredMetadataSchema

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 283 · prototype

```
const FMetadataSchema * TraceServices::IMetadataProvider::GetRegisteredMetadataSchema(uint16) const
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988961"></a>

## TraceServices::IMetadataProvider::GetMetadataStackSize

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 285 · prototype

```
uint32 TraceServices::IMetadataProvider::GetMetadataStackSize(uint32 InThreadId,uint32 InMetadataId) const
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988962"></a>

## TraceServices::IMetadataProvider::GetMetadata

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 286 · prototype

```
bool TraceServices::IMetadataProvider::GetMetadata(uint32 InThreadId,uint32 InMetadataId,uint32 InStackDepth,uint16 & OutType,const void * & OutData,uint32 & OutSize) const
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988963"></a>

## TraceServices::IMetadataProvider::EnumerateMetadata

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 287 · prototype

```
void TraceServices::IMetadataProvider::EnumerateMetadata(uint32 InThreadId,uint32 InMetadataId,TFunctionRef<bool (uint32 StackDepth,uint16 Type,const void * Data,uint32 Size)> Callback) const
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988964"></a>

## TraceServices::IEditableMetadataProvider::~IEditableMetadataProvider

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 293 · prototype

```
TraceServices::IEditableMetadataProvider::~IEditableMetadataProvider()
```

Явное объявление · строки 293–293

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988965"></a>

## TraceServices::IEditableMetadataProvider::BeginEdit

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 295 · prototype

```
void TraceServices::IEditableMetadataProvider::BeginEdit() const
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988966"></a>

## TraceServices::IEditableMetadataProvider::EndEdit

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 296 · prototype

```
void TraceServices::IEditableMetadataProvider::EndEdit() const
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988967"></a>

## TraceServices::IEditableMetadataProvider::EditAccessCheck

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 297 · prototype

```
void TraceServices::IEditableMetadataProvider::EditAccessCheck() const
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988968"></a>

## TraceServices::IEditableMetadataProvider::RegisterMetadataType

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 299 · prototype

```
uint16 TraceServices::IEditableMetadataProvider::RegisterMetadataType(const TCHAR * InName,const FMetadataSchema & InSchema)
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988969"></a>

## TraceServices::IEditableMetadataProvider::PushScopedMetadata

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 301 · prototype

```
void TraceServices::IEditableMetadataProvider::PushScopedMetadata(uint32 InThreadId,uint16 InType,const void * InData,uint32 InSize)
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988970"></a>

## TraceServices::IEditableMetadataProvider::PopScopedMetadata

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 302 · prototype

```
void TraceServices::IEditableMetadataProvider::PopScopedMetadata(uint32 InThreadId,uint16 InType)
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988971"></a>

## TraceServices::IEditableMetadataProvider::BeginClearStackScope

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 304 · prototype

```
void TraceServices::IEditableMetadataProvider::BeginClearStackScope(uint32 InThreadId)
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988972"></a>

## TraceServices::IEditableMetadataProvider::EndClearStackScope

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 305 · prototype

```
void TraceServices::IEditableMetadataProvider::EndClearStackScope(uint32 InThreadId)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988973"></a>

## TraceServices::IEditableMetadataProvider::SaveStack

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 307 · prototype

```
void TraceServices::IEditableMetadataProvider::SaveStack(uint32 InThreadId,uint32 InSavedStackId)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988974"></a>

## TraceServices::IEditableMetadataProvider::BeginRestoreSavedStackScope

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 308 · prototype

```
void TraceServices::IEditableMetadataProvider::BeginRestoreSavedStackScope(uint32 InThreadId,uint32 InSavedStackId)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988975"></a>

## TraceServices::IEditableMetadataProvider::EndRestoreSavedStackScope

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 309 · prototype

```
void TraceServices::IEditableMetadataProvider::EndRestoreSavedStackScope(uint32 InThreadId)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988976"></a>

## TraceServices::IEditableMetadataProvider::PinAndGetId

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 312 · prototype

```
uint32 TraceServices::IEditableMetadataProvider::PinAndGetId(uint32 InThreadId)
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988977"></a>

## TraceServices::IEditableMetadataProvider::OnAnalysisCompleted

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 314 · function

```
void TraceServices::IEditableMetadataProvider::OnAnalysisCompleted()
```

AST · строки 314–314

```
314 Пустое тело функции.
```

<a id="sym-988978"></a>

## TraceServices::GetMetadataProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 317 · prototype

```
FName TraceServices::GetMetadataProviderName()
```

[Разбор связанной реализации](symbols-0988.md#sym-987243)

<a id="sym-988979"></a>

## TraceServices::ReadMetadataProvider

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 318 · prototype

```
const IMetadataProvider * TraceServices::ReadMetadataProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987244)

<a id="sym-988980"></a>

## TraceServices::EditMetadataProvider

Source/Developer/TraceServices/Public/TraceServices/Model/MetadataProvider.h, строка 319 · prototype

```
IEditableMetadataProvider * TraceServices::EditMetadataProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987245)

<a id="sym-988981"></a>

## TraceServices::QueryResultToString

Source/Developer/TraceServices/Public/TraceServices/Model/Modules.h, строка 36 · function

```
const TCHAR * TraceServices::QueryResultToString(ESymbolQueryResult Result)
```

AST · строки 36–47

```
38 Объявляет — static const TCHAR* DisplayStrings[] = { TEXT("Pending..."), TEXT("Ok"), TEXT("Not loaded"), TEXT("Version mismatch"), TEXT("Not found") };
45 Операция — static_assert(UE_ARRAY_COUNT(DisplayStrings) == (uint8) ESymbolQueryResult::StatusNum, "Missing QueryResult");
46 Возвращает DisplayStrings[(uint8)Result]
```

<a id="sym-988982"></a>

## TraceServices::FResolvedSymbol::GetResult

Source/Developer/TraceServices/Public/TraceServices/Model/Modules.h, строка 73 · function

```
ESymbolQueryResult TraceServices::FResolvedSymbol::GetResult() const
```

Возвращает результат Result.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает Result.load(std::memory_order_acquire)
```

<a id="sym-988983"></a>

## TraceServices::FResolvedSymbol::FResolvedSymbol

Source/Developer/TraceServices/Public/TraceServices/Model/Modules.h, строка 78 · function

```
TraceServices::FResolvedSymbol::FResolvedSymbol(ESymbolQueryResult InResult,const TCHAR * InModule,const TCHAR * InName,const TCHAR * InFile,uint16 InLine,EResolvedSymbolFilterStatus InFilterStatus)
```

AST · строки 78–85

```
79 Инициализирует — : Module(InModule) , Name(InName) , File(InFile) , Line(InLine) , Result(InResult) , FilterStatus(InFilterStatus)
85 Пустое тело функции.
```

<a id="sym-988984"></a>

## TraceServices::IResolvedSymbolFilter::Update

Source/Developer/TraceServices/Public/TraceServices/Model/Modules.h, строка 92 · prototype

```
void TraceServices::IResolvedSymbolFilter::Update(FResolvedSymbol & InSymbol) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988985"></a>

## TraceServices::ModuleStatusToString

Source/Developer/TraceServices/Public/TraceServices/Model/Modules.h, строка 109 · function

```
const TCHAR * TraceServices::ModuleStatusToString(EModuleStatus Result)
```

AST · строки 109–121

```
111 Объявляет — static const TCHAR* DisplayStrings[] = { TEXT("Discovered"), TEXT("Pending..."), TEXT("Loaded"), TEXT("Version mismatch"), TEXT("Not found"), TEXT("Failed") };
119 Операция — static_assert(UE_ARRAY_COUNT(DisplayStrings) == (uint8) EModuleStatus::StatusNum, "Missing QueryResult");
120 Возвращает DisplayStrings[(uint8)Result]
```

<a id="sym-988986"></a>

## TraceServices::FModule::FModule

Source/Developer/TraceServices/Public/TraceServices/Model/Modules.h, строка 154 · function

```
TraceServices::FModule::FModule(const TCHAR * InName,const TCHAR * InFullName,uint64 InBase,uint32 InSize,EModuleStatus InStatus)
```

AST · строки 154–163

```
155 Инициализирует — : Name(InName) , FullName(InFullName) , Base(InBase) , Size(InSize) , bIsUnloaded(false) , Status(InStatus) , StatusMessage(nullptr)
162 Пустое тело функции.
```

<a id="sym-988987"></a>

## TraceServices::IModuleProvider::~IModuleProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Modules.h, строка 183 · prototype

```
TraceServices::IModuleProvider::~IModuleProvider()
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-988988"></a>

## TraceServices::IModuleProvider::GetSymbol

Source/Developer/TraceServices/Public/TraceServices/Model/Modules.h, строка 189 · prototype

```
const FResolvedSymbol * TraceServices::IModuleProvider::GetSymbol(uint64 Address)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988989"></a>

## TraceServices::IModuleProvider::GetNumModules

Source/Developer/TraceServices/Public/TraceServices/Model/Modules.h, строка 195 · prototype

```
uint32 TraceServices::IModuleProvider::GetNumModules() const
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988990"></a>

## TraceServices::IModuleProvider::EnumerateModules

Source/Developer/TraceServices/Public/TraceServices/Model/Modules.h, строка 203 · prototype

```
void TraceServices::IModuleProvider::EnumerateModules(uint32 Start,TFunctionRef<void (const FModule & Module)> Callback) const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988991"></a>

## TraceServices::IModuleProvider::LoadSymbolsForModuleUsingPath

Source/Developer/TraceServices/Public/TraceServices/Model/Modules.h, строка 212 · prototype

```
FGraphEventRef TraceServices::IModuleProvider::LoadSymbolsForModuleUsingPath(uint64 Base,const TCHAR * Path)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988992"></a>

## TraceServices::IModuleProvider::EnumerateSymbolSearchPaths

Source/Developer/TraceServices/Public/TraceServices/Model/Modules.h, строка 218 · prototype

```
void TraceServices::IModuleProvider::EnumerateSymbolSearchPaths(TFunctionRef<void (FStringView Path)> Callback) const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988993"></a>

## TraceServices::IModuleProvider::GetStats

Source/Developer/TraceServices/Public/TraceServices/Model/Modules.h, строка 221 · prototype

```
void TraceServices::IModuleProvider::GetStats(FStats * OutStats) const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988994"></a>

## TraceServices::IModuleProvider::HasFinishedResolving

Source/Developer/TraceServices/Public/TraceServices/Model/Modules.h, строка 224 · prototype

```
bool TraceServices::IModuleProvider::HasFinishedResolving() const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-988995"></a>

## TraceServices::GetModuleProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/Modules.h, строка 229 · prototype

```
FName TraceServices::GetModuleProviderName()
```

[Разбор связанной реализации](symbols-0988.md#sym-987331)

<a id="sym-988996"></a>

## TraceServices::ReadModuleProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Modules.h, строка 230 · prototype

```
const IModuleProvider * TraceServices::ReadModuleProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987332)

<a id="sym-988997"></a>

## TraceServices::LexToString

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 56 · prototype

```
const TCHAR * TraceServices::LexToString(const ENetProfilerChannelCloseReason Value)
```

[Разбор связанной реализации](symbols-0988.md#sym-987337)

<a id="sym-988998"></a>

## TraceServices::LexToString

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 57 · prototype

```
const TCHAR * TraceServices::LexToString(const ENetProfilerConnectionState Value)
```

[Разбор связанной реализации](symbols-0988.md#sym-987338)

<a id="sym-988999"></a>

## TraceServices::FNetProfilerBunchInfo::MakeBunchInfo

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 127 · function

```
FNetProfilerBunchInfo TraceServices::FNetProfilerBunchInfo::MakeBunchInfo(uint64 InValue)
```

AST · строки 127–127

```
127 Объявляет — FNetProfilerBunchInfo Info;
127 Записывает в Info.Value значение InValue
127 Возвращает Info
```

<a id="sym-989000"></a>

## TraceServices::FNetProfilerAggregatedStatsCounterStats::Reset

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 237 · function

```
void TraceServices::FNetProfilerAggregatedStatsCounterStats::Reset()
```

AST · строки 237–244

```
239 Записывает в Sum значение 0
240 Записывает в Min значение 0
241 Записывает в Max значение 0
242 Записывает в Average значение 0
243 Записывает в Count значение 0
```

