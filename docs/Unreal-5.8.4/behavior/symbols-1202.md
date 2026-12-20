# Записи 1201001–1202000

[По модулям](README.md) · [Предыдущий том](symbols-1201.md) · [Следующий том](symbols-1203.md)

<a id="sym-1201001"></a>

## FBootProfiling::GetBlockingDialogDuration

Source/Runtime/Core/Private/ProfilingDebugging/BootProfiling.cpp, строка 98 · function

```
double FBootProfiling::GetBlockingDialogDuration()
```

AST · строки 98–101

```
100 Возвращает GBlockingDialogDuration
```

<a id="sym-1201002"></a>

## CallstackTrace_CreateInternal

Source/Runtime/Core/Private/ProfilingDebugging/CallstackTrace.cpp, строка 11 · prototype

```
void CallstackTrace_CreateInternal(FMalloc *)
```

Комментарий исходника

```
Platform implementations of back tracing
```

<a id="sym-1201003"></a>

## CallstackTrace_InitializeInternal

Source/Runtime/Core/Private/ProfilingDebugging/CallstackTrace.cpp, строка 12 · prototype

```
void CallstackTrace_InitializeInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1201004"></a>

## UE_TRACE_EVENT_DEFINE

Source/Runtime/Core/Private/ProfilingDebugging/CallstackTrace.cpp, строка 16 · prototype

```
CallstackChannel,"Allows allocations to be associated with callstacks. Requires Module channel to be enabled for symbol resolution to be possible." UE_TRACE_EVENT_DEFINE(Memory,CallstackSpec)
```

[Одноимённые определения макроса](macros.md#macro-1991)

<a id="sym-1201005"></a>

## CallstackTrace_Create

Source/Runtime/Core/Private/ProfilingDebugging/CallstackTrace.cpp, строка 24 · function

```
void CallstackTrace_Create(class FMalloc * InMalloc)
```

AST · строки 24–31

```
26 Объявляет — static auto InitOnce = [&] { CallstackTrace_CreateInternal(InMalloc); return true; }();
```

<a id="sym-1201006"></a>

## CallstackTrace_Create::__anon069d5dd10102

Source/Runtime/Core/Private/ProfilingDebugging/CallstackTrace.cpp, строка 27 · function

```
CallstackTrace_Create::__anon069d5dd10102
```

Лямбда AST · строки 27–30

```
26 Захват лямбды — [&]
28 Вызывает CallstackTrace_CreateInternal(InMalloc)
29 Возвращает true
```

<a id="sym-1201007"></a>

## CallstackTrace_Initialize

Source/Runtime/Core/Private/ProfilingDebugging/CallstackTrace.cpp, строка 34 · function

```
void CallstackTrace_Initialize()
```

AST · строки 34–44

```
36 Записывает в GCallStackTracingTlsSlotIndex значение FPlatformTLS::AllocTlsSlot()
39 Объявляет — static auto InitOnce = [&] { CallstackTrace_InitializeInternal(); return true; }();
```

<a id="sym-1201008"></a>

## CallstackTrace_Initialize::__anon069d5dd10202

Source/Runtime/Core/Private/ProfilingDebugging/CallstackTrace.cpp, строка 40 · function

```
CallstackTrace_Initialize::__anon069d5dd10202
```

Лямбда AST · строки 40–43

```
39 Захват лямбды — [&]
41 Вызывает CallstackTrace_InitializeInternal()
42 Возвращает true
```

<a id="sym-1201009"></a>

## FCallstackTracer::FCallstackTracer

Source/Runtime/Core/Private/ProfilingDebugging/CallstackTracePrivate.h, строка 68 · function

```
FCallstackTracer::FCallstackTracer(FMalloc * InMalloc)
```

AST · строки 68–72

```
69 Инициализирует — : KnownSet(InMalloc) , CallstackIdCounter(1)
71 Пустое тело функции.
```

<a id="sym-1201010"></a>

## FCallstackTracer::AddCallstack

Source/Runtime/Core/Private/ProfilingDebugging/CallstackTracePrivate.h, строка 74 · function

```
uint32 FCallstackTracer::AddCallstack(const FBacktraceEntry & Entry)
```

AST · строки 74–118

```
76 Объявляет — bool bAlreadyAdded = false;
81 Объявляет — const uint64 Hash = FMath::Max(Entry.Hash, 1ull);
82 Объявляет — uint32 Id;
83 Вызывает KnownSet.Find(Hash, &Id, &bAlreadyAdded)
84 Если (!bAlreadyAdded)
86   Записывает в Id значение CallstackIdCounter.fetch_add(1, std::memory_order_relaxed)
88   Если (Id == 1)
90     Вызывает KnownSet.Reserve(InitialReserveCount)
92   Ветка препроцессора — #if !UE_CALLSTACK_TRACE_RESERVE_GROWABLE
94     Если (Id >= InitialReserveCount)
96       Возвращает 0
99   Вызывает KnownSet.Emplace(Hash, Id)
100   Ветка препроцессора — #if UE_CALLSTACK_TRACE_UNCOMPRESSED
101     Операция — UE_TRACE_LOG(Memory, CallstackSpec, CallstackChannel) << CallstackSpec.CallstackId(Id) << CallstackSpec.Frames(Entry.Frames, Entry.FrameCount)
104     Ветка препроцессора — #else
105       Объявляет — uint8 Compressed[UE_CALLSTACK_TRACE_MAX_FRAMES * 9];
106       Объявляет — const uint32 CompressedSize = FCallstackDeltaVarInt::Compress( MakeArrayView(Entry.Frames, Entry.FrameCount), Compressed );
111       Операция — UE_TRACE_LOG(Memory, CallstackSpecDeltaVarInt, CallstackChannel) << CallstackSpecDeltaVarInt.CallstackId(Id) << CallstackSpecDeltaVarInt.CompressedFrames(Compressed, CompressedSize)
117 Возвращает Id
```

<a id="sym-1201011"></a>

## FCallstackTracer::FEncounteredCallstackSetEntry::GetKey

Source/Runtime/Core/Private/ProfilingDebugging/CallstackTracePrivate.h, строка 125 · function

```
uint64 FCallstackTracer::FEncounteredCallstackSetEntry::GetKey() const
```

Возвращает результат Key.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает Key.load(std::memory_order_relaxed)
```

<a id="sym-1201012"></a>

## FCallstackTracer::FEncounteredCallstackSetEntry::GetValue

Source/Runtime/Core/Private/ProfilingDebugging/CallstackTracePrivate.h, строка 126 · function

```
uint32 FCallstackTracer::FEncounteredCallstackSetEntry::GetValue() const
```

Возвращает результат Value.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает Value.load(std::memory_order_relaxed)
```

<a id="sym-1201013"></a>

## FCallstackTracer::FEncounteredCallstackSetEntry::IsEmpty

Source/Runtime/Core/Private/ProfilingDebugging/CallstackTracePrivate.h, строка 127 · function

```
bool FCallstackTracer::FEncounteredCallstackSetEntry::IsEmpty() const
```

AST · строки 127–127

```
127 Возвращает Key.load(std::memory_order_relaxed) == 0
```

<a id="sym-1201014"></a>

## FCallstackTracer::FEncounteredCallstackSetEntry::SetKeyValue

Source/Runtime/Core/Private/ProfilingDebugging/CallstackTracePrivate.h, строка 128 · function

```
void FCallstackTracer::FEncounteredCallstackSetEntry::SetKeyValue(uint64 InKey,uint32 InValue)
```

AST · строки 128–132

```
130 Вызывает Value.store(InValue, std::memory_order_release)
131 Вызывает Key.store(InKey, std::memory_order_relaxed)
```

<a id="sym-1201015"></a>

## FCallstackTracer::FEncounteredCallstackSetEntry::KeyHash

Source/Runtime/Core/Private/ProfilingDebugging/CallstackTracePrivate.h, строка 133 · function

```
uint32 FCallstackTracer::FEncounteredCallstackSetEntry::KeyHash(uint64 Key)
```

AST · строки 133–133

```
133 Возвращает static_cast<uint32>(Key)
```

<a id="sym-1201016"></a>

## FCallstackTracer::FEncounteredCallstackSetEntry::ClearEntries

Source/Runtime/Core/Private/ProfilingDebugging/CallstackTracePrivate.h, строка 134 · function

```
void FCallstackTracer::FEncounteredCallstackSetEntry::ClearEntries(FEncounteredCallstackSetEntry * Entries,int32 EntryCount)
```

AST · строки 134–137

```
136 Вызывает memset(Entries, 0, EntryCount * sizeof(FEncounteredCallstackSetEntry))
```

<a id="sym-1201017"></a>

## FCookStatsManager::LogCookStats

Source/Runtime/Core/Private/ProfilingDebugging/CookStats.cpp, строка 11 · function

```
void FCookStatsManager::LogCookStats(AddStatFuncRef AddStat)
```

Передаёт управление CookStatsCallbacks.Broadcast с аргументами AddStat. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает CookStatsCallbacks.Broadcast(AddStat)
```

<a id="sym-1201018"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/ProfilingDebugging/CookStats.cpp, строка 18 · function

```
CookChannel,"Package cook events: package names and IDs, asset class names, and per-package timing scopes for each cook processing stage. Enables the Unreal Cooking Insights (Packages) tab in Timing Insights profiler." UE_TRACE_EVENT_BEGIN(CookTrace,Package)
```

Границы Ctags · строки 18–35

```
31 Операция — UE_TRACE_LOG(CookTrace, Package, CookChannel) << Package.Id(InId) << Package.Name(InName.GetData(), uint16(InName.Len())) << Package.Cycle(FPlatformTime::Cycles64())
```

<a id="sym-1201019"></a>

## TracePackageAssetClass

Source/Runtime/Core/Private/ProfilingDebugging/CookStats.cpp, строка 37 · function

```
void TracePackageAssetClass(uint64 InId,const FStringView InName)
```

AST · строки 37–42

```
39 Операция — UE_TRACE_LOG(CookTrace, PackageAssetClass, CookChannel) << PackageAssetClass.Id(InId) << PackageAssetClass.ClassName(InName.GetData(), uint16(InName.Len()))
```

<a id="sym-1201020"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/ProfilingDebugging/CookStats.cpp, строка 46 · function

```
UE_TRACE_EVENT_BEGIN(CookTrace,PackageStatBeginScope)
```

Границы Ctags · строки 46–64

```
60 Операция — UE_TRACE_LOG(CookTrace, PackageStatBeginScope, CookChannel) << PackageStatBeginScope.Id(InId) << PackageStatBeginScope.Time(Time) << PackageStatBeginScope.StatType((uint8)StatType)
```

<a id="sym-1201021"></a>

## TracePackageStatEndScope

Source/Runtime/Core/Private/ProfilingDebugging/CookStats.cpp, строка 66 · function

```
void TracePackageStatEndScope(uint64 InId,uint64 Time,EPackageEventStatType StatType)
```

AST · строки 66–72

```
68 Операция — UE_TRACE_LOG(CookTrace, PackageStatEndScope, CookChannel) << PackageStatEndScope.Id(InId) << PackageStatEndScope.Time(Time) << PackageStatEndScope.StatType((uint8)StatType)
```

<a id="sym-1201022"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/ProfilingDebugging/CookStats.cpp, строка 78 · function

```
UE_TRACE_EVENT_BEGIN(CookTrace,PackageStat)
```

Границы Ctags · строки 78–90

```
86 Операция — UE_TRACE_LOG(CookTrace, PackageStat, CookChannel) << PackageStat.Id(InId) << PackageStat.Duration(Duration) << PackageStat.StatType((uint8)StatType)
```

<a id="sym-1201023"></a>

## ShouldTracePackageInfo

Source/Runtime/Core/Private/ProfilingDebugging/CookStats.cpp, строка 94 · function

```
bool ShouldTracePackageInfo()
```

Возвращает результат UE_TRACE_CHANNELEXPR_IS_ENABLED с аргументами CookChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает UE_TRACE_CHANNELEXPR_IS_ENABLED(CookChannel)
```

<a id="sym-1201024"></a>

## UE_TRACE_EVENT_FIELD

Source/Runtime/Core/Private/ProfilingDebugging/CountersTrace.cpp, строка 14 · function

```
UE_TRACE_EVENT_FIELD(uint16,Id)
```

Границы Ctags · строки 14–38

```
34 Объявляет — int32 Len = FCString::Strlen(InCounterName);
35 Объявляет — const TCHAR* CounterName = new TCHAR[Len + 1];
36 Вызывает FCString::Strncpy((TCHAR*)CounterName, InCounterName, Len + 1)
37 Возвращает CounterName
```

<a id="sym-1201025"></a>

## FCountersTrace::FreeCounterName

Source/Runtime/Core/Private/ProfilingDebugging/CountersTrace.cpp, строка 40 · function

```
void FCountersTrace::FreeCounterName(const TCHAR * InCounterName)
```

AST · строки 40–43

```
42 Операция — delete[] InCounterName
```

<a id="sym-1201026"></a>

## FCountersTrace::OutputInitCounter

Source/Runtime/Core/Private/ProfilingDebugging/CountersTrace.cpp, строка 45 · function

```
uint16 FCountersTrace::OutputInitCounter(const TCHAR * CounterName,ETraceCounterType CounterType,ETraceCounterDisplayHint CounterDisplayHint)
```

AST · строки 45–65

```
47 Если (!UE_TRACE_CHANNELEXPR_IS_ENABLED(CountersChannel))
49   Возвращает 0
52 Объявляет — static std::atomic<uint32> NextId { 0 };
53 Объявляет — uint16 CounterId = uint16(++NextId);
55 Вызывает check(CounterName)
56 Объявляет — uint16 NameLen = uint16(FCString::Strlen(CounterName));
58 Операция — UE_TRACE_LOG(Counters, Spec, CountersChannel, NameLen * sizeof(ANSICHAR)) << Spec.Id(CounterId) << Spec.Type(uint8(CounterType)) << Spec.DisplayHint(uint8(CounterDisplayHint)) << Spec.Name(CounterName, NameLen)
64 Возвращает CounterId
```

<a id="sym-1201027"></a>

## FCountersTrace::OutputSetValue

Source/Runtime/Core/Private/ProfilingDebugging/CountersTrace.cpp, строка 67 · function

```
void FCountersTrace::OutputSetValue(uint16 CounterId,int64 Value)
```

AST · строки 67–78

```
69 Если (!CounterId)
71   Завершает вызов без значения
74 Операция — UE_TRACE_LOG(Counters, SetValueInt, CountersChannel) << SetValueInt.Cycle(FPlatformTime::Cycles64()) << SetValueInt.Value(Value) << SetValueInt.CounterId(CounterId)
```

<a id="sym-1201028"></a>

## FCountersTrace::OutputSetValue

Source/Runtime/Core/Private/ProfilingDebugging/CountersTrace.cpp, строка 80 · function

```
void FCountersTrace::OutputSetValue(uint16 CounterId,double Value)
```

AST · строки 80–91

```
82 Если (!CounterId)
84   Завершает вызов без значения
87 Операция — UE_TRACE_LOG(Counters, SetValueFloat, CountersChannel) << SetValueFloat.Cycle(FPlatformTime::Cycles64()) << SetValueFloat.Value(Value) << SetValueFloat.CounterId(CounterId)
```

<a id="sym-1201029"></a>

## FCpuProfilerTraceInternal::FDynamicScopeNameMapKeyFuncs::Matches

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 74 · function

```
bool FCpuProfilerTraceInternal::FDynamicScopeNameMapKeyFuncs::Matches(const CharType * A,const CharType * B)
```

AST · строки 74–77

```
76 Возвращает TCString<CharType>::Stricmp(A, B) == 0
```

<a id="sym-1201030"></a>

## FCpuProfilerTraceInternal::FDynamicScopeNameMapKeyFuncs::GetKeyHash

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 79 · function

```
uint32 FCpuProfilerTraceInternal::FDynamicScopeNameMapKeyFuncs::GetKeyHash(const CharType * Key)
```

AST · строки 79–87

```
81 Объявляет — uint32 Hash = 0;
82 Цикл — for (const CharType* P = Key; *P; ++P)
84   Записывает в Hash значение ((Hash << 13) | (Hash >> 19)) ^ uint32(*P)
86 Возвращает Hash
```

<a id="sym-1201031"></a>

## FCpuProfilerTraceInternal::FDynamicScopeNameMapKeyFuncs::GetSetKey

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 89 · function

```
KeyInitType FCpuProfilerTraceInternal::FDynamicScopeNameMapKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 89–92

```
91 Возвращает Element.Key
```

<a id="sym-1201032"></a>

## FCpuProfilerTraceInternal::FThreadBuffer::FThreadBuffer

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 106 · function

```
FCpuProfilerTraceInternal::FThreadBuffer::FThreadBuffer()
```

Выполняет присваивание ThreadState из EThreadState::Created. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–109

```
108 Записывает в ThreadState значение EThreadState::Created
```

<a id="sym-1201033"></a>

## FCpuProfilerTraceInternal::FThreadBuffer::~FThreadBuffer

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 111 · function

```
FCpuProfilerTraceInternal::FThreadBuffer::~FThreadBuffer()
```

AST · строки 111–124

```
113 Если (BufferSize > 0)
115   Вызывает FCpuProfilerTraceInternal::FlushThreadBuffer(this)
117 Операция — UE_TRACE_LOG(CpuProfiler, EndThread, CpuChannel) << EndThread.Cycle(FPlatformTime::Cycles64())
122 Записывает в ThreadBuffer значение nullptr
123 Записывает в ThreadState значение EThreadState::Destroyed
```

<a id="sym-1201034"></a>

## FCpuProfilerTraceInternal::GetNextSpecId

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 135 · prototype

```
uint32 FCpuProfilerTraceInternal::GetNextSpecId()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201071)

<a id="sym-1201035"></a>

## FCpuProfilerTraceInternal::GetNextMetadataId

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 136 · prototype

```
uint32 FCpuProfilerTraceInternal::GetNextMetadataId()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201072)

<a id="sym-1201036"></a>

## FCpuProfilerTraceInternal::CreateThreadBuffer

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 137 · prototype

```
FORCENOINLINE FThreadBuffer * FCpuProfilerTraceInternal::CreateThreadBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1201037"></a>

## FCpuProfilerTraceInternal::FlushThreadBuffer

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 138 · prototype

```
FORCENOINLINE void FCpuProfilerTraceInternal::FlushThreadBuffer(FThreadBuffer * ThreadBuffer)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 115](symbols-1202.md#sym-1201033) · [строка 406](symbols-1202.md#sym-1201064) · [строка 439](symbols-1202.md#sym-1201065) · [строка 509](symbols-1202.md#sym-1201069)

<a id="sym-1201038"></a>

## FCpuProfilerTraceInternal::CreateThreadBuffer

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 155 · function

```
FCpuProfilerTraceInternal::FThreadBuffer * FCpuProfilerTraceInternal::CreateThreadBuffer()
```

AST · строки 155–165

```
157 Если (FCpuProfilerTraceInternal::ThreadState == FCpuProfilerTraceInternal::EThreadState::Destroyed)
159   Возвращает nullptr
161 Вызывает LLM_SCOPE_BYNAME(TEXT("Trace/CpuProfiler"))
162 Записывает в ThreadBuffer значение new FThreadBuffer()
163 Вызывает ThreadBuffer->Register()
164 Возвращает ThreadBuffer
```

<a id="sym-1201039"></a>

## FCpuProfilerTraceInternal::FlushThreadBuffer

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 167 · function

```
void FCpuProfilerTraceInternal::FlushThreadBuffer(FThreadBuffer * InThreadBuffer)
```

AST · строки 167–173

```
169 Операция — UE_TRACE_LOG(CpuProfiler, EventBatchV3, true) << EventBatchV3.Data(InThreadBuffer->Buffer, InThreadBuffer->BufferSize)
171 Записывает в InThreadBuffer->BufferSize значение 0
172 Записывает в InThreadBuffer->LastCycle значение 0
```

<a id="sym-1201040"></a>

## FCpuProfilerTrace::GetOrCreateSpecId

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 205 · function

```
void FCpuProfilerTrace::GetOrCreateSpecId(uint32 & InOutSpecId,const ANSICHAR * InEventName,const ANSICHAR * File,uint32 Line)
```

AST · строки 205–217

```
207 Вызывает AutoRTFM::Open([&] { // We only do relaxed here to avoid barrier cost as the worst case that can happen is multiple threads could each create an event type. // At some point the last thread in the race will set the output event and no more thread will try to create new ones from then on. // We don't care which event type wins as long as all threads eventually converge and stop creating new ones. if (FPlatformAtomics::AtomicRead_Relaxed((volatile int32*)&InOutSpecId) == 0) { FPlatformAtomics::AtomicStore_Relaxed((volatile int32*)&InOutSpecId, FCpuProfilerTrace::OutputEventType(InEventName, File, Line)); } })
```

<a id="sym-1201041"></a>

## FCpuProfilerTrace::GetOrCreateSpecId::__anond8690e2a0302

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 208 · function

```
FCpuProfilerTrace::GetOrCreateSpecId::__anond8690e2a0302
```

Лямбда AST · строки 208–216

```
207 Захват лямбды — [&]
212 Если (FPlatformAtomics::AtomicRead_Relaxed((volatile int32*)&InOutSpecId) == 0)
214   Вызывает FPlatformAtomics::AtomicStore_Relaxed((volatile int32*)&InOutSpecId, FCpuProfilerTrace::OutputEventType(InEventName, File, Line))
```

<a id="sym-1201042"></a>

## FCpuProfilerTrace::GetOrCreateSpecId

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 219 · function

```
void FCpuProfilerTrace::GetOrCreateSpecId(uint32 & InOutSpecId,const TCHAR * InEventName,const ANSICHAR * File,uint32 Line)
```

AST · строки 219–231

```
221 Вызывает AutoRTFM::Open([&] { // We only do relaxed here to avoid barrier cost as the worst case that can happen is multiple threads could each create an event type. // At some point the last thread in the race will set the output event and no more thread will try to create new ones from then on. // We don't care which event type wins as long as all threads eventually converge and stop creating new ones. if (FPlatformAtomics::AtomicRead_Relaxed((volatile int32*)&InOutSpecId) == 0) { FPlatformAtomics::AtomicStore_Relaxed((volatile int32*)&InOutSpecId, FCpuProfilerTrace::OutputEventType(InEventName, File, Line)); } })
```

<a id="sym-1201043"></a>

## FCpuProfilerTrace::GetOrCreateSpecId::__anond8690e2a0402

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 222 · function

```
FCpuProfilerTrace::GetOrCreateSpecId::__anond8690e2a0402
```

Лямбда AST · строки 222–230

```
221 Захват лямбды — [&]
226 Если (FPlatformAtomics::AtomicRead_Relaxed((volatile int32*)&InOutSpecId) == 0)
228   Вызывает FPlatformAtomics::AtomicStore_Relaxed((volatile int32*)&InOutSpecId, FCpuProfilerTrace::OutputEventType(InEventName, File, Line))
```

<a id="sym-1201044"></a>

## FCpuProfilerTrace::GetOrCreateSpecId

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 233 · function

```
void FCpuProfilerTrace::GetOrCreateSpecId(uint32 & InOutSpecId,FNameParam InEventName,const ANSICHAR * File,uint32 Line)
```

AST · строки 233–245

```
235 Вызывает AutoRTFM::Open([&] { // We only do relaxed here to avoid barrier cost as the worst case that can happen is multiple threads could each create an event type. // At some point the last thread in the race will set the output event and no more thread will try to create new ones from then on. // We don't care which event type wins as long as all threads eventually converge and stop creating new ones. if (FPlatformAtomics::AtomicRead_Relaxed((volatile int32*)&InOutSpecId) == 0) { FPlatformAtomics::AtomicStore_Relaxed((volatile int32*)&InOutSpecId, FCpuProfilerTrace::OutputEventType(InEventName, File, Line)); } })
```

<a id="sym-1201045"></a>

## FCpuProfilerTrace::GetOrCreateSpecId::__anond8690e2a0502

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 236 · function

```
FCpuProfilerTrace::GetOrCreateSpecId::__anond8690e2a0502
```

Лямбда AST · строки 236–244

```
235 Захват лямбды — [&]
240 Если (FPlatformAtomics::AtomicRead_Relaxed((volatile int32*)&InOutSpecId) == 0)
242   Вызывает FPlatformAtomics::AtomicStore_Relaxed((volatile int32*)&InOutSpecId, FCpuProfilerTrace::OutputEventType(InEventName, File, Line))
```

<a id="sym-1201046"></a>

## FCpuProfilerTrace::OutputBeginEvent

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 247 · function

```
void FCpuProfilerTrace::OutputBeginEvent(uint32 SpecId)
```

AST · строки 247–266

```
249 Если (AutoRTFM::IsClosed())
251   Вызывает AutoRTFM::Open([&] { OutputBeginEvent(SpecId); })
256   Вызывает AutoRTFM::PushOnAbortHandler(&FCpuProfilerTrace::OnAbortKey, [] { OutputEndEvent(); })
261   Завершает вызов без значения
264 Вызывает CPUPROFILERTRACE_OUTPUTBEGINEVENT_PROLOGUE()
265 Вызывает CPUPROFILERTRACE_OUTPUTBEGINEVENT_EPILOGUE(SpecId << 1 | 0)
```

<a id="sym-1201047"></a>

## FCpuProfilerTrace::OutputBeginEvent::__anond8690e2a0602

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 252 · function

```
FCpuProfilerTrace::OutputBeginEvent::__anond8690e2a0602
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [&]
253 Вызывает OutputBeginEvent(SpecId)
```

<a id="sym-1201048"></a>

## FCpuProfilerTrace::OutputBeginEvent::__anond8690e2a0702

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 257 · function

```
FCpuProfilerTrace::OutputBeginEvent::__anond8690e2a0702
```

Лямбда AST · строки 257–259

```
256 Захват лямбды — []
258 Вызывает OutputEndEvent()
```

<a id="sym-1201049"></a>

## FCpuProfilerTrace::OutputBeginDynamicEvent

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 268 · function

```
void FCpuProfilerTrace::OutputBeginDynamicEvent(const ANSICHAR * Name,const ANSICHAR * File,uint32 Line)
```

AST · строки 268–288

```
270 Если (AutoRTFM::IsClosed())
272   Вызывает AutoRTFM::Open([&] { OutputBeginDynamicEvent(Name, File, Line); })
277   Вызывает AutoRTFM::PushOnAbortHandler(&FCpuProfilerTrace::OnAbortKey, [] { OutputEndEvent(); })
282   Завершает вызов без значения
285 Вызывает CPUPROFILERTRACE_OUTPUTBEGINEVENT_PROLOGUE()
286 Объявляет — uint32 SpecId = OutputDynamicEventType(Name, File, Line);
287 Вызывает CPUPROFILERTRACE_OUTPUTBEGINEVENT_EPILOGUE(SpecId << 1 | 0)
```

<a id="sym-1201050"></a>

## FCpuProfilerTrace::OutputBeginDynamicEvent::__anond8690e2a0802

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 273 · function

```
FCpuProfilerTrace::OutputBeginDynamicEvent::__anond8690e2a0802
```

Лямбда AST · строки 273–275

```
272 Захват лямбды — [&]
274 Вызывает OutputBeginDynamicEvent(Name, File, Line)
```

<a id="sym-1201051"></a>

## FCpuProfilerTrace::OutputBeginDynamicEvent::__anond8690e2a0902

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 278 · function

```
FCpuProfilerTrace::OutputBeginDynamicEvent::__anond8690e2a0902
```

Лямбда AST · строки 278–280

```
277 Захват лямбды — []
279 Вызывает OutputEndEvent()
```

<a id="sym-1201052"></a>

## FCpuProfilerTrace::OutputBeginDynamicEvent

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 290 · function

```
void FCpuProfilerTrace::OutputBeginDynamicEvent(const TCHAR * Name,const ANSICHAR * File,uint32 Line)
```

AST · строки 290–310

```
292 Если (AutoRTFM::IsClosed())
294   Вызывает AutoRTFM::Open([&] { OutputBeginDynamicEvent(Name, File, Line); })
299   Вызывает AutoRTFM::PushOnAbortHandler(&FCpuProfilerTrace::OnAbortKey, [] { OutputEndEvent(); })
304   Завершает вызов без значения
307 Вызывает CPUPROFILERTRACE_OUTPUTBEGINEVENT_PROLOGUE()
308 Объявляет — uint32 SpecId = OutputDynamicEventType(Name, File, Line);
309 Вызывает CPUPROFILERTRACE_OUTPUTBEGINEVENT_EPILOGUE(SpecId << 1 | 0)
```

<a id="sym-1201053"></a>

## FCpuProfilerTrace::OutputBeginDynamicEvent::__anond8690e2a0a02

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 295 · function

```
FCpuProfilerTrace::OutputBeginDynamicEvent::__anond8690e2a0a02
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [&]
296 Вызывает OutputBeginDynamicEvent(Name, File, Line)
```

<a id="sym-1201054"></a>

## FCpuProfilerTrace::OutputBeginDynamicEvent::__anond8690e2a0b02

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 300 · function

```
FCpuProfilerTrace::OutputBeginDynamicEvent::__anond8690e2a0b02
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — []
301 Вызывает OutputEndEvent()
```

<a id="sym-1201055"></a>

## FCpuProfilerTrace::OutputBeginDynamicEvent

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 312 · function

```
void FCpuProfilerTrace::OutputBeginDynamicEvent(FNameParam Name,const ANSICHAR * File,uint32 Line)
```

AST · строки 312–332

```
314 Если (AutoRTFM::IsClosed())
316   Вызывает AutoRTFM::Open([&] { OutputBeginDynamicEvent(Name, File, Line); })
321   Вызывает AutoRTFM::PushOnAbortHandler(&FCpuProfilerTrace::OnAbortKey, [] { OutputEndEvent(); })
326   Завершает вызов без значения
329 Вызывает CPUPROFILERTRACE_OUTPUTBEGINEVENT_PROLOGUE()
330 Объявляет — uint32 SpecId = OutputDynamicEventType(Name, File, Line);
331 Вызывает CPUPROFILERTRACE_OUTPUTBEGINEVENT_EPILOGUE(SpecId << 1 | 0)
```

<a id="sym-1201056"></a>

## FCpuProfilerTrace::OutputBeginDynamicEvent::__anond8690e2a0c02

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 317 · function

```
FCpuProfilerTrace::OutputBeginDynamicEvent::__anond8690e2a0c02
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — [&]
318 Вызывает OutputBeginDynamicEvent(Name, File, Line)
```

<a id="sym-1201057"></a>

## FCpuProfilerTrace::OutputBeginDynamicEvent::__anond8690e2a0d02

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 322 · function

```
FCpuProfilerTrace::OutputBeginDynamicEvent::__anond8690e2a0d02
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — []
323 Вызывает OutputEndEvent()
```

<a id="sym-1201058"></a>

## FCpuProfilerTrace::OutputBeginDynamicEventWithId

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 334 · function

```
void FCpuProfilerTrace::OutputBeginDynamicEventWithId(FNameParam Id,const ANSICHAR * Name,const ANSICHAR * File,uint32 Line)
```

AST · строки 334–354

```
336 Если (AutoRTFM::IsClosed())
338   Вызывает AutoRTFM::Open([&] { OutputBeginDynamicEventWithId(Id, Name, File, Line); })
343   Вызывает AutoRTFM::PushOnAbortHandler(&FCpuProfilerTrace::OnAbortKey, [] { OutputEndEvent(); })
348   Завершает вызов без значения
351 Вызывает CPUPROFILERTRACE_OUTPUTBEGINEVENT_PROLOGUE()
352 Объявляет — uint32 SpecId = OutputDynamicEventTypeWithId(Id, Name, File, Line);
353 Вызывает CPUPROFILERTRACE_OUTPUTBEGINEVENT_EPILOGUE(SpecId << 1 | 0)
```

<a id="sym-1201059"></a>

## FCpuProfilerTrace::OutputBeginDynamicEventWithId::__anond8690e2a0e02

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 339 · function

```
FCpuProfilerTrace::OutputBeginDynamicEventWithId::__anond8690e2a0e02
```

Лямбда AST · строки 339–341

```
338 Захват лямбды — [&]
340 Вызывает OutputBeginDynamicEventWithId(Id, Name, File, Line)
```

<a id="sym-1201060"></a>

## FCpuProfilerTrace::OutputBeginDynamicEventWithId::__anond8690e2a0f02

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 344 · function

```
FCpuProfilerTrace::OutputBeginDynamicEventWithId::__anond8690e2a0f02
```

Лямбда AST · строки 344–346

```
343 Захват лямбды — []
345 Вызывает OutputEndEvent()
```

<a id="sym-1201061"></a>

## FCpuProfilerTrace::OutputBeginDynamicEventWithId

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 356 · function

```
void FCpuProfilerTrace::OutputBeginDynamicEventWithId(FNameParam Id,const TCHAR * Name,const ANSICHAR * File,uint32 Line)
```

AST · строки 356–376

```
358 Если (AutoRTFM::IsClosed())
360   Вызывает AutoRTFM::Open([&] { OutputBeginDynamicEventWithId(Id, Name, File, Line); })
365   Вызывает AutoRTFM::PushOnAbortHandler(&FCpuProfilerTrace::OnAbortKey, [] { OutputEndEvent(); })
370   Завершает вызов без значения
373 Вызывает CPUPROFILERTRACE_OUTPUTBEGINEVENT_PROLOGUE()
374 Объявляет — uint32 SpecId = OutputDynamicEventTypeWithId(Id, Name, File, Line);
375 Вызывает CPUPROFILERTRACE_OUTPUTBEGINEVENT_EPILOGUE(SpecId << 1 | 0)
```

<a id="sym-1201062"></a>

## FCpuProfilerTrace::OutputBeginDynamicEventWithId::__anond8690e2a1002

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 361 · function

```
FCpuProfilerTrace::OutputBeginDynamicEventWithId::__anond8690e2a1002
```

Лямбда AST · строки 361–363

```
360 Захват лямбды — [&]
362 Вызывает OutputBeginDynamicEventWithId(Id, Name, File, Line)
```

<a id="sym-1201063"></a>

## FCpuProfilerTrace::OutputBeginDynamicEventWithId::__anond8690e2a1102

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 366 · function

```
FCpuProfilerTrace::OutputBeginDynamicEventWithId::__anond8690e2a1102
```

Лямбда AST · строки 366–368

```
365 Захват лямбды — []
367 Вызывает OutputEndEvent()
```

<a id="sym-1201064"></a>

## FCpuProfilerTrace::OutputResumeEvent

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 378 · function

```
void FCpuProfilerTrace::OutputResumeEvent(uint64 SpecId,uint32 & TimerScopeDepth)
```

AST · строки 378–408

```
380 Вызывает INSIGHTS_AUTORTFM_UNREACHABLE()
382 Объявляет — FCpuProfilerTraceInternal::FThreadBuffer* ThreadBuffer = FCpuProfilerTraceInternal::ThreadBuffer;
383 Если (!ThreadBuffer)
385   Записывает в ThreadBuffer значение FCpuProfilerTraceInternal::CreateThreadBuffer()
386   Если (!ThreadBuffer)
388     Завершает вызов без значения
392 Вызывает FCpuProfilerTraceInternal::NestedTimerScopeDepths.Push({&TimerScopeDepth, FCpuProfilerTraceInternal::ThreadDepth})
393 Записывает в FCpuProfilerTraceInternal::ThreadDepth значение FCpuProfilerTraceInternal::ThreadDepth + TimerScopeDepth
395 Объявляет — uint64 Cycle = FPlatformTime::Cycles64();
396 Объявляет — uint64 CycleDiff = Cycle - ThreadBuffer->LastCycle;
397 Записывает в ThreadBuffer->LastCycle значение Cycle
398 Объявляет — uint8* BufferPtr = ThreadBuffer->Buffer + ThreadBuffer->BufferSize;
399 Вызывает FTraceUtils::Encode7bit(CycleDiff << 2 | 3ull, BufferPtr)
400 Вызывает FTraceUtils::Encode7bit(SpecId, BufferPtr)
401 Вызывает FTraceUtils::Encode7bit(TimerScopeDepth, BufferPtr)
402 Записывает в ThreadBuffer->BufferSize значение (uint16)(BufferPtr - ThreadBuffer->Buffer)
404 Если (ThreadBuffer->BufferSize >= FCpuProfilerTraceInternal::FullBufferThreshold)
406   Вызывает FCpuProfilerTraceInternal::FlushThreadBuffer(ThreadBuffer)
```

<a id="sym-1201065"></a>

## FCpuProfilerTrace::OutputSuspendEvent

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 410 · function

```
void FCpuProfilerTrace::OutputSuspendEvent()
```

AST · строки 410–441

```
412 Вызывает INSIGHTS_AUTORTFM_UNREACHABLE()
414 Объявляет — FCpuProfilerTraceInternal::FThreadBuffer* ThreadBuffer = FCpuProfilerTraceInternal::ThreadBuffer;
415 Если (!ThreadBuffer)
417   Записывает в ThreadBuffer значение FCpuProfilerTraceInternal::CreateThreadBuffer()
418   Если (!ThreadBuffer)
420     Завершает вызов без значения
424 Объявляет — auto [TimerScopeDepth, SavedThreadDepth] = FCpuProfilerTraceInternal::NestedTimerScopeDepths.Pop();
425 Записывает в *TimerScopeDepth значение FCpuProfilerTraceInternal::ThreadDepth - SavedThreadDepth
426 Записывает в FCpuProfilerTraceInternal::ThreadDepth значение SavedThreadDepth
428 Объявляет — uint64 Cycle = FPlatformTime::Cycles64();
429 Объявляет — uint64 CycleDiff = Cycle - ThreadBuffer->LastCycle;
430 Записывает в ThreadBuffer->LastCycle значение Cycle
431 Объявляет — uint8* BufferPtr = ThreadBuffer->Buffer + ThreadBuffer->BufferSize;
432 Вызывает FTraceUtils::Encode7bit(CycleDiff << 2 | 2ull, BufferPtr)
433 Вызывает FTraceUtils::Encode7bit(uint64(*TimerScopeDepth), BufferPtr)
434 Записывает в ThreadBuffer->BufferSize значение (uint16)(BufferPtr - ThreadBuffer->Buffer)
436 Если ((FCpuProfilerTraceInternal::ThreadDepth == 0) || (ThreadBuffer->BufferSize >= FCpuProfilerTraceInternal::FullBufferThreshold))
439   Вызывает FCpuProfilerTraceInternal::FlushThreadBuffer(ThreadBuffer)
```

<a id="sym-1201066"></a>

## FCpuProfilerTrace::OutputBeginEventWithMetadata

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 443 · function

```
void FCpuProfilerTrace::OutputBeginEventWithMetadata(uint32 MetadataId)
```

AST · строки 443–462

```
445 Если (AutoRTFM::IsClosed())
447   Вызывает AutoRTFM::Open([&] { OutputBeginEventWithMetadata(MetadataId); })
452   Вызывает AutoRTFM::PushOnAbortHandler(&FCpuProfilerTrace::OnAbortKey, [] { OutputEndEventWithMetadata(); })
457   Завершает вызов без значения
460 Вызывает CPUPROFILERTRACE_OUTPUTBEGINEVENT_PROLOGUE()
461 Вызывает CPUPROFILERTRACE_OUTPUTBEGINEVENT_EPILOGUE(MetadataId << 1 | 1)
```

<a id="sym-1201067"></a>

## FCpuProfilerTrace::OutputBeginEventWithMetadata::__anond8690e2a1202

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 448 · function

```
FCpuProfilerTrace::OutputBeginEventWithMetadata::__anond8690e2a1202
```

Лямбда AST · строки 448–450

```
447 Захват лямбды — [&]
449 Вызывает OutputBeginEventWithMetadata(MetadataId)
```

<a id="sym-1201068"></a>

## FCpuProfilerTrace::OutputBeginEventWithMetadata::__anond8690e2a1302

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 453 · function

```
FCpuProfilerTrace::OutputBeginEventWithMetadata::__anond8690e2a1302
```

Лямбда AST · строки 453–455

```
452 Захват лямбды — []
454 Вызывает OutputEndEventWithMetadata()
```

<a id="sym-1201069"></a>

## FCpuProfilerTrace::OutputEndEvent

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 467 · function

```
void FCpuProfilerTrace::OutputEndEvent()
```

AST · строки 467–511

```
469 Если (AutoRTFM::IsClosed())
477   Вызывает AutoRTFM::Open([&] { OutputEndEvent(); })
482   Вызывает AutoRTFM::PopOnAbortHandler(&FCpuProfilerTrace::OnAbortKey)
484   Завершает вызов без значения
487 Объявляет — FCpuProfilerTraceInternal::FThreadBuffer* ThreadBuffer = FCpuProfilerTraceInternal::ThreadBuffer;
488 Если (!ThreadBuffer)
490   Записывает в ThreadBuffer значение FCpuProfilerTraceInternal::CreateThreadBuffer()
491   Если (!ThreadBuffer)
493     Завершает вызов без значения
497 Операция — --FCpuProfilerTraceInternal::ThreadDepth
499 Объявляет — uint64 Cycle = FPlatformTime::Cycles64();
500 Объявляет — uint64 CycleDiff = Cycle - ThreadBuffer->LastCycle;
501 Записывает в ThreadBuffer->LastCycle значение Cycle
502 Объявляет — uint8* BufferPtr = ThreadBuffer->Buffer + ThreadBuffer->BufferSize;
503 Вызывает FTraceUtils::Encode7bit(CycleDiff << 2, BufferPtr)
504 Записывает в ThreadBuffer->BufferSize значение (uint16)(BufferPtr - ThreadBuffer->Buffer)
506 Если ((FCpuProfilerTraceInternal::ThreadDepth == 0) || (ThreadBuffer->BufferSize >= FCpuProfilerTraceInternal::FullBufferThreshold))
509   Вызывает FCpuProfilerTraceInternal::FlushThreadBuffer(ThreadBuffer)
```

<a id="sym-1201070"></a>

## FCpuProfilerTrace::OutputEndEvent::__anond8690e2a1402

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 478 · function

```
FCpuProfilerTrace::OutputEndEvent::__anond8690e2a1402
```

Лямбда AST · строки 478–480

```
477 Захват лямбды — [&]
479 Вызывает OutputEndEvent()
```

<a id="sym-1201071"></a>

## FCpuProfilerTraceInternal::GetNextSpecId

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 513 · function

```
uint32 FCpuProfilerTraceInternal::GetNextSpecId()
```

AST · строки 513–517

```
515 Объявляет — static TAtomic<uint32> NextSpecId;
516 Возвращает (NextSpecId++) + 1
```

<a id="sym-1201072"></a>

## FCpuProfilerTraceInternal::GetNextMetadataId

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 519 · function

```
uint32 FCpuProfilerTraceInternal::GetNextMetadataId()
```

AST · строки 519–523

```
521 Объявляет — static TAtomic<uint32> NextMetadataId;
522 Возвращает (NextMetadataId++) + 1
```

<a id="sym-1201073"></a>

## FCpuProfilerTrace::OutputEventType

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 525 · function

```
uint32 FCpuProfilerTrace::OutputEventType(const TCHAR * Name,const ANSICHAR * File,uint32 Line)
```

AST с фрагментами · строки 525–552

```
527 Если (AutoRTFM::IsClosed())
529   Возвращает AutoRTFM::Open([&] { return OutputEventType(Name, File, Line); })
535 Объявляет — uint32 SpecId = FCpuProfilerTraceInternal::GetNextSpecId();
536 Объявляет — uint16 NameLen = uint16(FCString::Strlen(Name));
537 Объявляет — uint32 DataSize = NameLen * sizeof(ANSICHAR);
538 Ветка препроцессора — #if CPUPROFILERTRACE_FILE_AND_LINE_ENABLED
539   Объявляет — uint16 FileLen = (File != nullptr) ? uint16(strlen(File)) : 0;
540   Обновляет DataSize операцией += с FileLen * sizeof(ANSICHAR)
543 Операция — UE_TRACE_LOG(CpuProfiler, EventSpec, CpuChannel, DataSize) << EventSpec.Id(SpecId) << EventSpec.Name(Name, NameLen) #if CPUPROFILERTRACE_FILE_AND_LINE_ENABLED << EventSpec.File(File, FileLen) << EventSpec.Line(Line)
551 Возвращает SpecId
```

<a id="sym-1201074"></a>

## FCpuProfilerTrace::OutputEventType::__anond8690e2a1502

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 530 · function

```
FCpuProfilerTrace::OutputEventType::__anond8690e2a1502
```

Лямбда AST · строки 530–532

```
529 Захват лямбды — [&]
531 Возвращает OutputEventType(Name, File, Line)
```

<a id="sym-1201075"></a>

## FCpuProfilerTrace::OutputEventMetadataSpec

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 554 · function

```
void FCpuProfilerTrace::OutputEventMetadataSpec(uint32 SpecId,const TCHAR * StaticName,const TCHAR * NameFormat,const TArray<uint8> & FieldNames)
```

AST · строки 554–575

```
556 Если (AutoRTFM::IsClosed())
558   Возвращает AutoRTFM::Open([&] { return OutputEventMetadataSpec(SpecId, StaticName, NameFormat, FieldNames); })
564 Объявляет — uint16 NameLen = uint16(FCString::Strlen(StaticName));
565 Объявляет — uint32 DataSize = NameLen * sizeof(ANSICHAR);
566 Объявляет — uint16 NameFormatLen = uint16(FCString::Strlen(NameFormat));
567 Обновляет DataSize операцией += с NameFormatLen * sizeof(TCHAR)
568 Обновляет DataSize операцией += с FieldNames.Num() * sizeof(uint8)
570 Операция — UE_TRACE_LOG(CpuProfiler, MetadataSpec, CpuChannel, DataSize) << MetadataSpec.Id(SpecId) << MetadataSpec.Name(StaticName, NameLen) << MetadataSpec.NameFormat(NameFormat, NameFormatLen) << MetadataSpec.FieldNames(FieldNames.GetData(), FieldNames.Num())
```

<a id="sym-1201076"></a>

## FCpuProfilerTrace::OutputEventMetadataSpec::__anond8690e2a1602

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 559 · function

```
FCpuProfilerTrace::OutputEventMetadataSpec::__anond8690e2a1602
```

Лямбда AST · строки 559–561

```
558 Захват лямбды — [&]
560 Возвращает OutputEventMetadataSpec(SpecId, StaticName, NameFormat, FieldNames)
```

<a id="sym-1201077"></a>

## FCpuProfilerTrace::OutputMetadata

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 577 · function

```
uint32 FCpuProfilerTrace::OutputMetadata(uint32 SpecId,const TArray<uint8> & InMetadata)
```

AST · строки 577–600

```
579 Если (AutoRTFM::IsClosed())
581   Возвращает AutoRTFM::Open([&] { return OutputMetadata(SpecId, InMetadata); })
587 Если (!UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel))
589   Возвращает 0
592 Объявляет — uint32 MetadataId = FCpuProfilerTraceInternal::GetNextMetadataId();
594 Операция — UE_TRACE_LOG(CpuProfiler, Metadata, CpuChannel) << Metadata.Id(MetadataId) << Metadata.SpecId(SpecId) << Metadata.Metadata(InMetadata.GetData(), InMetadata.Num())
599 Возвращает MetadataId
```

<a id="sym-1201078"></a>

## FCpuProfilerTrace::OutputMetadata::__anond8690e2a1702

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 582 · function

```
FCpuProfilerTrace::OutputMetadata::__anond8690e2a1702
```

Лямбда AST · строки 582–584

```
581 Захват лямбды — [&]
583 Возвращает OutputMetadata(SpecId, InMetadata)
```

<a id="sym-1201079"></a>

## FCpuProfilerTrace::OutputEndEventWithMetadata

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 602 · function

```
void FCpuProfilerTrace::OutputEndEventWithMetadata()
```

Передаёт управление OutputEndEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 602–605

```
604 Вызывает OutputEndEvent()
```

<a id="sym-1201080"></a>

## FCpuProfilerTrace::OutputEventType

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 607 · function

```
uint32 FCpuProfilerTrace::OutputEventType(const ANSICHAR * Name,const ANSICHAR * File,uint32 Line)
```

AST с фрагментами · строки 607–634

```
609 Если (AutoRTFM::IsClosed())
611   Возвращает AutoRTFM::Open([&] { return OutputEventType(Name, File, Line); })
617 Объявляет — uint32 SpecId = FCpuProfilerTraceInternal::GetNextSpecId();
618 Объявляет — uint16 NameLen = uint16(strlen(Name));
619 Объявляет — uint32 DataSize = NameLen * sizeof(ANSICHAR);
620 Ветка препроцессора — #if CPUPROFILERTRACE_FILE_AND_LINE_ENABLED
621   Объявляет — uint16 FileLen = (File != nullptr) ? uint16(strlen(File)) : 0;
622   Обновляет DataSize операцией += с FileLen * sizeof(ANSICHAR)
625 Операция — UE_TRACE_LOG(CpuProfiler, EventSpec, CpuChannel, DataSize) << EventSpec.Id(SpecId) << EventSpec.Name(Name, NameLen) #if CPUPROFILERTRACE_FILE_AND_LINE_ENABLED << EventSpec.File(File, FileLen) << EventSpec.Line(Line)
633 Возвращает SpecId
```

<a id="sym-1201081"></a>

## FCpuProfilerTrace::OutputEventType::__anond8690e2a1802

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 612 · function

```
FCpuProfilerTrace::OutputEventType::__anond8690e2a1802
```

Лямбда AST · строки 612–614

```
611 Захват лямбды — [&]
613 Возвращает OutputEventType(Name, File, Line)
```

<a id="sym-1201082"></a>

## FCpuProfilerTrace::OutputEventType

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 636 · function

```
uint32 FCpuProfilerTrace::OutputEventType(FNameParam Name,const ANSICHAR * File,uint32 Line)
```

AST · строки 636–659

```
638 Если (AutoRTFM::IsClosed())
640   Возвращает AutoRTFM::Open([&] { return OutputEventType(Name, File, Line); })
646 Объявляет — const FNameEntry* NameEntry = Name.GetDisplayNameEntry();
647 Если (NameEntry->IsWide())
649   Объявляет — WIDECHAR WideName[NAME_SIZE];
650   Вызывает NameEntry->GetWideName(WideName)
651   Возвращает OutputEventType(WideName, File, Line)
653 Иначе
655   Объявляет — ANSICHAR AnsiName[NAME_SIZE];
656   Вызывает NameEntry->GetAnsiName(AnsiName)
657   Возвращает OutputEventType(AnsiName, File, Line)
```

<a id="sym-1201083"></a>

## FCpuProfilerTrace::OutputEventType::__anond8690e2a1902

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 641 · function

```
FCpuProfilerTrace::OutputEventType::__anond8690e2a1902
```

Лямбда AST · строки 641–643

```
640 Захват лямбды — [&]
642 Возвращает OutputEventType(Name, File, Line)
```

<a id="sym-1201084"></a>

## FCpuProfilerTrace::OutputDynamicEventType

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 661 · function

```
uint32 FCpuProfilerTrace::OutputDynamicEventType(const ANSICHAR * Name,const ANSICHAR * File,uint32 Line)
```

AST · строки 661–692

```
663 Если (AutoRTFM::IsClosed())
665   Возвращает AutoRTFM::Open([&] { return OutputDynamicEventType(Name, File, Line); })
671 Объявляет — FCpuProfilerTraceInternal::FThreadBuffer* ThreadBuffer = FCpuProfilerTraceInternal::ThreadBuffer;
672 Если (!ThreadBuffer)
674   Записывает в ThreadBuffer значение FCpuProfilerTraceInternal::CreateThreadBuffer()
675   Если (!ThreadBuffer)
677     Возвращает 0
681 Объявляет — uint32 SpecId = ThreadBuffer->DynamicAnsiScopeNamesMap.FindRef(Name);
682 Если (!SpecId)
684   Вызывает LLM_SCOPE_BYNAME(TEXT("Trace/CpuProfiler"))
685   Объявляет — int32 NameSize = strlen(Name) + 1;
686   Объявляет — ANSICHAR* NameCopy = reinterpret_cast<ANSICHAR*>(ThreadBuffer->DynamicScopeNamesMemory.Alloc(NameSize, alignof(ANSICHAR)));
687   Вызывает FMemory::Memmove(NameCopy, Name, NameSize)
688   Записывает в SpecId значение OutputEventType(NameCopy, File, Line)
689   Вызывает ThreadBuffer->DynamicAnsiScopeNamesMap.Add(NameCopy, SpecId)
691 Возвращает SpecId
```

<a id="sym-1201085"></a>

## FCpuProfilerTrace::OutputDynamicEventType::__anond8690e2a1a02

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 666 · function

```
FCpuProfilerTrace::OutputDynamicEventType::__anond8690e2a1a02
```

Лямбда AST · строки 666–668

```
665 Захват лямбды — [&]
667 Возвращает OutputDynamicEventType(Name, File, Line)
```

<a id="sym-1201086"></a>

## FCpuProfilerTrace::OutputDynamicEventType

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 694 · function

```
uint32 FCpuProfilerTrace::OutputDynamicEventType(const TCHAR * Name,const ANSICHAR * File,uint32 Line)
```

AST · строки 694–725

```
696 Если (AutoRTFM::IsClosed())
698   Возвращает AutoRTFM::Open([&] { return OutputDynamicEventType(Name, File, Line); })
704 Объявляет — FCpuProfilerTraceInternal::FThreadBuffer* ThreadBuffer = FCpuProfilerTraceInternal::ThreadBuffer;
705 Если (!ThreadBuffer)
707   Записывает в ThreadBuffer значение FCpuProfilerTraceInternal::CreateThreadBuffer()
708   Если (!ThreadBuffer)
710     Возвращает 0
714 Объявляет — uint32 SpecId = ThreadBuffer->DynamicTCharScopeNamesMap.FindRef(Name);
715 Если (!SpecId)
717   Вызывает LLM_SCOPE_BYNAME(TEXT("Trace/CpuProfiler"))
718   Объявляет — int32 NameSize = (FCString::Strlen(Name) + 1) * sizeof(TCHAR);
719   Объявляет — TCHAR* NameCopy = reinterpret_cast<TCHAR*>(ThreadBuffer->DynamicScopeNamesMemory.Alloc(NameSize, alignof(TCHAR)));
720   Вызывает FMemory::Memmove(NameCopy, Name, NameSize)
721   Записывает в SpecId значение OutputEventType(NameCopy, File, Line)
722   Вызывает ThreadBuffer->DynamicTCharScopeNamesMap.Add(NameCopy, SpecId)
724 Возвращает SpecId
```

<a id="sym-1201087"></a>

## FCpuProfilerTrace::OutputDynamicEventType::__anond8690e2a1b02

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 699 · function

```
FCpuProfilerTrace::OutputDynamicEventType::__anond8690e2a1b02
```

Лямбда AST · строки 699–701

```
698 Захват лямбды — [&]
700 Возвращает OutputDynamicEventType(Name, File, Line)
```

<a id="sym-1201088"></a>

## FCpuProfilerTrace::OutputDynamicEventType

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 727 · function

```
uint32 FCpuProfilerTrace::OutputDynamicEventType(FNameParam Name,const ANSICHAR * File,uint32 Line)
```

AST · строки 727–755

```
729 Если (AutoRTFM::IsClosed())
731   Возвращает AutoRTFM::Open([&] { return OutputDynamicEventType(Name, File, Line); })
737 Объявляет — FCpuProfilerTraceInternal::FThreadBuffer* ThreadBuffer = FCpuProfilerTraceInternal::ThreadBuffer;
738 Если (!ThreadBuffer)
740   Записывает в ThreadBuffer значение FCpuProfilerTraceInternal::CreateThreadBuffer()
741   Если (!ThreadBuffer)
743     Возвращает 0
747 Объявляет — uint32 SpecId = ThreadBuffer->DynamicFNameScopeNamesMap.FindRef(Name.GetComparisonIndex());
748 Если (!SpecId)
750   Вызывает LLM_SCOPE_BYNAME(TEXT("Trace/CpuProfiler"))
751   Записывает в SpecId значение OutputEventType(Name, File, Line)
752   Вызывает ThreadBuffer->DynamicFNameScopeNamesMap.Add(Name.GetComparisonIndex(), SpecId)
754 Возвращает SpecId
```

<a id="sym-1201089"></a>

## FCpuProfilerTrace::OutputDynamicEventType::__anond8690e2a1c02

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 732 · function

```
FCpuProfilerTrace::OutputDynamicEventType::__anond8690e2a1c02
```

Лямбда AST · строки 732–734

```
731 Захват лямбды — [&]
733 Возвращает OutputDynamicEventType(Name, File, Line)
```

<a id="sym-1201090"></a>

## FCpuProfilerTrace::OutputDynamicEventTypeWithId

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 757 · function

```
uint32 FCpuProfilerTrace::OutputDynamicEventTypeWithId(FNameParam Id,const ANSICHAR * Name,const ANSICHAR * File,uint32 Line)
```

AST · строки 757–792

```
759 Если (AutoRTFM::IsClosed())
761   Возвращает AutoRTFM::Open([&] { return OutputDynamicEventTypeWithId(Id, Name, File, Line); })
767 Объявляет — FCpuProfilerTraceInternal::FThreadBuffer* ThreadBuffer = FCpuProfilerTraceInternal::ThreadBuffer;
768 Если (!ThreadBuffer)
770   Записывает в ThreadBuffer значение FCpuProfilerTraceInternal::CreateThreadBuffer()
771   Если (!ThreadBuffer)
773     Возвращает 0
777 Объявляет — uint32 SpecId = ThreadBuffer->DynamicFNameScopeNamesMap.FindRef(Id.GetComparisonIndex());
778 Если (!SpecId)
780   Вызывает LLM_SCOPE_BYNAME(TEXT("Trace/CpuProfiler"))
781   Если (Name != nullptr)
783     Записывает в SpecId значение OutputEventType(Name, File, Line)
785   Иначе
787     Записывает в SpecId значение OutputEventType(Id, File, Line)
789   Вызывает ThreadBuffer->DynamicFNameScopeNamesMap.Add(Id.GetComparisonIndex(), SpecId)
791 Возвращает SpecId
```

<a id="sym-1201091"></a>

## FCpuProfilerTrace::OutputDynamicEventTypeWithId::__anond8690e2a1d02

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 762 · function

```
FCpuProfilerTrace::OutputDynamicEventTypeWithId::__anond8690e2a1d02
```

Лямбда AST · строки 762–764

```
761 Захват лямбды — [&]
763 Возвращает OutputDynamicEventTypeWithId(Id, Name, File, Line)
```

<a id="sym-1201092"></a>

## FCpuProfilerTrace::OutputDynamicEventTypeWithId

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 794 · function

```
uint32 FCpuProfilerTrace::OutputDynamicEventTypeWithId(FNameParam Id,const TCHAR * Name,const ANSICHAR * File,uint32 Line)
```

AST · строки 794–829

```
796 Если (AutoRTFM::IsClosed())
798   Возвращает AutoRTFM::Open([&] { return OutputDynamicEventTypeWithId(Id, Name, File, Line); })
804 Объявляет — FCpuProfilerTraceInternal::FThreadBuffer* ThreadBuffer = FCpuProfilerTraceInternal::ThreadBuffer;
805 Если (!ThreadBuffer)
807   Записывает в ThreadBuffer значение FCpuProfilerTraceInternal::CreateThreadBuffer()
808   Если (!ThreadBuffer)
810     Возвращает 0
814 Объявляет — uint32 SpecId = ThreadBuffer->DynamicFNameScopeNamesMap.FindRef(Id.GetComparisonIndex());
815 Если (!SpecId)
817   Вызывает LLM_SCOPE_BYNAME(TEXT("Trace/CpuProfiler"))
818   Если (Name != nullptr)
820     Записывает в SpecId значение OutputEventType(Name, File, Line)
822   Иначе
824     Записывает в SpecId значение OutputEventType(Id, File, Line)
826   Вызывает ThreadBuffer->DynamicFNameScopeNamesMap.Add(Id.GetComparisonIndex(), SpecId)
828 Возвращает SpecId
```

<a id="sym-1201093"></a>

## FCpuProfilerTrace::OutputDynamicEventTypeWithId::__anond8690e2a1e02

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 799 · function

```
FCpuProfilerTrace::OutputDynamicEventTypeWithId::__anond8690e2a1e02
```

Лямбда AST · строки 799–801

```
798 Захват лямбды — [&]
800 Возвращает OutputDynamicEventTypeWithId(Id, Name, File, Line)
```

<a id="sym-1201094"></a>

## FCpuProfilerTrace::FlushThreadBuffer

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 831 · function

```
void FCpuProfilerTrace::FlushThreadBuffer()
```

AST · строки 831–848

```
833 Если (AutoRTFM::IsClosed())
835   Вызывает AutoRTFM::Open([&] { FlushThreadBuffer(); })
840   Завершает вызов без значения
843 Объявляет — FCpuProfilerTraceInternal::FThreadBuffer* ThreadBuffer = FCpuProfilerTraceInternal::ThreadBuffer;
844 Если (ThreadBuffer && ThreadBuffer->BufferSize > 0)
846   Вызывает FCpuProfilerTraceInternal::FlushThreadBuffer(ThreadBuffer)
```

<a id="sym-1201095"></a>

## FCpuProfilerTrace::FlushThreadBuffer::__anond8690e2a1f02

Source/Runtime/Core/Private/ProfilingDebugging/CpuProfilerTrace.cpp, строка 836 · function

```
FCpuProfilerTrace::FlushThreadBuffer::__anond8690e2a1f02
```

Лямбда AST · строки 836–838

```
835 Захват лямбды — [&]
837 Вызывает FlushThreadBuffer()
```

<a id="sym-1201096"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 77 · prototype

```
CSV_DEFINE_CATEGORY(CsvProfiler,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

Комментарий исходника

```
Other categories
```

<a id="sym-1201097"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 78 · prototype

```
CSV_DEFINE_CATEGORY(CsvBench,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1201098"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 81 · prototype

```
CSV_DEFINE_CATEGORY(CsvTest,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1201099"></a>

## CSVTest

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 85 · prototype

```
void CSVTest()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201367)

<a id="sym-1201100"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 91 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCsvProfiler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1201101"></a>

## TSAN_ATOMIC

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 343 · prototype

```
TSAN_ATOMIC(bool)
```

[Одноимённые определения макроса](macros.md#macro-1881)

<a id="sym-1201102"></a>

## TSAN_ATOMIC

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 345 · prototype

```
TSAN_ATOMIC(bool)
```

[Одноимённые определения макроса](macros.md#macro-1881)

<a id="sym-1201103"></a>

## FCsvUniqueStatID::FCsvUniqueStatID

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 372 · function

```
FCsvUniqueStatID::FCsvUniqueStatID(const FCsvUniqueStatID & Src)
```

Выполняет присваивание Hash из Src.Hash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 372–375

```
374 Записывает в Hash значение Src.Hash
```

<a id="sym-1201104"></a>

## FCsvUniqueStatID::FCsvUniqueStatID

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 376 · function

```
FCsvUniqueStatID::FCsvUniqueStatID(uint64 InStatIDRaw,int32 InCategoryIndex,bool bInIsFName,bool bInIsCountStat=false)
```

AST · строки 376–383

```
378 Вызывает check(InCategoryIndex < CSV_MAX_CATEGORY_COUNT)
379 Записывает в Fields.IsFName значение bInIsFName ? 1 : 0
380 Записывает в Fields.FNameOrIndex значение InStatIDRaw
381 Записывает в Fields.CategoryIndex значение InCategoryIndex
382 Записывает в Fields.IsCountStat значение bInIsCountStat ? 1 : 0
```

<a id="sym-1201105"></a>

## FCsvUniqueStatID::FCsvUniqueStatID

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 384 · function

```
FCsvUniqueStatID::FCsvUniqueStatID(const FName & Name,int32 InCategoryIndex)
```

AST · строки 384–391

```
386 Вызывает check(InCategoryIndex < CSV_MAX_CATEGORY_COUNT)
387 Записывает в Fields.FNameOrIndex значение Name.ToUnstableInt()
388 Записывает в Fields.CategoryIndex значение InCategoryIndex
389 Записывает в Fields.IsFName значение 1
390 Записывает в Fields.IsCountStat значение 0
```

<a id="sym-1201106"></a>

## FCsvPersistentCustomStats::RecordStats

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 406 · function

```
void FCsvPersistentCustomStats::RecordStats()
```

AST · строки 406–425

```
408 Объявляет — UE::TScopeLock Lock(Cs);
409 Перебор — for (FCsvPersistentCustomStatBase* BaseStat : Stats)
411   Выбор ветви — switch(BaseStat->GetStatType())
413     Ветка ECsvPersistentCustomStatType::Float
415       Вызывает RecordStat<float>(BaseStat)
416       Выходит из ближайшего цикла или switch — break;
418     Ветка ECsvPersistentCustomStatType::Int
420       Вызывает RecordStat<int32>(BaseStat)
421       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1201107"></a>

## FCsvPersistentCustomStats::GetOrCreatePersistentCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 429 · function

```
TCsvPersistentCustomStat<T> * FCsvPersistentCustomStats::GetOrCreatePersistentCustomStat(FName Name,int32 CategoryIndex,bool bResetEachFrame)
```

AST · строки 429–448

```
431 Вызывает LLM_SCOPE(ELLMTag::CsvProfiler)
432 Объявляет — UE::TScopeLock Lock(Cs);
433 Объявляет — FCsvUniqueStatID Id(Name, CategoryIndex);
434 Объявляет — FCsvPersistentCustomStatBase** FindStat = StatLookup.Find(Id.Hash);
435 Если (FindStat)
437   Если (TCsvPersistentCustomStat<T>::GetClassStatType() == (*FindStat)->GetStatType())
439     Возвращает static_cast<TCsvPersistentCustomStat<T>*>(*FindStat)
441   Вызывает UE_LOGF(LogCsvProfiler, Fatal, "Error: Custom stat %ls was already registered with a different type", *Name.ToString())
444 Объявляет — TCsvPersistentCustomStat<T>* NewStat = new TCsvPersistentCustomStat<T>(Name, CategoryIndex, bResetEachFrame);
445 Вызывает StatLookup.Add(Id.Hash, NewStat)
446 Вызывает Stats.Add(NewStat)
447 Возвращает NewStat
```

<a id="sym-1201108"></a>

## FCsvPersistentCustomStats::RecordStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 451 · function

```
void FCsvPersistentCustomStats::RecordStat(FCsvPersistentCustomStatBase * BaseStat)
```

AST · строки 451–459

```
453 Объявляет — TCsvPersistentCustomStat<T>* Stat = static_cast<TCsvPersistentCustomStat<T>*>(BaseStat);
454 Вызывает FCsvProfiler::RecordCustomStat(Stat->Name, Stat->CategoryIndex, Stat->GetValue(), ECsvCustomStatOp::Set)
455 Если (Stat->bResetEachFrame)
457   Вызывает Stat->Set(0)
```

<a id="sym-1201109"></a>

## CsvBeginNamedEvent

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 476 · function

```
void CsvBeginNamedEvent(FColor Color,const char * NamedEventName)
```

AST с фрагментами · строки 476–492

```
478 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
479   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel))
481     Вызывает FCpuProfilerTrace::OutputBeginDynamicEvent(NamedEventName, __FILE__, __LINE__)
483   Фрагмент с неоднозначным синтаксисом — else
486 Ветка препроцессора — #if PLATFORM_IMPLEMENTS_BeginNamedEventStatic
487   Вызывает FPlatformMisc::BeginNamedEventStatic(Color, NamedEventName)
488   Ветка препроцессора — #else
489     Вызывает FPlatformMisc::BeginNamedEvent(Color, NamedEventName)
```

<a id="sym-1201110"></a>

## CsvBeginNamedEvent

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 494 · function

```
void CsvBeginNamedEvent(FColor Color,const FName & StatName)
```

AST с фрагментами · строки 494–510

```
496 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
497   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel))
499     Вызывает FCpuProfilerTrace::OutputBeginDynamicEvent(StatName, __FILE__, __LINE__)
501   Фрагмент с неоднозначным синтаксисом — else
504 Ветка препроцессора — #if PLATFORM_IMPLEMENTS_BeginNamedEventStatic
505   Вызывает FPlatformMisc::BeginNamedEventStatic(Color, *StatName.ToString())
506   Ветка препроцессора — #else
507     Вызывает FPlatformMisc::BeginNamedEvent(Color, *StatName.ToString())
```

<a id="sym-1201111"></a>

## CsvEndNamedEvent

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 512 · function

```
void CsvEndNamedEvent()
```

AST с фрагментами · строки 512–524

```
514 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
515   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel))
517     Вызывает FCpuProfilerTrace::OutputEndEvent()
519   Фрагмент с неоднозначным синтаксисом — else
522 Вызывает FPlatformMisc::EndNamedEvent()
```

<a id="sym-1201112"></a>

## IsContinuousWriteEnabled

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 538 · function

```
bool IsContinuousWriteEnabled(bool bGameThread)
```

AST с фрагментами · строки 538–556

```
540 Ветка препроцессора — #if CSV_PROFILER_ALLOW_DEBUG_FEATURES
541   Объявляет — static bool bContinuousWritesDisabled = FParse::Param(FCommandLine::Get(), TEXT("csvContinuousWritesDisabled"));
542   Если (bContinuousWritesDisabled)
544     Возвращает false
547 Объявляет — int32 CVarValue = -1;
548 Ветка препроцессора — #if UE_BUILD_SHIPPING
549   Записывает в CVarValue значение bGameThread ? CVarCsvShippingContinuousWrites.GetValueOnGameThread() : CVarCsvShippingContinuousWrites.GetValueOnAnyThread()
550   Если (CVarValue == -1)
550     Операция — 
553 Записывает в CVarValue значение bGameThread ? CVarCsvContinuousWrites.GetValueOnGameThread() : CVarCsvContinuousWrites.GetValueOnAnyThread()
555 Возвращает CVarValue > 0
```

<a id="sym-1201113"></a>

## GetMaxFileSizeMB

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 558 · function

```
int32 GetMaxFileSizeMB(bool bGameThread)
```

AST с фрагментами · строки 558–569

```
560 Объявляет — int32 CVarValue = -1;
561 Ветка препроцессора — #if UE_BUILD_SHIPPING
562   Записывает в CVarValue значение bGameThread ? CVarCsvShippingMaxFileSizeMB.GetValueOnGameThread() : CVarCsvShippingMaxFileSizeMB.GetValueOnAnyThread()
563   Если (CVarValue == -1)
563     Операция — 
566 Записывает в CVarValue значение bGameThread ? CVarCsvMaxFileSizeMB.GetValueOnGameThread() : CVarCsvMaxFileSizeMB.GetValueOnAnyThread()
568 Возвращает CVarValue
```

<a id="sym-1201114"></a>

## ValidateFName

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 571 · function

```
CSV_PROFILER_INLINE void ValidateFName(const FName & StatName)
```

AST · строки 571–580

```
573 Вызывает ensureMsgf(StatName.GetNumber() == 0, TEXT("Numbered FName stats (suffixed _<number>) are not supported. Stat name: '%s'"), *StatName.ToString())
574 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER && !UE_BUILD_SHIPPING
575   Если (StatName.GetNumber() > 0 && CVarNumberedFNamesStatsAreFatal.GetValueOnAnyThread())
577     Вызывает UE_LOGF(LogCsvProfiler, Fatal, "Numbered FName stats (suffixed _<number>) are not supported. Stat name: '%ls'. Disable csv.NumberedFNamesStatsAreFatal to make this non-fatal", *StatName.ToString())
```

<a id="sym-1201115"></a>

## FCsvABTest::FCsvABTest

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 586 · function

```
FCsvABTest::FCsvABTest()
```

AST · строки 586–591

```
587 Инициализирует — : StatFrameOffset(0) , SwitchDuration(7) , bPrevCapturing(false) , bFastCVarSet(false)
591 Пустое тело функции.
```

<a id="sym-1201116"></a>

## FCsvABTest::AddCVarABData

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 593 · function

```
void FCsvABTest::AddCVarABData(const FString & CVarName,int32 Count)
```

AST · строки 593–610

```
595 Записывает в Count значение CVarValues.Num() - Count
596 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(*CVarName);
598 Если (Count > 0 && ConsoleVariable != nullptr)
600   Вызывает CVarABDataArray.Add({ CVarName, *CVarName, ConsoleVariable, ConsoleVariable->GetString(), Count, FLT_MAX })
602 Иначе
602   Если (ConsoleVariable == nullptr)
604     Вызывает UE_LOGF(LogCsvProfiler, Log, "Skipping CVar %ls - Not found", *CVarName)
606   Иначе
606     Если (Count == 0)
608       Вызывает UE_LOGF(LogCsvProfiler, Log, "Skipping CVar %ls - No value specified", *CVarName)
```

<a id="sym-1201117"></a>

## FCsvABTest::IterateABTestArguments

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 612 · function

```
void FCsvABTest::IterateABTestArguments(const FString & ABTestString)
```

AST · строки 612–664

```
614 Объявляет — int32 FindIndex;
615 Если (!ABTestString.FindChar(TEXT('='), FindIndex))
617   Завершает вызов без значения
620 Объявляет — int32 Count = CVarValues.Num();
622 Объявляет — FString CVarName = ABTestString.Mid(0, FindIndex);
623 Объявляет — FString ValueStr = ABTestString.Mid(FindIndex + 1);
624 Цикл с условием — while (true)
626   Объявляет — int32 CommaIndex;
627   Объявляет — bool bComma = ValueStr.FindChar(TEXT(','), CommaIndex);
628   Объявляет — int32 SemiColonIndex;
629   Объявляет — bool bSemiColon = ValueStr.FindChar(TEXT(';'), SemiColonIndex);
631   Если (bComma)
633     Если (!bSemiColon || (bSemiColon && CommaIndex<SemiColonIndex))
635       Объявляет — FString Val = ValueStr.Mid(0, CommaIndex);
636       Вызывает CVarValues.Add(FCString::Atof(*Val))
637       Вызывает ValueStr.MidInline(CommaIndex + 1, MAX_int32, EAllowShrinking::No)
638       Переходит к следующей итерации — continue;
642   Если (bSemiColon)
644     Если (SemiColonIndex==0)
646       Вызывает AddCVarABData(CVarName, Count)
647       Вызывает IterateABTestArguments(ValueStr.Mid(SemiColonIndex + 1))
648       Выходит из ближайшего цикла или switch — break;
650     Иначе
652       Объявляет — FString Val = ValueStr.Mid(0, SemiColonIndex);
653       Вызывает CVarValues.Add(FCString::Atof(*Val))
654       Вызывает ValueStr.MidInline(SemiColonIndex, MAX_int32, EAllowShrinking::No)
655       Переходит к следующей итерации — continue;
659   Вызывает CVarValues.Add(FCString::Atof(*ValueStr))
660   Вызывает AddCVarABData(CVarName, Count)
661   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1201118"></a>

## FCsvABTest::InitFromCommandline

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 666 · function

```
void FCsvABTest::InitFromCommandline()
```

AST · строки 666–704

```
668 Объявляет — FString ABTestString;
669 Если (FParse::Value(FCommandLine::Get(), TEXT("csvABTest="), ABTestString, false))
671   Вызывает IterateABTestArguments(ABTestString)
673   Если (CVarABDataArray.Num() > 0)
675     Вызывает UE_LOGF(LogCsvProfiler, Log, "Initialized CSV Profiler A/B test")
677     Объявляет — int32 CVarValuesIndex = 0;
678     Цикл — for (int32 Index = 0; Index < CVarABDataArray.Num(); ++Index)
680       Объявляет — const FCVarABData& CVarABData = CVarABDataArray[Index];
682       Вызывает UE_LOGF(LogCsvProfiler, Log, "  CVar %ls [Original value: %ls] AB Test with values:", *CVarABData.CVarName, *CVarABData.OriginalValue)
683       Цикл — for (int32 i = 0; i < CVarABData.Count; ++i)
685         Вызывает UE_LOGF(LogCsvProfiler, Log, "    [%d] : %.2f", i, CVarValues[CVarValuesIndex + i])
688       Обновляет CVarValuesIndex операцией += с CVarABData.Count
691     Вызывает FParse::Value(FCommandLine::Get(), TEXT("csvABTestStatFrameOffset="), StatFrameOffset)
692     Вызывает FParse::Value(FCommandLine::Get(), TEXT("csvABTestSwitchDuration="), SwitchDuration)
693     Записывает в bFastCVarSet значение FParse::Param(FCommandLine::Get(), TEXT("csvABTestFastCVarSet"))
694     Вызывает UE_LOGF(LogCsvProfiler, Log, "Stat Offset: %d frames", StatFrameOffset)
695     Вызывает UE_LOGF(LogCsvProfiler, Log, "Switch Duration : %d frames", SwitchDuration)
696     Вызывает UE_LOGF(LogCsvProfiler, Log, "Fast cvar set: %ls", bFastCVarSet ? TEXT("Enabled") : TEXT("Disabled"))
699   Иначе
701     Вызывает UE_LOGF(LogCsvProfiler, Log, "CSV Profiler A/B has not initialized")
```

<a id="sym-1201119"></a>

## FCsvABTest::BeginFrameUpdate

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 706 · function

```
void FCsvABTest::BeginFrameUpdate(int32 FrameNumber,bool bCapturing)
```

AST · строки 706–758

```
708 Если (CVarABDataArray.Num() == 0)
710   Завершает вызов без значения
713 Если (bCapturing)
715   Объявляет — int32 CVarValuesIndex = 0;
716   Цикл — for (int32 Index = 0; Index < CVarABDataArray.Num(); ++Index)
718     Объявляет — FCVarABData& CVarABData = CVarABDataArray[Index];
720     Объявляет — int32 ValueIndex = (FrameNumber / SwitchDuration) % CVarABData.Count;
721     Объявляет — int32 StatValueIndex = ((FrameNumber - StatFrameOffset) / SwitchDuration) % CVarABData.Count;
723     Обновляет ValueIndex операцией += с CVarValuesIndex
724     Обновляет StatValueIndex операцией += с CVarValuesIndex
725     Обновляет CVarValuesIndex операцией += с CVarABData.Count
728     Объявляет — float Value = CVarValues[ValueIndex];
729     Если (Value != CVarABData.PreviousValue)
731       Объявляет — EConsoleVariableFlags CVarFlags = ECVF_SetByCode;
732       Если (bFastCVarSet)
734         Записывает в CVarFlags значение EConsoleVariableFlags(CVarFlags | ECVF_Set_NoSinkCall_Unsafe)
736       Вызывает CVarABData.ConsoleVariable->Set(*FString::Printf(TEXT("%f"), Value), CVarFlags)
738       Записывает в CVarABData.PreviousValue значение Value
742     Вызывает FCsvProfiler::RecordCustomStat(CVarABData.CVarStatFName, CSV_CATEGORY_INDEX_GLOBAL, CVarValues[StatValueIndex], ECsvCustomStatOp::Set)
745 Иначе
745   Если (bPrevCapturing == true)
749     Цикл — for (int32 Index = 0; Index < CVarABDataArray.Num(); ++Index)
751       Вызывает CVarABDataArray[Index].ConsoleVariable->Set(*CVarABDataArray[Index].OriginalValue)
753       Вызывает UE_LOGF(LogCsvProfiler, Log, "CSV Profiler A/B test - setting %ls=%ls", *CVarABDataArray[Index].CVarName, *CVarABDataArray[Index].OriginalValue)
757 Записывает в bPrevCapturing значение bCapturing
```

<a id="sym-1201120"></a>

## FCsvBenchmark::FTimer::FTimer

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 793 · function

```
FCsvBenchmark::FTimer::FTimer()
```

AST · строки 793–796

```
795 Записывает в StartCycles значение FPlatformTime::Cycles64()
```

<a id="sym-1201121"></a>

## FCsvBenchmark::FTimer::GetTimeElapsed

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 797 · function

```
double FCsvBenchmark::FTimer::GetTimeElapsed()
```

AST · строки 797–801

```
799 Объявляет — uint64 CyclesElapsed = FPlatformTime::Cycles64() - StartCycles;
800 Возвращает FPlatformTime::ToSeconds64(CyclesElapsed)
```

<a id="sym-1201122"></a>

## FCsvBenchmark::Run

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 807 · function

```
FCsvBenchmarkResult FCsvBenchmark::Run(int32 IterationCount)
```

AST · строки 807–844

```
809 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(CsvBench)
810 Записывает в bIsRunning значение true
811 Объявляет — FCsvBenchmarkResult Result;
812 Объявляет — FTimer MainTimer;
814 Объявляет — FTimer TimingStatTimer;
815 Цикл — for (int i=0; i<IterationCount; i++)
817   Вызывает CSV_SCOPED_TIMING_STAT(CsvBench, TimingStat1)
818   Вызывает CSV_SCOPED_TIMING_STAT(CsvBench, TimingStat2)
819   Вызывает CSV_SCOPED_TIMING_STAT(CsvBench, TimingStat3)
820   Вызывает CSV_SCOPED_TIMING_STAT(CsvBench, TimingStat4)
822 Записывает в Result.TimingStatTimeNs значение TimingStatTimer.GetTimeElapsed() * 1000000000.0 / double(IterationCount * 4)
824 Объявляет — FTimer CustomStatTimer;
825 Цикл — for (int i = 0; i < IterationCount; i++)
827   Вызывает CSV_CUSTOM_STAT(CsvBench, CustomStat, 1.0f, ECsvCustomStatOp::Accumulate)
828   Вызывает CSV_CUSTOM_STAT(CsvBench, CustomStat, 1.0f, ECsvCustomStatOp::Accumulate)
829   Вызывает CSV_CUSTOM_STAT(CsvBench, CustomStat, 1.0f, ECsvCustomStatOp::Accumulate)
830   Вызывает CSV_CUSTOM_STAT(CsvBench, CustomStat, 1.0f, ECsvCustomStatOp::Accumulate)
832 Записывает в Result.CustomStatTimeNs значение CustomStatTimer.GetTimeElapsed() * 1000000000.0 / double(IterationCount * 4)
834 Объявляет — double BenchTotalTimeMs = MainTimer.GetTimeElapsed() * 1000.0;
835 Вызывает UE_LOGF(LogCsvProfiler, Log, "Csv profiler benchmark completed (%d iterations). Time taken: %.2fms", IterationCount, BenchTotalTimeMs )
836 Вызывает UE_LOGF(LogCsvProfiler, Log, "Timing stat ns: %.2fns", Result.TimingStatTimeNs)
837 Вызывает UE_LOGF(LogCsvProfiler, Log, "Custom stat ns: %.2fns", Result.CustomStatTimeNs)
839 Вызывает CSV_METADATA(TEXT("CsvBench_TimingStat_ns"), *LexToString(Result.TimingStatTimeNs))
840 Вызывает CSV_METADATA(TEXT("CsvBench_CustomStat_ns"), *LexToString(Result.CustomStatTimeNs))
841 Вызывает CSV_METADATA(TEXT("CsvBench_Duration_ms"), *LexToString(BenchTotalTimeMs))
842 Записывает в bIsRunning значение false
843 Возвращает Result
```

<a id="sym-1201123"></a>

## FCsvBenchmark::IsRunning

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 846 · function

```
bool FCsvBenchmark::IsRunning() const
```

AST · строки 846–849

```
848 Возвращает bIsRunning
```

<a id="sym-1201124"></a>

## FCsvCategoryData::Get

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 857 · function

```
FCsvCategoryData * FCsvCategoryData::Get()
```

AST · строки 857–865

```
859 Если (!Instance)
861   Записывает в Instance значение new FCsvCategoryData
862   Вызывает FMemory::Memzero(GCsvCategoriesEnabled, sizeof(GCsvCategoriesEnabled))
864 Возвращает Instance
```

<a id="sym-1201125"></a>

## FCsvCategoryData::GetCategoryNameByIndex

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 867 · function

```
FString FCsvCategoryData::GetCategoryNameByIndex(int32 Index) const
```

AST · строки 867–871

```
869 Объявляет — UE::TScopeLock Lock(CS);
870 Возвращает CategoryNames[Index]
```

<a id="sym-1201126"></a>

## FCsvCategoryData::GetCategoryCount

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 873 · function

```
int32 FCsvCategoryData::GetCategoryCount() const
```

Возвращает результат CategoryNames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 873–876

```
875 Возвращает CategoryNames.Num()
```

<a id="sym-1201127"></a>

## FCsvCategoryData::GetCategoryIndex

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 878 · function

```
int32 FCsvCategoryData::GetCategoryIndex(const FString & CategoryName) const
```

AST · строки 878–887

```
880 Объявляет — UE::TScopeLock Lock(CS);
881 Объявляет — const int32* CategoryIndex = CategoryNameToIndex.Find(CategoryName.ToLower());
882 Если (CategoryIndex)
884   Возвращает *CategoryIndex
886 Возвращает -1
```

<a id="sym-1201128"></a>

## FCsvCategoryData::UpdateCategoryFromConfig

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 889 · function

```
void FCsvCategoryData::UpdateCategoryFromConfig(int32 CategoryIndex)
```

AST · строки 889–911

```
891 Если (GAllCategoriesStartDisabled)
893   Завершает вызов без значения
895 Перебор — for (FString const& DisabledCategory : CategoriesDisabledInConfig)
897   Если (FWildcardString::IsMatch(*DisabledCategory, *CategoryNames[CategoryIndex]))
899     Вызывает UE_LOGF(LogCsvProfiler, Log, "Config disabled category %ls", *CategoryNames[CategoryIndex])
900     Записывает в GCsvCategoriesEnabled[CategoryIndex] значение false
903 Перебор — for (FString const& EnabledCategory : CategoriesEnabledInConfig)
905   Если (FWildcardString::IsMatch(*EnabledCategory, *CategoryNames[CategoryIndex]))
907     Вызывает UE_LOGF(LogCsvProfiler, Log, "Config enabled category %ls", *CategoryNames[CategoryIndex])
908     Записывает в GCsvCategoriesEnabled[CategoryIndex] значение true
```

<a id="sym-1201129"></a>

## FCsvCategoryData::UpdateCategoriesFromConfig

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 913 · function

```
void FCsvCategoryData::UpdateCategoriesFromConfig()
```

AST · строки 913–931

```
915 Объявляет — TArray<FString> NewCategoriesDisabledInConfig;
916 Объявляет — TArray<FString> NewCategoriesEnabledInConfig;
918 Вызывает GConfig->GetArray(TEXT("CsvProfiler"), TEXT("EnabledCategories"), NewCategoriesEnabledInConfig, GEngineIni)
919 Вызывает GConfig->GetArray(TEXT("CsvProfiler"), TEXT("DisabledCategories"), NewCategoriesDisabledInConfig, GEngineIni)
922 Если (NewCategoriesEnabledInConfig != CategoriesEnabledInConfig || NewCategoriesDisabledInConfig != CategoriesDisabledInConfig )
924   Записывает в CategoriesEnabledInConfig значение NewCategoriesEnabledInConfig
925   Записывает в CategoriesDisabledInConfig значение NewCategoriesDisabledInConfig
926   Цикл — for (int i = 0; i < GetCategoryCount(); ++i)
928     Вызывает UpdateCategoryFromConfig(i)
```

<a id="sym-1201130"></a>

## FCsvCategoryData::RegisterCategory

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 933 · function

```
int32 FCsvCategoryData::RegisterCategory(const FString & CategoryName,bool bEnableByDefault,bool bIsGlobal)
```

AST · строки 933–973

```
935 Объявляет — int32 Index = -1;
939 Если (IsReloadActive())
941   Возвращает Index
943 Если (GAllCategoriesStartDisabled)
945   Записывает в bEnableByDefault значение false
947 Объявляет — UE::TScopeLock Lock(CS);
949 Записывает в Index значение GetCategoryIndex(CategoryName)
950 Если (ensureMsgf(Index == -1, TEXT("CSV stat category already declared: %s. Note: Categories are not case sensitive"), *CategoryName))
952   Если (bIsGlobal)
954     Записывает в Index значение 0
956   Иначе
958     Записывает в Index значение CategoryNames.Num()
959     Вызывает CategoryNames.AddDefaulted()
961   Вызывает check(Index < CSV_MAX_CATEGORY_COUNT)
962   Если (Index < CSV_MAX_CATEGORY_COUNT)
964     Записывает в GCsvCategoriesEnabled[Index] значение bEnableByDefault
965     Записывает в CategoryNames[Index] значение CategoryName
966     Вызывает CategoryNameToIndex.Add(CategoryName.ToLower(), Index)
967     Вызывает UpdateCategoryFromConfig(Index)
969   Вызывает TRACE_CSV_PROFILER_REGISTER_CATEGORY(Index, *CategoryName)
972 Возвращает Index
```

<a id="sym-1201131"></a>

## FCsvCategoryData::FCsvCategoryData

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 977 · function

```
FCsvCategoryData::FCsvCategoryData()
```

Передаёт управление CategoryNames.AddDefaulted с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 977–981

```
980 Вызывает CategoryNames.AddDefaulted(1)
```

<a id="sym-1201132"></a>

## FCsvProfiler::GetCategoryIndex

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 994 · function

```
int32 FCsvProfiler::GetCategoryIndex(const FString & CategoryName)
```

AST · строки 994–997

```
996 Возвращает FCsvCategoryData::Get()->GetCategoryIndex(CategoryName)
```

<a id="sym-1201133"></a>

## FCsvProfiler::RegisterCategory

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 999 · function

```
int32 FCsvProfiler::RegisterCategory(const FString & CategoryName,bool bEnableByDefault,bool bIsGlobal)
```

AST · строки 999–1002

```
1001 Возвращает FCsvCategoryData::Get()->RegisterCategory(CategoryName, bEnableByDefault, bIsGlobal)
```

<a id="sym-1201134"></a>

## FCsvProfiler::GetFrameExecCommands

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1004 · function

```
void FCsvProfiler::GetFrameExecCommands(TArray<FString> & OutFrameCommands)
```

AST · строки 1004–1041

```
1006 Вызывает check(IsInGameThread())
1007 Вызывает OutFrameCommands.Empty()
1008 Если (!GCsvProfilerIsCapturing)
1010   Завершает вызов без значения
1012 Если (GCsvFrameExecCmds)
1014   Объявляет — TArray<FString>* FrameCommands = GCsvFrameExecCmds->Find(CaptureFrameNumber);
1015   Если (FrameCommands)
1017     Записывает в OutFrameCommands значение *FrameCommands
1020 Если (GCsvFrameModuloExecCmds)
1022   Цикл — for (auto It(GCsvFrameModuloExecCmds->CreateConstIterator()); It; ++It)
1024     Объявляет — uint32 FrameModulo = It.Key();
1025     Если ((CaptureFrameNumber % FrameModulo) == 0)
1027       Вызывает OutFrameCommands.Append(It.Value())
1031 Если (GCsvEventExecCmds)
1033   Перебор — for (FEventExecCmds& EventPair : *GCsvEventExecCmds)
1035     Если (FPlatformAtomics::InterlockedExchange(&EventPair.bIsActive, (int32)0) > 0)
1037       Вызывает OutFrameCommands.Append(EventPair.Cmds)
```

<a id="sym-1201135"></a>

## IsInCsvProcessingThread

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1044 · function

```
bool IsInCsvProcessingThread()
```

AST · строки 1044–1048

```
1046 Объявляет — uint32 ProcessingThreadId = GGameThreadIsCsvProcessingThread ? GGameThreadId : GCsvProcessingThreadId;
1047 Возвращает FPlatformTLS::GetCurrentThreadId() == ProcessingThreadId
```

<a id="sym-1201136"></a>

## HandleCSVProfileCommand

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1050 · function

```
void HandleCSVProfileCommand(const TArray<FString> & Args)
```

AST · строки 1050–1087

```
1052 Если (Args.Num() < 1)
1054   Завершает вызов без значения
1057 Объявляет — FString Param = Args[0];
1059 Если (Param == TEXT("START"))
1061   Вызывает FCsvProfiler::Get()->BeginCapture(-1, FString(), GCsvFileName)
1063 Иначе
1063   Если (Param == TEXT("STOP"))
1065     Вызывает FCsvProfiler::Get()->EndCapture()
1067   Иначе
1067     Если (FParse::Value(*Param, TEXT("STARTFILE="), GCsvFileName))
1070     Иначе
1070       Если (Param == TEXT("EXITONCOMPLETION"))
1072         Записывает в GCsvExitOnCompletion значение true
1074       Иначе
1076         Объявляет — int32 CaptureFrames = 0;
1077         Если (FParse::Value(*Param, TEXT("FRAMES="), CaptureFrames))
1079           Вызывает FCsvProfiler::Get()->BeginCapture(CaptureFrames, FString(), GCsvFileName)
1081         Объявляет — int32 RepeatCount = 0;
1082         Если (FParse::Value(*Param, TEXT("REPEAT="), RepeatCount))
1084           Записывает в GCsvRepeatCount значение RepeatCount
```

<a id="sym-1201137"></a>

## CsvProfilerBeginFrame

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1089 · function

```
void CsvProfilerBeginFrame()
```

AST · строки 1089–1092

```
1091 Вызывает FCsvProfiler::Get()->BeginFrame()
```

<a id="sym-1201138"></a>

## CsvProfilerEndFrame

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1094 · function

```
void CsvProfilerEndFrame()
```

AST · строки 1094–1097

```
1096 Вызывает FCsvProfiler::Get()->EndFrame()
```

<a id="sym-1201139"></a>

## CsvProfilerBeginFrameRT

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1099 · function

```
void CsvProfilerBeginFrameRT()
```

AST · строки 1099–1102

```
1101 Вызывает FCsvProfiler::Get()->BeginFrameRT()
```

<a id="sym-1201140"></a>

## CsvProfilerEndFrameRT

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1104 · function

```
void CsvProfilerEndFrameRT()
```

AST · строки 1104–1107

```
1106 Вызывает FCsvProfiler::Get()->EndFrameRT()
```

<a id="sym-1201141"></a>

## CsvProfilerReadConfig

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1109 · function

```
void CsvProfilerReadConfig()
```

AST · строки 1109–1114

```
1111 Вызывает check(GConfig)
1112 Вызывает GConfig->GetBool(TEXT("CsvProfiler"), TEXT("bEventTimestamps"), GCsvEventTimestamps, GEngineIni)
1113 Вызывает FCsvCategoryData::Get()->UpdateCategoriesFromConfig()
```

<a id="sym-1201142"></a>

## HandleCSVCategoryCommand

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1123 · function

```
void HandleCSVCategoryCommand(const TArray<FString> & Args,UWorld * World,FOutputDevice & OutputDevice)
```

AST · строки 1123–1165

```
1125 Если ((Args.Num() >= 1) && (Args.Num() <= 2))
1127   Объявляет — const FCsvProfiler* CsvProfiler = FCsvProfiler::Get();
1128   Объявляет — const FString& Category = Args[0];
1129   Объявляет — const int32 CategoryIndex = CsvProfiler->GetCategoryIndex(Category);
1130   Если (CategoryIndex < 0)
1132     Вызывает OutputDevice.Logf(ELogVerbosity::Error, TEXT("CsvProfiler: category '%s' does not exist."), *Category)
1133     Завершает вызов без значения
1136   Объявляет — bool bEnabled = true;
1137   Объявляет — bool bIsOperationValid = true;
1138   Если (Args.Num() == 2)
1140     Объявляет — const FString& Operation = Args[1];
1141     Если (Operation.Compare(TEXT("disable"), ESearchCase::IgnoreCase) == 0)
1143       Записывает в bEnabled значение false
1145     Иначе
1145       Если (Operation.Compare(TEXT("enable"), ESearchCase::IgnoreCase) != 0)
1147         Записывает в bIsOperationValid значение false
1150   Иначе
1153     Записывает в bEnabled значение !CsvProfiler->IsCategoryEnabled(CategoryIndex)
1155   Если (bIsOperationValid)
1157     Вызывает CsvProfiler->EnableCategoryByIndex(CategoryIndex, bEnabled)
1158     Вызывает OutputDevice.Logf(ELogVerbosity::Log, TEXT("CsvProfiler: category '%s' is now %s."), *Category, bEnabled ? TEXT("enabled") : TEXT("disabled"))
1159     Завершает вызов без значения
1164 Вызывает OutputDevice.Logf(ELogVerbosity::Error, TEXT("CsvProfiler: Usage: csvcategory <category> [enable/disable] (toggles if second parameter is omitted)"))
```

<a id="sym-1201143"></a>

## HandleCSVDeleteDefaultDirectoryCommand

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1173 · function

```
void HandleCSVDeleteDefaultDirectoryCommand()
```

AST · строки 1173–1183

```
1175 Если ((GCsvProfilerIsCapturing && IsContinuousWriteEnabled(true)) || GCsvProfilerIsWritingFile)
1177   Вызывает UE_LOGF(LogCsvProfiler, Error, "CSV Profiler is writing file, ignoring command csv.DeleteDefaultDirectory")
1179 Иначе
1181   Вызывает IFileManager::Get().DeleteDirectory(*FCsvProfiler::GetDefaultDirectory(), false, true)
```

<a id="sym-1201144"></a>

## TSingleProducerSingleConsumerList::FBlock::FBlock

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1202 · function

```
TSingleProducerSingleConsumerList::FBlock::FBlock()
```

AST · строки 1202–1204

```
1202 Инициализирует — : Next(nullptr)
1203 Пустое тело функции.
```

<a id="sym-1201145"></a>

## TSingleProducerSingleConsumerList::TSingleProducerSingleConsumerList

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1214 · function

```
TSingleProducerSingleConsumerList::TSingleProducerSingleConsumerList()
```

AST · строки 1214–1227

```
1216 Записывает в HeadBlock значение nullptr
1217 Записывает в TailBlock значение nullptr
1218 Ветка препроцессора — #if DO_GUARD_SLOW
1219   Записывает в bElementReserved значение false
1221 Ветка препроцессора — #if LIST_VALIDATION
1222   Записывает в LastDebugIndex значение -1
1224 Записывает в Counter значение 0
1225 Записывает в ConsumerThreadReadIndex значение 0
1226 Записывает в ConsumerThreadDeleteIndex значение 0
```

<a id="sym-1201146"></a>

## TSingleProducerSingleConsumerList::~TSingleProducerSingleConsumerList

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1229 · function

```
TSingleProducerSingleConsumerList::~TSingleProducerSingleConsumerList()
```

AST · строки 1229–1243

```
1234 Цикл с условием — while (HeadBlock)
1236   Объявляет — FBlock* PrevBlock = HeadBlock;
1237   Записывает в HeadBlock значение HeadBlock->Next
1238   Операция — delete PrevBlock
1241 Записывает в HeadBlock значение nullptr
1242 Записывает в TailBlock значение nullptr
```

<a id="sym-1201147"></a>

## TSingleProducerSingleConsumerList::ReserveElement

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1247 · function

```
CSV_PROFILER_INLINE T * TSingleProducerSingleConsumerList::ReserveElement()
```

AST · строки 1247–1262

```
1249 Ветка препроцессора — #if DO_GUARD_SLOW
1250   Вызывает checkSlow(!bElementReserved)
1251   Записывает в bElementReserved значение true
1253 Объявляет — uint32 TailBlockSize = Counter % BlockSize;
1254 Если (TailBlockSize == 0)
1256   Вызывает AddTailBlock()
1258 Ветка препроцессора — #if LIST_VALIDATION
1259   Записывает в TailBlock->DebugIndices[Counter % BlockSize] значение Counter
1261 Возвращает &TailBlock->Entries[TailBlockSize]
```

<a id="sym-1201148"></a>

## TSingleProducerSingleConsumerList::CommitElement

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1266 · function

```
CSV_PROFILER_INLINE void TSingleProducerSingleConsumerList::CommitElement()
```

AST · строки 1266–1276

```
1268 Ветка препроцессора — #if DO_GUARD_SLOW
1269   Вызывает checkSlow(bElementReserved)
1270   Записывает в bElementReserved значение false
1272 Вызывает FPlatformMisc::MemoryBarrier()
1275 Операция — Counter++
```

<a id="sym-1201149"></a>

## TSingleProducerSingleConsumerList::HasNewData

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1279 · function

```
bool TSingleProducerSingleConsumerList::HasNewData() const
```

AST · строки 1279–1284

```
1281 Объявляет — volatile uint64 CurrentCounterValue = Counter;
1282 Вызывает FPlatformMisc::MemoryBarrier()
1283 Возвращает CurrentCounterValue > ConsumerThreadReadIndex
```

<a id="sym-1201150"></a>

## TSingleProducerSingleConsumerList::PopAll

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1287 · function

```
void TSingleProducerSingleConsumerList::PopAll(TArray<T> & ElementsOut,int64 MaxSlackMemBytes=-1)
```

AST · строки 1287–1337

```
1289 Объявляет — volatile uint64 CurrentCounterValue = Counter;
1290 Вызывает FPlatformMisc::MemoryBarrier()
1292 Объявляет — uint32 MaxElementsToPop = uint32(CurrentCounterValue - ConsumerThreadReadIndex);
1295 Объявляет — int64 SlackMemBytes = ( (int64)ElementsOut.GetSlack() - (int64)MaxElementsToPop ) * (int64)sizeof(T);
1296 Если ( MaxSlackMemBytes >= 0 && SlackMemBytes > MaxSlackMemBytes )
1298   Вызывает ElementsOut.Shrink()
1302 Вызывает ElementsOut.Reserve(ElementsOut.Num() + MaxElementsToPop)
1304 Объявляет — uint32 IndexInBlock = ConsumerThreadReadIndex % BlockSize;
1306 Цикл — for (uint32 Index = 0; Index < MaxElementsToPop; ++Index)
1309   Если (ConsumerThreadReadIndex == (ConsumerThreadDeleteIndex + BlockSize))
1314     Объявляет — FBlock* PrevBlock = HeadBlock;
1315     Записывает в HeadBlock значение HeadBlock->Next
1316     Записывает в IndexInBlock значение 0
1317     Операция — delete PrevBlock
1319     Записывает в ConsumerThreadDeleteIndex значение ConsumerThreadReadIndex
1321   Вызывает check(HeadBlock != nullptr)
1322   Вызывает check(IndexInBlock < BlockSize)
1324   Объявляет — T& Element = HeadBlock->Entries[IndexInBlock];
1327   Вызывает ElementsOut.Emplace(MoveTemp(Element))
1329   Ветка препроцессора — #if LIST_VALIDATION
1330     Объявляет — int32 DebugIndex = HeadBlock->DebugIndices[IndexInBlock];
1331     Вызывает ensure(DebugIndex == LastDebugIndex + 1)
1332     Записывает в LastDebugIndex значение DebugIndex
1334   Операция — IndexInBlock++
1335   Операция — ConsumerThreadReadIndex++
```

<a id="sym-1201151"></a>

## TSingleProducerSingleConsumerList::GetAllocatedSize

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1339 · function

```
uint64 TSingleProducerSingleConsumerList::GetAllocatedSize() const
```

AST · строки 1339–1349

```
1341 Объявляет — volatile uint64 CurrentCounterValue = Counter;
1342 Вызывает FPlatformMisc::MemoryBarrier()
1345 Объявляет — uint64 NumElements = CurrentCounterValue - ConsumerThreadDeleteIndex;
1346 Объявляет — uint64 NumBlocks = FMath::DivideAndRoundUp(NumElements, (uint64)BlockSize);
1348 Возвращает NumBlocks * sizeof(FBlock)
```

<a id="sym-1201152"></a>

## TSingleProducerSingleConsumerList::AddTailBlock

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1352 · function

```
void TSingleProducerSingleConsumerList::AddTailBlock()
```

AST · строки 1352–1368

```
1354 Вызывает LLM_SCOPE(ELLMTag::CsvProfiler)
1355 Объявляет — FBlock* NewTail = new FBlock;
1356 Если (TailBlock == nullptr)
1359   Вызывает checkSlow(Counter == 0)
1360   Вызывает checkSlow(HeadBlock == nullptr)
1361   Записывает в HeadBlock значение NewTail
1363 Иначе
1365   Записывает в TailBlock->Next значение NewTail
1367 Записывает в TailBlock значение NewTail
```

<a id="sym-1201153"></a>

## FFrameBoundaries::FFrameBoundaries

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1408 · function

```
FFrameBoundaries::FFrameBoundaries()
```

AST · строки 1408–1409

```
1408 Инициализирует — : CurrentReadFrameIndex(0)
1409 Пустое тело функции.
```

<a id="sym-1201154"></a>

## FFrameBoundaries::Clear

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1411 · function

```
void FFrameBoundaries::Clear()
```

AST · строки 1411–1421

```
1413 Вызывает check(IsInCsvProcessingThread())
1414 Вызывает Update()
1415 Цикл — for (int i = 0; i < ECsvTimeline::Count; i++)
1417   Вызывает FrameBoundaryTimestamps[i].Empty()
1419 Записывает в CurrentReadFrameIndex значение 0
1420 Записывает в EOPCounter значение 0
```

<a id="sym-1201155"></a>

## FFrameBoundaries::GetFrameNumberForTimestamp

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1423 · function

```
int32 FFrameBoundaries::GetFrameNumberForTimestamp(ECsvTimeline::Type Timeline,uint64 Timestamp) const
```

AST · строки 1423–1480

```
1426 Если (FrameBoundaryTimestampsWriteBuffer[Timeline].HasNewData())
1428   Вызывает const_cast<FFrameBoundaries*>(this)->Update(Timeline)
1431 Объявляет — const TArray<uint64>& ThreadTimestamps = FrameBoundaryTimestamps[Timeline];
1432 Если (ThreadTimestamps.Num() == 0 || Timestamp < ThreadTimestamps[0])
1435   Записывает в CurrentReadFrameIndex значение 0
1436   Возвращает -1
1439 Если (CurrentReadFrameIndex >= ThreadTimestamps.Num())
1441   Записывает в CurrentReadFrameIndex значение ThreadTimestamps.Num() - 1
1446 Если (CurrentReadFrameIndex > 0 && ThreadTimestamps[CurrentReadFrameIndex - 1] > Timestamp)
1449   Объявляет — int32 StartPos = 0;
1450   Объявляет — int32 EndPos = CurrentReadFrameIndex;
1451   Цикл с условием — while (true)
1453     Объявляет — int32 Diff = (EndPos - StartPos);
1454     Если (Diff <= 4)
1456       Записывает в CurrentReadFrameIndex значение StartPos
1457       Выходит из ближайшего цикла или switch — break;
1459     Объявляет — int32 MidPos = (EndPos + StartPos) / 2;
1460     Если (ThreadTimestamps[MidPos] > Timestamp)
1462       Записывает в EndPos значение MidPos
1464     Иначе
1466       Записывает в StartPos значение MidPos
1471 Цикл — for (; CurrentReadFrameIndex < ThreadTimestamps.Num(); CurrentReadFrameIndex++)
1473   Если (Timestamp < ThreadTimestamps[CurrentReadFrameIndex])
1476     Возвращает CurrentReadFrameIndex - 1
1479 Возвращает ThreadTimestamps.Num() - 1
```

<a id="sym-1201156"></a>

## FFrameBoundaries::AddBeginFrameTimestamp

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1482 · function

```
uint64 FFrameBoundaries::AddBeginFrameTimestamp(ECsvTimeline::Type Timeline,const bool bDoThreadCheck=true)
```

AST · строки 1482–1523

```
1484 Ветка препроцессора — #if DO_CHECK
1485   Если (bDoThreadCheck)
1487     Выбор ветви — switch (Timeline)
1489       Ветка ECsvTimeline::Gamethread
1490         Вызывает check(IsInGameThread())
1491         Выходит из ближайшего цикла или switch — break;
1492       Ветка ECsvTimeline::Renderthread
1493         Вызывает check(IsInRenderingThread())
1494         Выходит из ближайшего цикла или switch — break;
1503 Если (Timeline == ECsvTimeline::Renderthread)
1505   Операция — EOPCounter++
1507 Иначе
1507   Если (Timeline == ECsvTimeline::EndOfPipe)
1509     Объявляет — int32 Counter = EOPCounter--;
1510     Если (Counter == 0)
1513       Операция — EOPCounter++
1514       Возвращает 0
1518 Объявляет — uint64 Timestamp = FPlatformTime::Cycles64();
1519 Объявляет — uint64* Element = FrameBoundaryTimestampsWriteBuffer[Timeline].ReserveElement();
1520 Записывает в *Element значение Timestamp
1521 Вызывает FrameBoundaryTimestampsWriteBuffer[Timeline].CommitElement()
1522 Возвращает Timestamp
```

<a id="sym-1201157"></a>

## FFrameBoundaries::Update

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1526 · function

```
void FFrameBoundaries::Update(ECsvTimeline::Type Timeline=ECsvTimeline::Count)
```

AST · строки 1526–1540

```
1528 Вызывает check(IsInCsvProcessingThread())
1529 Если (Timeline == ECsvTimeline::Count)
1531   Цикл — for (int32 i = 0; i < int32(ECsvTimeline::Count); i++)
1533     Вызывает FrameBoundaryTimestampsWriteBuffer[i].PopAll(FrameBoundaryTimestamps[i])
1536 Иначе
1538   Вызывает FrameBoundaryTimestampsWriteBuffer[Timeline].PopAll(FrameBoundaryTimestamps[Timeline])
```

<a id="sym-1201158"></a>

## FAnsiStringRegister::GetUniqueStringIndex

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1557 · function

```
uint32 FAnsiStringRegister::GetUniqueStringIndex(const ANSICHAR * AnsiStr)
```

AST · строки 1557–1580

```
1559 Объявляет — uint32* IndexPtr = CharPtrToStringIndex.Find(AnsiStr);
1560 Если (IndexPtr)
1562   Возвращает *IndexPtr
1566 Объявляет — FString Str = FString(StringCast<TCHAR>(AnsiStr).Get());
1567 Объявляет — uint32* Value = UniqueNonFNameStatIDStrings.Find(Str);
1568 Если (Value)
1571   Вызывает CharPtrToStringIndex.Add(AnsiStr, *Value)
1572   Возвращает *Value
1575 Объявляет — uint32 NewIndex = UniqueNonFNameStatIDIndices.Num();
1576 Вызывает UniqueNonFNameStatIDStrings.Add(Str, NewIndex)
1577 Вызывает UniqueNonFNameStatIDIndices.Add(Str)
1578 Вызывает CharPtrToStringIndex.Add(AnsiStr, NewIndex)
1579 Возвращает NewIndex
```

<a id="sym-1201159"></a>

## FAnsiStringRegister::GetString

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1582 · function

```
FString FAnsiStringRegister::GetString(uint32 Index)
```

Возвращает результат индексирования UniqueNonFNameStatIDIndices значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа UniqueNonFNameStatIDIndices.

AST · строки 1582–1585

```
1584 Возвращает UniqueNonFNameStatIDIndices[Index]
```

<a id="sym-1201160"></a>

## FCsvStatRegister::FCsvStatRegister

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1599 · function

```
FCsvStatRegister::FCsvStatRegister()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1599–1602

```
1601 Вызывает Clear()
```

<a id="sym-1201161"></a>

## FCsvStatRegister::GetUniqueIndex

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1604 · function

```
int32 FCsvStatRegister::GetUniqueIndex(uint64 InStatIDRaw,int32 InCategoryIndex,bool bInIsFName,bool bInIsCountStat)
```

AST · строки 1604–1669

```
1606 Вызывает check(IsInCsvProcessingThread())
1609 Объявляет — FCsvUniqueStatID UniqueID(InStatIDRaw, InCategoryIndex, bInIsFName, bInIsCountStat);
1611 Объявляет — uint64 Hash = UniqueID.Hash;
1612 Объявляет — int32 *IndexPtr = StatIDToIndex.Find(Hash);
1613 Если (IndexPtr)
1615   Возвращает *IndexPtr
1617 Иначе
1619   Объявляет — int32 IndexOut = -1;
1620   Объявляет — FString NameStr;
1621   Если (bInIsFName)
1623     Вызывает check((InStatIDRaw & FNameOrIndexMask) == InStatIDRaw)
1624     Объявляет — const FNameEntry* NameEntry = FName::GetEntry(FNameEntryId::FromUnstableInt(UniqueID.Fields.FNameOrIndex));
1625     Записывает в NameStr значение NameEntry->GetPlainNameString()
1627   Иначе
1631     Объявляет — uint32 AnsiNameIndex = FAnsiStringRegister::GetUniqueStringIndex((ANSICHAR*)InStatIDRaw);
1632     Объявляет — FCsvUniqueStatID AnsiUniqueID(UniqueID);
1633     Записывает в AnsiUniqueID.Fields.FNameOrIndex значение AnsiNameIndex
1634     Объявляет — int32 *AnsiIndexPtr = AnsiStringStatIDToIndex.Find(AnsiUniqueID.Hash);
1635     Если (AnsiIndexPtr)
1638       Записывает в IndexOut значение *AnsiIndexPtr
1640       Вызывает StatIDToIndex.Add(UniqueID.Hash, IndexOut)
1641       Возвращает IndexOut
1643     Иначе
1646       Вызывает AnsiStringStatIDToIndex.Add(AnsiUniqueID.Hash, StatIndexCount)
1648     Записывает в NameStr значение FAnsiStringRegister::GetString(AnsiNameIndex)
1652   Записывает в IndexOut значение StatIndexCount
1653   Вызывает StatIDToIndex.Add( UniqueID.Hash, IndexOut)
1654   Операция — StatIndexCount++
1657   Вызывает StatNames.Add(NameStr)
1658   Вызывает StatCategoryIndices.Add(InCategoryIndex)
1660   Объявляет — uint8 Flags = 0;
1661   Если (bInIsCountStat)
1663     Обновляет Flags операцией |= с FStatIDFlags::IsCountStat
1665   Вызывает StatFlags.Add(Flags)
1667   Возвращает IndexOut
```

<a id="sym-1201162"></a>

## FCsvStatRegister::Clear

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1671 · function

```
void FCsvStatRegister::Clear()
```

AST · строки 1671–1679

```
1673 Записывает в StatIndexCount значение 0
1674 Вызывает StatIDToIndex.Reset()
1675 Вызывает AnsiStringStatIDToIndex.Reset()
1676 Вызывает StatNames.Empty()
1677 Вызывает StatCategoryIndices.Empty()
1678 Вызывает StatFlags.Empty()
```

<a id="sym-1201163"></a>

## FCsvStatRegister::GetStatName

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1681 · function

```
const FString & FCsvStatRegister::GetStatName(int32 Index) const
```

Возвращает результат индексирования StatNames значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа StatNames.

Границы Ctags · строки 1681–1684

```
1683 Возвращает StatNames[Index]
```

<a id="sym-1201164"></a>

## FCsvStatRegister::GetCategoryIndex

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1685 · function

```
int32 FCsvStatRegister::GetCategoryIndex(int32 Index) const
```

Возвращает результат индексирования StatCategoryIndices значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа StatCategoryIndices.

AST · строки 1685–1688

```
1687 Возвращает StatCategoryIndices[Index]
```

<a id="sym-1201165"></a>

## FCsvStatRegister::IsCountStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1690 · function

```
bool FCsvStatRegister::IsCountStat(int32 Index) const
```

AST · строки 1690–1693

```
1692 Возвращает !!(StatFlags[Index] & FStatIDFlags::IsCountStat)
```

<a id="sym-1201166"></a>

## FCsvStatBase::Init

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1719 · function

```
CSV_PROFILER_INLINE void FCsvStatBase::Init(uint64 InStatID,int32 InCategoryIndex,uint8 InFlags,uint64 InTimestamp)
```

AST · строки 1719–1725

```
1721 Записывает в Timestamp значение InTimestamp
1722 Записывает в Flags значение InFlags
1723 Записывает в RawStatID значение InStatID
1724 Записывает в CategoryIndex значение InCategoryIndex
```

<a id="sym-1201167"></a>

## FCsvStatBase::Init

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1727 · function

```
CSV_PROFILER_INLINE void FCsvStatBase::Init(uint64 InStatID,int32 InCategoryIndex,uint8 InFlags,uint64 InTimestamp,uint8 InUserData)
```

AST · строки 1727–1734

```
1729 Записывает в Timestamp значение InTimestamp
1730 Записывает в RawStatID значение InStatID
1731 Записывает в CategoryIndex значение InCategoryIndex
1732 Записывает в UserData значение InUserData
1733 Записывает в Flags значение InFlags
```

<a id="sym-1201168"></a>

## FCsvStatBase::GetUserData

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1736 · function

```
CSV_PROFILER_INLINE uint32 FCsvStatBase::GetUserData() const
```

AST · строки 1736–1739

```
1738 Возвращает UserData
```

<a id="sym-1201169"></a>

## FCsvStatBase::GetTimestamp

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1741 · function

```
CSV_PROFILER_INLINE uint64 FCsvStatBase::GetTimestamp() const
```

AST · строки 1741–1744

```
1743 Возвращает Timestamp
```

<a id="sym-1201170"></a>

## FCsvStatBase::IsCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1746 · function

```
CSV_PROFILER_INLINE bool FCsvStatBase::IsCustomStat() const
```

AST · строки 1746–1749

```
1748 Возвращает !!(Flags & FCsvStatBase::FFlags::IsCustomStat)
```

<a id="sym-1201171"></a>

## FCsvStatBase::IsFNameStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1751 · function

```
CSV_PROFILER_INLINE bool FCsvStatBase::IsFNameStat() const
```

AST · строки 1751–1754

```
1753 Возвращает !!(Flags & FCsvStatBase::FFlags::StatIDIsFName)
```

<a id="sym-1201172"></a>

## FCsvTimingMarker::IsBeginMarker

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1769 · function

```
bool FCsvTimingMarker::IsBeginMarker() const
```

AST · строки 1769–1772

```
1771 Возвращает !!(Flags & FCsvStatBase::FFlags::TimestampBegin)
```

<a id="sym-1201173"></a>

## FCsvTimingMarker::IsExclusiveMarker

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1773 · function

```
bool FCsvTimingMarker::IsExclusiveMarker() const
```

AST · строки 1773–1776

```
1775 Возвращает !!(Flags & FCsvStatBase::FFlags::IsExclusiveTimestamp)
```

<a id="sym-1201174"></a>

## FCsvTimingMarker::IsExclusiveArtificialMarker

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1777 · function

```
bool FCsvTimingMarker::IsExclusiveArtificialMarker() const
```

AST · строки 1777–1780

```
1779 Возвращает !!(Flags & FCsvStatBase::FFlags::IsExclusiveInsertedMarker)
```

<a id="sym-1201175"></a>

## FCsvCustomStat::GetCustomStatOp

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1785 · function

```
ECsvCustomStatOp FCsvCustomStat::GetCustomStatOp() const
```

AST · строки 1785–1788

```
1787 Возвращает (ECsvCustomStatOp)GetUserData()
```

<a id="sym-1201176"></a>

## FCsvCustomStat::IsInteger

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1790 · function

```
bool FCsvCustomStat::IsInteger() const
```

AST · строки 1790–1793

```
1792 Возвращает !!(Flags & FCsvStatBase::FFlags::IsInteger)
```

<a id="sym-1201177"></a>

## FCsvCustomStat::GetValueAsDouble

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1795 · function

```
double FCsvCustomStat::GetValueAsDouble() const
```

AST · строки 1795–1798

```
1797 Возвращает IsInteger() ? double(Value.AsInt) : double(Value.AsFloat)
```

<a id="sym-1201178"></a>

## FCsvEvent::GetAllocatedSize

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1809 · function

```
uint64 FCsvEvent::GetAllocatedSize() const
```

AST · строки 1809–1809

```
1809 Возвращает (uint64)EventText.GetAllocatedSize()
```

<a id="sym-1201179"></a>

## FCsvStatSeriesValue::FCsvStatSeriesValue

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1819 · function

```
FCsvStatSeriesValue::FCsvStatSeriesValue()
```

Выполняет присваивание Value.AsInt из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1819–1819

```
1819 Записывает в Value.AsInt значение 0
```

<a id="sym-1201180"></a>

## FCsvWriterHelper::FCsvWriterHelper

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1831 · function

```
FCsvWriterHelper::FCsvWriterHelper(const TSharedRef<FArchive> & InOutputFile,int32 InBufferSize,bool bInCompressOutput,bool bInContinuousWrites)
```

AST · строки 1831–1867

```
1832 Инициализирует — : OutputFile(InOutputFile) , bIsLineStart(true) , BytesInBuffer(0) , MaxFileBytes(0)
1837 Если (InBufferSize > 0)
1839   Вызывает Buffer.SetNumUninitialized(InBufferSize)
1840   Если (bInCompressOutput)
1842     Вызывает GZipBuffer.SetNumUninitialized(InBufferSize)
1846 Вызывает BytesWritten.store(0)
1848 Объявляет — int32 MaxFileSizeMB = GetMaxFileSizeMB(false);
1849 Если (MaxFileSizeMB > 0)
1851   Если (!bInContinuousWrites)
1853     Вызывает UE_LOGF(LogCsvProfiler, Error, "cvar csv.MaxFileSizeMB not supported unless the appropriate ContinuousWrites cvar is true. Ignoring MaxFileSizeMB.")
1854     Записывает в MaxFileBytes значение 0
1856   Иначе
1858     Записывает в MaxFileBytes значение MaxFileSizeMB
1859     Обновляет MaxFileBytes операцией *= с 1024 * 1024
1860     Если (MaxFileBytes > InBufferSize)
1863       Обновляет MaxFileBytes операцией -= с InBufferSize
```

<a id="sym-1201181"></a>

## FCsvWriterHelper::~FCsvWriterHelper

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1869 · function

```
FCsvWriterHelper::~FCsvWriterHelper()
```

Передаёт управление Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1869–1872

```
1871 Вызывает Flush()
```

<a id="sym-1201182"></a>

## FCsvWriterHelper::WriteSemicolonSeparatedStringList

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1874 · function

```
void FCsvWriterHelper::WriteSemicolonSeparatedStringList(const TArray<FString> & Strings)
```

AST · строки 1874–1893

```
1876 Вызывает WriteEmptyString()
1878 Цикл — for (int32 Index = 0; Index < Strings.Num(); ++Index)
1880   Объявляет — FString SanitizedText = Strings[Index];
1883   Вызывает SanitizedText.ReplaceInline(TEXT(";"), TEXT("."))
1884   Вызывает SanitizedText.ReplaceInline(TEXT(","), TEXT("."))
1886   Если (Index > 0)
1888     Вызывает WriteChar(';')
1891   Вызывает WriteStringInternal(SanitizedText)
```

<a id="sym-1201183"></a>

## FCsvWriterHelper::NewLine

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1895 · function

```
void FCsvWriterHelper::NewLine()
```

AST · строки 1895–1899

```
1897 Вызывает WriteChar('\n')
1898 Записывает в bIsLineStart значение true
```

<a id="sym-1201184"></a>

## FCsvWriterHelper::WriteString

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1901 · function

```
void FCsvWriterHelper::WriteString(const FString & Str)
```

AST · строки 1901–1909

```
1903 Если (!bIsLineStart)
1905   Вызывает WriteChar(',')
1907 Записывает в bIsLineStart значение false
1908 Вызывает WriteStringInternal(Str)
```

<a id="sym-1201185"></a>

## FCsvWriterHelper::WriteEmptyString

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1911 · function

```
void FCsvWriterHelper::WriteEmptyString()
```

AST · строки 1911–1918

```
1913 Если (!bIsLineStart)
1915   Вызывает WriteChar(',')
1917 Записывает в bIsLineStart значение false
```

<a id="sym-1201186"></a>

## FCsvWriterHelper::WriteValue

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1920 · function

```
void FCsvWriterHelper::WriteValue(double Value)
```

AST · строки 1920–1944

```
1922 Если (!bIsLineStart)
1924   Вызывает WriteChar(',')
1926 Записывает в bIsLineStart значение false
1928 Объявляет — int32 StrLen;
1929 Объявляет — ANSICHAR StringBuffer[256];
1931 Если (FMath::Frac((float)Value) == 0.0f)
1933   Записывает в StrLen значение FCStringAnsi::Snprintf(StringBuffer, 256, "%.0f", Value)
1935 Иначе
1935   Если (FMath::Abs(Value) < 0.1)
1937     Записывает в StrLen значение FCStringAnsi::Snprintf(StringBuffer, 256, "%.6f", Value)
1939   Иначе
1941     Записывает в StrLen значение FCStringAnsi::Snprintf(StringBuffer, 256, "%.4f", Value)
1943 Вызывает SerializeInternal((void*)StringBuffer, sizeof(ANSICHAR) * StrLen)
```

<a id="sym-1201187"></a>

## FCsvWriterHelper::WriteMetadataEntry

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1946 · function

```
void FCsvWriterHelper::WriteMetadataEntry(const FString & Key,const FString & Value)
```

AST · строки 1946–1950

```
1948 Вызывает WriteString(*FString::Printf(TEXT("[%s]"), *Key))
1949 Вызывает WriteString(Value)
```

<a id="sym-1201188"></a>

## FCsvWriterHelper::WriteStringInternal

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1953 · function

```
void FCsvWriterHelper::WriteStringInternal(const FString & Str)
```

AST · строки 1953–1957

```
1955 Объявляет — auto AnsiStr = StringCast<ANSICHAR>(*Str);
1956 Вызывает SerializeInternal((void*)AnsiStr.Get(), AnsiStr.Length())
```

<a id="sym-1201189"></a>

## FCsvWriterHelper::WriteChar

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1959 · function

```
void FCsvWriterHelper::WriteChar(ANSICHAR Char)
```

AST · строки 1959–1962

```
1961 Вызывает SerializeInternal((void*)&Char, sizeof(ANSICHAR))
```

<a id="sym-1201190"></a>

## FCsvWriterHelper::SerializeInternal

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1964 · function

```
void FCsvWriterHelper::SerializeInternal(void * Src,int32 NumBytes)
```

AST · строки 1964–1990

```
1966 Если (Buffer.Num() == 0)
1968   Вызывает SerializeToOutputFile(Src, NumBytes)
1970 Иначе
1972   Объявляет — uint8* SrcPtr = (uint8*)Src;
1974   Цикл с условием — while (NumBytes)
1976     Объявляет — int32 BytesToWrite = FMath::Min(Buffer.Num() - BytesInBuffer, NumBytes);
1977     Если (BytesToWrite == 0)
1979       Вызывает Flush()
1981     Иначе
1983       Вызывает FMemory::Memcpy(&Buffer[BytesInBuffer], SrcPtr, BytesToWrite)
1984       Обновляет BytesInBuffer операцией += с BytesToWrite
1985       Обновляет SrcPtr операцией += с BytesToWrite
1986       Обновляет NumBytes операцией -= с BytesToWrite
```

<a id="sym-1201191"></a>

## FCsvWriterHelper::Flush

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 1992 · function

```
void FCsvWriterHelper::Flush()
```

AST · строки 1992–2042

```
1994 Если (BytesInBuffer > 0)
1996   Если (GZipBuffer.Num() > 0)
1999     Объявляет — int32 CompressedSize;
2001     Цикл с условием — while (true)
2004       Записывает в CompressedSize значение GZipBuffer.Num()
2005       Если (FCompression::CompressMemory( NAME_Gzip, GZipBuffer.GetData(), CompressedSize, Buffer.GetData(), BytesInBuffer, ECompressionFlags::COMPRESS_BiasSpeed))
2011         Выходит из ближайшего цикла или switch — break;
2015       Если (CompressedSize > GZipBuffer.Num())
2018         Вызывает GZipBuffer.SetNumUninitialized(CompressedSize)
2020       Иначе
2023         Вызывает UE_LOGF(LogCsvProfiler, Error, "CSV data compression failed.")
2024         Записывает в BytesInBuffer значение 0
2025         Завершает вызов без значения
2031     Вызывает SerializeToOutputFile(GZipBuffer.GetData(), CompressedSize)
2034   Иначе
2037     Вызывает SerializeToOutputFile(Buffer.GetData(), BytesInBuffer)
2040   Записывает в BytesInBuffer значение 0
```

<a id="sym-1201192"></a>

## FCsvWriterHelper::SerializeToOutputFile

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2044 · function

```
void FCsvWriterHelper::SerializeToOutputFile(void * Src,int32 NumBytes)
```

AST · строки 2044–2058

```
2046 Вызывает OutputFile->Serialize(Src, NumBytes)
2048 Объявляет — uint64 PreviousBytesWritten = BytesWritten.fetch_add(NumBytes, std::memory_order_relaxed);
2049 Если (MaxFileBytes > 0)
2051   Объявляет — uint64 CurrentBytesWritten = PreviousBytesWritten;
2052   Обновляет CurrentBytesWritten операцией += с NumBytes
2053   Если (PreviousBytesWritten < MaxFileBytes && CurrentBytesWritten >= MaxFileBytes)
2055     Вызывает UE_LOGF(LogCsvProfiler, Log, "CSV Profiler will no longer write values due to exceeding csv.MaxFileSizeMB. %llu written of %llu max bytes)", CurrentBytesWritten, MaxFileBytes)
```

<a id="sym-1201193"></a>

## FCsvWriterHelper::GetAllocatedSize

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2071 · function

```
uint64 FCsvWriterHelper::GetAllocatedSize() const
```

AST · строки 2071–2074

```
2073 Возвращает Buffer.GetAllocatedSize() + GZipBuffer.GetAllocatedSize()
```

<a id="sym-1201194"></a>

## FCsvWriterHelper::GetNumBytesWritten

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2076 · function

```
uint64 FCsvWriterHelper::GetNumBytesWritten() const
```

Возвращает результат BytesWritten.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2076–2079

```
2078 Возвращает BytesWritten.load(std::memory_order_relaxed)
```

<a id="sym-1201195"></a>

## FCsvWriterHelper::HasReachedMaxFileBytes

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2081 · function

```
bool FCsvWriterHelper::HasReachedMaxFileBytes() const
```

AST · строки 2081–2084

```
2083 Возвращает MaxFileBytes <= 0 ? false : GetNumBytesWritten() >= MaxFileBytes
```

<a id="sym-1201196"></a>

## FCsvProcessedEvent::GetAllocatedSize

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2089 · function

```
uint64 FCsvProcessedEvent::GetAllocatedSize() const
```

Возвращает результат EventText.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2089–2089

```
2089 Возвращает EventText.GetAllocatedSize()
```

<a id="sym-1201197"></a>

## FCsvProcessedEvent::GetFullText

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2091 · function

```
FString FCsvProcessedEvent::GetFullText() const
```

AST · строки 2091–2107

```
2094 Если (TimeOffsetSeconds != std::numeric_limits<double>::max())
2096   Если (CategoryIndex == 0)
2098     Возвращает FString::Printf(TEXT("%s##%.6f"), *EventText, TimeOffsetSeconds)
2100   Возвращает FString::Printf(TEXT("%s/%s##%.6f"), *FCsvCategoryData::Get()->GetCategoryNameByIndex(CategoryIndex), *EventText, TimeOffsetSeconds)
2102 Если (CategoryIndex == 0)
2104   Возвращает EventText
2106 Возвращает FString::Printf(TEXT("%s/%s"), *FCsvCategoryData::Get()->GetCategoryNameByIndex(CategoryIndex), *EventText)
```

<a id="sym-1201198"></a>

## FCsvStatNameValidator::FCsvStatNameValidator

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2119 · function

```
FCsvStatNameValidator::FCsvStatNameValidator()
```

AST · строки 2119–2126

```
2121 Записывает в ValidCharacters значение TEXT("0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ /_-[]()#.:")
2122 Перебор — for (TCHAR Character : ValidCharacters)
2124   Вызывает ValidCharactersSet.Add(Character)
```

<a id="sym-1201199"></a>

## FCsvStatNameValidator::IsNameValid

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2127 · function

```
bool FCsvStatNameValidator::IsNameValid(const FString & StatName) const
```

AST · строки 2127–2137

```
2129 Перебор — for (TCHAR Character : StatName)
2131   Если (!ValidCharactersSet.Contains(Character))
2133     Возвращает false
2136 Возвращает true
```

<a id="sym-1201200"></a>

## FCsvStatNameValidator::SanitizeName

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2139 · function

```
FString FCsvStatNameValidator::SanitizeName(const FString & StatName) const
```

AST · строки 2139–2150

```
2141 Объявляет — FString NameOut;
2142 Перебор — for (TCHAR Character : StatName)
2144   Если (ValidCharactersSet.Contains(Character))
2146     Обновляет NameOut операцией += с Character
2149 Возвращает NameOut
```

<a id="sym-1201201"></a>

## FCsvStatNameValidator::GetValidCharacters

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2152 · function

```
const FString & FCsvStatNameValidator::GetValidCharacters() const
```

Границы Ctags · строки 2152–2155

```
2154 Возвращает ValidCharacters
```

<a id="sym-1201202"></a>

## FCsvStatSeries::FCsvStatSeries

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2173 · prototype

```
FCsvStatSeries::FCsvStatSeries(EType InSeriesType,const FCsvStatID & InStatID,FCsvStreamWriter * InWriter,FCsvStatRegister & StatRegister,const FString & ThreadName,FCsvAggregateStatSeries * InLinkedAggregateStatSeries)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201229)

<a id="sym-1201203"></a>

## FCsvStatSeries::~FCsvStatSeries

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2175 · function

```
FCsvStatSeries::~FCsvStatSeries()
```

AST · строки 2175–2177

```
2176 Пустое тело функции.
```

<a id="sym-1201204"></a>

## FCsvStatSeries::FlushIfDirty

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2179 · prototype

```
void FCsvStatSeries::FlushIfDirty()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201230)

<a id="sym-1201205"></a>

## FCsvStatSeries::SetTimerValue

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2181 · function

```
void FCsvStatSeries::SetTimerValue(uint32 DataFrameNumber,uint64 ElapsedCycles)
```

AST · строки 2181–2197

```
2183 Вызывает check(SeriesType == EType::TimerData)
2184 Вызывает ensure(CurrentWriteFrameNumber <= DataFrameNumber || CurrentWriteFrameNumber == -1)
2187 Если (CurrentWriteFrameNumber != DataFrameNumber)
2189   Если (CurrentWriteFrameNumber != -1)
2191     Вызывает FlushIfDirty()
2193   Записывает в CurrentWriteFrameNumber значение DataFrameNumber
2194   Записывает в bDirty значение true
2196 Обновляет CurrentValue.AsTimerCycles операцией += с ElapsedCycles
```

<a id="sym-1201206"></a>

## FCsvStatSeries::SetCustomStatValue_Int

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2199 · function

```
void FCsvStatSeries::SetCustomStatValue_Int(uint32 DataFrameNumber,ECsvCustomStatOp Op,int32 Value)
```

AST · строки 2199–2236

```
2201 Вызывает check(SeriesType == EType::CustomStatInt)
2202 Вызывает ensure(CurrentWriteFrameNumber <= DataFrameNumber || CurrentWriteFrameNumber == -1)
2205 Если (CurrentWriteFrameNumber != DataFrameNumber)
2208   Если (CurrentWriteFrameNumber != -1)
2210     Вызывает FlushIfDirty()
2214   Записывает в Op значение ECsvCustomStatOp::Set
2215   Записывает в CurrentWriteFrameNumber значение DataFrameNumber
2216   Записывает в bDirty значение true
2219 Выбор ветви — switch (Op)
2221   Ветка ECsvCustomStatOp::Set
2222     Записывает в CurrentValue.AsIntValue значение Value
2223     Выходит из ближайшего цикла или switch — break;
2225   Ветка ECsvCustomStatOp::Min
2226     Записывает в CurrentValue.AsIntValue значение FMath::Min(Value, CurrentValue.AsIntValue)
2227     Выходит из ближайшего цикла или switch — break;
2229   Ветка ECsvCustomStatOp::Max
2230     Записывает в CurrentValue.AsIntValue значение FMath::Max(Value, CurrentValue.AsIntValue)
2231     Выходит из ближайшего цикла или switch — break;
2232   Ветка ECsvCustomStatOp::Accumulate
2233     Обновляет CurrentValue.AsIntValue операцией += с Value
2234     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1201207"></a>

## FCsvStatSeries::SetCustomStatValue_Float

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2238 · function

```
void FCsvStatSeries::SetCustomStatValue_Float(uint32 DataFrameNumber,ECsvCustomStatOp Op,float Value)
```

AST · строки 2238–2276

```
2240 Вызывает check(SeriesType == EType::CustomStatFloat)
2241 Вызывает ensure(CurrentWriteFrameNumber <= DataFrameNumber || CurrentWriteFrameNumber == -1)
2244 Если (CurrentWriteFrameNumber != DataFrameNumber)
2247   Если (CurrentWriteFrameNumber != -1)
2249     Вызывает FlushIfDirty()
2253   Записывает в Op значение ECsvCustomStatOp::Set
2254   Записывает в CurrentWriteFrameNumber значение DataFrameNumber
2255   Записывает в bDirty значение true
2258 Выбор ветви — switch (Op)
2260   Ветка ECsvCustomStatOp::Set
2261     Записывает в CurrentValue.AsFloatValue значение Value
2262     Выходит из ближайшего цикла или switch — break;
2264   Ветка ECsvCustomStatOp::Min
2265     Записывает в CurrentValue.AsFloatValue значение FMath::Min(Value, CurrentValue.AsFloatValue)
2266     Выходит из ближайшего цикла или switch — break;
2268   Ветка ECsvCustomStatOp::Max
2269     Записывает в CurrentValue.AsFloatValue значение FMath::Max(Value, CurrentValue.AsFloatValue)
2270     Выходит из ближайшего цикла или switch — break;
2272   Ветка ECsvCustomStatOp::Accumulate
2273     Обновляет CurrentValue.AsFloatValue операцией += с Value
2274     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1201208"></a>

## FCsvStatSeries::IsCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2278 · function

```
bool FCsvStatSeries::IsCustomStat() const
```

AST · строки 2278–2281

```
2280 Возвращает (SeriesType == EType::CustomStatFloat || SeriesType == EType::CustomStatInt)
```

<a id="sym-1201209"></a>

## FCsvStatSeries::FinalizeFrame

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2283 · function

```
void FCsvStatSeries::FinalizeFrame(int64 FrameNumber)
```

AST · строки 2283–2292

```
2288 Если (CurrentWriteFrameNumber == FrameNumber)
2290   Вызывает FlushIfDirty()
```

<a id="sym-1201210"></a>

## FCsvStatSeries::IsAggregateSeries

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2294 · function

```
bool FCsvStatSeries::IsAggregateSeries() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2294–2297

```
2296 Возвращает false
```

<a id="sym-1201211"></a>

## FCsvStatSeries::GetAllocatedSize

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2299 · function

```
uint64 FCsvStatSeries::GetAllocatedSize() const
```

AST · строки 2299–2302

```
2301 Возвращает sizeof(*this) + Name.GetAllocatedSize()
```

<a id="sym-1201212"></a>

## FCsvAggregateStatSeries::FCsvAggregateStatSeries

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2328 · function

```
FCsvAggregateStatSeries::FCsvAggregateStatSeries(EType InSeriesType,const FCsvStatID & InStatID,FCsvStreamWriter * InWriter,FCsvStatRegister & StatRegister,const FString & ThreadName)
```

AST · строки 2328–2331

```
2329 Инициализирует — : FCsvStatSeries(InSeriesType, InStatID, InWriter, StatRegister, ThreadName, nullptr)
2330 Пустое тело функции.
```

<a id="sym-1201213"></a>

## FCsvAggregateStatSeries::AccumulateLinkedSeriesValue

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2334 · function

```
void FCsvAggregateStatSeries::AccumulateLinkedSeriesValue(int64 FrameNumber,const FCsvStatSeriesValue & Value)
```

AST · строки 2334–2346

```
2336 Объявляет — FCsvStatSeriesValue& FrameValue = RowValues.FindOrAdd(FrameNumber);
2337 Выбор ветви — switch (SeriesType)
2339   Ветка EType::TimerData
2340   Ветка EType::CustomStatFloat
2341     Обновляет FrameValue.Value.AsFloat операцией += с Value.Value.AsFloat
2342     Выходит из ближайшего цикла или switch — break;
2343   Ветка EType::CustomStatInt
2344     Обновляет FrameValue.Value.AsInt операцией += с Value.Value.AsInt
```

<a id="sym-1201214"></a>

## FCsvAggregateStatSeries::FinalizeFrame

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2348 · prototype

```
void FCsvAggregateStatSeries::FinalizeFrame(int64 FrameNumber)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201231)

<a id="sym-1201215"></a>

## FCsvAggregateStatSeries::IsAggregateSeries

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2350 · function

```
bool FCsvAggregateStatSeries::IsAggregateSeries() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2350–2353

```
2352 Возвращает true
```

<a id="sym-1201216"></a>

## FCsvAggregateStatSeries::GetAllocatedSize

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2355 · function

```
uint64 FCsvAggregateStatSeries::GetAllocatedSize() const
```

AST · строки 2355–2358

```
2357 Возвращает ((uint64)RowValues.GetAllocatedSize())
```

<a id="sym-1201217"></a>

## FCsvStreamWriter::FCsvRow::GetAllocatedSize

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2372 · function

```
uint64 FCsvStreamWriter::FCsvRow::GetAllocatedSize() const
```

AST · строки 2372–2380

```
2374 Объявляет — uint64 Size = Values.GetAllocatedSize() + Events.GetAllocatedSize();
2375 Перебор — for (const FCsvProcessedEvent& Event : Events)
2377   Обновляет Size операцией += с Event.GetAllocatedSize()
2379 Возвращает Size
```

<a id="sym-1201218"></a>

## FCsvStreamWriter::FCsvStreamWriter

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2412 · prototype

```
FCsvStreamWriter::FCsvStreamWriter(const TSharedRef<FArchive> & InOutputFile,bool bInContinuousWrites,int32 InBufferSize,int64 InNumFramesToBuffer,bool bInCompressOutput,uint32 RenderThreadId,uint32 RHIThreadId,bool bAggregateTaskWorkerStats)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201271)

<a id="sym-1201219"></a>

## FCsvStreamWriter::~FCsvStreamWriter

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2413 · prototype

```
FCsvStreamWriter::~FCsvStreamWriter()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201272)

<a id="sym-1201220"></a>

## FCsvStreamWriter::AddSeries

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2415 · prototype

```
void FCsvStreamWriter::AddSeries(FCsvStatSeries * Series,bool bIsVisible)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201273)

<a id="sym-1201221"></a>

## FCsvStreamWriter::PushValue

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2417 · prototype

```
void FCsvStreamWriter::PushValue(FCsvStatSeries * Series,int64 FrameNumber,const FCsvStatSeriesValue & Value)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201274)

<a id="sym-1201222"></a>

## FCsvStreamWriter::PushEvent

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2418 · prototype

```
void FCsvStreamWriter::PushEvent(const FCsvProcessedEvent & Event)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201275)

<a id="sym-1201223"></a>

## FCsvStreamWriter::FinalizeNextRow

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2420 · prototype

```
void FCsvStreamWriter::FinalizeNextRow()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201276)

<a id="sym-1201224"></a>

## FCsvStreamWriter::Process

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2421 · prototype

```
void FCsvStreamWriter::Process(FCsvProcessThreadDataStats & OutStats)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201278)

<a id="sym-1201225"></a>

## FCsvStreamWriter::Finalize

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2423 · prototype

```
void FCsvStreamWriter::Finalize(const TMap<FString,FString> & Metadata)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201277)

<a id="sym-1201226"></a>

## FCsvStreamWriter::GetAllocatedSize

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2425 · prototype

```
uint64 FCsvStreamWriter::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201279)

<a id="sym-1201227"></a>

## FCsvStreamWriter::GetNumBytesWritten

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2427 · prototype

```
uint64 FCsvStreamWriter::GetNumBytesWritten() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201280)

<a id="sym-1201228"></a>

## FCsvStreamWriter::HasReachedMaxFileBytes

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2428 · prototype

```
bool FCsvStreamWriter::HasReachedMaxFileBytes() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201281)

<a id="sym-1201229"></a>

## FCsvStatSeries::FCsvStatSeries

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2431 · function

```
FCsvStatSeries::FCsvStatSeries(EType InSeriesType,const FCsvStatID & InStatID,FCsvStreamWriter * InWriter,FCsvStatRegister & StatRegister,const FString & ThreadName,FCsvAggregateStatSeries * InLinkedAggregateStatSeries)
```

AST · строки 2431–2489

```
2432 Инициализирует — : StatID(InStatID) , SeriesType(InSeriesType) , CurrentWriteFrameNumber(-1) , Writer(InWriter) , ColumnIndex(-1) , LinkedAggregateStatSeries(InLinkedAggregateStatSeries) , bDirty(false)
2440 Записывает в CurrentValue.AsTimerCycles значение 0
2442 Объявляет — int32 StatCategoryIndex = StatRegister.GetCategoryIndex(StatID);
2444 Записывает в Name значение StatRegister.GetStatName(StatID)
2445 Объявляет — bool bIsCountStat = StatRegister.IsCountStat(StatID);
2447 Если (!IsCustomStat() || bIsCountStat || LinkedAggregateStatSeries != nullptr || (CSV_DEBUG_CUSTOM_STATS_INCLUDE_THREAD_NAME==1))
2450   Записывает в Name значение ThreadName + TEXT("/") + Name
2453 Если (StatCategoryIndex > 0)
2456   Записывает в Name значение FCsvCategoryData::Get()->GetCategoryNameByIndex(StatCategoryIndex) + TEXT("/") + Name
2459 Если (bIsCountStat)
2462   Записывает в Name значение TEXT("COUNTS/") + Name
2466 Объявляет — bool bVisible = LinkedAggregateStatSeries == nullptr || (CSV_DEBUG_EMIT_SEPARATE_THREAD_STATS_WHEN_TASK_AGGREGATION_ENABLED==1);
2469 Если (CVarCsvStatNameValidation.GetValueOnAnyThread() > 0 && GCsvStatNameValidator != nullptr && !GCsvStatNameValidator->IsNameValid(Name))
2471   Вызывает UE_LOGF(LogCsvProfiler, Warning, "Stat name '%ls' contains invalid characters. Valid characters are: '%ls'", *Name, *GCsvStatNameValidator->GetValidCharacters())
2472   Если (CVarCsvStatNameValidation.GetValueOnAnyThread() == 2)
2474     Записывает в Name значение GCsvStatNameValidator->SanitizeName(Name)
2476   Иначе
2476     Если (CVarCsvStatNameValidation.GetValueOnAnyThread() == 3)
2478       Записывает в bVisible значение false
2483 Если (StatCategoryIndex == CSV_CATEGORY_INDEX(CsvBench))
2485   Записывает в bVisible значение false
2488 Вызывает Writer->AddSeries(this, bVisible)
```

<a id="sym-1201230"></a>

## FCsvStatSeries::FlushIfDirty

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2491 · function

```
void FCsvStatSeries::FlushIfDirty()
```

AST · строки 2491–2521

```
2493 Если (bDirty)
2495   Объявляет — FCsvStatSeriesValue Value;
2496   Выбор ветви — switch (SeriesType)
2498     Ветка EType::TimerData
2499       Записывает в Value.Value.AsFloat значение (float)FPlatformTime::ToMilliseconds64(CurrentValue.AsTimerCycles)
2500       Выходит из ближайшего цикла или switch — break;
2501     Ветка EType::CustomStatInt
2502       Записывает в Value.Value.AsInt значение CurrentValue.AsIntValue
2503       Выходит из ближайшего цикла или switch — break;
2504     Ветка EType::CustomStatFloat
2505       Записывает в Value.Value.AsFloat значение CurrentValue.AsFloatValue
2506       Выходит из ближайшего цикла или switch — break;
2509   Если (LinkedAggregateStatSeries)
2511     Вызывает LinkedAggregateStatSeries->AccumulateLinkedSeriesValue(CurrentWriteFrameNumber, Value)
2514   Если (ColumnIndex != -1)
2516     Вызывает Writer->PushValue(this, CurrentWriteFrameNumber, Value)
2518   Записывает в CurrentValue.AsTimerCycles значение 0
2519   Записывает в bDirty значение false
```

<a id="sym-1201231"></a>

## FCsvAggregateStatSeries::FinalizeFrame

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2523 · function

```
void FCsvAggregateStatSeries::FinalizeFrame(int64 FrameNumber)
```

AST · строки 2523–2531

```
2526 Объявляет — FCsvStatSeriesValue Value;
2527 Если (RowValues.RemoveAndCopyValue(FrameNumber, Value))
2529   Вызывает Writer->PushValue(this, FrameNumber, Value)
```

<a id="sym-1201232"></a>

## FCsvWaitStatName::FCsvWaitStatName

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2535 · function

```
FCsvWaitStatName::FCsvWaitStatName(const char * InStatName,const char * InFormattedStatName=nullptr,const char * InFormattedStatNameNonCP=nullptr)
```

AST · строки 2535–2543

```
2539 Инициализирует — : StatName(InStatName) , FormattedStatName(InFormattedStatName) , FormattedStatNameNonCP(InFormattedStatNameNonCP)
2542 Пустое тело функции.
```

<a id="sym-1201233"></a>

## operator ==

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2545 · function

```
bool operator ==(const FCsvWaitStatName & Lhs,const FCsvWaitStatName & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.StatName и правого операнда Rhs.StatName.

AST · строки 2545–2548

```
2547 Возвращает Lhs.StatName == Rhs.StatName
```

<a id="sym-1201234"></a>

## FCsvProfilerThreadData::GetStatID

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2565 · function

```
CSV_PROFILER_INLINE uint64 FCsvProfilerThreadData::GetStatID(const char * StatName)
```

Возвращает результат uint64 с аргументами StatName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2565–2565

```
2565 Возвращает uint64(StatName)
```

<a id="sym-1201235"></a>

## FCsvProfilerThreadData::GetStatID

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2566 · function

```
CSV_PROFILER_INLINE uint64 FCsvProfilerThreadData::GetStatID(const FName & StatId)
```

Возвращает результат StatId.ToUnstableInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2566–2566

```
2566 Возвращает StatId.ToUnstableInt()
```

<a id="sym-1201236"></a>

## FCsvProfilerThreadData::InitTls

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2577 · function

```
void FCsvProfilerThreadData::InitTls()
```

AST · строки 2577–2584

```
2579 Если (!FPlatformTLS::IsValidTlsSlot(Singleton.TlsSlot))
2581   Записывает в Singleton.TlsSlot значение FPlatformTLS::AllocTlsSlot()
2582   Вызывает FPlatformMisc::MemoryBarrier()
```

<a id="sym-1201237"></a>

## FCsvProfilerThreadData::IsTlsSlotInitialized

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2586 · function

```
bool FCsvProfilerThreadData::IsTlsSlotInitialized()
```

Возвращает результат FPlatformTLS::IsValidTlsSlot с аргументами Singleton.TlsSlot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2586–2589

```
2588 Возвращает FPlatformTLS::IsValidTlsSlot(Singleton.TlsSlot)
```

<a id="sym-1201238"></a>

## FCsvProfilerThreadData::CreateTLSData

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2591 · function

```
FORCENOINLINE FCsvProfilerThreadData * FCsvProfilerThreadData::CreateTLSData()
```

Границы Ctags · строки 2591–2607

```
2593 Вызывает QUICK_SCOPE_CYCLE_COUNTER(CSVProfiler_ThreadData_CreateTLSData)
2594 Объявляет — UE::TScopeLock Lock(Singleton.TlsCS);
2596 Объявляет — FSharedPtr ProfilerThreadPtr = MakeShareable(new FCsvProfilerThreadData());
2597 Вызывает FPlatformTLS::SetTlsValue(Singleton.TlsSlot, ProfilerThreadPtr.Get())
2600 Вызывает Singleton.TlsInstances.Emplace(ProfilerThreadPtr)
2604 Вызывает (new TTlsAutoCleanupValue<FSharedPtr>(ProfilerThreadPtr))->Register()
2606 Возвращает ProfilerThreadPtr.Get()
```

<a id="sym-1201239"></a>

## FCsvProfilerThreadData::Get

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2609 · function

```
CSV_PROFILER_INLINE FCsvProfilerThreadData & FCsvProfilerThreadData::Get()
```

Границы Ctags · строки 2609–2617

```
2611 Объявляет — FCsvProfilerThreadData* ProfilerThread = (FCsvProfilerThreadData*)FPlatformTLS::GetTlsValue(Singleton.TlsSlot);
2612 Если (UNLIKELY(!ProfilerThread))
2614   Записывает в ProfilerThread значение CreateTLSData()
2616 Возвращает *ProfilerThread
```

<a id="sym-1201240"></a>

## FCsvProfilerThreadData::GetEndOfPipe

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2619 · function

```
CSV_PROFILER_INLINE FSharedPtr FCsvProfilerThreadData::GetEndOfPipe()
```

AST · строки 2619–2623

```
2621 Объявляет — static FSharedPtr EndOfPipeData = MakeShared<FCsvProfilerThreadData>(ECsvTimeline::EndOfPipe);
2622 Возвращает EndOfPipeData
```

<a id="sym-1201241"></a>

## FCsvProfilerThreadData::GetTlsInstances

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2625 · function

```
void FCsvProfilerThreadData::GetTlsInstances(TArray<FSharedPtr> & OutTlsInstances)
```

AST · строки 2625–2643

```
2627 Вызывает QUICK_SCOPE_CYCLE_COUNTER(CSVProfiler_ThreadData_GetTlsInstances)
2628 Объявляет — UE::TScopeLock Lock(Singleton.TlsCS);
2629 Вызывает OutTlsInstances.Empty(Singleton.TlsInstances.Num() + 1)
2631 Цикл — for (int32 Index = Singleton.TlsInstances.Num() - 1; Index >= 0; --Index)
2633   Объявляет — FSharedPtr SharedPtr = Singleton.TlsInstances[Index].Pin();
2634   Если (SharedPtr.IsValid())
2637     Вызывает OutTlsInstances.Emplace(MoveTemp(SharedPtr))
2642 Вызывает OutTlsInstances.Add(FCsvProfilerThreadData::GetEndOfPipe())
```

<a id="sym-1201242"></a>

## FCsvProfilerThreadData::FCsvProfilerThreadData

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2645 · function

```
FCsvProfilerThreadData::FCsvProfilerThreadData(TOptional<ECsvTimeline::Type> InCsvTimeline=NullOpt)
```

AST · строки 2645–2652

```
2646 Инициализирует — : ThreadId(FPlatformTLS::GetCurrentThreadId()) , ThreadName(FThreadManager::GetThreadName(ThreadId)) , bIsTaskWorkerThread(LowLevelTasks::FScheduler::Get().IsWorkerThread()) , CsvTimeline(InCsvTimeline) , DataProcessor(nullptr)
2651 Пустое тело функции.
```

<a id="sym-1201243"></a>

## FCsvProfilerThreadData::~FCsvProfilerThreadData

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2654 · function

```
FCsvProfilerThreadData::~FCsvProfilerThreadData()
```

AST · строки 2654–2677

```
2657 Если (!GIsRunning)
2659   Завершает вызов без значения
2663 Вызывает check(DataProcessor == nullptr)
2665 Вызывает QUICK_SCOPE_CYCLE_COUNTER(CSVProfiler_ThreadData_Destructor)
2669 Объявляет — UE::TScopeLock Lock(Singleton.TlsCS);
2670 Цикл — for (auto Iter = Singleton.TlsInstances.CreateIterator(); Iter; ++Iter)
2672   Если (!Iter->IsValid())
2674     Вызывает Iter.RemoveCurrent()
```

<a id="sym-1201244"></a>

## FCsvProfilerThreadData::FlushResults

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2679 · function

```
void FCsvProfilerThreadData::FlushResults(TArray<FCsvTimingMarker> & OutMarkers,TArray<FCsvCustomStat> & OutCustomStats,TArray<FCsvEvent> & OutEvents)
```

AST · строки 2679–2690

```
2681 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCsvProfilerThreadData_FlushResults)
2683 Вызывает check(IsInCsvProcessingThread())
2685 Объявляет — int64 MaxSlackMemBytes = (int64)CVarMaxPerThreadStatDataSlackKB.GetValueOnAnyThread() * 1024;
2687 Вызывает TimingMarkers.PopAll(OutMarkers, MaxSlackMemBytes)
2688 Вызывает CustomStats.PopAll(OutCustomStats, MaxSlackMemBytes)
2689 Вызывает Events.PopAll(OutEvents, MaxSlackMemBytes)
```

<a id="sym-1201245"></a>

## FCsvProfilerThreadData::AddTimestampBegin

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2692 · function

```
CSV_PROFILER_INLINE void FCsvProfilerThreadData::AddTimestampBegin(const char * StatName,int32 CategoryIndex)
```

AST · строки 2692–2698

```
2694 Объявляет — uint64 Cycles = FPlatformTime::Cycles64();
2695 Вызывает TRACE_CSV_PROFILER_BEGIN_STAT(StatName, CategoryIndex, Cycles)
2696 Вызывает TimingMarkers.ReserveElement()->Init(GetStatID(StatName), CategoryIndex, FCsvStatBase::FFlags::TimestampBegin, Cycles)
2697 Вызывает TimingMarkers.CommitElement()
```

<a id="sym-1201246"></a>

## FCsvProfilerThreadData::AddTimestampEnd

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2700 · function

```
CSV_PROFILER_INLINE void FCsvProfilerThreadData::AddTimestampEnd(const char * StatName,int32 CategoryIndex)
```

AST · строки 2700–2706

```
2702 Объявляет — uint64 Cycles = FPlatformTime::Cycles64();
2703 Вызывает TRACE_CSV_PROFILER_END_STAT(StatName, CategoryIndex, Cycles)
2704 Вызывает TimingMarkers.ReserveElement()->Init(GetStatID(StatName), CategoryIndex, 0, Cycles)
2705 Вызывает TimingMarkers.CommitElement()
```

<a id="sym-1201247"></a>

## FCsvProfilerThreadData::AddTimestampExclusiveBegin

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2708 · function

```
CSV_PROFILER_INLINE void FCsvProfilerThreadData::AddTimestampExclusiveBegin(const char * StatName)
```

AST · строки 2708–2714

```
2710 Объявляет — uint64 Cycles = FPlatformTime::Cycles64();
2711 Вызывает TRACE_CSV_PROFILER_BEGIN_EXCLUSIVE_STAT(StatName, CSV_CATEGORY_INDEX(Exclusive), Cycles)
2712 Вызывает TimingMarkers.ReserveElement()->Init(GetStatID(StatName), CSV_CATEGORY_INDEX(Exclusive), FCsvStatBase::FFlags::TimestampBegin | FCsvStatBase::FFlags::IsExclusiveTimestamp, Cycles)
2713 Вызывает TimingMarkers.CommitElement()
```

<a id="sym-1201248"></a>

## FCsvProfilerThreadData::AddTimestampExclusiveEnd

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2716 · function

```
CSV_PROFILER_INLINE void FCsvProfilerThreadData::AddTimestampExclusiveEnd(const char * StatName)
```

AST · строки 2716–2722

```
2718 Объявляет — uint64 Cycles = FPlatformTime::Cycles64();
2719 Вызывает TRACE_CSV_PROFILER_END_EXCLUSIVE_STAT(StatName, CSV_CATEGORY_INDEX(Exclusive), Cycles)
2720 Вызывает TimingMarkers.ReserveElement()->Init(GetStatID(StatName), CSV_CATEGORY_INDEX(Exclusive), FCsvStatBase::FFlags::IsExclusiveTimestamp, Cycles)
2721 Вызывает TimingMarkers.CommitElement()
```

<a id="sym-1201249"></a>

## FCsvProfilerThreadData::AddTimestampBegin

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2724 · function

```
CSV_PROFILER_INLINE void FCsvProfilerThreadData::AddTimestampBegin(const FName & StatName,int32 CategoryIndex)
```

AST · строки 2724–2730

```
2726 Объявляет — uint64 Cycles = FPlatformTime::Cycles64();
2727 Вызывает TRACE_CSV_PROFILER_BEGIN_STAT(StatName, CategoryIndex, Cycles)
2728 Вызывает TimingMarkers.ReserveElement()->Init(GetStatID(StatName), CategoryIndex, FCsvStatBase::FFlags::StatIDIsFName | FCsvStatBase::FFlags::TimestampBegin, Cycles)
2729 Вызывает TimingMarkers.CommitElement()
```

<a id="sym-1201250"></a>

## FCsvProfilerThreadData::AddTimestampEnd

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2732 · function

```
CSV_PROFILER_INLINE void FCsvProfilerThreadData::AddTimestampEnd(const FName & StatName,int32 CategoryIndex)
```

AST · строки 2732–2738

```
2734 Объявляет — uint64 Cycles = FPlatformTime::Cycles64();
2735 Вызывает TRACE_CSV_PROFILER_END_STAT(StatName, CategoryIndex, Cycles)
2736 Вызывает TimingMarkers.ReserveElement()->Init(GetStatID(StatName), CategoryIndex, FCsvStatBase::FFlags::StatIDIsFName, Cycles)
2737 Вызывает TimingMarkers.CommitElement()
```

<a id="sym-1201251"></a>

## FCsvProfilerThreadData::AddCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2740 · function

```
CSV_PROFILER_INLINE void FCsvProfilerThreadData::AddCustomStat(const char * StatName,const int32 CategoryIndex,const float Value,const ECsvCustomStatOp CustomStatOp)
```

AST · строки 2740–2748

```
2742 Объявляет — FCsvCustomStat* CustomStat = CustomStats.ReserveElement();
2743 Объявляет — uint64 Cycles = FPlatformTime::Cycles64();
2744 Вызывает TRACE_CSV_PROFILER_CUSTOM_STAT(StatName, CategoryIndex, Value, uint8(CustomStatOp), Cycles)
2745 Вызывает CustomStat->Init(GetStatID(StatName), CategoryIndex, FCsvStatBase::FFlags::IsCustomStat, Cycles, uint8(CustomStatOp))
2746 Записывает в CustomStat->Value.AsFloat значение Value
2747 Вызывает CustomStats.CommitElement()
```

<a id="sym-1201252"></a>

## FCsvProfilerThreadData::AddCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2750 · function

```
CSV_PROFILER_INLINE void FCsvProfilerThreadData::AddCustomStat(const FName & StatName,const int32 CategoryIndex,const float Value,const ECsvCustomStatOp CustomStatOp)
```

AST · строки 2750–2758

```
2752 Объявляет — FCsvCustomStat* CustomStat = CustomStats.ReserveElement();
2753 Объявляет — uint64 Cycles = FPlatformTime::Cycles64();
2754 Вызывает TRACE_CSV_PROFILER_CUSTOM_STAT(StatName, CategoryIndex, Value, uint8(CustomStatOp), Cycles)
2755 Вызывает CustomStat->Init(GetStatID(StatName), CategoryIndex, FCsvStatBase::FFlags::IsCustomStat | FCsvStatBase::FFlags::StatIDIsFName, Cycles, uint8(CustomStatOp))
2756 Записывает в CustomStat->Value.AsFloat значение Value
2757 Вызывает CustomStats.CommitElement()
```

<a id="sym-1201253"></a>

## FCsvProfilerThreadData::AddCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2760 · function

```
CSV_PROFILER_INLINE void FCsvProfilerThreadData::AddCustomStat(const char * StatName,const int32 CategoryIndex,const int32 Value,const ECsvCustomStatOp CustomStatOp)
```

AST · строки 2760–2768

```
2762 Объявляет — FCsvCustomStat* CustomStat = CustomStats.ReserveElement();
2763 Объявляет — uint64 Cycles = FPlatformTime::Cycles64();
2764 Вызывает TRACE_CSV_PROFILER_CUSTOM_STAT(StatName, CategoryIndex, Value, uint8(CustomStatOp), Cycles)
2765 Вызывает CustomStat->Init(GetStatID(StatName), CategoryIndex, FCsvStatBase::FFlags::IsCustomStat | FCsvStatBase::FFlags::IsInteger, Cycles, uint8(CustomStatOp))
2766 Записывает в CustomStat->Value.AsInt значение Value
2767 Вызывает CustomStats.CommitElement()
```

<a id="sym-1201254"></a>

## FCsvProfilerThreadData::AddCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2770 · function

```
CSV_PROFILER_INLINE void FCsvProfilerThreadData::AddCustomStat(const FName & StatName,const int32 CategoryIndex,const int32 Value,const ECsvCustomStatOp CustomStatOp)
```

AST · строки 2770–2778

```
2772 Объявляет — FCsvCustomStat* CustomStat = CustomStats.ReserveElement();
2773 Объявляет — uint64 Cycles = FPlatformTime::Cycles64();
2774 Вызывает TRACE_CSV_PROFILER_CUSTOM_STAT(StatName, CategoryIndex, Value, uint8(CustomStatOp), Cycles)
2775 Вызывает CustomStat->Init(GetStatID(StatName), CategoryIndex, FCsvStatBase::FFlags::IsCustomStat | FCsvStatBase::FFlags::IsInteger | FCsvStatBase::FFlags::StatIDIsFName, Cycles, uint8(CustomStatOp))
2776 Записывает в CustomStat->Value.AsInt значение Value
2777 Вызывает CustomStats.CommitElement()
```

<a id="sym-1201255"></a>

## FCsvProfilerThreadData::AddEvent

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2780 · function

```
CSV_PROFILER_INLINE void FCsvProfilerThreadData::AddEvent(const FString & EventText,const int32 CategoryIndex)
```

AST · строки 2780–2789

```
2782 Объявляет — FCsvEvent* Event = Events.ReserveElement();
2783 Объявляет — uint64 Cycles = FPlatformTime::Cycles64();
2784 Вызывает TRACE_CSV_PROFILER_EVENT(*EventText, CategoryIndex, Cycles)
2785 Записывает в Event->EventText значение EventText
2786 Записывает в Event->Timestamp значение Cycles
2787 Записывает в Event->CategoryIndex значение CategoryIndex
2788 Вызывает Events.CommitElement()
```

<a id="sym-1201256"></a>

## FCsvProfilerThreadData::AddEventWithTimestamp

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2791 · function

```
CSV_PROFILER_INLINE void FCsvProfilerThreadData::AddEventWithTimestamp(const FString & EventText,const int32 CategoryIndex,const uint64 Timestamp)
```

AST · строки 2791–2799

```
2793 Вызывает TRACE_CSV_PROFILER_EVENT(*EventText, CategoryIndex, Timestamp)
2794 Объявляет — FCsvEvent* Event = Events.ReserveElement();
2795 Записывает в Event->EventText значение EventText
2796 Записывает в Event->Timestamp значение Timestamp
2797 Записывает в Event->CategoryIndex значение CategoryIndex
2798 Вызывает Events.CommitElement()
```

<a id="sym-1201257"></a>

## FCsvProfilerThreadData::GetAllocatedSize

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2801 · function

```
uint64 FCsvProfilerThreadData::GetAllocatedSize() const
```

AST · строки 2801–2809

```
2805 Возвращает ((uint64)TimingMarkers.GetAllocatedSize()) + ((uint64)CustomStats.GetAllocatedSize()) + ((uint64)Events.GetAllocatedSize())
```

<a id="sym-1201258"></a>

## FCsvProfilerThreadData::GetWaitStatName

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2811 · function

```
CSV_PROFILER_INLINE const FCsvWaitStatName & FCsvProfilerThreadData::GetWaitStatName() const
```

Границы Ctags · строки 2811–2814

```
2813 Возвращает WaitStatNameStack.Num() == 0 ? GDefaultWaitStatName : WaitStatNameStack.Last()
```

<a id="sym-1201259"></a>

## FCsvProfilerThreadData::PushWaitStatName

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2816 · function

```
CSV_PROFILER_INLINE void FCsvProfilerThreadData::PushWaitStatName(const FCsvWaitStatName & WaitStatName)
```

AST · строки 2816–2820

```
2818 Вызывает LLM_SCOPE(ELLMTag::CsvProfiler)
2819 Вызывает WaitStatNameStack.Push(WaitStatName)
```

<a id="sym-1201260"></a>

## FCsvProfilerThreadData::PopWaitStatName

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2821 · function

```
CSV_PROFILER_INLINE TOptional<FCsvWaitStatName> FCsvProfilerThreadData::PopWaitStatName()
```

AST · строки 2821–2828

```
2823 Если (WaitStatNameStack.Num() > 0)
2825   Возвращает WaitStatNameStack.Pop()
2827 Возвращает NullOpt
```

<a id="sym-1201261"></a>

## FCsvThreadGroupStatProcessor::FCsvThreadGroupStatProcessor

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2855 · function

```
FCsvThreadGroupStatProcessor::FCsvThreadGroupStatProcessor(FCsvStreamWriter * InWriter,FString InName)
```

AST · строки 2855–2860

```
2856 Инициализирует — : Writer(InWriter) , Name(InName) , AggregateStatProcessor(nullptr)
2859 Пустое тело функции.
```

<a id="sym-1201262"></a>

## FCsvThreadGroupStatProcessor::~FCsvThreadGroupStatProcessor

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2862 · function

```
FCsvThreadGroupStatProcessor::~FCsvThreadGroupStatProcessor()
```

AST · строки 2862–2869

```
2865 Перебор — for (FCsvStatSeries* Series : StatSeriesArray)
2867   Операция — delete Series
```

<a id="sym-1201263"></a>

## FCsvThreadGroupStatProcessor::SetAggregateStatProcessor

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2871 · function

```
void FCsvThreadGroupStatProcessor::SetAggregateStatProcessor(FCsvThreadGroupStatProcessor * InAggregateStatProcessor)
```

Выполняет присваивание AggregateStatProcessor из InAggregateStatProcessor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2871–2874

```
2873 Записывает в AggregateStatProcessor значение InAggregateStatProcessor
```

<a id="sym-1201264"></a>

## FCsvThreadGroupStatProcessor::FinalizeStatSeriesFrame

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2876 · function

```
void FCsvThreadGroupStatProcessor::FinalizeStatSeriesFrame(int64 FrameNumber)
```

AST · строки 2876–2882

```
2878 Перебор — for (FCsvStatSeries* Series : StatSeriesArray)
2880   Вызывает Series->FinalizeFrame(FrameNumber)
```

<a id="sym-1201265"></a>

## FCsvThreadGroupStatProcessor::FindOrCreateStatSeries

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2884 · function

```
FCsvStatSeries * FCsvThreadGroupStatProcessor::FindOrCreateStatSeries(const FCsvStatBase & Stat,FCsvStatSeries::EType SeriesType,bool bIsCountStat,bool bIsAggregateSeries=false)
```

AST · строки 2884–2922

```
2886 Вызывает check(IsInCsvProcessingThread())
2888 Объявляет — FCsvAggregateStatSeries* LinkedAggregateStatSeries = nullptr;
2889 Если ( AggregateStatProcessor )
2892   Записывает в LinkedAggregateStatSeries значение (FCsvAggregateStatSeries*)AggregateStatProcessor->FindOrCreateStatSeries(Stat, SeriesType, bIsCountStat, true )
2895 Объявляет — const int32 StatIndex = StatRegister.GetUniqueIndex(Stat.RawStatID, Stat.CategoryIndex, Stat.IsFNameStat(), bIsCountStat);
2896 Объявляет — FCsvStatSeries* Series = nullptr;
2897 Если (StatSeriesArray.Num() <= StatIndex)
2899   Объявляет — int32 GrowBy = StatIndex + 1 - StatSeriesArray.Num();
2900   Вызывает StatSeriesArray.AddZeroed(GrowBy)
2902 Если (StatSeriesArray[StatIndex] == nullptr)
2904   Если (bIsAggregateSeries)
2906     Записывает в Series значение new FCsvAggregateStatSeries(SeriesType, StatIndex, Writer, StatRegister, Name)
2908   Иначе
2910     Записывает в Series значение new FCsvStatSeries(SeriesType, StatIndex, Writer, StatRegister, Name, LinkedAggregateStatSeries)
2912   Записывает в StatSeriesArray[StatIndex] значение Series
2914 Иначе
2916   Записывает в Series значение StatSeriesArray[StatIndex]
2917   Ветка препроцессора — #if DO_CHECK
2918     Вызывает checkf(SeriesType == Series->SeriesType, TEXT("Stat named %s was used in multiple stat types. Can't use same identifier for different stat types. Stat types are: Custom(Int), Custom(Float) and Timing"), *StatRegister.GetStatName(StatIndex))
2921 Возвращает Series
```

<a id="sym-1201266"></a>

## FCsvThreadGroupStatProcessor::GetAllocatedSize

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2924 · function

```
uint64 FCsvThreadGroupStatProcessor::GetAllocatedSize() const
```

AST · строки 2924–2932

```
2926 Объявляет — uint64 TotalSize = (uint64)StatSeriesArray.GetAllocatedSize();
2927 Перебор — for (const FCsvStatSeries* Series : StatSeriesArray)
2929   Обновляет TotalSize операцией += с Series->GetAllocatedSize()
2931 Возвращает TotalSize
```

<a id="sym-1201267"></a>

## FCsvProfilerThreadDataProcessor::FCsvProfilerThreadDataProcessor

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2953 · function

```
FCsvProfilerThreadDataProcessor::FCsvProfilerThreadDataProcessor(FCsvProfilerThreadData::FSharedPtr InThreadData,FCsvStreamWriter * InWriter,uint32 InRenderThreadId,uint32 InRHIThreadId)
```

AST · строки 2953–2963

```
2954 Инициализирует — : ThreadData(InThreadData) , Writer(InWriter) , LastProcessedTimestamp(0) , RenderThreadId(InRenderThreadId) , RHIThreadId(InRHIThreadId) , StatProcessor(new FCsvThreadGroupStatProcessor(InWriter, InThreadData->ThreadName))
2961 Вызывает check(ThreadData->DataProcessor == nullptr)
2962 Записывает в ThreadData->DataProcessor значение this
```

<a id="sym-1201268"></a>

## FCsvProfilerThreadDataProcessor::~FCsvProfilerThreadDataProcessor

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2965 · function

```
FCsvProfilerThreadDataProcessor::~FCsvProfilerThreadDataProcessor()
```

AST · строки 2965–2969

```
2967 Вызывает check(ThreadData->DataProcessor == this)
2968 Записывает в ThreadData->DataProcessor значение nullptr
```

<a id="sym-1201269"></a>

## FCsvProfilerThreadDataProcessor::GetAllocatedSize

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2971 · function

```
uint64 FCsvProfilerThreadDataProcessor::GetAllocatedSize() const
```

AST · строки 2971–2978

```
2973 Возвращает ((uint64)MarkerStack.GetAllocatedSize()) + ((uint64)ExclusiveMarkerStack.GetAllocatedSize()) + StatProcessor->GetAllocatedSize() + ((uint64)ThreadData->GetAllocatedSize())
```

<a id="sym-1201270"></a>

## FCsvProfilerThreadDataProcessor::Process

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2980 · prototype

```
void FCsvProfilerThreadDataProcessor::Process(FCsvProcessThreadDataStats & OutStats,int32 & OutMinFrameNumberProcessed,TSharedPtr<FCsvThreadGroupStatProcessor> TaskWorkerThreadGroupStatProcessor)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201295)

<a id="sym-1201271"></a>

## FCsvStreamWriter::FCsvStreamWriter

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 2990 · function

```
FCsvStreamWriter::FCsvStreamWriter(const TSharedRef<FArchive> & InOutputFile,bool bInContinuousWrites,int32 InBufferSize,int64 InNumFramesToBuffer,bool bInCompressOutput,uint32 InRenderThreadId,uint32 InRHIThreadId,bool bAggregateTaskWorkerStats)
```

AST · строки 2990–3001

```
2991 Инициализирует — : Stream(InOutputFile, InBufferSize, bInCompressOutput, bInContinuousWrites) , NumFramesToBuffer(InNumFramesToBuffer) , WriteFrameIndex(-1) , ReadFrameIndex(-1) , bContinuousWrites(bInContinuousWrites) , bFirstRow(true) , TaskWorkerThreadGroupStatProcessor(bAggregateTaskWorkerStats ? new FCsvThreadGroupStatProcessor(this, TEXT("AllWorkers")) : nullptr) , RenderThreadId(InRenderThreadId) , RHIThreadId(InRHIThreadId)
3000 Пустое тело функции.
```

<a id="sym-1201272"></a>

## FCsvStreamWriter::~FCsvStreamWriter

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3003 · function

```
FCsvStreamWriter::~FCsvStreamWriter()
```

AST · строки 3003–3010

```
3006 Перебор — for (FCsvProfilerThreadDataProcessor* DataProcessor : DataProcessors)
3008   Операция — delete DataProcessor
```

<a id="sym-1201273"></a>

## FCsvStreamWriter::AddSeries

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3012 · function

```
void FCsvStreamWriter::AddSeries(FCsvStatSeries * Series,bool bIsVisible)
```

AST · строки 3012–3021

```
3014 Вызывает check(Series->ColumnIndex == -1)
3015 Если (bIsVisible)
3017   Записывает в Series->ColumnIndex значение VisibleSeries.Num()
3018   Вызывает VisibleSeries.Add(Series)
3020 Вызывает AllSeries.Add(Series)
```

<a id="sym-1201274"></a>

## FCsvStreamWriter::PushValue

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3023 · function

```
void FCsvStreamWriter::PushValue(FCsvStatSeries * Series,int64 FrameNumber,const FCsvStatSeriesValue & Value)
```

AST · строки 3023–3043

```
3025 Вызывает check(Series->ColumnIndex != -1)
3027 Если (Stream.HasReachedMaxFileBytes())
3029   Завершает вызов без значения
3032 Записывает в WriteFrameIndex значение FMath::Max(FrameNumber, WriteFrameIndex)
3034 Объявляет — FCsvRow& Row = Rows.FindOrAdd(FrameNumber);
3037 Если (Row.Values.Num() < VisibleSeries.Num())
3039   Вызывает Row.Values.SetNumZeroed(VisibleSeries.Num(), EAllowShrinking::No)
3042 Записывает в Row.Values[Series->ColumnIndex] значение Value
```

<a id="sym-1201275"></a>

## FCsvStreamWriter::PushEvent

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3045 · function

```
void FCsvStreamWriter::PushEvent(const FCsvProcessedEvent & Event)
```

AST · строки 3045–3053

```
3047 Если (Stream.HasReachedMaxFileBytes())
3049   Завершает вызов без значения
3052 Вызывает Rows.FindOrAdd(Event.FrameNumber).Events.Add(Event)
```

<a id="sym-1201276"></a>

## FCsvStreamWriter::FinalizeNextRow

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3055 · function

```
void FCsvStreamWriter::FinalizeNextRow()
```

AST · строки 3055–3134

```
3057 Операция — ReadFrameIndex++
3059 Если (bFirstRow)
3062   Вызывает Stream.WriteString("EVENTS")
3064   Перебор — for (FCsvStatSeries* Series : VisibleSeries)
3066     Вызывает Stream.WriteString(Series->Name)
3069   Вызывает Stream.NewLine()
3070   Записывает в bFirstRow значение false
3074 Объявляет — FCsvRow* Row = Rows.Find(ReadFrameIndex);
3075 Если (Row)
3077   Если (Row->Events.Num() > 0)
3080     Объявляет — TArray<FString> EventStrings;
3081     Вызывает EventStrings.Reserve(Row->Events.Num())
3082     Перебор — for (FCsvProcessedEvent& Event : Row->Events)
3084       Вызывает EventStrings.Add(Event.GetFullText())
3087     Вызывает Stream.WriteSemicolonSeparatedStringList(EventStrings)
3089   Иначе
3092     Вызывает Stream.WriteEmptyString()
3096   Перебор — for (FCsvStatSeries* Series : AllSeries)
3098     Если (!Series->IsAggregateSeries())
3100       Вызывает Series->FinalizeFrame(ReadFrameIndex)
3103   Если ( TaskWorkerThreadGroupStatProcessor )
3105     Вызывает TaskWorkerThreadGroupStatProcessor->FinalizeStatSeriesFrame(ReadFrameIndex)
3109   Перебор — for (FCsvStatSeries* Series : VisibleSeries)
3111     Если (Row->Values.IsValidIndex(Series->ColumnIndex))
3113       Объявляет — const FCsvStatSeriesValue& Value = Row->Values[Series->ColumnIndex];
3114       Если (Series->SeriesType == FCsvStatSeries::EType::CustomStatInt)
3116         Вызывает Stream.WriteValue(Value.Value.AsInt)
3118       Иначе
3120         Вызывает Stream.WriteValue(Value.Value.AsFloat)
3123     Иначе
3125       Вызывает Stream.WriteValue(0)
3129   Вызывает Stream.NewLine()
3132   Вызывает Rows.FindAndRemoveChecked(ReadFrameIndex)
```

<a id="sym-1201277"></a>

## FCsvStreamWriter::Finalize

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3136 · function

```
void FCsvStreamWriter::Finalize(const TMap<FString,FString> & Metadata)
```

AST · строки 3136–3173

```
3139 Цикл с условием — while (ReadFrameIndex < WriteFrameIndex)
3141   Вызывает FinalizeNextRow()
3145 Вызывает Stream.WriteString("EVENTS")
3146 Перебор — for (FCsvStatSeries* Series : VisibleSeries)
3148   Вызывает Stream.WriteString(Series->Name)
3150 Вызывает Stream.NewLine()
3153 Вызывает Stream.WriteMetadataEntry((TEXT("HasHeaderRowAtEnd")), TEXT("1"))
3154 Вызывает Stream.WriteMetadataEntry((TEXT("EventTimestamps")), GCsvEventTimestamps ? TEXT("1") : TEXT("0") )
3157 Объявляет — const TPair<FString, FString>* CommandlineEntry = NULL;
3158 Перебор — for (const auto& Pair : Metadata)
3160   Если (Pair.Key == "Commandline")
3162     Записывает в CommandlineEntry значение &Pair
3164   Иначе
3166     Вызывает Stream.WriteMetadataEntry(Pair.Key, Pair.Value)
3169 Если (CommandlineEntry)
3171   Вызывает Stream.WriteMetadataEntry(CommandlineEntry->Key, CommandlineEntry->Value)
```

<a id="sym-1201278"></a>

## FCsvStreamWriter::Process

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3175 · function

```
void FCsvStreamWriter::Process(FCsvProcessThreadDataStats & OutStats)
```

AST · строки 3175–3217

```
3177 Объявляет — TArray<FCsvProfilerThreadData::FSharedPtr> TlsData;
3178 Вызывает FCsvProfilerThreadData::GetTlsInstances(TlsData)
3181 Вызывает QUICK_SCOPE_CYCLE_COUNTER(CSVProfiler_Writer_GetDataProcessors)
3182 Перебор — for (FCsvProfilerThreadData::FSharedPtr Data : TlsData)
3184   Если (!Data->DataProcessor)
3186     Вызывает DataProcessors.Add(new FCsvProfilerThreadDataProcessor(Data, this, RenderThreadId, RHIThreadId))
3191 Записывает в OutStats.MemoryUseBytes значение 0
3192 Если (CVarCsvTrackMemoryUse.GetValueOnAnyThread(true))
3194   Вызывает CSV_SCOPED_TIMING_STAT(CsvProfiler, GetMemoryUse)
3195   Записывает в OutStats.MemoryUseBytes значение GetAllocatedSize()
3198 Объявляет — int32 MinFrameNumberProcessed = MAX_int32;
3200 Вызывает QUICK_SCOPE_CYCLE_COUNTER(CSVProfiler_Writer_ProcessDataProcessors)
3201 Перебор — for (FCsvProfilerThreadDataProcessor* DataProcessor : DataProcessors)
3203   Вызывает DataProcessor->Process(OutStats, MinFrameNumberProcessed, TaskWorkerThreadGroupStatProcessor)
3208 Если (bContinuousWrites && MinFrameNumberProcessed < MAX_int32)
3210   Вызывает QUICK_SCOPE_CYCLE_COUNTER(CSVProfiler_Writer_FinalizeNextRow)
3211   Объявляет — int64 NewReadFrameIndex = MinFrameNumberProcessed - NumFramesToBuffer;
3212   Цикл с условием — while (ReadFrameIndex < NewReadFrameIndex)
3214     Вызывает FinalizeNextRow()
```

<a id="sym-1201279"></a>

## FCsvStreamWriter::GetAllocatedSize

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3219 · function

```
uint64 FCsvStreamWriter::GetAllocatedSize() const
```

AST · строки 3219–3238

```
3221 Объявляет — uint64 Size = ((uint64)Rows.GetAllocatedSize()) + ((uint64)AllSeries.GetAllocatedSize()) + ((uint64)VisibleSeries.GetAllocatedSize()) + ((uint64)DataProcessors.GetAllocatedSize()) + ((uint64)Stream.GetAllocatedSize());
3228 Если ( TaskWorkerThreadGroupStatProcessor.IsValid() )
3230   Обновляет Size операцией += с TaskWorkerThreadGroupStatProcessor->GetAllocatedSize()
3233 Перебор — for (const auto& Pair : Rows)
3233   Обновляет Size операцией += с (uint64)Pair.Value.GetAllocatedSize()
3234 Перебор — for (const auto& Series : AllSeries)
3234   Обновляет Size операцией += с (uint64)Series->GetAllocatedSize()
3235 Перебор — for (const auto& DataProcessor : DataProcessors)
3235   Обновляет Size операцией += с (uint64)DataProcessor->GetAllocatedSize()
3237 Возвращает Size
```

<a id="sym-1201280"></a>

## FCsvStreamWriter::GetNumBytesWritten

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3240 · function

```
uint64 FCsvStreamWriter::GetNumBytesWritten() const
```

Возвращает результат Stream.GetNumBytesWritten без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3240–3243

```
3242 Возвращает Stream.GetNumBytesWritten()
```

<a id="sym-1201281"></a>

## FCsvStreamWriter::HasReachedMaxFileBytes

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3245 · function

```
bool FCsvStreamWriter::HasReachedMaxFileBytes() const
```

Возвращает результат Stream.HasReachedMaxFileBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3245–3248

```
3247 Возвращает Stream.HasReachedMaxFileBytes()
```

<a id="sym-1201282"></a>

## FCsvProfilerProcessingThread::FCsvProfilerProcessingThread

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3270 · function

```
FCsvProfilerProcessingThread::FCsvProfilerProcessingThread(FCsvProfiler & InCsvProfiler)
```

AST · строки 3270–3284

```
3271 Инициализирует — : CsvProfiler(InCsvProfiler)
3273 Объявляет — uint64 AffinityMask = FPlatformAffinity::GetTaskGraphBackgroundTaskMask();
3274 Ветка препроцессора — #if CSV_PROFILER_ALLOW_DEBUG_FEATURES
3275   Если (FParse::Param(FCommandLine::Get(), TEXT("csvProfilerHighPriority")))
3277     Записывает в GCsvThreadPriorityIndex значение 5
3278     Записывает в AffinityMask значение FPlatformAffinity::GetTaskGraphThreadMask()
3281 Вызывает UE_LOGF(LogCsvProfiler, Display, "Starting CSV processing thread with priority %ls", GetThreadPriorityNameFromIndex(GCsvThreadPriorityIndex))
3282 Записывает в CurrentThreadPriority значение GetThreadPriorityFromIndex(GCsvThreadPriorityIndex)
3283 Записывает в Thread значение FForkProcessHelper::CreateForkableThread(this, TEXT("CSVProfiler"), 0, CurrentThreadPriority, AffinityMask)
```

<a id="sym-1201283"></a>

## FCsvProfilerProcessingThread::~FCsvProfilerProcessingThread

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3286 · function

```
FCsvProfilerProcessingThread::~FCsvProfilerProcessingThread()
```

AST · строки 3286–3294

```
3288 Если (Thread)
3290   Вызывает Thread->Kill(true)
3291   Операция — delete Thread
3292   Записывает в Thread значение nullptr
```

<a id="sym-1201284"></a>

## FCsvProfilerProcessingThread::IsValid

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3296 · function

```
bool FCsvProfilerProcessingThread::IsValid() const
```

Результат определяет оператор != для левого операнда Thread и правого операнда nullptr.

AST · строки 3296–3299

```
3298 Возвращает Thread != nullptr
```

<a id="sym-1201285"></a>

## FCsvProfilerProcessingThread::Init

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3302 · function

```
bool FCsvProfilerProcessingThread::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3302–3305

```
3304 Возвращает true
```

<a id="sym-1201286"></a>

## FCsvProfilerProcessingThread::Run

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3307 · function

```
uint32 FCsvProfilerProcessingThread::Run()
```

AST · строки 3307–3369

```
3310 Цикл с условием — while (GDelayProcessingThreadStart)
3312   Вызывает FPlatformProcess::SleepNoStats(0.001f)
3315 Записывает в UpdateStats.LastUpdateStartTime значение UpdateStats.LastUpdateEndTime = FPlatformTime::Seconds()
3317 Записывает в GCsvProcessingThreadId значение FPlatformTLS::GetCurrentThreadId()
3318 Записывает в GGameThreadIsCsvProcessingThread значение false
3320 Вызывает FMemory::SetupTLSCachesOnCurrentThread()
3322 Вызывает LLM_SCOPE(ELLMTag::CsvProfiler)
3323 Цикл с условием — while (StopCounter.GetValue() == 0)
3325   Вызывает UpdateThreadPriorityIfNeeded()
3326   Объявляет — const float TimeBetweenUpdatesMS = CVarCsvProcessingThreadTimeBetweenUpdates.GetValueOnAnyThread();
3329   Если (CVarCsvPauseProcessingThread.GetValueOnAnyThread() || GCsvBenchmark.IsRunning())
3331     Вызывает FPlatformProcess::Sleep(5.0f / 1000.0f)
3332     Переходит к следующей итерации — continue;
3334   Объявляет — double UpdateStartTime = FPlatformTime::Seconds();
3336   Объявляет — FCsvProcessThreadDataStats Stats;
3337   Объявляет — float ElapsedMs = CsvProfiler.ProcessStatData(&Stats);
3339   Объявляет — double UpdateEndTime = FPlatformTime::Seconds();
3341   Если (GCsvProfilerIsWritingFile)
3343     Вызывает CsvProfiler.FinalizeCsvFile()
3344     Вызывает CsvProfiler.FileWriteBlockingEvent->Trigger()
3347   Вызывает HandleGtStalling(Stats, ElapsedMs)
3351   Объявляет — UE::TScopeLock Lock(StatsCs);
3352   Записывает в UpdateStats.LastUpdateStartTime значение UpdateStartTime
3353   Записывает в UpdateStats.LastUpdateEndTime значение UpdateEndTime
3354   Записывает в UpdateStats.ProcessingStats значение Stats
3357   Объявляет — float SleepTimeSeconds = FMath::Max(TimeBetweenUpdatesMS - ElapsedMs, 0.0f) / 1000.0f;
3358   Вызывает FPlatformProcess::Sleep(SleepTimeSeconds)
3361 Если (bHasGtStallLock)
3363   Вызывает StallGameThreadCs.Unlock()
3366 Вызывает FMemory::ClearAndDisableTLSCachesOnCurrentThread()
3368 Возвращает 0
```

<a id="sym-1201287"></a>

## FCsvProfilerProcessingThread::Stop

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3371 · function

```
void FCsvProfilerProcessingThread::Stop()
```

Передаёт управление StopCounter.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3371–3374

```
3373 Вызывает StopCounter.Increment()
```

<a id="sym-1201288"></a>

## FCsvProfilerProcessingThread::Exit

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3376 · function

```
void FCsvProfilerProcessingThread::Exit()
```

AST · строки 3376–3376

```
3376 Пустое тело функции.
```

<a id="sym-1201289"></a>

## FCsvProfilerProcessingThread::StallGameThreadIfNeeded

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3378 · function

```
bool FCsvProfilerProcessingThread::StallGameThreadIfNeeded()
```

AST · строки 3378–3417

```
3380 Вызывает check(IsInGameThread())
3383 Объявляет — const double MaxUpdateLatency = (double)CVarCsvProcessingThreadGtStallMaxUpdateLatencyMs.GetValueOnGameThread()/1000.0;
3384 Если (MaxUpdateLatency > 0.0)
3386   Объявляет — double GtTime = FPlatformTime::Seconds();
3387   Объявляет — double LastUpdateTime = GetStats().LastUpdateStartTime;
3388   Объявляет — double ElapsedSinceLastUpdate = GtTime - GetStats().LastUpdateStartTime;
3390   Если (ElapsedSinceLastUpdate > MaxUpdateLatency)
3392     Записывает в bThreadPriorityBoost значение true
3393     Вызывает CSV_EVENT(CsvProfiler, TEXT("GT Stall"))
3394     Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(CsvProfiler_Stall)
3395     Вызывает CSV_SCOPED_TIMING_STAT(CsvProfiler, Stall)
3396     Вызывает UE_LOGF(LogCsvProfiler, Warning, "Game thread stalled waiting for CSV processing thread to catch up!")
3398     Тело цикла — do
3400       Вызывает FPlatformProcess::Sleep(0.f)
3398     Условие продолжения — (GetStats().LastUpdateStartTime < GtTime)
3402     Возвращает true
3407 Если (StallGameThreadCs.TryLock())
3409   Записывает в bThreadPriorityBoost значение false
3410   Вызывает StallGameThreadCs.Unlock()
3411   Возвращает false
3413 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(CsvProfiler_Stall)
3414 Вызывает CSV_SCOPED_TIMING_STAT(CsvProfiler, Stall)
3415 Объявляет — UE::TScopeLock Lock(StallGameThreadCs);
3416 Возвращает true
```

<a id="sym-1201290"></a>

## FCsvProfilerProcessingThread::GetStats

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3419 · function

```
FProcessingThreadStats FCsvProfilerProcessingThread::GetStats()
```

AST · строки 3419–3423

```
3421 Объявляет — UE::TScopeLock Lock(StatsCs);
3422 Возвращает UpdateStats
```

<a id="sym-1201291"></a>

## FCsvProfilerProcessingThread::GetThreadPriorityFromIndex

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3426 · function

```
EThreadPriority FCsvProfilerProcessingThread::GetThreadPriorityFromIndex(int32 Index)
```

AST · строки 3426–3430

```
3428 Объявляет — const int32 ClampedIndex = FMath::Clamp(Index, 0, (int32)UE_ARRAY_COUNT(GCsvThreadPriorities) - 1);
3429 Возвращает GCsvThreadPriorities[ClampedIndex]
```

<a id="sym-1201292"></a>

## FCsvProfilerProcessingThread::GetThreadPriorityNameFromIndex

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3432 · function

```
const TCHAR * FCsvProfilerProcessingThread::GetThreadPriorityNameFromIndex(int32 Index)
```

AST · строки 3432–3436

```
3434 Объявляет — const int32 ClampedIndex = FMath::Clamp(Index, 0, (int32)UE_ARRAY_COUNT(GCsvThreadPriorityNames) - 1);
3435 Возвращает GCsvThreadPriorityNames[ClampedIndex]
```

<a id="sym-1201293"></a>

## FCsvProfilerProcessingThread::UpdateThreadPriorityIfNeeded

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3437 · function

```
void FCsvProfilerProcessingThread::UpdateThreadPriorityIfNeeded()
```

AST · строки 3437–3451

```
3439 Объявляет — int32 ThreadPriIndex = GCsvThreadPriorityIndex;
3440 Если (bThreadPriorityBoost)
3442   Записывает в ThreadPriIndex значение 5
3444 Объявляет — EThreadPriority DesiredThreadPriority = GetThreadPriorityFromIndex(ThreadPriIndex);
3445 Если (DesiredThreadPriority != CurrentThreadPriority)
3447   Вызывает UE_LOGF(LogCsvProfiler, Display, "Setting CSV processing thread priority to %ls%ls", GetThreadPriorityNameFromIndex(ThreadPriIndex), bThreadPriorityBoost ? TEXT(" - Boost active") : TEXT(""))
3448   Вызывает FPlatformProcess::SetThreadPriority(DesiredThreadPriority)
3449   Записывает в CurrentThreadPriority значение DesiredThreadPriority
```

<a id="sym-1201294"></a>

## FCsvProfilerProcessingThread::HandleGtStalling

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3453 · function

```
void FCsvProfilerProcessingThread::HandleGtStalling(const FCsvProcessThreadDataStats & ProcessingStats,float ElapsedMs)
```

AST · строки 3453–3509

```
3455 Вызывает check(IsInCsvProcessingThread())
3456 Объявляет — const float TimeBetweenUpdatesMs = CVarCsvProcessingThreadTimeBetweenUpdates.GetValueOnAnyThread();
3459 Объявляет — uint32 NumStatEntriesProcessed = ProcessingStats.CustomStatCount + ProcessingStats.TimestampCount;
3460 Обновляет TotalStatEntriesProcessed операцией += с (uint64)NumStatEntriesProcessed
3461 Обновляет TotalProcessingTime операцией += с (double)ElapsedMs / 1000.0
3464 Если (StallCounter > 0)
3466   Операция — StallCounter--
3467   Если (StallCounter == 0 || ElapsedMs < TimeBetweenUpdatesMs)
3469     Если (bHasGtStallLock)
3471       Вызывает StallGameThreadCs.Unlock()
3472       Записывает в bHasGtStallLock значение false
3474     Записывает в StallCounter значение 0
3477 Иначе
3479   Объявляет — const float StallThresholdMs = CVarCsvProcessingThreadGtStallUpdateTimeThresholdMs.GetValueOnAnyThread();
3481   Если (StallThresholdMs > 0.0f && PrevElapsedMs > StallThresholdMs && ElapsedMs > PrevElapsedMs && NumStatEntriesProcessed > PrevNumStatEntriesProcessed)
3483     Операция — SlowUpdateEscalationCount++
3484     Если (SlowUpdateEscalationCount >= CVarCsvProcessingThreadGtStallUpdateEscalationThreshold.GetValueOnAnyThread())
3487       Вызывает StallGameThreadCs.Lock()
3488       Записывает в bHasGtStallLock значение true
3489       Записывает в StallCounter значение 2
3490       Объявляет — double StatEntriesProcessedPerSecond = (double)TotalStatEntriesProcessed / TotalProcessingTime;
3491       Вызывает UE_LOGF(LogCsvProfiler, Warning, "Stats coming in faster than we can process them! GT stalled until we can catch up!")
3492       Вызывает UE_LOGF(LogCsvProfiler, Warning, "Avg processing rate: %.0f stat entries per second (timestamps+custom stats)", StatEntriesProcessedPerSecond)
3493       Вызывает UE_LOGF(LogCsvProfiler, Warning, "Check CsvProfiler/* stats to see current rates. Run with -csvStatCounts to report per-stat counts")
3495       Записывает в bThreadPriorityBoost значение true
3496       Записывает в SlowUpdateEscalationCount значение 0
3499   Иначе
3501     Записывает в SlowUpdateEscalationCount значение 0
3505 Записывает в PrevNumStatEntriesProcessed значение NumStatEntriesProcessed
3506 Записывает в PrevElapsedMs значение ElapsedMs
3508 Вызывает UpdateThreadPriorityIfNeeded()
```

<a id="sym-1201295"></a>

## FCsvProfilerThreadDataProcessor::Process

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3527 · function

```
void FCsvProfilerThreadDataProcessor::Process(FCsvProcessThreadDataStats & OutStats,int32 & OutMinFrameNumberProcessed,TSharedPtr<FCsvThreadGroupStatProcessor> TaskWorkerThreadGroupStatProcessor)
```

AST · строки 3527–3737

```
3529 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCsvProfilerThreadData_ProcessThreadData)
3532 Вызывает check(IsInCsvProcessingThread())
3535 Вызывает ThreadMarkers.Reset(0)
3536 Вызывает CustomStats.Reset(0)
3537 Вызывает Events.Reset(0)
3538 Вызывает ThreadData->FlushResults(ThreadMarkers, CustomStats, Events)
3540 Объявляет — FCsvThreadGroupStatProcessor* ThreadStatProcessor = StatProcessor.Get();
3543 Объявляет — FCsvThreadGroupStatProcessor* AggregateStatProcessor = nullptr;
3544 Если (ThreadData->bIsTaskWorkerThread && TaskWorkerThreadGroupStatProcessor.IsValid())
3546   Записывает в AggregateStatProcessor значение TaskWorkerThreadGroupStatProcessor.Get()
3548 Вызывает ThreadStatProcessor->SetAggregateStatProcessor(AggregateStatProcessor)
3550 Обновляет OutStats.TimestampCount операцией += с ThreadMarkers.Num()
3551 Обновляет OutStats.CustomStatCount операцией += с CustomStats.Num()
3552 Обновляет OutStats.EventCount операцией += с Events.Num()
3556 Вызывает FPlatformMisc::MemoryBarrier()
3557 Объявляет — ECsvTimeline::Type Timeline = ThreadData->CsvTimeline.IsSet() ? *ThreadData->CsvTimeline : ((ThreadData->ThreadId == RenderThreadId || ThreadData->ThreadId == RHIThreadId) ? ECsvTimeline::Renderthread : ECsvTimeline::Gamethread);
3559 Если (ThreadMarkers.Num() > 0)
3561   Ветка препроцессора — #if !UE_BUILD_SHIPPING
3562     Вызывает ensure(ThreadMarkers[0].GetTimestamp() >= LastProcessedTimestamp)
3564   Записывает в LastProcessedTimestamp значение ThreadMarkers.Last().GetTimestamp()
3568 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCsvProfilerThreadData_TimingMarkers)
3571 Объявляет — FCsvTimingMarker InsertedMarker;
3572 Объявляет — bool bAllowExclusiveMarkerInsertion = true;
3573 Цикл — for (int i = 0; i < ThreadMarkers.Num(); i++)
3575   Объявляет — FCsvTimingMarker* MarkerPtr = &ThreadMarkers[i];
3578   Объявляет — bool bInsertExtraMarker = false;
3579   Если (bAllowExclusiveMarkerInsertion && MarkerPtr->IsExclusiveMarker())
3581     Если (MarkerPtr->IsBeginMarker())
3583       Если (ExclusiveMarkerStack.Num() > 0)
3586         Записывает в InsertedMarker значение ExclusiveMarkerStack.Last()
3587         Обновляет InsertedMarker.Flags операцией &= с (~FCsvStatBase::FFlags::TimestampBegin)
3588         Обновляет InsertedMarker.Flags операцией |= с FCsvStatBase::FFlags::IsExclusiveInsertedMarker
3589         Записывает в InsertedMarker.Timestamp значение MarkerPtr->Timestamp
3591         Записывает в bInsertExtraMarker значение true
3593       Вызывает ExclusiveMarkerStack.Add(*MarkerPtr)
3595     Иначе
3597       Если (ExclusiveMarkerStack.Num() > 0)
3599         Вызывает ExclusiveMarkerStack.Pop(EAllowShrinking::No)
3600         Если (ExclusiveMarkerStack.Num() > 0)
3603           Записывает в InsertedMarker значение ExclusiveMarkerStack.Last()
3604           Обновляет InsertedMarker.Flags операцией |= с FCsvStatBase::FFlags::TimestampBegin
3605           Обновляет InsertedMarker.Flags операцией |= с FCsvStatBase::FFlags::IsExclusiveInsertedMarker
3606           Записывает в InsertedMarker.Timestamp значение MarkerPtr->Timestamp
3608           Записывает в bInsertExtraMarker значение true
3614   Если (bInsertExtraMarker)
3617     Записывает в MarkerPtr значение &InsertedMarker
3618     Операция — i--
3621   Записывает в bAllowExclusiveMarkerInsertion значение !bInsertExtraMarker
3623   Объявляет — FCsvTimingMarker& Marker = *MarkerPtr;
3624   Объявляет — int32 FrameNumber = GFrameBoundaries.GetFrameNumberForTimestamp(Timeline, Marker.GetTimestamp());
3625   Записывает в OutMinFrameNumberProcessed значение FMath::Min(FrameNumber, OutMinFrameNumberProcessed)
3626   Если (Marker.IsBeginMarker())
3628     Вызывает MarkerStack.Push(Marker)
3630   Иначе
3633     Если (MarkerStack.Num() > 0)
3636       Объявляет — bool bFoundStart = false;
3637       Ветка препроцессора — #if REPAIR_MARKER_STACKS
3638         Объявляет — FCsvTimingMarker StartMarker;
3640         Вызывает StartMarker.Init(0, 0, 0, 0)
3642         Цикл — for (int j = MarkerStack.Num() - 1; j >= 0; j--)
3644           Если (MarkerStack[j].RawStatID == Marker.RawStatID)
3646             Записывает в StartMarker значение MarkerStack[j]
3647             Вызывает MarkerStack.RemoveAt(j, EAllowShrinking::No)
3648             Записывает в bFoundStart значение true
3649             Выходит из ближайшего цикла или switch — break;
3652         Ветка препроцессора — #else
3653           Объявляет — FCsvTimingMarker StartMarker = MarkerStack.Pop();
3654           Записывает в bFoundStart значение true
3659       Если (FrameNumber >= 0 && bFoundStart)
3661         Ветка препроцессора — #if !UE_BUILD_SHIPPING
3662           Вызывает ensure(Marker.RawStatID == StartMarker.RawStatID)
3663           Вызывает ensure(Marker.GetTimestamp() >= StartMarker.GetTimestamp())
3665         Если (Marker.GetTimestamp() > StartMarker.GetTimestamp())
3667           Объявляет — uint64 ElapsedCycles = Marker.GetTimestamp() - StartMarker.GetTimestamp();
3670           Объявляет — FCsvStatSeries* Series = ThreadStatProcessor->FindOrCreateStatSeries(Marker, FCsvStatSeries::EType::TimerData, false);
3671           Вызывает Series->SetTimerValue(FrameNumber, ElapsedCycles)
3674           Если (GCsvStatCounts && !Marker.IsExclusiveArtificialMarker())
3676             Объявляет — FCsvStatSeries* CountSeries = ThreadStatProcessor->FindOrCreateStatSeries(Marker, FCsvStatSeries::EType::CustomStatInt, true);
3677             Вызывает CountSeries->SetCustomStatValue_Int(FrameNumber, ECsvCustomStatOp::Accumulate, 1)
3687 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCsvProfilerThreadData_CustomStats)
3689 Цикл — for (int i = 0; i < CustomStats.Num(); i++)
3691   Объявляет — FCsvCustomStat& CustomStat = CustomStats[i];
3692   Объявляет — int32 FrameNumber = GFrameBoundaries.GetFrameNumberForTimestamp(Timeline, CustomStat.GetTimestamp());
3693   Записывает в OutMinFrameNumberProcessed значение FMath::Min(FrameNumber, OutMinFrameNumberProcessed)
3694   Если (FrameNumber >= 0)
3696     Объявляет — bool bIsInteger = CustomStat.IsInteger();
3697     Объявляет — FCsvStatSeries* Series = ThreadStatProcessor->FindOrCreateStatSeries(CustomStat, bIsInteger ? FCsvStatSeries::EType::CustomStatInt : FCsvStatSeries::EType::CustomStatFloat, false);
3698     Если (bIsInteger)
3700       Вызывает Series->SetCustomStatValue_Int(FrameNumber, CustomStat.GetCustomStatOp(), CustomStat.Value.AsInt)
3702     Иначе
3704       Вызывает Series->SetCustomStatValue_Float(FrameNumber, CustomStat.GetCustomStatOp(), CustomStat.Value.AsFloat)
3708     Если (GCsvStatCounts)
3710       Объявляет — FCsvStatSeries* CountSeries = ThreadStatProcessor->FindOrCreateStatSeries(CustomStat, FCsvStatSeries::EType::CustomStatInt, true);
3711       Вызывает CountSeries->SetCustomStatValue_Int(FrameNumber, ECsvCustomStatOp::Accumulate, 1)
3718 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCsvProfilerThreadData_Events)
3721 Цикл — for (int i = 0; i < Events.Num(); i++)
3723   Объявляет — FCsvEvent& Event = Events[i];
3724   Объявляет — int32 FrameNumber = GFrameBoundaries.GetFrameNumberForTimestamp(Timeline, Event.Timestamp);
3725   Записывает в OutMinFrameNumberProcessed значение FMath::Min(FrameNumber, OutMinFrameNumberProcessed)
3726   Если (FrameNumber >= 0)
3728     Объявляет — FCsvProcessedEvent ProcessedEvent;
3729     Записывает в ProcessedEvent.EventText значение Event.EventText
3730     Записывает в ProcessedEvent.FrameNumber значение FrameNumber
3731     Записывает в ProcessedEvent.CategoryIndex значение Event.CategoryIndex
3732     Записывает в ProcessedEvent.TimeOffsetSeconds значение GCsvEventTimestamps ? FPlatformTime::ToSeconds64(Event.Timestamp-GCaptureStartTimestamp) : std::numeric_limits<double>::max()
3733     Вызывает Writer->PushEvent(ProcessedEvent)
```

<a id="sym-1201296"></a>

## FCsvProfiler::Get

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3740 · function

```
FCsvProfiler * FCsvProfiler::Get()
```

AST · строки 3740–3756

```
3742 Объявляет — static FCsvProfiler* InstancePtr;
3744 Если (!InstancePtr)
3751   Объявляет — static FCsvProfiler Instance;
3752   Записывает в InstancePtr значение &Instance
3755 Возвращает InstancePtr
```

<a id="sym-1201297"></a>

## FCsvProfiler::FCsvProfiler

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3758 · function

```
FCsvProfiler::FCsvProfiler()
```

AST · строки 3758–3838

```
3759 Инициализирует — : NumFramesToCapture(-1) , CaptureFrameNumber(0) , CaptureFrameNumberRT(0) , CaptureOnEventFrameCount(-1) , CsvGUID(FGuid(0, 0, 0, 0)) , bInsertEndFrameAtFrameStart(false) , bNamedEventsWasEnabled(false) , LastEndFrameTimestamp(0) , CaptureEndFrameCount(0) , CaptureStartTime(0.0) , ProcessingThread(nullptr) , FileWriteBlockingEvent(FPlatformProcess::GetSynchEventFromPool())
3772 Вызывает check(IsInGameThread())
3774 Ветка препроцессора — #if !CSV_PROFILER_USE_CUSTOM_FRAME_TIMINGS
3775   Вызывает FCoreDelegates::OnBeginFrame.AddStatic(CsvProfilerBeginFrame)
3776   Вызывает FCoreDelegates::OnEndFrame.AddStatic(CsvProfilerEndFrame)
3777   Вызывает FCoreDelegates::OnBeginFrameRT.AddStatic(CsvProfilerBeginFrameRT)
3778   Вызывает FCoreDelegates::OnEndFrameRT.AddStatic(CsvProfilerEndFrameRT)
3782 Объявляет — FString PlatformStr = FString::Printf(TEXT("%s"), ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName()));
3783 Объявляет — FString BuildConfigurationStr = LexToString(FApp::GetBuildConfiguration());
3784 Объявляет — FString CommandlineStr = FString("\"") + FCommandLine::Get() + FString("\"");
3786 Вызывает CommandlineStr.ReplaceInline(TEXT("\n"), TEXT(""))
3787 Вызывает CommandlineStr.ReplaceInline(TEXT("\r"), TEXT(""))
3788 Объявляет — FString BuildVersionString = FApp::GetBuildVersion();
3789 Объявляет — FString EngineVersionString = FEngineVersion::Current().ToString();
3790 Объявляет — FString EngineReleaseVersionString = FEngineVersion::Current().ToString(EVersionComponent::Patch);
3792 Объявляет — FString OSMajor, OSMinor;
3793 Вызывает FPlatformMisc::GetOSVersions(OSMajor, OSMinor)
3794 Вызывает OSMajor.TrimStartAndEndInline()
3795 Вызывает OSMinor.TrimStartAndEndInline()
3796 Объявляет — FString OSString = FString::Printf(TEXT("%s %s"), *OSMajor, *OSMinor);
3798 Записывает в GCsvStatNameValidator значение new FCsvStatNameValidator()
3800 Вызывает SetMetadataInternal(TEXT("Platform"), *PlatformStr)
3801 Вызывает SetMetadataInternal(TEXT("Config"), *BuildConfigurationStr)
3802 Вызывает SetMetadataInternal(TEXT("BuildVersion"), *BuildVersionString)
3803 Вызывает SetMetadataInternal(TEXT("EngineVersion"), *EngineVersionString)
3804 Вызывает SetMetadataInternal(TEXT("EngineReleaseVersion"), *EngineReleaseVersionString)
3805 Вызывает SetMetadataInternal(TEXT("OS"), *OSString)
3806 Вызывает SetMetadataInternal(TEXT("CPU"), *FPlatformMisc::GetDeviceMakeAndModel())
3807 Вызывает SetMetadataInternal(TEXT("PGOEnabled"), FPlatformMisc::IsPGOEnabled() ? TEXT("1") : TEXT("0"))
3808 Вызывает SetMetadataInternal(TEXT("PGOProfilingEnabled"), PLATFORM_COMPILER_OPTIMIZATION_PG_PROFILING ? TEXT("1") : TEXT("0"))
3809 Вызывает SetMetadataInternal(TEXT("LTOEnabled"), PLATFORM_COMPILER_OPTIMIZATION_LTCG ? TEXT("1") : TEXT("0"))
3810 Вызывает SetMetadataInternal(TEXT("ASan"), USING_ADDRESS_SANITISER ? TEXT("1") : TEXT("0"))
3811 Вызывает SetMetadataInternal(TEXT("MergedModules"), UE_MERGED_MODULES ? TEXT("1") : TEXT("0"))
3812 Вызывает SetMetadataInternal(TEXT("CompactTSet"), UE_USE_COMPACT_SET_AS_DEFAULT ? TEXT("1") : TEXT("0"))
3814 Вызывает FCoreDelegates::OnSystemResolutionChanged.AddLambda([](uint32 ResX, uint32 ResY) { SetMetadata(TEXT("SystemResolution.ResX"), *LexToString(ResX)); SetMetadata(TEXT("SystemResolution.ResY"), *LexToString(ResY)); } )
3821 Ветка препроцессора — #if CSV_PROFILER_ALLOW_SENSITIVE_BUILTIN_METADATA
3823   Вызывает SetMetadataInternal(TEXT("Commandline"), *CommandlineStr, false)
3824   Вызывает SetMetadataInternal(TEXT("LoginID"), *FPlatformMisc::GetLoginId())
3825   Объявляет — FString DeviceTag = FPlatformMisc::GetDeviceTag();
3826   Если (!DeviceTag.IsEmpty())
3828     Вызывает SetMetadataInternal(TEXT("DeviceTag"), *DeviceTag)
3832   Объявляет — FString DeviceID = FPlatformMisc::GetDeviceId();
3833   Если (!DeviceID.IsEmpty())
3835     Вызывает SetMetadataInternal(TEXT("DeviceID"), *DeviceID)
```

<a id="sym-1201298"></a>

## FCsvProfiler::FCsvProfiler::__anoncccb237f0402

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3815 · function

```
FCsvProfiler::FCsvProfiler::__anoncccb237f0402(uint32 ResX, uint32 ResY)
```

Лямбда AST · строки 3815–3818

```
3814 Захват лямбды — []
3816 Вызывает SetMetadata(TEXT("SystemResolution.ResX"), *LexToString(ResX))
3817 Вызывает SetMetadata(TEXT("SystemResolution.ResY"), *LexToString(ResY))
```

<a id="sym-1201299"></a>

## FCsvProfiler::~FCsvProfiler

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3840 · function

```
FCsvProfiler::~FCsvProfiler()
```

AST · строки 3840–3867

```
3842 Записывает в GCsvProfilerIsCapturing значение false
3843 Вызывает IsShuttingDown.Increment()
3844 Если (ProcessingThread)
3846   Операция — delete ProcessingThread
3847   Записывает в ProcessingThread значение nullptr
3850 Если (FileWriteBlockingEvent)
3852   Вызывает FPlatformProcess::ReturnSynchEventToPool(FileWriteBlockingEvent)
3853   Записывает в FileWriteBlockingEvent значение nullptr
3856 Если (GStartOnEvent)
3858   Операция — delete GStartOnEvent
3859   Записывает в GStartOnEvent значение nullptr
3862 Если (GStopOnEvent)
3864   Операция — delete GStopOnEvent
3865   Записывает в GStopOnEvent значение nullptr
```

<a id="sym-1201300"></a>

## FCsvProfiler::BeginFrame

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3870 · function

```
void FCsvProfiler::BeginFrame()
```

AST · строки 3870–3928

```
3872 Вызывает LLM_SCOPE(ELLMTag::CsvProfiler)
3873 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCsvProfiler_BeginFrame)
3874 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(CsvProfiler)
3876 Вызывает check(IsInGameThread())
3879 Записывает в GCsvThreadLocalWaitsEnabled значение GCsvTrackWaitsOnGameThread
3881 Если (bInsertEndFrameAtFrameStart)
3883   Записывает в bInsertEndFrameAtFrameStart значение false
3884   Вызывает EndFrame()
3887 Если (!GCsvProfilerIsWritingFile)
3890   Объявляет — FCsvCaptureCommand CurrentCommand;
3891   Если (CommandQueue.Peek(CurrentCommand) && CurrentCommand.CommandType == ECsvCommandType::Start)
3893     Вызывает CommandQueue.Dequeue(CurrentCommand)
3894     Вызывает BeginCaptureInternal(CurrentCommand)
3897   Если (GCsvProfilerIsCapturing)
3899     Вызывает GFrameBoundaries.AddBeginFrameTimestamp(ECsvTimeline::Gamethread)
3901     Если (CaptureFrameNumber == 0)
3903       Вызывает OnCSVProfileFirstFrameDelegate.Broadcast()
3906     Если (!bNamedEventsWasEnabled && (GCycleStatsShouldEmitNamedEvents > 0))
3908       Записывает в bNamedEventsWasEnabled значение true
3909       Ветка препроцессора — #if !UE_SERVER
3914         Вызывает SetMetadataInternal(TEXT("NamedEvents"), TEXT("1"))
3920 Ветка препроцессора — #if CSV_PROFILER_ALLOW_DEBUG_FEATURES
3921   Если (GCsvTestingGT)
3923     Вызывает CSVTest()
3926   Вызывает GCsvABTest.BeginFrameUpdate(CaptureFrameNumber, GCsvProfilerIsCapturing)
```

<a id="sym-1201301"></a>

## FCsvProfiler::BeginCaptureInternal

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 3931 · function

```
void FCsvProfiler::BeginCaptureInternal(const FCsvCaptureCommand & CurrentCommand)
```

AST · строки 3931–4116

```
3933 Если (GCsvProfilerIsCapturing)
3935   Вызывает UE_LOGF(LogCsvProfiler, Warning, "Capture start requested, but a capture was already running")
3936   Завершает вызов без значения
3939 Вызывает UE_LOGF(LogCsvProfiler, Display, "Capture Starting")
3940 Если (GConfig)
3943   Вызывает FCsvCategoryData::Get()->UpdateCategoriesFromConfig()
3947 Вызывает OnCSVProfileStartDelegate.Broadcast()
3950 Объявляет — int32 BufferSize = FMath::Max(CVarCsvWriteBufferSize.GetValueOnAnyThread(), 0);
3951 Объявляет — bool bContinuousWrites = IsContinuousWriteEnabled(true);
3954 Объявляет — bool bCompressOutput;
3955 Выбор ветви — switch (CVarCsvCompressionMode.GetValueOnGameThread())
3957   Ветка 0
3958     Записывает в bCompressOutput значение false
3959     Выходит из ближайшего цикла или switch — break;
3961   Ветка 1
3962     Записывает в bCompressOutput значение (BufferSize > 0)
3963     Выходит из ближайшего цикла или switch — break;
3965   Ветка default
3966     Записывает в bCompressOutput значение EnumHasAnyFlags(CurrentCommand.Flags, ECsvProfilerFlags::CompressOutput) && (BufferSize > 0)
3967     Выходит из ближайшего цикла или switch — break;
3970 Объявляет — const TCHAR* CsvExtension = bCompressOutput ? TEXT(".csv.gz") : TEXT(".csv");
3973 Объявляет — FString DestinationFolder = CurrentCommand.DestinationFolder.IsEmpty() ? GetDefaultDirectory() : CurrentCommand.DestinationFolder + TEXT("/");
3974 Объявляет — FString Filename = CurrentCommand.Filename.IsEmpty() ? FString::Printf(TEXT("Profile(%s)"), *FDateTime::Now().ToString(TEXT("%Y%m%d_%H%M%S"))) : CurrentCommand.Filename;
3975 Записывает в Filename значение FPaths::SetExtension(Filename, CsvExtension)
3976 Записывает в OutputFilename значение DestinationFolder + Filename
3978 Объявляет — TSharedPtr<FArchive> OutputFile = MakeShareable(IFileManager::Get().CreateFileWriter(*OutputFilename));
3979 Если (!OutputFile)
3981   Вызывает UE_LOGF(LogCsvProfiler, Error, "Failed to create CSV file \"%ls\". Capture will not start.", *OutputFilename)
3982   Завершает вызов без значения
3986 Объявляет — int64 NumFramesToBuffer = CVarCsvStreamFramesToBuffer.GetValueOnAnyThread();
3987 Записывает в CsvWriter значение new FCsvStreamWriter(OutputFile.ToSharedRef(), bContinuousWrites, BufferSize, NumFramesToBuffer, bCompressOutput, RenderThreadId, RHIThreadId, CVarCsvAggregateTaskWorkerStats.GetValueOnAnyThread())
3989 Записывает в NumFramesToCapture значение CurrentCommand.Value
3990 Записывает в GCsvRepeatFrameCount значение NumFramesToCapture
3991 Записывает в CaptureFrameNumber значение 0
3992 Записывает в CaptureFrameNumberRT значение 0
3994 Если (EnumHasAnyFlags(CurrentCommand.Flags, ECsvProfilerFlags::BootCapture))
3998   Вызывает check(GFrameNumber==1)
3999   Вызывает UE_LOGF(LogCsvProfiler, Log, "Doing a boot time capture. Start time offset %.2f", FPlatformTime::Seconds()-GStartTime)
4000   Записывает в CaptureStartTime значение GStartTime
4003   Записывает в GCaptureStartTimestamp значение FPlatformTime::SecondsToCycles64(CaptureStartTime - FPlatformTime::GetSecondsTimeOffset())
4007   Вызывает GFrameBoundaries.AddBeginFrameTimestamp(ECsvTimeline::Renderthread, false)
4008   Записывает в bInsertEndFrameAtFrameStart значение true
4010 Иначе
4015   Записывает в CaptureStartTime значение FPlatformTime::Seconds()
4016   Записывает в GCaptureStartTimestamp значение FPlatformTime::Cycles64()
4019 Записывает в LastEndFrameTimestamp значение GCaptureStartTimestamp
4021 Записывает в CurrentFlags значение CurrentCommand.Flags
4023 Если (GCsvUseProcessingThread && ProcessingThread == nullptr)
4026   Записывает в ProcessingThread значение new FCsvProfilerProcessingThread(*this)
4027   Если (ProcessingThread->IsValid() == false)
4029     Вызывает UE_LOGF(LogCsvProfiler, Error, "CSV Processing Thread could not be created due to being in a single-thread environment ")
4030     Операция — delete ProcessingThread
4031     Записывает в ProcessingThread значение nullptr
4032     Записывает в GCsvUseProcessingThread значение false
4037 Записывает в CsvGUID значение FGuid::NewGuid()
4038 Объявляет — FString CsvIdString = CsvGUID.ToString();
4039 Вызывает SetMetadataInternal(TEXT("CsvID"), *CsvIdString)
4040 Вызывает UE_LOGF(LogCsvProfiler, Display, "Capture started. CSV ID: %ls", *CsvIdString)
4042 Объявляет — int32 TargetFPS = FPlatformMisc::GetMaxRefreshRate();
4043 Объявляет — static IConsoleVariable* CsvTargetFrameRateCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("csv.TargetFrameRateOverride"));
4044 Объявляет — static IConsoleVariable* MaxFPSCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("t.MaxFPS"));
4045 Объявляет — static IConsoleVariable* SyncIntervalCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("rhi.SyncInterval"));
4046 Объявляет — int32 CmdLineTargetFPS = TargetFPS;
4047 Если (CsvTargetFrameRateCVar && CsvTargetFrameRateCVar->GetInt() > 0)
4049   Записывает в TargetFPS значение CsvTargetFrameRateCVar->GetInt()
4051 Иначе
4051   Если (FParse::Value(FCommandLine::Get(), TEXT("csv.TargetFrameRateOverride"), CmdLineTargetFPS))
4053     Записывает в TargetFPS значение CmdLineTargetFPS
4055   Иначе
4058     Если (MaxFPSCVar && MaxFPSCVar->GetInt() > 0)
4060       Записывает в TargetFPS значение MaxFPSCVar->GetInt()
4062     Если (SyncIntervalCVar && SyncIntervalCVar->GetInt() > 0)
4064       Записывает в TargetFPS значение FMath::Min(TargetFPS, FPlatformMisc::GetMaxRefreshRate() / SyncIntervalCVar->GetInt())
4070 Если (GCsvEventExecCmds)
4072   Перебор — for (FEventExecCmds& EventPair : *GCsvEventExecCmds)
4074     Вызывает FPlatformAtomics::AtomicStore(&EventPair.bIsActive, (int32)0)
4078 Вызывает SetMetadataInternal(TEXT("TargetFramerate"), *FString::FromInt(TargetFPS))
4079 Вызывает SetMetadataInternal(TEXT("StartTimestamp"), *FString::Printf(TEXT("%lld"), FDateTime::UtcNow().ToUnixTimestamp()))
4080 Вызывает SetMetadataInternal(TEXT("NamedEvents"), (GCycleStatsShouldEmitNamedEvents > 0) ? TEXT("1") : TEXT("0"))
4081 Вызывает SetMetadataInternal(TEXT("HasGtStalls"), TEXT("0"))
4083 Объявляет — static IConsoleVariable* VSyncCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.VSync"));
4084 Если (VSyncCVar)
4086   Вызывает SetMetadataInternal(TEXT("VSyncEnabled"), *FString::FromInt(VSyncCVar->GetInt()))
4089 Если (FPlatformMemory::GetProgramSize() > 0)
4092   Вызывает SetMetadataInternal(TEXT("ProgramSizeMB"), *FString::SanitizeFloat((float)FPlatformMemory::GetProgramSize() / 1024.0f / 1024.0f))
4095 Объявляет — const EDeviceThermalState ThermalState = FPlatformMisc::GetDeviceThermalState();
4096 Если (ThermalState != EDeviceThermalState::Unsupported)
4098   Вызывает SetNonPersistentMetadata(TEXT("ThermalState_Start"), *FString::FromInt((int32)ThermalState))
4101 Записывает в bNamedEventsWasEnabled значение (GCycleStatsShouldEmitNamedEvents > 0)
4103 Записывает в GCsvStatCounts значение !!CVarCsvStatCounts.GetValueOnGameThread()
4106 Вызывает check(FCsvProfilerThreadData::IsTlsSlotInitialized())
4107 Вызывает TRACE_CSV_PROFILER_BEGIN_CAPTURE(*Filename, RenderThreadId, RHIThreadId, GDefaultWaitStatName.StatName, GCsvStatCounts)
4108 Записывает в GCsvProfilerIsCapturing значение true
4111 Если (CVarCsvBenchmark.GetValueOnGameThread() || FParse::Param(FCommandLine::Get(), TEXT("csvBench")))
4114   Вызывает GCsvBenchmark.Run(CVarCsvBenchmarkIterationCount.GetValueOnGameThread())
```

<a id="sym-1201302"></a>

## FCsvProfiler::EndFrame

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4119 · function

```
void FCsvProfiler::EndFrame()
```

AST · строки 4119–4221

```
4121 Вызывает LLM_SCOPE(ELLMTag::CsvProfiler)
4123 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(CsvProfiler)
4125 Вызывает check(IsInGameThread())
4126 Если (GCsvProfilerIsCapturing)
4128   Если (ProcessingThread)
4130     Объявляет — FProcessingThreadStats ProcessingThreadStats = ProcessingThread->GetStats();
4131     Объявляет — double ElapsedSinceLastUpdate = FPlatformTime::Seconds()-ProcessingThreadStats.LastUpdateStartTime;
4133     Если (ProcessingThreadStats.ProcessingStats.MemoryUseBytes>0)
4135       Вызывает CSV_CUSTOM_STAT(CsvProfiler, MemUsedLastUpdateMB, (float)ProcessingThreadStats.ProcessingStats.MemoryUseBytes / 1024.0f / 1024.0f, ECsvCustomStatOp::Set)
4137     Вызывает CSV_CUSTOM_STAT(CsvProfiler, UpdateLatencyMs, (float)ElapsedSinceLastUpdate*1000.0f, ECsvCustomStatOp::Set)
4140     Если ( ProcessingThread->StallGameThreadIfNeeded() )
4142       Вызывает CSV_METADATA(TEXT("HasGtStalls"), TEXT("1"))
4146   Вызывает OnCSVProfileEndFrameDelegate.Broadcast()
4148   Вызывает GCsvPersistentCustomStats.RecordStats()
4150   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCsvProfiler_EndFrame_Capturing)
4151   Если (NumFramesToCapture >= 0)
4153     Операция — NumFramesToCapture--
4154     Если (NumFramesToCapture == 0)
4156       Вызывает EndCapture()
4160   Объявляет — const uint64 CurrentTimeStamp = FPlatformTime::Cycles64();
4163   Если (EnumHasAnyFlags(CurrentFlags, ECsvProfilerFlags::BootCapture) || CVarCsvUseLegacyFrameTime->GetBool())
4166     Объявляет — uint64 ElapsedCycles = CurrentTimeStamp - LastEndFrameTimestamp;
4167     Объявляет — double ElapsedMs = FPlatformTime::ToMilliseconds64(ElapsedCycles);
4168     Вызывает CSV_CUSTOM_STAT_MINIMAL_GLOBAL(FrameTime, ElapsedMs, ECsvCustomStatOp::Set)
4171   Объявляет — FPlatformMemoryStats MemoryStats = PlatformMemoryHelpers::GetFrameMemoryStats();
4173   Объявляет — float PhysicalMBFree = float(MemoryStats.AvailablePhysical) / (1024.0f * 1024.0f);
4174   Объявляет — float UsedExtendedMB = 0;
4175   Объявляет — float PhysicalMBUsed = float(MemoryStats.UsedPhysical) / (1024.0f * 1024.0f);
4176   Объявляет — float VirtualMBUsed = float(MemoryStats.UsedVirtual) / (1024.0f * 1024.0f);
4179   Объявляет — float TotalSystemMB = PhysicalMBFree + PhysicalMBUsed;
4180   Ветка препроцессора — #if !UE_BUILD_SHIPPING
4182     Обновляет PhysicalMBFree операцией -= с float(FPlatformMemory::GetExtraDevelopmentMemorySize() / 1024ull / 1024ull)
4183     Записывает в UsedExtendedMB значение PhysicalMBFree < 0.0f ? -PhysicalMBFree : 0
4185     Обновляет TotalSystemMB операцией -= с float(FPlatformMemory::GetExtraDevelopmentMemorySize() / 1024ull / 1024ull)
4188   Вызывает CSV_CUSTOM_STAT_MINIMAL_GLOBAL(MemoryFreeMB, PhysicalMBFree, ECsvCustomStatOp::Set)
4189   Вызывает CSV_CUSTOM_STAT_MINIMAL_GLOBAL(PhysicalUsedMB, PhysicalMBUsed, ECsvCustomStatOp::Set)
4190   Вызывает CSV_CUSTOM_STAT_MINIMAL_GLOBAL(VirtualUsedMB, VirtualMBUsed, ECsvCustomStatOp::Set)
4191   Вызывает CSV_CUSTOM_STAT_MINIMAL_GLOBAL(ExtendedUsedMB, UsedExtendedMB, ECsvCustomStatOp::Set)
4192   Вызывает CSV_CUSTOM_STAT_MINIMAL_GLOBAL(SystemMaxMB, TotalSystemMB, ECsvCustomStatOp::Set)
4194   Вызывает MemoryStats.SetEndFrameCsvStats()
4197   Если (ProcessingThread == nullptr)
4199     Вызывает ProcessStatData()
4204   Записывает в LastEndFrameTimestamp значение CurrentTimeStamp
4205   Операция — CaptureFrameNumber++
4209 Объявляет — FCsvCaptureCommand CurrentCommand;
4210 Если (CommandQueue.Peek(CurrentCommand) && CurrentCommand.CommandType == ECsvCommandType::Stop)
4212   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCsvProfiler_EndFrame_Stop)
4213   Если ( TryEndCaptureInternal(CurrentCommand) )
4216     Вызывает CommandQueue.Dequeue(CurrentCommand)
4220 Операция — GCsvProfilerFrameNumber++
```

<a id="sym-1201303"></a>

## FCsvProfiler::TryEndCaptureInternal

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4223 · function

```
bool FCsvProfiler::TryEndCaptureInternal(const FCsvCaptureCommand & CurrentCommand)
```

AST · строки 4223–4315

```
4225 Если (GCsvProfilerIsCapturing || GCsvProfilerIsWritingFile)
4228   Если (CurrentCommand.FrameRequested == GCsvProfilerFrameNumber)
4230     Записывает в CaptureEndFrameCount значение CaptureFrameNumber
4231     Возвращает false
4234   Вызывает UE_LOGF(LogCsvProfiler, Display, "Capture Stop requested")
4237   Вызывает OnCSVProfileEndDelegate.Broadcast()
4240   Записывает в GCsvProfilerIsWritingFile значение true
4241   Записывает в GCsvProfilerIsCapturing значение false
4243   Вызывает TRACE_CSV_PROFILER_END_CAPTURE()
4245   Если (!ProcessingThread)
4248     Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
4249     Объявляет — FDisableHitchDetectorScope SuspendGameThreadHitch;
4252     Вызывает FinalizeCsvFile()
4254   Иначе
4256     Если (CVarCsvBlockOnCaptureEnd.GetValueOnGameThread() == 1)
4259       Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
4260       Объявляет — FDisableHitchDetectorScope SuspendGameThreadHitch;
4263       Вызывает FileWriteBlockingEvent->Wait()
4266     Возвращает false
4271 Вызывает check(!GCsvProfilerIsCapturing && !GCsvProfilerIsWritingFile)
4274 Если (CurrentCommand.Completion)
4276   Вызывает CurrentCommand.Completion->SetValue(OutputFilename)
4277   Операция — delete CurrentCommand.Completion
4280 Вызывает FileWriteBlockingEvent->Reset()
4283 Объявляет — bool bCaptureEnded = true;
4284 Если (OutputFilename.IsEmpty())
4286   Вызывает UE_LOGF(LogCsvProfiler, Warning, "Capture Stop requested, but no capture was running!")
4288 Иначе
4290   Вызывает OutputFilename.Reset()
4293   Если (GCsvRepeatCount != 0 && GCsvRepeatFrameCount > 0)
4295     Если (GCsvRepeatCount > 0)
4297       Операция — GCsvRepeatCount--
4299     Если (GCsvRepeatCount != 0)
4301       Записывает в bCaptureEnded значение false
4304       Вызывает BeginCapture(GCsvRepeatFrameCount)
4309 Если (bCaptureEnded && (GCsvExitOnCompletion || FParse::Param(FCommandLine::Get(), TEXT("ExitAfterCsvProfiling"))))
4311   Объявляет — bool bForceExit = !!CVarCsvForceExit.GetValueOnGameThread();
4312   Вызывает FPlatformMisc::RequestExit(bForceExit, TEXT("CsvProfiler.ExitAfterCsvProfiling"))
4314 Возвращает true
```

<a id="sym-1201304"></a>

## FCsvProfiler::OnEndFramePostFork

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4317 · function

```
void FCsvProfiler::OnEndFramePostFork()
```

AST · строки 4317–4324

```
4320 Записывает в GCsvUseProcessingThread значение FForkProcessHelper::IsForkedMultithreadInstance() && !FParse::Param(FCommandLine::Get(), TEXT("csvNoProcessingThread"))
4321 Записывает в GGameThreadIsCsvProcessingThread значение !GCsvUseProcessingThread
4323 Вызывает checkf(ProcessingThread == nullptr, TEXT("CSV profiling should not be started pre-fork"))
```

<a id="sym-1201305"></a>

## FCsvProfiler::BeginFrameRT

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4327 · function

```
void FCsvProfiler::BeginFrameRT()
```

AST · строки 4327–4349

```
4329 Вызывает LLM_SCOPE(ELLMTag::CsvProfiler)
4330 Записывает в RenderThreadId значение FPlatformTLS::GetCurrentThreadId()
4332 Вызывает check(IsInRenderingThread())
4333 Если (GCsvProfilerIsCapturing)
4336   Вызывает GFrameBoundaries.AddBeginFrameTimestamp(ECsvTimeline::Renderthread)
4338 Записывает в GCsvProfilerIsCapturingRT значение GCsvProfilerIsCapturing
4340 Ветка препроцессора — #if CSV_PROFILER_ALLOW_DEBUG_FEATURES
4341   Если (GCsvTestingRT)
4343     Вызывает CSVTest()
4348 Записывает в GCsvThreadLocalWaitsEnabled значение GCsvTrackWaitsOnRenderThread
```

<a id="sym-1201306"></a>

## FCsvProfiler::EndFrameRT

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4351 · function

```
void FCsvProfiler::EndFrameRT()
```

AST · строки 4351–4359

```
4353 Вызывает LLM_SCOPE(ELLMTag::CsvProfiler)
4354 Вызывает check(IsInRenderingThread())
4355 Если (GCsvProfilerIsCapturing)
4357   Операция — CaptureFrameNumberRT++
```

<a id="sym-1201307"></a>

## FCsvProfiler::BeginFrameEOP

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4361 · function

```
void FCsvProfiler::BeginFrameEOP()
```

AST · строки 4361–4367

```
4363 Если (GCsvProfilerIsCapturing)
4365   Вызывает GFrameBoundaries.AddBeginFrameTimestamp(ECsvTimeline::EndOfPipe)
```

<a id="sym-1201308"></a>

## FCsvProfiler::UpdateFrameTime

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4369 · function

```
void FCsvProfiler::UpdateFrameTime()
```

AST · строки 4369–4392

```
4372 Если (!EnumHasAnyFlags(CurrentFlags, ECsvProfilerFlags::BootCapture) && !CVarCsvUseLegacyFrameTime->GetBool())
4383   Объявляет — static double LastTimestamp = 0.0;
4384   Объявляет — const double CurrentTimestamp = FPlatformTime::Seconds();
4385   Если (LastTimestamp > 0.0)
4387     Объявляет — double FrameTimeMs = (CurrentTimestamp - LastTimestamp) * 1000.0;
4388     Вызывает CSV_CUSTOM_STAT_MINIMAL_GLOBAL(FrameTime, FrameTimeMs, ECsvCustomStatOp::Set)
4390   Записывает в LastTimestamp значение CurrentTimestamp
```

<a id="sym-1201309"></a>

## FCsvProfiler::BeginCapture

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4394 · function

```
void FCsvProfiler::BeginCapture(int InNumFramesToCapture,const FString & InDestinationFolder,const FString & InFilename,ECsvProfilerFlags InFlags)
```

AST · строки 4394–4422

```
4399 Вызывает LLM_SCOPE(ELLMTag::CsvProfiler)
4400 Вызывает check(IsInGameThread())
4403 Объявляет — FCsvCaptureCommand CurrentCommand;
4404 Если (CommandQueue.Peek(CurrentCommand) && CurrentCommand.CommandType == ECsvCommandType::Start)
4406   Вызывает UE_LOGF(LogCsvProfiler, Warning, "BeginCapture() called, but there is already a pending start command. Ignoring!")
4407   Завершает вызов без значения
4411 Вызывает FCsvProfilerThreadData::InitTls()
4414 Если (!FCsvProfilerThreadData::IsTlsSlotInitialized())
4416   Вызывает UE_LOGF(LogCsvProfiler, Error, "Failed to allocate TLS! Not starting the CSV capture")
4418 Иначе
4420   Вызывает CommandQueue.Enqueue(FCsvCaptureCommand(ECsvCommandType::Start, GCsvProfilerFrameNumber, InNumFramesToCapture, InDestinationFolder, InFilename, InFlags))
```

<a id="sym-1201310"></a>

## FCsvProfiler::EndCapture

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4424 · function

```
TSharedFuture<FString> FCsvProfiler::EndCapture(FGraphEventRef EventToSignal)
```

AST · строки 4424–4505

```
4426 Если (AutoRTFM::IsClosed())
4429   Вызывает ensure(!EventToSignal.IsValid())
4434   Вызывает AutoRTFM::OnCommit([this] { EndCapture(); })
4441   Возвращает {}
4444 Вызывает LLM_SCOPE(ELLMTag::CsvProfiler)
4445 Вызывает check(IsInGameThread())
4447 Если (!IsCapturing())
4449   Вызывает UE_LOGF(LogCsvProfiler, Warning, "EndCapture() called, but no capture was in progress. Ignoring!")
4450   Возвращает {}
4454 Объявляет — FCsvCaptureCommand CurrentCommand;
4455 Если (CommandQueue.Peek(CurrentCommand) && CurrentCommand.CommandType == ECsvCommandType::Stop)
4457   Вызывает UE_LOGF(LogCsvProfiler, Warning, "EndCapture() called, but there is already a pending stop command. Ignoring!")
4458   Возвращает CurrentCommand.Future
4461 Если (CommandQueue.Peek(CurrentCommand) && CurrentCommand.CommandType == ECsvCommandType::Start)
4463   Вызывает UE_LOGF(LogCsvProfiler, Warning, "EndCapture() called, but there is already a pending start command!")
4467 Вызывает OnCSVProfileEndRequestedDelegate.Broadcast()
4469 Объявляет — const EDeviceThermalState ThermalState = FPlatformMisc::GetDeviceThermalState();
4470 Если (ThermalState != EDeviceThermalState::Unsupported)
4472   Вызывает SetNonPersistentMetadata(TEXT("ThermalState_End"), *FString::FromInt((int32)ThermalState))
4475 Вызывает SetNonPersistentMetadata(TEXT("EndTimestamp"), *FString::Printf(TEXT("%lld"), FDateTime::UtcNow().ToUnixTimestamp()))
4476 Вызывает SetNonPersistentMetadata(TEXT("CaptureDuration"), *FString::SanitizeFloat(FPlatformTime::Seconds()-CaptureStartTime))
4478 Объявляет — bool bHasReachedMaxFileBytes = CsvWriter == nullptr ? false : CsvWriter->HasReachedMaxFileBytes();
4479 Вызывает SetNonPersistentMetadata(TEXT("CsvMaxFileBytesReached"), bHasReachedMaxFileBytes ? TEXT("1") : TEXT("0"))
4481 Объявляет — TPromise<FString>* Completion = new TPromise<FString>([EventToSignal]() { if (EventToSignal) { EventToSignal->DispatchSubsequents(); } });
4490 Объявляет — TMap<FString, FString> CopyMetadataMap;
4492 Объявляет — UE::TScopeLock Lock(MetadataCS);
4493 Записывает в CopyMetadataMap значение MetadataMap
4495 Вызывает CopyMetadataMap.Append(MoveTemp(NonPersistentMetadataMap))
4497 Записывает в NonPersistentMetadataMap значение TMap<FString, FString>()
4499 Вызывает MetadataQueue.Enqueue(MoveTemp(CopyMetadataMap))
4501 Объявляет — TSharedFuture<FString> Future = Completion->GetFuture().Share();
4502 Вызывает CommandQueue.Enqueue(FCsvCaptureCommand(ECsvCommandType::Stop, GCsvProfilerFrameNumber, Completion, Future))
4504 Возвращает Future
```

<a id="sym-1201311"></a>

## FCsvProfiler::EndCapture::__anoncccb237f0502

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4435 · function

```
FCsvProfiler::EndCapture::__anoncccb237f0502
```

Лямбда AST · строки 4435–4437

```
4434 Захват лямбды — [this]
4436 Вызывает EndCapture()
```

<a id="sym-1201312"></a>

## FCsvProfiler::EndCapture::__anoncccb237f0602

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4482 · function

```
FCsvProfiler::EndCapture::__anoncccb237f0602()
```

Лямбда AST · строки 4482–4487

```
4481 Захват лямбды — [EventToSignal]
4483 Если (EventToSignal)
4485   Вызывает EventToSignal->DispatchSubsequents()
```

<a id="sym-1201313"></a>

## FCsvProfiler::FinalizeCsvFile

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4507 · function

```
void FCsvProfiler::FinalizeCsvFile()
```

AST · строки 4507–4543

```
4509 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCsvProfiler_FinalizeCsvFile)
4510 Вызывает check(IsInCsvProcessingThread())
4512 Вызывает UE_LOGF(LogCsvProfiler, Display, "Capture Ending")
4514 Объявляет — double FinalizeStartTime = FPlatformTime::Seconds();
4517 Вызывает ProcessStatData()
4519 Объявляет — uint64 MemoryBytesAtEndOfCapture = CsvWriter->GetAllocatedSize();
4522 Объявляет — TMap<FString, FString> CurrentMetadata;
4523 Вызывает MetadataQueue.Dequeue(CurrentMetadata)
4525 Вызывает CsvWriter->Finalize(CurrentMetadata)
4527 Операция — delete CsvWriter
4528 Записывает в CsvWriter значение nullptr
4531 Вызывает GFrameBoundaries.Clear()
4533 Вызывает UE_LOGF(LogCsvProfiler, Display, "Capture Ended. Writing CSV to file : %ls", *OutputFilename)
4534 Вызывает UE_LOGF(LogCsvProfiler, Display, "  Frames : %d", CaptureEndFrameCount)
4535 Вызывает UE_LOGF(LogCsvProfiler, Display, "  Peak memory usage  : %.2fMB", float(MemoryBytesAtEndOfCapture) / (1024.0f * 1024.0f))
4537 Вызывает OnCSVProfileFinished().Broadcast(OutputFilename)
4539 Объявляет — float FinalizeDuration = float(FPlatformTime::Seconds() - FinalizeStartTime);
4540 Вызывает UE_LOGF(LogCsvProfiler, Display, "  CSV finalize time : %.3f seconds", FinalizeDuration)
4542 Записывает в GCsvProfilerIsWritingFile значение false
```

<a id="sym-1201314"></a>

## FCsvProfiler::SetDeviceProfileName

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4545 · function

```
void FCsvProfiler::SetDeviceProfileName(FString InDeviceProfileName)
```

AST · строки 4545–4548

```
4547 Вызывает CSV_METADATA(TEXT("DeviceProfile"), *InDeviceProfileName)
```

<a id="sym-1201315"></a>

## FCsvProfiler::BeginStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4551 · function

```
void FCsvProfiler::BeginStat(const char * StatName,uint32 CategoryIndex,const char * NamedEventName)
```

AST · строки 4551–4565

```
4553 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
4554   Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CategoryIndex])
4556     Ветка препроцессора — #if CSV_PROFILER_SUPPORT_NAMED_EVENTS
4557       Если (UNLIKELY(GCsvProfilerNamedEventsTiming))
4559         Вызывает CsvBeginNamedEvent(FColor(255, 128, 255), NamedEventName ? NamedEventName : StatName)
4562     Вызывает FCsvProfilerThreadData::Get().AddTimestampBegin(StatName, CategoryIndex)
```

<a id="sym-1201316"></a>

## FCsvProfiler::BeginStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4567 · function

```
void FCsvProfiler::BeginStat(const FName & StatName,uint32 CategoryIndex)
```

AST · строки 4567–4582

```
4569 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
4570   Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CategoryIndex])
4572     Вызывает ValidateFName(StatName)
4573     Ветка препроцессора — #if CSV_PROFILER_SUPPORT_NAMED_EVENTS
4574       Если (UNLIKELY(GCsvProfilerNamedEventsTiming))
4576         Вызывает CsvBeginNamedEvent(FColor(255, 128, 255), StatName)
4579     Вызывает FCsvProfilerThreadData::Get().AddTimestampBegin(StatName, CategoryIndex)
```

<a id="sym-1201317"></a>

## FCsvProfiler::EndStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4584 · function

```
void FCsvProfiler::EndStat(const char * StatName,uint32 CategoryIndex)
```

AST · строки 4584–4598

```
4586 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
4587   Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CategoryIndex])
4589     Вызывает FCsvProfilerThreadData::Get().AddTimestampEnd(StatName, CategoryIndex)
4590     Ветка препроцессора — #if CSV_PROFILER_SUPPORT_NAMED_EVENTS
4591       Если (UNLIKELY(GCsvProfilerNamedEventsTiming))
4593         Вызывает CsvEndNamedEvent()
```

<a id="sym-1201318"></a>

## FCsvProfiler::EndStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4600 · function

```
void FCsvProfiler::EndStat(const FName & StatName,uint32 CategoryIndex)
```

AST · строки 4600–4615

```
4602 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
4603   Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CategoryIndex])
4605     Вызывает ValidateFName(StatName)
4606     Вызывает FCsvProfilerThreadData::Get().AddTimestampEnd(StatName, CategoryIndex)
4607     Ветка препроцессора — #if CSV_PROFILER_SUPPORT_NAMED_EVENTS
4608       Если (UNLIKELY(GCsvProfilerNamedEventsTiming))
4610         Вызывает CsvEndNamedEvent()
```

<a id="sym-1201319"></a>

## FCsvProfiler::BeginExclusiveStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4617 · function

```
void FCsvProfiler::BeginExclusiveStat(const char * StatName,const char * NamedEventName)
```

AST · строки 4617–4631

```
4619 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
4620   Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CSV_CATEGORY_INDEX(Exclusive)])
4622     Ветка препроцессора — #if CSV_PROFILER_SUPPORT_NAMED_EVENTS
4623       Если (UNLIKELY(GCsvProfilerNamedEventsExclusive))
4625         Вызывает CsvBeginNamedEvent(FColor(255, 128, 128), NamedEventName ? NamedEventName : StatName)
4628     Вызывает FCsvProfilerThreadData::Get().AddTimestampExclusiveBegin(StatName)
```

<a id="sym-1201320"></a>

## FCsvProfiler::EndExclusiveStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4633 · function

```
void FCsvProfiler::EndExclusiveStat(const char * StatName)
```

AST · строки 4633–4647

```
4635 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
4636   Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CSV_CATEGORY_INDEX(Exclusive)])
4638     Вызывает FCsvProfilerThreadData::Get().AddTimestampExclusiveEnd(StatName)
4639     Ветка препроцессора — #if CSV_PROFILER_SUPPORT_NAMED_EVENTS
4640       Если (UNLIKELY(GCsvProfilerNamedEventsExclusive))
4642         Вызывает CsvEndNamedEvent()
```

<a id="sym-1201321"></a>

## FCsvProfiler::BeginSetWaitStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4650 · function

```
void FCsvProfiler::BeginSetWaitStat(const char * StatName,const char * FormattedStatName,const char * FormattedStatNameNonCP)
```

AST · строки 4650–4665

```
4652 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
4653   Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CSV_CATEGORY_INDEX(Exclusive)])
4655     Если (StatName == nullptr)
4657       Вызывает FCsvProfilerThreadData::Get().PushWaitStatName(GIgnoreWaitStatName)
4659     Иначе
4661       Вызывает FCsvProfilerThreadData::Get().PushWaitStatName(FCsvWaitStatName(StatName, FormattedStatName, FormattedStatNameNonCP))
```

<a id="sym-1201322"></a>

## FCsvProfiler::EndSetWaitStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4667 · function

```
void FCsvProfiler::EndSetWaitStat()
```

AST · строки 4667–4675

```
4669 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
4670   Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CSV_CATEGORY_INDEX(Exclusive)])
4672     Вызывает FCsvProfilerThreadData::Get().PopWaitStatName()
```

<a id="sym-1201323"></a>

## FCsvProfiler::BeginWait

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4677 · function

```
void FCsvProfiler::BeginWait()
```

AST · строки 4677–4712

```
4679 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
4680   Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CSV_CATEGORY_INDEX(Exclusive)])
4682     Объявляет — const FCsvWaitStatName& WaitStatName = FCsvProfilerThreadData::Get().GetWaitStatName();
4683     Если (WaitStatName != GIgnoreWaitStatName)
4685       Ветка препроцессора — #if CSV_PROFILER_SUPPORT_NAMED_EVENTS
4686         Если (UNLIKELY(GCsvProfilerNamedEventsExclusive))
4688           Если ( UE::Stats::FThreadIdleStats::Get().IsCriticalPath() )
4690             Вызывает CsvBeginNamedEvent(FColor(192, 96, 96), "CsvEventWait")
4692             Если (WaitStatName.FormattedStatName != nullptr)
4694               Вызывает CsvBeginNamedEvent(FColor(192, 96, 96), WaitStatName.FormattedStatName)
4697           Иначе
4699             Вызывает CsvBeginNamedEvent(FColor(255, 128, 128), "CsvEventWait (Non-CP)")
4701             Если (WaitStatName.FormattedStatNameNonCP != nullptr)
4703               Вызывает CsvBeginNamedEvent(FColor(255, 128, 128), WaitStatName.FormattedStatNameNonCP)
4708       Вызывает FCsvProfilerThreadData::Get().AddTimestampExclusiveBegin(WaitStatName.StatName)
```

<a id="sym-1201324"></a>

## FCsvProfiler::EndWait

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4714 · function

```
void FCsvProfiler::EndWait()
```

AST · строки 4714–4737

```
4716 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
4717   Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CSV_CATEGORY_INDEX(Exclusive)])
4719     Объявляет — const FCsvWaitStatName& WaitStatName = FCsvProfilerThreadData::Get().GetWaitStatName();
4720     Если (WaitStatName != GIgnoreWaitStatName)
4722       Вызывает FCsvProfilerThreadData::Get().AddTimestampExclusiveEnd(WaitStatName.StatName)
4723       Ветка препроцессора — #if CSV_PROFILER_SUPPORT_NAMED_EVENTS
4724         Если (UNLIKELY(GCsvProfilerNamedEventsExclusive))
4726           Вызывает CsvEndNamedEvent()
4728           Если (WaitStatName.FormattedStatName != nullptr || WaitStatName.FormattedStatNameNonCP != nullptr)
4730             Вызывает CsvEndNamedEvent()
```

<a id="sym-1201325"></a>

## FCsvProfiler::GetDefaultDirectory

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4739 · function

```
FString FCsvProfiler::GetDefaultDirectory()
```

AST · строки 4739–4742

```
4741 Возвращает FPaths::ProfilingDir() + TEXT("CSV/")
```

<a id="sym-1201326"></a>

## FCsvProfiler::RecordEventfInternal

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4744 · function

```
void FCsvProfiler::RecordEventfInternal(int32 CategoryIndex,bool bLog,const TCHAR * Fmt,...)
```

AST с фрагментами · строки 4744–4776

```
4746 Объявляет — bool bIsCsvRecording = GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CategoryIndex];
4747 Если (bIsCsvRecording || GStartOnEvent)
4749   Вызывает LLM_SCOPE(ELLMTag::CsvProfiler)
4750   Объявляет — TCHAR Buffer[256];
4751   Вызывает GET_TYPED_VARARGS(TCHAR, Buffer, UE_ARRAY_COUNT(Buffer), UE_ARRAY_COUNT(Buffer) - 1, Fmt, Fmt)
4752   Записывает в Buffer[255] значение '\0'
4753   Объявляет — FString Str = Buffer;
4755   Если (bIsCsvRecording)
4757     Вызывает RecordEvent(CategoryIndex, Str, bLog)
4759     Ветка препроцессора — #if CSV_PROFILER_ALLOW_DEBUG_FEATURES
4760       Если (GStopOnEvent && GStopOnEvent->Equals(Str, ESearchCase::IgnoreCase))
4762         Вызывает FCsvProfiler::Get()->EndCapture()
4766   Ветка препроцессора — #if CSV_PROFILER_ALLOW_DEBUG_FEATURES
4767     Операция — else { if (GStartOnEvent && GStartOnEvent->Equals(Str, ESearchCase::IgnoreCase)) { FCsvProfiler::Get()->BeginCapture(FCsvProfiler::Get()->GetNumFrameToCaptureOnEvent()); } }
```

<a id="sym-1201327"></a>

## FCsvProfiler::RecordEvent

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4778 · function

```
void FCsvProfiler::RecordEvent(int32 CategoryIndex,const FString & EventText,bool bLog,bool bAllowDelegate)
```

AST · строки 4778–4819

```
4780 Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CategoryIndex])
4782   Вызывает LLM_SCOPE(ELLMTag::CsvProfiler)
4784   Вызывает FCsvProfilerThreadData::Get().AddEvent(EventText, CategoryIndex)
4787   Объявляет — FString CategoryName;
4788   Объявляет — FString FullEventText = EventText;
4789   Если (CategoryIndex != CSV_CATEGORY_INDEX_GLOBAL)
4791     Записывает в CategoryName значение FCsvCategoryData::Get()->GetCategoryNameByIndex(CategoryIndex)
4792     Если (bLog || GCsvEventExecCmds)
4794       Записывает в FullEventText значение FString::Printf(TEXT("%s/%s"), *CategoryName, *EventText)
4797   Если (bLog)
4799     Вызывает UE_LOGF(LogCsvProfiler, Display, "CSVEvent \"%ls\" [Frame %d]", *FullEventText, FCsvProfiler::Get()->GetCaptureFrameNumber())
4801   Ветка препроцессора — #if CSV_PROFILER_ALLOW_DEBUG_FEATURES
4802     Если (bAllowDelegate)
4804       Вызывает FCsvProfiler::Get()->OnCSVProfileEvent().Broadcast(CategoryName, EventText)
4806     Если (GCsvEventExecCmds)
4808       Объявляет — FStringView Match(FullEventText);
4809       Перебор — for (FEventExecCmds& EventWildcard : *GCsvEventExecCmds)
4811         Если (FWildcardString::IsMatchSubstring(*EventWildcard.EventWildcard, Match.begin(), Match.end(), ESearchCase::IgnoreCase))
4813           Вызывает FPlatformAtomics::AtomicStore(&EventWildcard.bIsActive, 1)
```

<a id="sym-1201328"></a>

## FCsvProfiler::RecordEventAtFrameStart

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4821 · function

```
void FCsvProfiler::RecordEventAtFrameStart(int32 CategoryIndex,const FString & EventText,bool bLog)
```

AST · строки 4821–4824

```
4823 Вызывает RecordEventAtTimestamp(CategoryIndex, EventText, FCsvProfiler::Get()->LastEndFrameTimestamp, bLog)
```

<a id="sym-1201329"></a>

## FCsvProfiler::BeginRegion

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4826 · function

```
void FCsvProfiler::BeginRegion(int32 CategoryIndex,const TCHAR * RegionName,const TCHAR * SubCategoryName)
```

AST · строки 4826–4832

```
4828 Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CategoryIndex])
4830   Вызывает RecordRegionEventInternal(CategoryIndex == CSV_CATEGORY_INDEX_GLOBAL ? nullptr : *FCsvCategoryData::Get()->GetCategoryNameByIndex(CategoryIndex), RegionName, SubCategoryName, true)
```

<a id="sym-1201330"></a>

## FCsvProfiler::EndRegion

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4834 · function

```
void FCsvProfiler::EndRegion(int32 CategoryIndex,const TCHAR * RegionName,const TCHAR * SubCategoryName)
```

AST · строки 4834–4840

```
4836 Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CategoryIndex])
4838   Вызывает RecordRegionEventInternal(CategoryIndex == CSV_CATEGORY_INDEX_GLOBAL ? nullptr : *FCsvCategoryData::Get()->GetCategoryNameByIndex(CategoryIndex), RegionName, SubCategoryName, false)
```

<a id="sym-1201331"></a>

## FCsvProfiler::RecordRegionEventInternal

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4842 · function

```
void FCsvProfiler::RecordRegionEventInternal(const TCHAR * CategoryName,const TCHAR * RegionName,const TCHAR * SubCategoryName,bool bBegin)
```

AST · строки 4842–4859

```
4844 Объявляет — const TCHAR* Suffix = bBegin ? TEXT("Begin") : TEXT("End");
4845 Объявляет — FString EventText;
4846 Если (CategoryName)
4848   Записывает в EventText значение SubCategoryName ? FString::Printf(TEXT("Region: %s/%s/%s - %s"), CategoryName, SubCategoryName, RegionName, Suffix) : FString::Printf(TEXT("Region: %s/%s - %s"), CategoryName, RegionName, Suffix)
4852 Иначе
4854   Записывает в EventText значение SubCategoryName ? FString::Printf(TEXT("Region: %s/%s - %s"), SubCategoryName, RegionName, Suffix) : FString::Printf(TEXT("Region: %s - %s"), RegionName, Suffix)
4858 Вызывает RecordEvent(CSV_CATEGORY_INDEX_GLOBAL, EventText, false, false)
```

<a id="sym-1201332"></a>

## FCsvProfiler::SetMetadata

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4862 · function

```
void FCsvProfiler::SetMetadata(const TCHAR * Key,const TCHAR * Value)
```

AST · строки 4862–4865

```
4864 Вызывает FCsvProfiler::Get()->SetMetadataInternal(Key, Value, true, EMetadataPersistenceType::Persistent)
```

<a id="sym-1201333"></a>

## FCsvProfiler::SetNonPersistentMetadata

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4867 · function

```
void FCsvProfiler::SetNonPersistentMetadata(const TCHAR * Key,const TCHAR * Value)
```

AST · строки 4867–4870

```
4869 Вызывает FCsvProfiler::Get()->SetMetadataInternal(Key, Value, true, EMetadataPersistenceType::NonPersistent)
```

<a id="sym-1201334"></a>

## FCsvProfiler::GetMetadataMapCopy

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4872 · function

```
TMap<FString,FString> FCsvProfiler::GetMetadataMapCopy()
```

AST · строки 4872–4879

```
4874 Вызывает LLM_SCOPE(ELLMTag::CsvProfiler)
4875 Объявляет — UE::TScopeLock Lock(MetadataCS);
4876 Объявляет — TMap<FString, FString> MetadataMapCopy = MetadataMap;
4877 Вызывает MetadataMapCopy.Append(NonPersistentMetadataMap)
4878 Возвращает MetadataMapCopy
```

<a id="sym-1201335"></a>

## FCsvProfiler::SetMetadataInternal

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4881 · function

```
void FCsvProfiler::SetMetadataInternal(const TCHAR * Key,const TCHAR * Value,bool bSanitize,EMetadataPersistenceType PersistenceType)
```

AST · строки 4881–4918

```
4885 Вызывает LLM_SCOPE(ELLMTag::CsvProfiler)
4886 Объявляет — FString KeyLower = FString(Key).ToLower();
4888 Объявляет — TMap<FString, FString>& CurrentMetadataMap = PersistenceType == EMetadataPersistenceType::Persistent ? MetadataMap : NonPersistentMetadataMap;
4889 Если (Value == nullptr)
4891   Объявляет — UE::TScopeLock Lock(MetadataCS);
4892   Если (CurrentMetadataMap.Contains(KeyLower))
4894     Вызывает UE_LOGF(LogCsvProfiler, Display, "Metadata unset : %ls", *KeyLower)
4895     Вызывает CurrentMetadataMap.Remove(KeyLower)
4898 Иначе
4900   Вызывает TRACE_CSV_PROFILER_METADATA(Key, Value)
4901   Объявляет — FString ValueStr = Value;
4902   Если (bSanitize)
4904     Вызывает check(!KeyLower.Contains(TEXT(",")))
4905     Если (ValueStr.ReplaceInline(TEXT(","), TEXT("&#44;")) > 0)
4907       Вызывает UE_LOGF(LogCsvProfiler, Warning, "Metadata value sanitized due to invalid characters: %ls=\"%ls\"", *KeyLower, Value)
4911   Объявляет — UE::TScopeLock Lock(MetadataCS);
4912   Если (!CurrentMetadataMap.Contains(KeyLower) || CurrentMetadataMap[KeyLower] != ValueStr)
4914     Вызывает UE_LOGF(LogCsvProfiler, Display, "Metadata set : %ls=\"%ls\"", *KeyLower, *ValueStr)
4916   Записывает в CurrentMetadataMap.FindOrAdd(KeyLower) значение ValueStr
```

<a id="sym-1201336"></a>

## FCsvProfiler::RecordEventAtTimestamp

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4920 · function

```
void FCsvProfiler::RecordEventAtTimestamp(int32 CategoryIndex,const FString & EventText,uint64 Cycles64,bool bLog)
```

AST · строки 4920–4937

```
4922 Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CategoryIndex])
4924   Вызывает LLM_SCOPE(ELLMTag::CsvProfiler)
4925   Если (bLog)
4927     Вызывает UE_LOGF(LogCsvProfiler, Display, "CSVEvent [Frame %d] : \"%ls\"", FCsvProfiler::Get()->GetCaptureFrameNumber(), *EventText)
4929   Вызывает FCsvProfilerThreadData::Get().AddEventWithTimestamp(EventText, CategoryIndex,Cycles64)
4931   Если (IsContinuousWriteEnabled(false))
4933     Вызывает UE_LOGF(LogCsvProfiler, Warning, "RecordEventAtTimestamp is not compatible with continuous CSV writing. " "Some events may be missing in the output file. Set 'csv.ContinuousWrites' " "to 0 to ensure events recorded with specific timestamps are captured correctly.")
```

<a id="sym-1201337"></a>

## FCsvProfiler::RecordCustomStatMinimal

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4939 · function

```
void FCsvProfiler::RecordCustomStatMinimal(const char * StatName,uint32 CategoryIndex,float Value,const ECsvCustomStatOp CustomStatOp)
```

AST · строки 4939–4945

```
4941 Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CategoryIndex])
4943   Вызывает FCsvProfilerThreadData::Get().AddCustomStat(StatName, CategoryIndex, Value, CustomStatOp)
```

<a id="sym-1201338"></a>

## FCsvProfiler::RecordCustomStatMinimal

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4947 · function

```
void FCsvProfiler::RecordCustomStatMinimal(const char * StatName,uint32 CategoryIndex,int32 Value,const ECsvCustomStatOp CustomStatOp)
```

AST · строки 4947–4953

```
4949 Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CategoryIndex])
4951   Вызывает FCsvProfilerThreadData::Get().AddCustomStat(StatName, CategoryIndex, Value, CustomStatOp)
```

<a id="sym-1201339"></a>

## FCsvProfiler::RecordCustomStatMinimal

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4955 · function

```
void FCsvProfiler::RecordCustomStatMinimal(const char * StatName,uint32 CategoryIndex,double Value,const ECsvCustomStatOp CustomStatOp)
```

AST · строки 4955–4959

```
4958 Вызывает RecordCustomStatMinimal(StatName, CategoryIndex, (float)Value, CustomStatOp)
```

<a id="sym-1201340"></a>

## FCsvProfiler::RecordCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4962 · function

```
void FCsvProfiler::RecordCustomStat(const char * StatName,uint32 CategoryIndex,float Value,const ECsvCustomStatOp CustomStatOp)
```

AST с фрагментами · строки 4962–4973

```
4964 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
4965   Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CategoryIndex])
4967     Операция — UE_AUTORTFM_OPEN { FCsvProfilerThreadData::Get().AddCustomStat(StatName, CategoryIndex, Value, CustomStatOp); }
```

<a id="sym-1201341"></a>

## FCsvProfiler::RecordCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4975 · function

```
void FCsvProfiler::RecordCustomStat(const char * StatName,uint32 CategoryIndex,double Value,const ECsvCustomStatOp CustomStatOp)
```

AST · строки 4975–4981

```
4977 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
4979   Вызывает RecordCustomStat(StatName, CategoryIndex, (float)Value, CustomStatOp)
```

<a id="sym-1201342"></a>

## FCsvProfiler::RecordCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4983 · function

```
void FCsvProfiler::RecordCustomStat(const FName & StatName,uint32 CategoryIndex,float Value,const ECsvCustomStatOp CustomStatOp)
```

AST с фрагментами · строки 4983–4995

```
4985 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
4986   Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CategoryIndex])
4988     Операция — UE_AUTORTFM_OPEN { ValidateFName(StatName)
4991     Вызывает FCsvProfilerThreadData::Get().AddCustomStat(StatName, CategoryIndex, Value, CustomStatOp)
4992   Операция — ;
4993   Фрагмент с неоднозначным синтаксисом — }
```

<a id="sym-1201343"></a>

## FCsvProfiler::RecordCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 4997 · function

```
void FCsvProfiler::RecordCustomStat(const FName & StatName,uint32 CategoryIndex,double Value,const ECsvCustomStatOp CustomStatOp)
```

AST · строки 4997–5003

```
4999 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
5001   Вызывает RecordCustomStat(StatName, CategoryIndex, (float)Value, CustomStatOp)
```

<a id="sym-1201344"></a>

## FCsvProfiler::RecordCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5006 · function

```
void FCsvProfiler::RecordCustomStat(const char * StatName,uint32 CategoryIndex,int32 Value,const ECsvCustomStatOp CustomStatOp)
```

AST с фрагментами · строки 5006–5017

```
5008 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
5009   Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CategoryIndex])
5011     Операция — UE_AUTORTFM_OPEN { FCsvProfilerThreadData::Get().AddCustomStat(StatName, CategoryIndex, Value, CustomStatOp); }
```

<a id="sym-1201345"></a>

## FCsvProfiler::RecordCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5019 · function

```
void FCsvProfiler::RecordCustomStat(const FName & StatName,uint32 CategoryIndex,int32 Value,const ECsvCustomStatOp CustomStatOp)
```

AST с фрагментами · строки 5019–5031

```
5021 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
5022   Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CategoryIndex])
5024     Операция — UE_AUTORTFM_OPEN { ValidateFName(StatName)
5027     Вызывает FCsvProfilerThreadData::Get().AddCustomStat(StatName, CategoryIndex, Value, CustomStatOp)
5028   Операция — ;
5029   Фрагмент с неоднозначным синтаксисом — }
```

<a id="sym-1201346"></a>

## FCsvProfiler::RecordEndOfPipeCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5033 · function

```
void FCsvProfiler::RecordEndOfPipeCustomStat(const FName & StatName,uint32 CategoryIndex,double Value,const ECsvCustomStatOp CustomStatOp)
```

AST · строки 5033–5042

```
5035 Ветка препроцессора — #if !CSV_PROFILER_MINIMAL
5036   Если (GCsvProfilerIsCapturing && GCsvCategoriesEnabled[CategoryIndex])
5038     Вызывает ValidateFName(StatName)
5039     Вызывает FCsvProfilerThreadData::GetEndOfPipe()->AddCustomStat(StatName, CategoryIndex, (float)Value, CustomStatOp)
```

<a id="sym-1201347"></a>

## FCsvProfiler::PreInit

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5044 · function

```
void FCsvProfiler::PreInit(const TCHAR * Commandline)
```

AST · строки 5044–5060

```
5046 Ветка препроцессора — #if CSV_PROFILER_ALLOW_DEBUG_FEATURES
5048   Объявляет — int32 NumCsvFrames = 0;
5049   Если (FParse::Value(Commandline, TEXT("csvCaptureFrames="), NumCsvFrames))
5051     Если (!FCommandLine::IsInitialized())
5053       Вызывает FCommandLine::Set(Commandline)
5056     Записывает в GDelayProcessingThreadStart значение true
5057     Вызывает FCsvProfiler::Get()->InitInternal()
```

<a id="sym-1201348"></a>

## FCsvProfiler::Init

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5062 · function

```
void FCsvProfiler::Init()
```

AST · строки 5062–5067

```
5064 Вызывает InitInternal()
5066 Записывает в GDelayProcessingThreadStart значение false
```

<a id="sym-1201349"></a>

## FCsvProfiler::InitInternal

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5069 · function

```
void FCsvProfiler::InitInternal()
```

AST · строки 5069–5304

```
5071 Если (GCsvProfilerInitialized)
5073   Завершает вызов без значения
5075 Записывает в GCsvProfilerInitialized значение true
5077 Ветка препроцессора — #if CSV_PROFILER_ALLOW_DEBUG_FEATURES
5078   Вызывает FParse::Value(FCommandLine::Get(), TEXT("csvCaptureOnEventFrameCount="), CaptureOnEventFrameCount)
5080   Записывает в GStartOnEvent значение new FString()
5081   Вызывает FParse::Value(FCommandLine::Get(), TEXT("csvStartOnEvent="), *GStartOnEvent)
5083   Если (GStartOnEvent->IsEmpty())
5085     Операция — delete GStartOnEvent
5086     Записывает в GStartOnEvent значение nullptr
5089   Записывает в GStopOnEvent значение new FString()
5090   Вызывает FParse::Value(FCommandLine::Get(), TEXT("csvStopOnEvent="), *GStopOnEvent)
5092   Если (GStopOnEvent->IsEmpty())
5094     Операция — delete GStopOnEvent
5095     Записывает в GStopOnEvent значение nullptr
5098   Если (FParse::Param(FCommandLine::Get(), TEXT("csvGpuStats")))
5100     Объявляет — IConsoleVariable* CVarGPUCsvStatsEnabled = IConsoleManager::Get().FindConsoleVariable(TEXT("r.GPUCsvStatsEnabled"));
5101     Если (CVarGPUCsvStatsEnabled)
5103       Вызывает CVarGPUCsvStatsEnabled->Set(1)
5106   Если (FParse::Param(FCommandLine::Get(), TEXT("csvTest")))
5108     Записывает в GCsvTestingGT значение true
5110   Если (FParse::Param(FCommandLine::Get(), TEXT("csvTestMT")))
5112     Записывает в GCsvTestingGT значение true
5113     Записывает в GCsvTestingRT значение true
5115   Если (FParse::Param(FCommandLine::Get(), TEXT("csvTestCategoryOnly")))
5117     Записывает в GAllCategoriesStartDisabled значение true
5118     Записывает в GCsvTestCategoryOnly значение true
5121   Если (FParse::Param(FCommandLine::Get(), TEXT("csvAllCategoriesDisabled")))
5123     Записывает в GAllCategoriesStartDisabled значение true
5126   Если (GAllCategoriesStartDisabled)
5128     Вызывает FMemory::Memzero(GCsvCategoriesEnabled, sizeof(GCsvCategoriesEnabled))
5131   Объявляет — FString CsvCategoriesStr;
5132   Если (FParse::Value(FCommandLine::Get(), TEXT("csvCategories="), CsvCategoriesStr, /*bShouldStopOnSeparator*/false))
5134     Объявляет — TArray<FString> CsvCategories;
5135     Вызывает CsvCategoriesStr.ParseIntoArray(CsvCategories, TEXT(","), true)
5136     Цикл — for (int i = 0; i < CsvCategories.Num(); i++)
5138       Вызывает EnableCategoryByString(CsvCategories[i])
5142   Объявляет — FString CsvMetadataStr;
5143   Если (FParse::Value(FCommandLine::Get(), TEXT("csvMetadata="), CsvMetadataStr, false))
5145     Объявляет — TArray<FString> CsvMetadataList;
5146     Вызывает CsvMetadataStr.ParseIntoArray(CsvMetadataList, TEXT(","), true)
5147     Цикл — for (int i = 0; i < CsvMetadataList.Num(); i++)
5149       Объявляет — const FString& Metadata = CsvMetadataList[i];
5150       Объявляет — FString Key;
5151       Объявляет — FString Value;
5152       Если (Metadata.Split(TEXT("="), &Key, &Value))
5154         Вызывает SetMetadata(*Key, *Value)
5158   Если (FParse::Param(FCommandLine::Get(), TEXT("csvNoProcessingThread")))
5160     Записывает в GCsvUseProcessingThread значение false
5162   Ветка препроцессора — #if CSV_PROFILER_SUPPORT_NAMED_EVENTS
5163     Если (FParse::Param(FCommandLine::Get(), TEXT("csvNamedEvents")))
5165       Записывает в GCsvProfilerNamedEventsExclusive значение true
5167     Если (FParse::Param(FCommandLine::Get(), TEXT("csvNamedEventsTiming")))
5169       Записывает в GCsvProfilerNamedEventsTiming значение true
5172   Если (FParse::Param(FCommandLine::Get(), TEXT("csvStatCounts")))
5174     Вызывает CVarCsvStatCounts.AsVariable()->Set(1)
5176   Объявляет — int32 NumCsvFrames = 0;
5177   Если (FParse::Value(FCommandLine::Get(), TEXT("csvCaptureFrames="), NumCsvFrames))
5179     Вызывает check(IsInGameThread())
5180     Вызывает BeginCapture(NumCsvFrames, FString(), FString(), ECsvProfilerFlags::BootCapture)
5182     Вызывает BeginFrame()
5184     Вызывает EndRegion(CSV_CATEGORY_INDEX_GLOBAL, TEXT("EngineInit/Launch"))
5186   Вызывает FParse::Value(FCommandLine::Get(), TEXT("csvRepeat="), GCsvRepeatCount)
5188   Объявляет — int32 CompressionMode;
5189   Если (FParse::Value(FCommandLine::Get(), TEXT("csvCompression="), CompressionMode))
5191     Выбор ветви — switch (CompressionMode)
5193       Ветка 0
5193         Вызывает CVarCsvCompressionMode->Set(0)
5193         Выходит из ближайшего цикла или switch — break;
5194       Ветка 1
5194         Вызывает CVarCsvCompressionMode->Set(1)
5194         Выходит из ближайшего цикла или switch — break;
5195       Ветка default
5196         Вызывает UE_LOGF(LogCsvProfiler, Warning, "Invalid command line compression mode \"%d\".", CompressionMode)
5197         Выходит из ближайшего цикла или switch — break;
5200   Вызывает GCsvABTest.InitFromCommandline()
5203   Объявляет — FString CsvExecCommandsStr;
5204   Если (FParse::Value(FCommandLine::Get(), TEXT("-csvExecCmds="), CsvExecCommandsStr, false))
5206     Записывает в GCsvFrameExecCmds значение new TMap<uint32, TArray<FString>>()
5207     Записывает в GCsvFrameModuloExecCmds значение new TMap<uint32, TArray<FString>>()
5209     Объявляет — TArray<FString> CsvExecCommandsList;
5210     Если (CsvExecCommandsStr.ParseIntoArray(CsvExecCommandsList, TEXT(","), true) > 0)
5212       Перебор — for (FString FrameAndCommand : CsvExecCommandsList)
5214         Объявляет — int32 ColonIndex = -1;
5215         Если (FrameAndCommand.FindChar(TEXT(':'), ColonIndex))
5217           Объявляет — FString FrameStr = FrameAndCommand.Mid(0,ColonIndex).ToLower();
5218           Объявляет — FString CommandStr = FrameAndCommand.Mid(ColonIndex+1);
5221           Объявляет — bool bModuloCommand = FrameStr.StartsWith(TEXT("r"));
5222           Если (bModuloCommand)
5224             Записывает в FrameStr значение FrameAndCommand.Mid(1, ColonIndex)
5227           Объявляет — TMap<uint32, TArray<FString>>* ExecCmdList = bModuloCommand ? GCsvFrameModuloExecCmds : GCsvFrameExecCmds;
5228           Объявляет — uint32 Frame = FCString::Atoi(*FrameStr);
5229           Если (!ExecCmdList->Find(Frame))
5231             Вызывает ExecCmdList->Add(Frame, TArray<FString>())
5233           Вызывает (*ExecCmdList)[Frame].Add(CommandStr)
5235           Если ( bModuloCommand )
5237             Вызывает UE_LOGF(LogCsvProfiler, Display, "Added CsvExecCommand (repeating) - Modulo: %d : %ls", Frame, *CommandStr)
5239           Иначе
5241             Вызывает UE_LOGF(LogCsvProfiler, Display, "Added CsvExecCommand - frame %d : %ls", Frame, *CommandStr)
5249   Если (FParse::Value(FCommandLine::Get(), TEXT("-csvEventExecCmds="), CsvExecCommandsStr, false))
5251     Записывает в GCsvEventExecCmds значение new TArray<FEventExecCmds>()
5253     Объявляет — TArray<FString> CsvExecCommandsList;
5254     Если (CsvExecCommandsStr.ParseIntoArray(CsvExecCommandsList, TEXT(","), true) > 0)
5256       Перебор — for (FString FrameAndCommand : CsvExecCommandsList)
5258         Объявляет — int32 ColonIndex = FrameAndCommand.Find(TEXT("::"));
5259         Если (ColonIndex != INDEX_NONE)
5261           Объявляет — FString EventStr = FrameAndCommand.Mid(0,ColonIndex);
5262           Объявляет — FString CommandStr = FrameAndCommand.Mid(ColonIndex+2);
5263           Если (EventStr.IsEmpty())
5265             Записывает в EventStr значение TEXT("*")
5267           Объявляет — bool bAlreadyExists = false;
5268           Перебор — for (FEventExecCmds& EventDesc : *GCsvEventExecCmds)
5270             Если (EventDesc.EventWildcard == EventStr)
5272               Записывает в bAlreadyExists значение true
5273               Вызывает EventDesc.Cmds.Add(CommandStr)
5276           Если (!bAlreadyExists)
5278             Объявляет — FEventExecCmds& EventDesc = GCsvEventExecCmds->Emplace_GetRef();
5279             Записывает в EventDesc.EventWildcard значение EventStr
5280             Вызывает EventDesc.Cmds.Add(CommandStr)
5282           Вызывает UE_LOGF(LogCsvProfiler, Display, "Added CsvEventExecCommand - event \"%ls\" : %ls", *EventStr, *CommandStr)
5291 Если (!FPlatformProcess::SupportsMultithreading())
5293   Записывает в GCsvUseProcessingThread значение false
5296 Если (GConfig != nullptr && GConfig->IsReadyForUse())
5298   Вызывает CsvProfilerReadConfig()
5300 Иначе
5302   Вызывает FCoreDelegates::OnInit.AddStatic(CsvProfilerReadConfig)
```

<a id="sym-1201350"></a>

## FCsvProfiler::IsCapturing

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5306 · function

```
bool FCsvProfiler::IsCapturing()
```

AST · строки 5306–5310

```
5308 Вызывает check(IsInGameThread())
5309 Возвращает GCsvProfilerIsCapturing
```

<a id="sym-1201351"></a>

## FCsvProfiler::IsWritingFile

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5312 · function

```
bool FCsvProfiler::IsWritingFile() const
```

AST · строки 5312–5316

```
5314 Вызывает check(IsInGameThread())
5315 Возвращает GCsvProfilerIsWritingFile
```

<a id="sym-1201352"></a>

## FCsvProfiler::IsEndCapturePending

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5318 · function

```
bool FCsvProfiler::IsEndCapturePending() const
```

AST · строки 5318–5324

```
5320 Вызывает check(IsInGameThread())
5322 Объявляет — FCsvCaptureCommand CurrentCommand;
5323 Возвращает CommandQueue.Peek(CurrentCommand) && CurrentCommand.CommandType == ECsvCommandType::Stop
```

<a id="sym-1201353"></a>

## FCsvProfiler::IsWaitTrackingEnabledOnCurrentThread

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5327 · function

```
bool FCsvProfiler::IsWaitTrackingEnabledOnCurrentThread()
```

AST · строки 5327–5330

```
5329 Возвращает GCsvTrackWaitsOnAllThreads || GCsvThreadLocalWaitsEnabled
```

<a id="sym-1201354"></a>

## FCsvProfiler::GetCaptureFrameNumber

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5333 · function

```
int32 FCsvProfiler::GetCaptureFrameNumber() const
```

AST · строки 5333–5336

```
5335 Возвращает CaptureFrameNumber
```

<a id="sym-1201355"></a>

## FCsvProfiler::GetCaptureFrameNumberRT

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5338 · function

```
int32 FCsvProfiler::GetCaptureFrameNumberRT() const
```

AST · строки 5338–5341

```
5340 Возвращает CaptureFrameNumberRT
```

<a id="sym-1201356"></a>

## FCsvProfiler::GetNumFrameToCaptureOnEvent

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5347 · function

```
int32 FCsvProfiler::GetNumFrameToCaptureOnEvent() const
```

AST · строки 5347–5350

```
5349 Возвращает CaptureOnEventFrameCount
```

<a id="sym-1201357"></a>

## FCsvProfiler::GetCsvID

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5352 · function

```
const FGuid & FCsvProfiler::GetCsvID() const
```

Границы Ctags · строки 5352–5355

```
5354 Возвращает CsvGUID
```

<a id="sym-1201358"></a>

## FCsvProfiler::GetNumBytesWritten

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5358 · function

```
uint64 FCsvProfiler::GetNumBytesWritten() const
```

AST · строки 5358–5361

```
5360 Возвращает CsvWriter == nullptr ? 0 : CsvWriter->GetNumBytesWritten()
```

<a id="sym-1201359"></a>

## FCsvProfiler::EnableCategoryByString

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5363 · function

```
bool FCsvProfiler::EnableCategoryByString(const FString & CategoryName) const
```

AST · строки 5363–5374

```
5365 Объявляет — int32 Category = FCsvCategoryData::Get()->GetCategoryIndex(CategoryName);
5366 Если (Category >= 0)
5368   Вызывает UE_LOGF(LogCsvProfiler, Log, "Enabled category %ls", *CategoryName)
5369   Записывает в GCsvCategoriesEnabled[Category] значение true
5370   Возвращает true
5372 Вызывает UE_LOGF(LogCsvProfiler, Warning, "Error: Can't find category %ls", *CategoryName)
5373 Возвращает false
```

<a id="sym-1201360"></a>

## FCsvProfiler::EnableCategoryByIndex

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5376 · function

```
void FCsvProfiler::EnableCategoryByIndex(uint32 CategoryIndex,bool bEnable) const
```

AST · строки 5376–5380

```
5378 Вызывает check(CategoryIndex < CSV_MAX_CATEGORY_COUNT)
5379 Записывает в GCsvCategoriesEnabled[CategoryIndex] значение bEnable
```

<a id="sym-1201361"></a>

## FCsvProfiler::IsCategoryEnabled

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5382 · function

```
bool FCsvProfiler::IsCategoryEnabled(uint32 CategoryIndex) const
```

AST · строки 5382–5386

```
5384 Вызывает check(CategoryIndex < CSV_MAX_CATEGORY_COUNT)
5385 Возвращает GCsvCategoriesEnabled[CategoryIndex]
```

<a id="sym-1201362"></a>

## FCsvProfiler::IsCapturing_Renderthread

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5388 · function

```
bool FCsvProfiler::IsCapturing_Renderthread()
```

AST · строки 5388–5392

```
5390 Вызывает check(IsInParallelRenderingThread())
5391 Возвращает GCsvProfilerIsCapturingRT
```

<a id="sym-1201363"></a>

## FCsvProfiler::ProcessStatData

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5394 · function

```
float FCsvProfiler::ProcessStatData(FCsvProcessThreadDataStats * OutStats)
```

AST · строки 5394–5422

```
5396 Вызывает check(IsInCsvProcessingThread())
5398 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCsvProfiler_ProcessStatData)
5400 Объявляет — float ElapsedMs = 0.0f;
5401 Если (!IsShuttingDown.GetValue())
5403   Объявляет — double StartTime = FPlatformTime::Seconds();
5405   Объявляет — FCsvProcessThreadDataStats Stats;
5406   Если (CsvWriter)
5408     Вызывает CsvWriter->Process(Stats)
5410   Записывает в ElapsedMs значение float(FPlatformTime::Seconds() - StartTime) * 1000.0f
5411   Вызывает CSV_CUSTOM_STAT(CsvProfiler, NumTimestampsProcessed, (int32)Stats.TimestampCount, ECsvCustomStatOp::Accumulate)
5412   Вызывает CSV_CUSTOM_STAT(CsvProfiler, NumCustomStatsProcessed, (int32)Stats.CustomStatCount, ECsvCustomStatOp::Accumulate)
5413   Вызывает CSV_CUSTOM_STAT(CsvProfiler, NumEventsProcessed, (int32)Stats.EventCount, ECsvCustomStatOp::Accumulate)
5414   Вызывает CSV_CUSTOM_STAT(CsvProfiler, ProcessCSVStats, ElapsedMs, ECsvCustomStatOp::Accumulate)
5416   Если (OutStats)
5418     Записывает в *OutStats значение Stats
5421 Возвращает ElapsedMs
```

<a id="sym-1201364"></a>

## FCsvProfiler::GetOrCreatePersistentCustomStatInt

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5424 · function

```
TCsvPersistentCustomStat<int32> * FCsvProfiler::GetOrCreatePersistentCustomStatInt(FName Name,int32 CategoryIndex,bool bResetEachFrame)
```

AST · строки 5424–5427

```
5426 Возвращает GCsvPersistentCustomStats.GetOrCreatePersistentCustomStat<int32>(Name, CategoryIndex, bResetEachFrame)
```

<a id="sym-1201365"></a>

## FCsvProfiler::GetOrCreatePersistentCustomStatFloat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5429 · function

```
TCsvPersistentCustomStat<float> * FCsvProfiler::GetOrCreatePersistentCustomStatFloat(FName Name,int32 CategoryIndex,bool bResetEachFrame)
```

AST · строки 5429–5432

```
5431 Возвращает GCsvPersistentCustomStats.GetOrCreatePersistentCustomStat<float>(Name, CategoryIndex, bResetEachFrame)
```

<a id="sym-1201366"></a>

## SpinWaitMs

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5436 · function

```
void SpinWaitMs(double Milliseconds)
```

AST · строки 5436–5445

```
5438 Объявляет — double CurrentTime = FPlatformTime::Seconds();
5439 Объявляет — double SecondsToWait = Milliseconds*0.001;
5440 Объявляет — double TargetTime = CurrentTime + SecondsToWait;
5441 Цикл с условием — while (CurrentTime < TargetTime)
5443   Записывает в CurrentTime значение FPlatformTime::Seconds()
```

<a id="sym-1201367"></a>

## CSVTest

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5448 · function

```
void CSVTest()
```

AST · строки 5448–5568

```
5450 Если (GCsvTestCategoryOnly)
5452   Вызывает FMemory::Memzero(GCsvCategoriesEnabled, sizeof(GCsvCategoriesEnabled))
5453   Записывает в GCsvCategoriesEnabled[CSV_CATEGORY_INDEX(CsvTest)] значение true
5455 Объявляет — TCsvPersistentCustomStat<float>* PersistentStatFloat = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatFloat(TEXT("PersistentStatFloat"), CSV_CATEGORY_INDEX(CsvTest));
5456 Вызывает PersistentStatFloat->Add(0.15f)
5457 Вызывает PersistentStatFloat->Sub(0.1f)
5459 Объявляет — TCsvPersistentCustomStat<int>* PersistentStatInt = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatInt(TEXT("PersistentStatInt"), CSV_CATEGORY_INDEX(CsvTest));
5460 Вызывает PersistentStatInt->Add(15)
5461 Вызывает PersistentStatInt->Sub(1)
5463 Объявляет — uint32 FrameNumber = FCsvProfiler::Get()->GetCaptureFrameNumber();
5465 Объявляет — static bool bTaskStats = FParse::Param(FCommandLine::Get(), TEXT("csvTestTasks"));
5466 Если (bTaskStats)
5468   Вызывает ParallelFor(4, [FrameNumber](int32 Index) { CSV_SCOPED_TIMING_STAT(CsvTest, TaskTimer); if (!IsInGameThread()) { CSV_CUSTOM_STAT(CsvTest, TaskCustomStatSet, 0.5, ECsvCustomStatOp::Set); CSV_CUSTOM_STAT(CsvTest, TaskCustomStatSet, 1.0, ECsvCustomStatOp::Set); CSV_CUSTOM_STAT(CsvTest, TaskCustomStatAccumulate, 0.5, ECsvCustomStatOp::Accumulate); CSV_CUSTOM_STAT(CsvTest, TaskCustomStatAccumulate, 0.5, ECsvCustomStatOp::Accumulate); CSV_CUSTOM_STAT(CsvTest, TaskCustomStatMax, 0.5, ECsvCustomStatOp::Max); CSV_CUSTOM_STAT(CsvTest, TaskCustomStatMax, 1.0, ECsvCustomStatOp::Max); if (FrameNumber % 321 == 0) { CSV_CUSTOM_STAT(CsvTest, TaskSparse, 1.0, ECsvCustomStatOp::Set); } } SpinWaitMs(1.0); }, EParallelForFlags::BackgroundPriority)
5490 Вызывает CSV_SCOPED_TIMING_STAT(CsvTest, CsvTestStat)
5491 Вызывает CSV_CUSTOM_STAT(CsvTest, CaptureFrameNumber, int32(FrameNumber), ECsvCustomStatOp::Set)
5492 Вызывает CSV_CUSTOM_STAT(CsvTest, SameCustomStat, 1, ECsvCustomStatOp::Set)
5493 Вызывает CSV_CUSTOM_STAT(CsvTest, SameCustomStat, 1, ECsvCustomStatOp::Accumulate)
5494 Цикл — for (int i = 0; i < 3; i++)
5496   Вызывает CSV_SCOPED_TIMING_STAT(CsvTest, RepeatStat1MS)
5497   Вызывает SpinWaitMs(1.0)
5505 Вызывает CSV_SCOPED_TIMING_STAT(CsvTest, TimerStatTimer)
5506 Цикл — for (int i = 0; i < 2500; i++)
5508   Вызывает CSV_SCOPED_TIMING_STAT(CsvTest, BeginEndbenchmarkInner0)
5509   Вызывает CSV_SCOPED_TIMING_STAT(CsvTest, BeginEndbenchmarkInner1)
5510   Вызывает CSV_SCOPED_TIMING_STAT(CsvTest, BeginEndbenchmarkInner2)
5511   Вызывает CSV_SCOPED_TIMING_STAT(CsvTest, BeginEndbenchmarkInner3)
5516 Вызывает CSV_SCOPED_TIMING_STAT(CsvTest, CustomStatTimer)
5517 Цикл — for (int i = 0; i < 100; i++)
5519   Вызывает CSV_CUSTOM_STAT(CsvTest, SetStat_99, i, ECsvCustomStatOp::Set)
5520   Вызывает CSV_CUSTOM_STAT(CsvTest, MaxStat_99, 99 - i, ECsvCustomStatOp::Max)
5521   Вызывает CSV_CUSTOM_STAT(CsvTest, MinStat_0, i, ECsvCustomStatOp::Min)
5522   Вызывает CSV_CUSTOM_STAT(CsvTest, AccStat_4950, i, ECsvCustomStatOp::Accumulate)
5524 Если (FrameNumber > 100)
5526   Вызывает CSV_SCOPED_TIMING_STAT(CsvTest, TimerOver100)
5527   Вызывает CSV_CUSTOM_STAT(CsvTest, CustomStatOver100, int32(FrameNumber - 100), ECsvCustomStatOp::Set)
5531 Вызывает CSV_SCOPED_TIMING_STAT(CsvTest, EventTimer)
5532 Если (FrameNumber % 20 < 2)
5534   Вызывает CSV_EVENT(CsvTest, TEXT("This is frame %d"), GFrameNumber)
5536 Если (FrameNumber % 50 == 0)
5538   Цикл — for (int i = 0; i < 5; i++)
5540     Вызывает CSV_EVENT(CsvTest, TEXT("Multiple Event %d"), i)
5545 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(ExclusiveLevel0)
5547 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(ExclusiveLevel1)
5548 Вызывает CSV_SCOPED_TIMING_STAT(CsvTest, NonExclusiveTestLevel1)
5549 Вызывает FPlatformProcess::Sleep(0.002f)
5551 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(ExclusiveLevel2)
5552 Вызывает CSV_SCOPED_TIMING_STAT(CsvTest, NonExclusiveTestLevel2)
5553 Вызывает FPlatformProcess::Sleep(0.003f)
5556 Вызывает FPlatformProcess::Sleep(0.001f)
5559 Вызывает CSV_SCOPED_TIMING_STAT(CsvTest, ExclusiveTimerStatTimer)
5560 Цикл — for (int i = 0; i < 100; i++)
5562   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(ExclusiveBeginEndbenchmarkInner0)
5563   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(ExclusiveBeginEndbenchmarkInner1)
5564   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(ExclusiveBeginEndbenchmarkInner2)
5565   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(ExclusiveBeginEndbenchmarkInner3)
```

<a id="sym-1201368"></a>

## CSVTest::__anoncccb237f0702

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfiler.cpp, строка 5469 · function

```
CSVTest::__anoncccb237f0702(int32 Index)
```

Лямбда AST · строки 5469–5486

```
5468 Захват лямбды — [FrameNumber]
5470 Вызывает CSV_SCOPED_TIMING_STAT(CsvTest, TaskTimer)
5471 Если (!IsInGameThread())
5473   Вызывает CSV_CUSTOM_STAT(CsvTest, TaskCustomStatSet, 0.5, ECsvCustomStatOp::Set)
5474   Вызывает CSV_CUSTOM_STAT(CsvTest, TaskCustomStatSet, 1.0, ECsvCustomStatOp::Set)
5475   Вызывает CSV_CUSTOM_STAT(CsvTest, TaskCustomStatAccumulate, 0.5, ECsvCustomStatOp::Accumulate)
5476   Вызывает CSV_CUSTOM_STAT(CsvTest, TaskCustomStatAccumulate, 0.5, ECsvCustomStatOp::Accumulate)
5477   Вызывает CSV_CUSTOM_STAT(CsvTest, TaskCustomStatMax, 0.5, ECsvCustomStatOp::Max)
5478   Вызывает CSV_CUSTOM_STAT(CsvTest, TaskCustomStatMax, 1.0, ECsvCustomStatOp::Max)
5480   Если (FrameNumber % 321 == 0)
5482     Вызывает CSV_CUSTOM_STAT(CsvTest, TaskSparse, 1.0, ECsvCustomStatOp::Set)
5485 Вызывает SpinWaitMs(1.0)
```

<a id="sym-1201369"></a>

## FCsvProfilerTraceInternal::GetStatId

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 98 · function

```
uint64 FCsvProfilerTraceInternal::GetStatId(const char * StatName,int32 CategoryIndex)
```

AST · строки 98–105

```
100 Объявляет — FStatId StatId;
101 Записывает в StatId.Fields.IsFName значение false
102 Записывает в StatId.Fields.CategoryIndex значение CategoryIndex
103 Записывает в StatId.Fields.FNameOrCString значение uint64(StatName)
104 Возвращает StatId.Hash
```

<a id="sym-1201370"></a>

## FCsvProfilerTraceInternal::GetStatId

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 107 · function

```
uint64 FCsvProfilerTraceInternal::GetStatId(const FName & StatName,int32 CategoryIndex)
```

AST · строки 107–114

```
109 Объявляет — FStatId StatId;
110 Записывает в StatId.Fields.IsFName значение true
111 Записывает в StatId.Fields.CategoryIndex значение CategoryIndex
112 Записывает в StatId.Fields.FNameOrCString значение StatName.GetComparisonIndex().ToUnstableInt()
113 Возвращает StatId.Hash
```

<a id="sym-1201371"></a>

## FCsvProfilerTrace::OutputRegisterCategory

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 117 · function

```
void FCsvProfilerTrace::OutputRegisterCategory(int32 Index,const TCHAR * Name)
```

AST · строки 117–123

```
119 Объявляет — uint16 NameLen = uint16(FCString::Strlen(Name));
120 Операция — UE_TRACE_LOG(CsvProfiler, RegisterCategory, CountersChannel, NameLen * sizeof(ANSICHAR)) << RegisterCategory.Index(Index) << RegisterCategory.Name(Name, NameLen)
```

<a id="sym-1201372"></a>

## FCsvProfilerTrace::OutputInlineStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 125 · function

```
void FCsvProfilerTrace::OutputInlineStat(const char * StatName,int32 CategoryIndex)
```

AST · строки 125–132

```
127 Объявляет — uint16 NameLen = uint16(strlen(StatName));
128 Операция — UE_TRACE_LOG(CsvProfiler, DefineInlineStat, CountersChannel, NameLen * sizeof(ANSICHAR)) << DefineInlineStat.StatId(FCsvProfilerTraceInternal::GetStatId(StatName, CategoryIndex)) << DefineInlineStat.CategoryIndex(CategoryIndex) << DefineInlineStat.Name(StatName, NameLen)
```

<a id="sym-1201373"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 134 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(Exclusive)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1201374"></a>

## FCsvProfilerTrace::OutputInlineStatExclusive

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 136 · function

```
void FCsvProfilerTrace::OutputInlineStatExclusive(const char * StatName)
```

AST · строки 136–139

```
138 Вызывает OutputInlineStat(StatName, CSV_CATEGORY_INDEX(Exclusive))
```

<a id="sym-1201375"></a>

## FCsvProfilerTrace::OutputDeclaredStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 141 · function

```
void FCsvProfilerTrace::OutputDeclaredStat(const FName & StatName,int32 CategoryIndex)
```

AST · строки 141–150

```
143 Объявляет — TCHAR NameString[NAME_SIZE];
144 Вызывает StatName.GetPlainNameString(NameString)
145 Объявляет — uint16 NameLen = uint16(FCString::Strlen(NameString));
146 Операция — UE_TRACE_LOG(CsvProfiler, DefineDeclaredStat, CountersChannel, NameLen * sizeof(ANSICHAR)) << DefineDeclaredStat.StatId(FCsvProfilerTraceInternal::GetStatId(StatName, CategoryIndex)) << DefineDeclaredStat.CategoryIndex(CategoryIndex) << DefineDeclaredStat.Name(NameString, NameLen)
```

<a id="sym-1201376"></a>

## FCsvProfilerTrace::OutputBeginStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 152 · function

```
void FCsvProfilerTrace::OutputBeginStat(const char * StatName,int32 CategoryIndex,uint64 Cycles)
```

AST · строки 152–157

```
154 Операция — UE_TRACE_LOG(CsvProfiler, BeginStat, CountersChannel) << BeginStat.StatId(FCsvProfilerTraceInternal::GetStatId(StatName, CategoryIndex)) << BeginStat.Cycle(Cycles)
```

<a id="sym-1201377"></a>

## FCsvProfilerTrace::OutputBeginStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 159 · function

```
void FCsvProfilerTrace::OutputBeginStat(const FName & StatName,int32 CategoryIndex,uint64 Cycles)
```

AST · строки 159–164

```
161 Операция — UE_TRACE_LOG(CsvProfiler, BeginStat, CountersChannel) << BeginStat.StatId(FCsvProfilerTraceInternal::GetStatId(StatName, CategoryIndex)) << BeginStat.Cycle(Cycles)
```

<a id="sym-1201378"></a>

## FCsvProfilerTrace::OutputEndStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 166 · function

```
void FCsvProfilerTrace::OutputEndStat(const char * StatName,int32 CategoryIndex,uint64 Cycles)
```

AST · строки 166–171

```
168 Операция — UE_TRACE_LOG(CsvProfiler, EndStat, CountersChannel) << EndStat.StatId(FCsvProfilerTraceInternal::GetStatId(StatName, CategoryIndex)) << EndStat.Cycle(Cycles)
```

<a id="sym-1201379"></a>

## FCsvProfilerTrace::OutputEndStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 173 · function

```
void FCsvProfilerTrace::OutputEndStat(const FName & StatName,int32 CategoryIndex,uint64 Cycles)
```

AST · строки 173–178

```
175 Операция — UE_TRACE_LOG(CsvProfiler, EndStat, CountersChannel) << EndStat.StatId(FCsvProfilerTraceInternal::GetStatId(StatName, CategoryIndex)) << EndStat.Cycle(Cycles)
```

<a id="sym-1201380"></a>

## FCsvProfilerTrace::OutputBeginExclusiveStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 180 · function

```
void FCsvProfilerTrace::OutputBeginExclusiveStat(const char * StatName,int32 CategoryIndex,uint64 Cycles)
```

AST · строки 180–185

```
182 Операция — UE_TRACE_LOG(CsvProfiler, BeginExclusiveStat, CountersChannel) << BeginExclusiveStat.StatId(FCsvProfilerTraceInternal::GetStatId(StatName, CategoryIndex)) << BeginExclusiveStat.Cycle(Cycles)
```

<a id="sym-1201381"></a>

## FCsvProfilerTrace::OutputEndExclusiveStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 187 · function

```
void FCsvProfilerTrace::OutputEndExclusiveStat(const char * StatName,int32 CategoryIndex,uint64 Cycles)
```

AST · строки 187–192

```
189 Операция — UE_TRACE_LOG(CsvProfiler, EndExclusiveStat, CountersChannel) << EndExclusiveStat.StatId(FCsvProfilerTraceInternal::GetStatId(StatName, CategoryIndex)) << EndExclusiveStat.Cycle(Cycles)
```

<a id="sym-1201382"></a>

## FCsvProfilerTrace::OutputCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 194 · function

```
void FCsvProfilerTrace::OutputCustomStat(const char * StatName,int32 CategoryIndex,int32 Value,uint8 OpType,uint64 Cycles)
```

AST · строки 194–201

```
196 Операция — UE_TRACE_LOG(CsvProfiler, CustomStatInt, CountersChannel) << CustomStatInt.Cycle(Cycles) << CustomStatInt.StatId(FCsvProfilerTraceInternal::GetStatId(StatName, CategoryIndex)) << CustomStatInt.Value(Value) << CustomStatInt.OpType(OpType)
```

<a id="sym-1201383"></a>

## FCsvProfilerTrace::OutputCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 203 · function

```
void FCsvProfilerTrace::OutputCustomStat(const FName & StatName,int32 CategoryIndex,int32 Value,uint8 OpType,uint64 Cycles)
```

AST · строки 203–210

```
205 Операция — UE_TRACE_LOG(CsvProfiler, CustomStatInt, CountersChannel) << CustomStatInt.Cycle(Cycles) << CustomStatInt.StatId(FCsvProfilerTraceInternal::GetStatId(StatName, CategoryIndex)) << CustomStatInt.Value(Value) << CustomStatInt.OpType(OpType)
```

<a id="sym-1201384"></a>

## FCsvProfilerTrace::OutputCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 212 · function

```
void FCsvProfilerTrace::OutputCustomStat(const char * StatName,int32 CategoryIndex,float Value,uint8 OpType,uint64 Cycles)
```

AST · строки 212–219

```
214 Операция — UE_TRACE_LOG(CsvProfiler, CustomStatFloat, CountersChannel) << CustomStatFloat.Cycle(Cycles) << CustomStatFloat.StatId(FCsvProfilerTraceInternal::GetStatId(StatName, CategoryIndex)) << CustomStatFloat.Value(Value) << CustomStatFloat.OpType(OpType)
```

<a id="sym-1201385"></a>

## FCsvProfilerTrace::OutputCustomStat

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 221 · function

```
void FCsvProfilerTrace::OutputCustomStat(const FName & StatName,int32 CategoryIndex,float Value,uint8 OpType,uint64 Cycles)
```

AST · строки 221–228

```
223 Операция — UE_TRACE_LOG(CsvProfiler, CustomStatFloat, CountersChannel) << CustomStatFloat.Cycle(Cycles) << CustomStatFloat.StatId(FCsvProfilerTraceInternal::GetStatId(StatName, CategoryIndex)) << CustomStatFloat.Value(Value) << CustomStatFloat.OpType(OpType)
```

<a id="sym-1201386"></a>

## FCsvProfilerTrace::OutputBeginCapture

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 230 · function

```
void FCsvProfilerTrace::OutputBeginCapture(const TCHAR * Filename,uint32 RenderThreadId,uint32 RHIThreadId,const char * DefaultWaitStatName,bool bEnableCounts)
```

AST · строки 230–239

```
232 Вызывает OutputInlineStat(DefaultWaitStatName, CSV_CATEGORY_INDEX(Exclusive))
233 Операция — UE_TRACE_LOG(CsvProfiler, BeginCapture, CountersChannel) << BeginCapture.Cycle(FPlatformTime::Cycles64()) << BeginCapture.RenderThreadId(RenderThreadId) << BeginCapture.RHIThreadId(RHIThreadId) << BeginCapture.EnableCounts(bEnableCounts) << BeginCapture.FileName(Filename)
```

<a id="sym-1201387"></a>

## FCsvProfilerTrace::OutputEvent

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 241 · function

```
void FCsvProfilerTrace::OutputEvent(const TCHAR * Text,int32 CategoryIndex,uint64 Cycles)
```

AST · строки 241–247

```
243 Операция — UE_TRACE_LOG(CsvProfiler, Event, CountersChannel) << Event.Cycle(Cycles) << Event.CategoryIndex(CategoryIndex) << Event.Text(Text)
```

<a id="sym-1201388"></a>

## FCsvProfilerTrace::OutputEndCapture

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 249 · function

```
void FCsvProfilerTrace::OutputEndCapture()
```

AST · строки 249–253

```
251 Операция — UE_TRACE_LOG(CsvProfiler, EndCapture, CountersChannel) << EndCapture.Cycle(FPlatformTime::Cycles64())
```

<a id="sym-1201389"></a>

## FCsvProfilerTrace::OutputMetadata

Source/Runtime/Core/Private/ProfilingDebugging/CsvProfilerTrace.cpp, строка 255 · function

```
void FCsvProfilerTrace::OutputMetadata(const TCHAR * Key,const TCHAR * Value)
```

AST · строки 255–260

```
257 Операция — UE_TRACE_LOG(CsvProfiler, Metadata, CountersChannel) << Metadata.Key(Key) << Metadata.Value(Value)
```

<a id="sym-1201390"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/ProfilingDebugging/ExternalProfiler.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogExternalProfiler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1201391"></a>

## FExternalProfiler::FExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/ExternalProfiler.cpp, строка 15 · function

```
FExternalProfiler::FExternalProfiler()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1201392"></a>

## FExternalProfiler::GetFeatureName

Source/Runtime/Core/Private/ProfilingDebugging/ExternalProfiler.cpp, строка 19 · function

```
FName FExternalProfiler::GetFeatureName()
```

AST · строки 19–23

```
21 Объявляет — static FName ProfilerFeatureName( "ExternalProfiler" );
22 Возвращает ProfilerFeatureName
```

<a id="sym-1201393"></a>

## FindProfilerByName

Source/Runtime/Core/Private/ProfilingDebugging/ExternalProfiler.cpp, строка 33 · function

```
FExternalProfiler * FindProfilerByName(TArrayView<FExternalProfiler * > Profilers,FStringView Name)
```

AST · строки 33–42

```
35 Объявляет — FExternalProfiler** Found = Algo::FindByPredicate( Profilers, [&Name](const FExternalProfiler* Profiler) { return Name == Profiler->GetProfilerName(); });
41 Возвращает Found ? *Found : nullptr
```

<a id="sym-1201394"></a>

## FindProfilerByName::__anoncda580160102

Source/Runtime/Core/Private/ProfilingDebugging/ExternalProfiler.cpp, строка 38 · function

```
FindProfilerByName::__anoncda580160102(const FExternalProfiler* Profiler)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [&Name]
39 Возвращает Name == Profiler->GetProfilerName()
```

<a id="sym-1201395"></a>

## FActiveExternalProfilerBase::InitActiveProfiler

Source/Runtime/Core/Private/ProfilingDebugging/ExternalProfiler.cpp, строка 44 · function

```
FExternalProfiler * FActiveExternalProfilerBase::InitActiveProfiler()
```

AST · строки 44–103

```
47 Если (ActiveProfiler == nullptr && !bDidInitialize && FCommandLine::IsInitialized())
49   Объявляет — const FName FeatureName = FExternalProfiler::GetFeatureName();
50   Объявляет — TArray<FExternalProfiler*> AvailableProfilers = IModularFeatures::Get().GetModularFeatureImplementations<FExternalProfiler>(FeatureName);
52   Перебор — for (FExternalProfiler* CurProfiler : AvailableProfilers)
54     Вызывает check(CurProfiler != nullptr)
56     Ветка препроцессора — #if 0
58       Вызывает UE_LOGF(LogExternalProfiler, Log, "Found external profiler: %ls", CurProfiler->GetProfilerName())
62     Если (FParse::Param(FCommandLine::Get(), CurProfiler->GetProfilerName()))
64       Записывает в ActiveProfiler значение CurProfiler
68   Ветка препроцессора — #if 0
70     Если (ActiveProfiler != nullptr)
72       Вызывает UE_LOGF(LogExternalProfiler, Log, "Using external profiler: %ls", ActiveProfiler->GetProfilerName())
74     Иначе
76       Вызывает UE_LOGF(LogExternalProfiler, Log, "No external profilers were discovered.  External profiling features will not be available.")
80   Если (ActiveProfiler == nullptr)
82     Объявляет — FString ProfilerName = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_EXTERNAL_PROFILER"));
83     Если (!ProfilerName.IsEmpty())
85       Записывает в ActiveProfiler значение FindProfilerByName(AvailableProfilers, ProfilerName)
89   Если (ActiveProfiler == nullptr)
91     Объявляет — FString ProfilerName = GConfig->GetStr(TEXT("Core.ProfilingDebugging"), TEXT("ExternalProfiler"), GEngineIni);
92     Если (!ProfilerName.IsEmpty())
94       Записывает в ActiveProfiler значение FindProfilerByName(AvailableProfilers, ProfilerName)
99   Записывает в bDidInitialize значение true
102 Возвращает ActiveProfiler
```

<a id="sym-1201396"></a>

## FActiveExternalProfilerBase::SetActiveProfilerRecording

Source/Runtime/Core/Private/ProfilingDebugging/ExternalProfiler.cpp, строка 105 · function

```
bool FActiveExternalProfilerBase::SetActiveProfilerRecording(bool bRecording)
```

AST · строки 105–122

```
107 Объявляет — bool bWasRecording = bIsRecording.exchange(bRecording);
109 Если (FExternalProfiler* Profiler = GetActiveProfiler())
111   Если (bWasRecording && !bRecording)
113     Вызывает Profiler->ProfilerPauseFunction()
115   Иначе
115     Если (!bWasRecording && bRecording)
117       Вызывает Profiler->ProfilerResumeFunction()
121 Возвращает bWasRecording
```

<a id="sym-1201397"></a>

## FActiveExternalProfilerBase::IsActiveProfilerRecording

Source/Runtime/Core/Private/ProfilingDebugging/ExternalProfiler.cpp, строка 124 · function

```
bool FActiveExternalProfilerBase::IsActiveProfilerRecording()
```

Возвращает результат bIsRecording.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает bIsRecording.load(std::memory_order_relaxed)
```

<a id="sym-1201398"></a>

## FActiveExternalProfilerBase::EnableScopedEvents

Source/Runtime/Core/Private/ProfilingDebugging/ExternalProfiler.cpp, строка 129 · function

```
void FActiveExternalProfilerBase::EnableScopedEvents(bool bEnable)
```

AST · строки 129–145

```
131 Объявляет — bool bPreviousEnable = bEnableScopedEvents.exchange(bEnable, std::memory_order_relaxed);
133 Если (bPreviousEnable == bEnable)
135   Завершает вызов без значения
138 Объявляет — FExternalProfiler* Profiler = GetActiveProfiler();
139 Если (!Profiler)
141   Завершает вызов без значения
144 Вызывает Profiler->OnEnableScopedEventsChanged(bEnable)
```

<a id="sym-1201399"></a>

## FActiveExternalProfilerBase::AreScopedEventsEnabled

Source/Runtime/Core/Private/ProfilingDebugging/ExternalProfiler.cpp, строка 147 · function

```
bool FActiveExternalProfilerBase::AreScopedEventsEnabled()
```

Возвращает результат bEnableScopedEvents.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает bEnableScopedEvents.load(std::memory_order_relaxed)
```

<a id="sym-1201400"></a>

## FScopedExternalProfilerBase::StartScopedTimer

Source/Runtime/Core/Private/ProfilingDebugging/ExternalProfiler.cpp, строка 152 · function

```
void FScopedExternalProfilerBase::StartScopedTimer(const bool bWantPause)
```

AST · строки 152–155

```
154 Записывает в bWasRecording значение FActiveExternalProfilerBase::SetActiveProfilerRecording(!bWantPause)
```

<a id="sym-1201401"></a>

## FScopedExternalProfilerBase::StopScopedTimer

Source/Runtime/Core/Private/ProfilingDebugging/ExternalProfiler.cpp, строка 157 · function

```
void FScopedExternalProfilerBase::StopScopedTimer()
```

Передаёт управление FActiveExternalProfilerBase::SetActiveProfilerRecording с аргументами bWasRecording. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает FActiveExternalProfilerBase::SetActiveProfilerRecording(bWasRecording)
```

<a id="sym-1201402"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/ProfilingDebugging/Histogram.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogHistograms)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1201403"></a>

## FHistogram::InitLinear

Source/Runtime/Core/Private/ProfilingDebugging/Histogram.cpp, строка 14 · function

```
void FHistogram::InitLinear(double MinTime,double MaxTime,double BinSize)
```

AST · строки 14–30

```
16 Записывает в SumOfAllMeasures значение 0.0
17 Записывает в CountOfAllMeasures значение 0
18 Записывает в MinimalMeasurement значение DBL_MAX
19 Записывает в MaximalMeasurement значение -DBL_MAX
21 Вызывает Bins.Empty()
23 Объявляет — double CurrentBinMin = MinTime;
24 Цикл с условием — while (CurrentBinMin < MaxTime)
26   Вызывает Bins.Add(FBin(CurrentBinMin, CurrentBinMin + BinSize))
27   Обновляет CurrentBinMin операцией += с BinSize
29 Вызывает Bins.Add(FBin(CurrentBinMin))
```

<a id="sym-1201404"></a>

## FHistogram::InitHitchTracking

Source/Runtime/Core/Private/ProfilingDebugging/Histogram.cpp, строка 32 · function

```
void FHistogram::InitHitchTracking()
```

AST · строки 32–57

```
34 Записывает в SumOfAllMeasures значение 0.0
35 Записывает в CountOfAllMeasures значение 0
36 Записывает в MinimalMeasurement значение DBL_MAX
37 Записывает в MaximalMeasurement значение -DBL_MAX
39 Вызывает Bins.Empty()
41 Вызывает Bins.Add(FBin(0.0, 9.0))
42 Вызывает Bins.Add(FBin(9.0, 17.0))
43 Вызывает Bins.Add(FBin(17.0, 34.0))
44 Вызывает Bins.Add(FBin(34.0, 50.0))
45 Вызывает Bins.Add(FBin(50.0, 67.0))
46 Вызывает Bins.Add(FBin(67.0, 100.0))
47 Вызывает Bins.Add(FBin(100.0, 200.0))
48 Вызывает Bins.Add(FBin(200.0, 300.0))
49 Вызывает Bins.Add(FBin(300.0, 500.0))
50 Вызывает Bins.Add(FBin(500.0, 750.0))
51 Вызывает Bins.Add(FBin(750.0, 1000.0))
52 Вызывает Bins.Add(FBin(1000.0, 1500.0))
53 Вызывает Bins.Add(FBin(1500.0, 2000.0))
54 Вызывает Bins.Add(FBin(2000.0, 2500.0))
55 Вызывает Bins.Add(FBin(2500.0, 5000.0))
56 Вызывает Bins.Add(FBin(5000.0))
```

<a id="sym-1201405"></a>

## FHistogram::InitFromArray

Source/Runtime/Core/Private/ProfilingDebugging/Histogram.cpp, строка 59 · function

```
void FHistogram::InitFromArray(TArrayView<const double> Thresholds)
```

AST · строки 59–79

```
61 Записывает в SumOfAllMeasures значение 0.0
62 Записывает в CountOfAllMeasures значение 0
63 Записывает в MinimalMeasurement значение DBL_MAX
64 Записывает в MaximalMeasurement значение -DBL_MAX
65 Вызывает Bins.Empty()
67 Цикл — for (int32 Index = 0; Index < Thresholds.Num(); ++Index)
69   Объявляет — const int32 NextIndex = Index + 1;
70   Если (NextIndex == Thresholds.Num())
72     Вызывает Bins.Emplace(Thresholds[Index])
74   Иначе
76     Вызывает Bins.Emplace(Thresholds[Index], Thresholds[NextIndex])
```

<a id="sym-1201406"></a>

## FHistogram::Reset

Source/Runtime/Core/Private/ProfilingDebugging/Histogram.cpp, строка 81 · function

```
void FHistogram::Reset()
```

AST · строки 81–92

```
83 Перебор — for (FBin& Bin : Bins)
85   Записывает в Bin.Count значение 0
86   Записывает в Bin.Sum значение 0.0
88 Записывает в SumOfAllMeasures значение 0.0
89 Записывает в CountOfAllMeasures значение 0
90 Записывает в MinimalMeasurement значение DBL_MAX
91 Записывает в MaximalMeasurement значение -DBL_MAX
```

<a id="sym-1201407"></a>

## FHistogram::AddMeasurement

Source/Runtime/Core/Private/ProfilingDebugging/Histogram.cpp, строка 94 · function

```
void FHistogram::AddMeasurement(double ValueForBinning,double MeasurementValue)
```

AST · строки 94–128

```
96 Если (LIKELY(Bins.Num()))
98   Объявляет — FBin& FirstBin = Bins[0];
99   Если (UNLIKELY(ValueForBinning < FirstBin.MinValue))
101     Завершает вызов без значения
104   Цикл — for (int BinIdx = 0, LastBinIdx = Bins.Num() - 1; BinIdx < LastBinIdx; ++BinIdx)
106     Объявляет — FBin& Bin = Bins[BinIdx];
107     Если (Bin.UpperBound > ValueForBinning)
109       Операция — ++Bin.Count
110       Операция — ++CountOfAllMeasures
111       Обновляет Bin.Sum операцией += с MeasurementValue
112       Обновляет SumOfAllMeasures операцией += с MeasurementValue
113       Записывает в MinimalMeasurement значение FMath::Min(MinimalMeasurement, MeasurementValue)
114       Записывает в MaximalMeasurement значение FMath::Max(MaximalMeasurement, MeasurementValue)
115       Завершает вызов без значения
120   Объявляет — FBin& LastBin = Bins.Last();
121   Операция — ++LastBin.Count
122   Операция — ++CountOfAllMeasures
123   Обновляет LastBin.Sum операцией += с MeasurementValue
124   Обновляет SumOfAllMeasures операцией += с MeasurementValue
125   Записывает в MinimalMeasurement значение FMath::Min(MinimalMeasurement, MeasurementValue)
126   Записывает в MaximalMeasurement значение FMath::Max(MaximalMeasurement, MeasurementValue)
```

<a id="sym-1201408"></a>

## FHistogram::DumpToJsonString

Source/Runtime/Core/Private/ProfilingDebugging/Histogram.cpp, строка 130 · function

```
FString FHistogram::DumpToJsonString(TFunctionRef<FString (double,double)> ConvertBinToLabel) const
```

AST · строки 130–149

```
133 Объявляет — FString Result;
134 Если (LIKELY(Bins.Num()))
136   Обновляет Result операцией += с TEXT('[')
137   Цикл — for (int BinIdx = 0, LastBinIdx = Bins.Num() - 1; BinIdx < LastBinIdx+1; ++BinIdx)
139     Объявляет — const FBin& Bin = Bins[BinIdx];
140     Если (BinIdx != 0)
142       Обновляет Result операцией += с TEXT(',')
144     Обновляет Result операцией += с FString::Printf(TEXT("{\"Bin\":\"%s\",\"Count\":%d,\"Sum\":%.5f}"), *ConvertBinToLabel(Bin.MinValue, Bin.UpperBound), Bin.Count, Bin.Sum)
146   Вызывает Result.AppendChar(TEXT(']'))
148 Возвращает Result
```

<a id="sym-1201409"></a>

## FHistogram::DumpToJsonString

Source/Runtime/Core/Private/ProfilingDebugging/Histogram.cpp, строка 151 · function

```
FString FHistogram::DumpToJsonString() const
```

Возвращает результат DumpToJsonString с аргументами &DefaultConvertBinToLabel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает DumpToJsonString(&DefaultConvertBinToLabel)
```

<a id="sym-1201410"></a>

## FHistogram::DumpToJsonString2

Source/Runtime/Core/Private/ProfilingDebugging/Histogram.cpp, строка 156 · function

```
FString FHistogram::DumpToJsonString2(TFunctionRef<FString (double,double)> ConvertBinToLabel) const
```

AST · строки 156–175

```
159 Объявляет — FString Result;
160 Если (LIKELY(Bins.Num()))
162   Обновляет Result операцией += с TEXT('[')
163   Цикл — for (int BinIdx = 0, LastBinIdx = Bins.Num() - 1; BinIdx < LastBinIdx+1; ++BinIdx)
165     Объявляет — const FBin& Bin = Bins[BinIdx];
166     Если (BinIdx != 0)
168       Обновляет Result операцией += с TEXT(',')
170     Обновляет Result операцией += с FString::Printf(TEXT("{\"%s\":{\"Count\":%d,\"Sum\":%.5f}}"), *ConvertBinToLabel(Bin.MinValue, Bin.UpperBound), Bin.Count, Bin.Sum)
172   Вызывает Result.AppendChar(TEXT(']'))
174 Возвращает Result
```

<a id="sym-1201411"></a>

## FHistogram::DumpToJsonString2

Source/Runtime/Core/Private/ProfilingDebugging/Histogram.cpp, строка 177 · function

```
FString FHistogram::DumpToJsonString2() const
```

Возвращает результат DumpToJsonString2 с аргументами &DefaultConvertBinToLabel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает DumpToJsonString2(&DefaultConvertBinToLabel)
```

<a id="sym-1201412"></a>

## FHistogram::DefaultConvertBinToLabel

Source/Runtime/Core/Private/ProfilingDebugging/Histogram.cpp, строка 182 · function

```
FString FHistogram::DefaultConvertBinToLabel(double MinValue,double UpperBound)
```

AST · строки 182–192

```
184 Если (UpperBound >= FLT_MAX)
186   Возвращает FString::Printf(TEXT("%d_Plus"), (int)MinValue)
188 Иначе
190   Возвращает FString::Printf(TEXT("%d_%d"), (int)MinValue, (int)UpperBound)
```

<a id="sym-1201413"></a>

## FHistogram::DumpToLog

Source/Runtime/Core/Private/ProfilingDebugging/Histogram.cpp, строка 194 · function

```
void FHistogram::DumpToLog(const FString & HistogramName)
```

AST · строки 194–222

```
196 Вызывает UE_LOGF(LogHistograms, Log, "Histogram '%ls': %d bins", *HistogramName, Bins.Num())
198 Если (LIKELY(Bins.Num()))
200   Объявляет — double TotalSum = 0;
201   Объявляет — double TotalObservations = 0;
203   Цикл — for (int BinIdx = 0, LastBinIdx = Bins.Num() - 1; BinIdx < LastBinIdx; ++BinIdx)
205     Объявляет — FBin& Bin = Bins[BinIdx];
206     Вызывает UE_LOGF(LogHistograms, Log, "Bin %4.0f - %4.0f: %5d observation(s) which sum up to %f", Bin.MinValue, Bin.UpperBound, Bin.Count, Bin.Sum)
208     Обновляет TotalObservations операцией += с Bin.Count
209     Обновляет TotalSum операцией += с Bin.Sum
212   Объявляет — FBin& LastBin = Bins.Last();
213   Вызывает UE_LOGF(LogHistograms, Log, "Bin %4.0f +     : %5d observation(s) which sum up to %f", LastBin.MinValue, LastBin.Count, LastBin.Sum)
214   Обновляет TotalObservations операцией += с LastBin.Count
215   Обновляет TotalSum операцией += с LastBin.Sum
217   Если (TotalObservations > 0)
219     Вызывает UE_LOGF(LogHistograms, Log, "Average value for observation: %f", TotalSum / TotalObservations)
```

<a id="sym-1201414"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/ProfilingDebugging/HttpTrace.cpp, строка 15 · function

```
HttpChannel,"HTTP dispatcher and request lifecycle events: dispatcher/category creation, request start (URL, priority), chunk range additions, and request completion (status code, content length)." UE_TRACE_EVENT_BEGIN(Http,DispatcherCreated,NoSync)
```

Границы Ctags · строки 15–25

```
22 Операция — UE_TRACE_LOG(Http, DispatcherCreated, HttpChannel) << DispatcherCreated.Dispatcher(Dispatcher) << DispatcherCreated.Name(Name)
```

<a id="sym-1201415"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/ProfilingDebugging/HttpTrace.cpp, строка 28 · function

```
UE_TRACE_EVENT_BEGIN(Http,CategoryCreated,NoSync)
```

Границы Ctags · строки 28–38

```
35 Операция — UE_TRACE_LOG(Http, CategoryCreated, HttpChannel) << CategoryCreated.Category(Category) << CategoryCreated.Name(Name)
```

<a id="sym-1201416"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/ProfilingDebugging/HttpTrace.cpp, строка 41 · function

```
UE_TRACE_EVENT_BEGIN(Http,RequestStarted,NoSync)
```

Границы Ctags · строки 41–59

```
52 Операция — UE_TRACE_LOG(Http, RequestStarted, HttpChannel) << RequestStarted.Dispatcher(Dispatcher) << RequestStarted.Request(Request) << RequestStarted.StartTime(FPlatformTime::Cycles64()) << RequestStarted.Priority(Priority) << RequestStarted.Category(Category) << RequestStarted.Url(Url)
```

<a id="sym-1201417"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/ProfilingDebugging/HttpTrace.cpp, строка 62 · function

```
UE_TRACE_EVENT_BEGIN(Http,ChunkRangeAdded,NoSync)
```

Границы Ctags · строки 62–76

```
71 Операция — UE_TRACE_LOG(Http, ChunkRangeAdded, HttpChannel) << ChunkRangeAdded.Request(Request) << ChunkRangeAdded.Start(Start) << ChunkRangeAdded.End(End) << ChunkRangeAdded.ChunkId(reinterpret_cast<const uint8*>(&ChunkId), uint32(sizeof(FIoChunkId)))
```

<a id="sym-1201418"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/ProfilingDebugging/HttpTrace.cpp, строка 79 · function

```
UE_TRACE_EVENT_BEGIN(Http,RequestCompleted,NoSync)
```

Границы Ctags · строки 79–95

```
89 Операция — UE_TRACE_LOG(Http, RequestCompleted, HttpChannel) << RequestCompleted.Request(Request) << RequestCompleted.CompletionTime(FPlatformTime::Cycles64()) << RequestCompleted.StatusCode(StatusCode) << RequestCompleted.ContentLength(ContentLength) << RequestCompleted.Host(Host)
```

<a id="sym-1201419"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/ProfilingDebugging/InstanceCounter.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogInstanceCount,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1201420"></a>

## FInstanceCountingObject::GetGlobals

Source/Runtime/Core/Private/ProfilingDebugging/InstanceCounter.cpp, строка 21 · function

```
FInstanceCountingObject::FGlobalVars & FInstanceCountingObject::GetGlobals()
```

Границы Ctags · строки 21–28

```
23 Если (Globals == nullptr)
25   Записывает в Globals значение new FGlobalVars()
27 Возвращает *Globals
```

<a id="sym-1201421"></a>

## FInstanceCountingObject::FInstanceCountingObject

Source/Runtime/Core/Private/ProfilingDebugging/InstanceCounter.cpp, строка 30 · function

```
FInstanceCountingObject::FInstanceCountingObject(const TCHAR * InName,bool InLogConstruction)
```

AST · строки 30–35

```
31 Инициализирует — : Name(InName) , DoLog(InLogConstruction)
34 Вызывает IncrementStats()
```

<a id="sym-1201422"></a>

## FInstanceCountingObject::FInstanceCountingObject

Source/Runtime/Core/Private/ProfilingDebugging/InstanceCounter.cpp, строка 37 · function

```
FInstanceCountingObject::FInstanceCountingObject(const FInstanceCountingObject & RHS)
```

AST · строки 37–42

```
38 Инициализирует — : Name(RHS.Name) , DoLog(RHS.DoLog)
41 Вызывает IncrementStats()
```

<a id="sym-1201423"></a>

## FInstanceCountingObject::~FInstanceCountingObject

Source/Runtime/Core/Private/ProfilingDebugging/InstanceCounter.cpp, строка 44 · function

```
FInstanceCountingObject::~FInstanceCountingObject()
```

Передаёт управление DecrementStats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает DecrementStats()
```

<a id="sym-1201424"></a>

## FInstanceCountingObject::IncrementStats

Source/Runtime/Core/Private/ProfilingDebugging/InstanceCounter.cpp, строка 49 · function

```
void FInstanceCountingObject::IncrementStats()
```

AST с фрагментами · строки 49–66

```
51 Объявляет — int32 Count = 0;
54 Объявляет — FScopeLock Lock(&GetGlobals().Mutex);
56 Объявляет — int32& RefCount = GetGlobals().InstanceCounts.FindOrAdd(Name);
58 Операция — RefCount++
59 Записывает в Count значение RefCount
62 Если (DoLog)
64   Вызывает UE_LOG(LogInstanceCount, Log, TEXT("Constructed %s at 0x%08" UPTRINT_X_FMT ", count=%d"), *Name.ToString(), this, Count)
```

<a id="sym-1201425"></a>

## FInstanceCountingObject::DecrementStats

Source/Runtime/Core/Private/ProfilingDebugging/InstanceCounter.cpp, строка 68 · function

```
void FInstanceCountingObject::DecrementStats()
```

AST с фрагментами · строки 68–86

```
70 Объявляет — int32 Count = 0;
73 Вызывает check(Globals)
74 Объявляет — FScopeLock Lock(&Globals->Mutex);
76 Объявляет — int32& RefCount = Globals->InstanceCounts[Name];
78 Операция — RefCount--
79 Записывает в Count значение RefCount
82 Если (DoLog)
84   Вызывает UE_LOG(LogInstanceCount, Log, TEXT("Destructed %s at 0x%08" UPTRINT_X_FMT ", count=%d"), *Name.ToString(), this, Count)
```

<a id="sym-1201426"></a>

## FInstanceCountingObject::GetInstanceCount

Source/Runtime/Core/Private/ProfilingDebugging/InstanceCounter.cpp, строка 88 · function

```
int32 FInstanceCountingObject::GetInstanceCount(const TCHAR * Name)
```

AST · строки 88–93

```
90 Вызывает check(Globals)
91 Объявляет — FScopeLock Lock(&Globals->Mutex);
92 Возвращает Globals->InstanceCounts.FindOrAdd(FName(Name))
```

<a id="sym-1201427"></a>

## FInstanceCountingObject::LogCounts

Source/Runtime/Core/Private/ProfilingDebugging/InstanceCounter.cpp, строка 95 · function

```
void FInstanceCountingObject::LogCounts(FOutputDevice & OutputDevice)
```

AST · строки 95–113

```
97 Если (Globals)
99   Объявляет — FScopeLock Lock(&Globals->Mutex);
101   Если (Globals->InstanceCounts.Num())
103     Вызывает OutputDevice.Logf(TEXT("Manually tracked object counts:"))
105     Перебор — for (const auto& KP : Globals->InstanceCounts)
107       Вызывает OutputDevice.Logf(TEXT("\t%s: %d instances"), *KP.Key.ToString(), KP.Value)
110     Вызывает OutputDevice.Logf(TEXT(""))
```

<a id="sym-1201428"></a>

## UE_TRACE_METADATA_EVENT_DEFINE

Source/Runtime/Core/Private/ProfilingDebugging/IoStoreTrace.cpp, строка 19 · function

```
IoStoreChannel,"I/O dispatcher requests, backend operations, and chunk loading." UE_TRACE_METADATA_EVENT_DEFINE(IoStoreTag)
```

Границы Ctags · строки 19–65

```
61 Операция — UE_TRACE_LOG(IoStore, BackendName, IoStoreChannel) << BackendName.BackendHandle((uint64)IoDispatcherBackend) << BackendName.Name(Name)
```

<a id="sym-1201429"></a>

## FIoStoreTrace::RequestCreate

Source/Runtime/Core/Private/ProfilingDebugging/IoStoreTrace.cpp, строка 67 · function

```
void FIoStoreTrace::RequestCreate(FIoBatch * IoBatch,FIoRequestImpl * IoRequestImpl)
```

AST · строки 67–89

```
69 Объявляет — const uint32 CallstackId = 0;
70 Объявляет — const uint32 ChunkIdHash = GetTypeHash(IoRequestImpl->ChunkId);
72 Ветка препроцессора — #if UE_TRACE_IOSTORE_CAPTURE_CALLSTACKS
73   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(IoStoreChannel))
75     Записывает в CallstackId значение CallstackTrace_GetCurrentId()
79 Операция — UE_TRACE_LOG(IoStore, RequestCreate, IoStoreChannel) << RequestCreate.Cycle(FPlatformTime::Cycles64()) << RequestCreate.RequestHandle((uint64)IoRequestImpl) << RequestCreate.BatchHandle((uint64)IoBatch) << RequestCreate.ChunkIdHash(ChunkIdHash) << RequestCreate.ChunkType((uint8)IoRequestImpl->ChunkId.GetChunkType()) << RequestCreate.CallstackId(CallstackId) << RequestCreate.Offset(IoRequestImpl->Options.GetOffset()) << RequestCreate.Size(IoRequestImpl->Options.GetSize())
```

<a id="sym-1201430"></a>

## FIoStoreTrace::RequestUnresolved

Source/Runtime/Core/Private/ProfilingDebugging/IoStoreTrace.cpp, строка 91 · function

```
void FIoStoreTrace::RequestUnresolved(FIoRequestImpl * IoRequestImpl)
```

AST · строки 91–97

```
93 Операция — UE_TRACE_LOG(IoStore, RequestUnresolved, IoStoreChannel) << RequestUnresolved.Cycle(FPlatformTime::Cycles64()) << RequestUnresolved.RequestHandle((uint64)IoRequestImpl)
```

<a id="sym-1201431"></a>

## FIoStoreTrace::RequestStarted

Source/Runtime/Core/Private/ProfilingDebugging/IoStoreTrace.cpp, строка 99 · function

```
void FIoStoreTrace::RequestStarted(FIoRequestImpl * IoRequestImpl,IIoDispatcherBackend * IoDispatcherBackend)
```

AST · строки 99–106

```
101 Операция — UE_TRACE_LOG(IoStore, RequestStarted, IoStoreChannel) << RequestStarted.Cycle(FPlatformTime::Cycles64()) << RequestStarted.RequestHandle((uint64)IoRequestImpl) << RequestStarted.BackendHandle((uint64)IoDispatcherBackend)
```

<a id="sym-1201432"></a>

## FIoStoreTrace::RequestCompleted

Source/Runtime/Core/Private/ProfilingDebugging/IoStoreTrace.cpp, строка 108 · function

```
void FIoStoreTrace::RequestCompleted(FIoRequestImpl * IoRequestImpl,uint64 Size)
```

AST · строки 108–115

```
110 Операция — UE_TRACE_LOG(IoStore, RequestCompleted, IoStoreChannel) << RequestCompleted.Cycle(FPlatformTime::Cycles64()) << RequestCompleted.RequestHandle((uint64)IoRequestImpl) << RequestCompleted.Size(Size)
```

<a id="sym-1201433"></a>

## FIoStoreTrace::RequestFailed

Source/Runtime/Core/Private/ProfilingDebugging/IoStoreTrace.cpp, строка 117 · function

```
void FIoStoreTrace::RequestFailed(FIoRequestImpl * IoRequestImpl)
```

AST · строки 117–123

```
119 Операция — UE_TRACE_LOG(IoStore, RequestFailed, IoStoreChannel) << RequestFailed.Cycle(FPlatformTime::Cycles64()) << RequestFailed.RequestHandle((uint64)IoRequestImpl)
```

<a id="sym-1201434"></a>

## FScopedLoadTimeAccumulatorTimer::FScopedLoadTimeAccumulatorTimer

Source/Runtime/Core/Private/ProfilingDebugging/LoadTimeTracker.cpp, строка 17 · function

```
FScopedLoadTimeAccumulatorTimer::FScopedLoadTimeAccumulatorTimer(const FName & InTimerName,const FName & InInstanceName)
```

AST · строки 17–19

```
18 Инициализирует — : FScopedDurationTimer(FLoadTimeTracker::Get().IsAccumulating() ? FLoadTimeTracker::Get().GetScopeTimeAccumulator(InTimerName, InInstanceName) : DummyTimer)
19 Пустое тело функции.
```

<a id="sym-1201435"></a>

## FLoadTimeTracker::FLoadTimeTracker

Source/Runtime/Core/Private/ProfilingDebugging/LoadTimeTracker.cpp, строка 21 · function

```
FLoadTimeTracker::FLoadTimeTracker()
```

AST · строки 21–25

```
23 Вызывает ResetRawLoadTimes()
24 Записывает в bAccumulating значение false
```

<a id="sym-1201436"></a>

## FLoadTimeTracker::Get

Source/Runtime/Core/Private/ProfilingDebugging/LoadTimeTracker.cpp, строка 27 · function

```
FLoadTimeTracker & FLoadTimeTracker::Get()
```

Границы Ctags · строки 27–31

```
29 Объявляет — static FLoadTimeTracker Singleton;
30 Возвращает Singleton
```

<a id="sym-1201437"></a>

## FLoadTimeTracker::ReportScopeTime

Source/Runtime/Core/Private/ProfilingDebugging/LoadTimeTracker.cpp, строка 33 · function

```
void FLoadTimeTracker::ReportScopeTime(double ScopeTime,const FName ScopeLabel)
```

AST · строки 33–38

```
35 Вызывает check(IsInGameThread())
36 Объявляет — TArray<double>& LoadTimes = TimeInfo.FindOrAdd(ScopeLabel);
37 Вызывает LoadTimes.Add(ScopeTime)
```

<a id="sym-1201438"></a>

## FLoadTimeTracker::GetScopeTimeAccumulator

Source/Runtime/Core/Private/ProfilingDebugging/LoadTimeTracker.cpp, строка 40 · function

```
double & FLoadTimeTracker::GetScopeTimeAccumulator(const FName & ScopeLabel,const FName & ScopeInstance)
```

Границы Ctags · строки 40–47

```
42 Вызывает check(IsInGameThread())
43 Объявляет — FAccumulatorTracker& Tracker = AccumulatedTimeInfo.FindOrAdd(ScopeLabel);
44 Объявляет — FTimeAndCount& TimeAndCount = Tracker.TimeInfo.FindOrAdd(ScopeInstance);
45 Операция — TimeAndCount.Count++
46 Возвращает TimeAndCount.Time
```

<a id="sym-1201439"></a>

## FLoadTimeTracker::DumpHighLevelLoadTimes

Source/Runtime/Core/Private/ProfilingDebugging/LoadTimeTracker.cpp, строка 49 · function

```
void FLoadTimeTracker::DumpHighLevelLoadTimes() const
```

AST · строки 49–79

```
51 Объявляет — double TotalTime = 0.0;
52 Вызывает UE_LOGF(LogLoad, Log, "------------- Load times -------------")
53 Цикл — for(auto Itr = TimeInfo.CreateConstIterator(); Itr; ++Itr)
55   Объявляет — const FString KeyName = Itr.Key().ToString();
56   Объявляет — const TArray<double>& LoadTimes = Itr.Value();
57   Если (LoadTimes.Num() == 1)
59     Обновляет TotalTime операцией += с Itr.Value()[0]
60     Вызывает UE_LOGF(LogLoad, Log, "%ls: %f", *KeyName, Itr.Value()[0])
62   Иначе
64     Объявляет — double InnerTotal = 0.0;
65     Цикл — for(int Index = 0; Index < LoadTimes.Num(); ++Index)
67       Обновляет InnerTotal операцией += с Itr.Value()[Index]
68       Вызывает UE_LOGF(LogLoad, Log, "%ls[%d]: %f", *KeyName, Index, LoadTimes[Index])
71     Вызывает UE_LOGF(LogLoad, Log, "    Sub-Total: %f", InnerTotal)
73     Обновляет TotalTime операцией += с InnerTotal
77 Вызывает UE_LOGF(LogLoad, Log, "------------- ---------- -------------")
78 Вызывает UE_LOGF(LogLoad, Log, "Total Load times: %f", TotalTime)
```

<a id="sym-1201440"></a>

## FLoadTimeTracker::ResetHighLevelLoadTimes

Source/Runtime/Core/Private/ProfilingDebugging/LoadTimeTracker.cpp, строка 81 · function

```
void FLoadTimeTracker::ResetHighLevelLoadTimes()
```

AST · строки 81–88

```
83 Объявляет — static bool bActuallyReset = !FParse::Param(FCommandLine::Get(), TEXT("NoLoadTrackClear"));
84 Если (bActuallyReset)
86   Вызывает TimeInfo.Reset()
```

<a id="sym-1201441"></a>

## FLoadTimeTracker::DumpRawLoadTimes

Source/Runtime/Core/Private/ProfilingDebugging/LoadTimeTracker.cpp, строка 90 · function

```
void FLoadTimeTracker::DumpRawLoadTimes() const
```

AST · строки 90–227

```
92 Ветка препроцессора — #if ENABLE_LOADTIME_RAW_TIMINGS
93   Вызывает UE_LOGF(LogStreaming, Display, "-------------------------------------------------")
94   Вызывает UE_LOGF(LogStreaming, Display, "Async Loading Stats")
95   Вызывает UE_LOGF(LogStreaming, Display, "-------------------------------------------------")
96   Вызывает UE_LOGF(LogStreaming, Display, "AsyncLoadingTime: %f", AsyncLoadingTime)
97   Вызывает UE_LOGF(LogStreaming, Display, "CreateAsyncPackagesFromQueueTime: %f", CreateAsyncPackagesFromQueueTime)
98   Вызывает UE_LOGF(LogStreaming, Display, "ProcessAsyncLoadingTime: %f", ProcessAsyncLoadingTime)
99   Вызывает UE_LOGF(LogStreaming, Display, "ProcessLoadedPackagesTime: %f", ProcessLoadedPackagesTime)
101   Вызывает UE_LOGF(LogStreaming, Display, "CreateLinkerTime: %f", CreateLinkerTime)
102   Вызывает UE_LOGF(LogStreaming, Display, "FinishLinkerTime: %f", FinishLinkerTime)
103   Вызывает UE_LOGF(LogStreaming, Display, "CreateImportsTime: %f", CreateImportsTime)
104   Вызывает UE_LOGF(LogStreaming, Display, "CreateExportsTime: %f", CreateExportsTime)
105   Вызывает UE_LOGF(LogStreaming, Display, "PreLoadObjectsTime: %f", PreLoadObjectsTime)
106   Вызывает UE_LOGF(LogStreaming, Display, "PostLoadObjectsTime: %f", PostLoadObjectsTime)
107   Вызывает UE_LOGF(LogStreaming, Display, "PostLoadDeferredObjectsTime: %f", PostLoadDeferredObjectsTime)
108   Вызывает UE_LOGF(LogStreaming, Display, "FinishObjectsTime: %f", FinishObjectsTime)
109   Вызывает UE_LOGF(LogStreaming, Display, "MaterialPostLoad: %f", MaterialPostLoad)
110   Вызывает UE_LOGF(LogStreaming, Display, "MaterialInstancePostLoad: %f", MaterialInstancePostLoad)
111   Вызывает UE_LOGF(LogStreaming, Display, "SerializeInlineShaderMaps: %f", SerializeInlineShaderMaps)
112   Вызывает UE_LOGF(LogStreaming, Display, "MaterialSerializeTime: %f", MaterialSerializeTime)
113   Вызывает UE_LOGF(LogStreaming, Display, "MaterialInstanceSerializeTime: %f", MaterialInstanceSerializeTime)
114   Вызывает UE_LOGF(LogStreaming, Display, "")
115   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_CreateLoader: %f", LinkerLoad_CreateLoader)
116   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_SerializePackageFileSummary: %f", LinkerLoad_SerializePackageFileSummary)
117   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_SerializeNameMap: %f", LinkerLoad_SerializeNameMap)
118   Вызывает UE_LOGF(LogStreaming, Display, "\tProcessingEntries: %f", LinkerLoad_SerializeNameMap_ProcessingEntries)
119   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_SerializeGatherableTextDataMap: %f", LinkerLoad_SerializeGatherableTextDataMap)
120   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_SerializeImportMap: %f", LinkerLoad_SerializeImportMap)
121   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_SerializeExportMap: %f", LinkerLoad_SerializeExportMap)
122   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_FixupImportMap: %f", LinkerLoad_FixupImportMap)
123   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_FixupExportMap: %f", LinkerLoad_FixupExportMap)
124   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_SerializeMetaData: %f", LinkerLoad_SerializeMetaData)
125   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_SerializeDependsMap: %f", LinkerLoad_SerializeDependsMap)
126   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_SerializePreloadDependencies: %f", LinkerLoad_SerializePreloadDependencies)
127   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_CreateExportHash: %f", LinkerLoad_CreateExportHash)
128   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_FindExistingExports: %f", LinkerLoad_FindExistingExports)
129   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_FinalizeCreation: %f", LinkerLoad_FinalizeCreation)
131   Вызывает UE_LOGF(LogStreaming, Display, "Package_FinishLinker: %f", Package_FinishLinker)
132   Вызывает UE_LOGF(LogStreaming, Display, "Package_LoadImports: %f", Package_LoadImports)
133   Вызывает UE_LOGF(LogStreaming, Display, "Package_CreateImports: %f", Package_CreateImports)
134   Вызывает UE_LOGF(LogStreaming, Display, "Package_CreateLinker: %f", Package_CreateLinker)
135   Вызывает UE_LOGF(LogStreaming, Display, "Package_CreateExports: %f", Package_CreateExports)
136   Вызывает UE_LOGF(LogStreaming, Display, "Package_PreLoadObjects: %f", Package_PreLoadObjects)
137   Вызывает UE_LOGF(LogStreaming, Display, "Package_ExternalReadDependencies: %f", Package_ExternalReadDependencies)
138   Вызывает UE_LOGF(LogStreaming, Display, "Package_PostLoadObjects: %f", Package_PostLoadObjects)
139   Вызывает UE_LOGF(LogStreaming, Display, "Package_Tick: %f", Package_Tick)
140   Вызывает UE_LOGF(LogStreaming, Display, "Package_CreateAsyncPackagesFromQueue: %f", Package_CreateAsyncPackagesFromQueue)
141   Вызывает UE_LOGF(LogStreaming, Display, "Package_EventIOWait: %f", Package_EventIOWait)
143   Вызывает UE_LOGF(LogStreaming, Display, "TickAsyncLoading_ProcessLoadedPackages: %f", TickAsyncLoading_ProcessLoadedPackages)
145   Вызывает UE_LOGF(LogStreaming, Display, "Package_Temp1: %f", Package_Temp1)
146   Вызывает UE_LOGF(LogStreaming, Display, "Package_Temp2: %f", Package_Temp2)
147   Вызывает UE_LOGF(LogStreaming, Display, "Package_Temp3: %f", Package_Temp3)
148   Вызывает UE_LOGF(LogStreaming, Display, "Package_Temp4: %f", Package_Temp4)
150   Вызывает UE_LOGF(LogStreaming, Display, "Graph_AddNode: %f     %u", Graph_AddNode, Graph_AddNodeCnt)
151   Вызывает UE_LOGF(LogStreaming, Display, "Graph_AddArc: %f     %u", Graph_AddArc, Graph_AddArcCnt)
152   Вызывает UE_LOGF(LogStreaming, Display, "Graph_RemoveNode: %f     %u", Graph_RemoveNode, Graph_RemoveNodeCnt)
153   Вызывает UE_LOGF(LogStreaming, Display, "Graph_RemoveNodeFire: %f     %u", Graph_RemoveNodeFire, Graph_RemoveNodeFireCnt)
154   Вызывает UE_LOGF(LogStreaming, Display, "Graph_DoneAddingPrerequistesFireIfNone: %f     %u", Graph_DoneAddingPrerequistesFireIfNone, Graph_DoneAddingPrerequistesFireIfNoneCnt)
155   Вызывает UE_LOGF(LogStreaming, Display, "Graph_DoneAddingPrerequistesFireIfNoneFire: %f     %u", Graph_DoneAddingPrerequistesFireIfNoneFire, Graph_DoneAddingPrerequistesFireIfNoneFireCnt)
156   Вызывает UE_LOGF(LogStreaming, Display, "Graph_Misc: %f     %u", Graph_Misc, Graph_MiscCnt)
159   Вызывает UE_LOGF(LogStreaming, Display, "TickAsyncLoading_ProcessLoadedPackages: %f", TickAsyncLoading_ProcessLoadedPackages)
160   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_SerializeNameMap_ProcessingEntries: %f", LinkerLoad_SerializeNameMap_ProcessingEntries)
161   Вызывает UE_LOGF(LogStreaming, Display, "FFileCacheHandle_AcquireSlotAndReadLine: %f", FFileCacheHandle_AcquireSlotAndReadLine)
162   Вызывает UE_LOGF(LogStreaming, Display, "FFileCacheHandle_PreloadData: %f", FFileCacheHandle_PreloadData)
163   Вызывает UE_LOGF(LogStreaming, Display, "FFileCacheHandle_ReadData: %f", FFileCacheHandle_ReadData)
164   Вызывает UE_LOGF(LogStreaming, Display, "FTypeLayoutDesc_Find: %f", FTypeLayoutDesc_Find)
165   Вызывает UE_LOGF(LogStreaming, Display, "FMemoryImageResult_ApplyPatchesFromArchive: %f", FMemoryImageResult_ApplyPatchesFromArchive)
166   Вызывает UE_LOGF(LogStreaming, Display, "LoadImports_Event: %f", LoadImports_Event)
167   Вызывает UE_LOGF(LogStreaming, Display, "StartPrecacheRequests: %f", StartPrecacheRequests)
168   Вызывает UE_LOGF(LogStreaming, Display, "MakeNextPrecacheRequestCurrent: %f", MakeNextPrecacheRequestCurrent)
169   Вызывает UE_LOGF(LogStreaming, Display, "FlushPrecacheBuffer: %f", FlushPrecacheBuffer)
170   Вызывает UE_LOGF(LogStreaming, Display, "ProcessImportsAndExports_Event: %f", ProcessImportsAndExports_Event)
171   Вызывает UE_LOGF(LogStreaming, Display, "CreateLinker_CreatePackage: %f", CreateLinker_CreatePackage)
172   Вызывает UE_LOGF(LogStreaming, Display, "CreateLinker_SetFlags: %f", CreateLinker_SetFlags)
173   Вызывает UE_LOGF(LogStreaming, Display, "CreateLinker_FindLinker: %f", CreateLinker_FindLinker)
174   Вызывает UE_LOGF(LogStreaming, Display, "CreateLinker_GetRedirectedName: %f", CreateLinker_GetRedirectedName)
175   Вызывает UE_LOGF(LogStreaming, Display, "CreateLinker_MassagePath: %f", CreateLinker_MassagePath)
176   Вызывает UE_LOGF(LogStreaming, Display, "CreateLinker_DoesExist: %f", CreateLinker_DoesExist)
177   Вызывает UE_LOGF(LogStreaming, Display, "CreateLinker_MissingPackage: %f", CreateLinker_MissingPackage)
178   Вызывает UE_LOGF(LogStreaming, Display, "CreateLinker_CreateLinkerAsync: %f", CreateLinker_CreateLinkerAsync)
179   Вызывает UE_LOGF(LogStreaming, Display, "FPackageName_DoesPackageExist: %f", FPackageName_DoesPackageExist)
180   Вызывает UE_LOGF(LogStreaming, Display, "PreLoadAndSerialize: %f", PreLoadAndSerialize)
181   Вызывает UE_LOGF(LogStreaming, Display, "PostLoad: %f", PostLoad)
182   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_ReconstructImportAndExportMap: %f", LinkerLoad_ReconstructImportAndExportMap)
183   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_PopulateInstancingContext: %f", LinkerLoad_PopulateInstancingContext)
184   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_VerifyImportInner: %f", LinkerLoad_VerifyImportInner)
185   Вызывает UE_LOGF(LogStreaming, Display, "LinkerLoad_LoadAllObjects: %f", LinkerLoad_LoadAllObjects)
186   Вызывает UE_LOGF(LogStreaming, Display, "UObject_Serialize: %f", UObject_Serialize)
187   Вызывает UE_LOGF(LogStreaming, Display, "BulkData_Serialize: %f", BulkData_Serialize)
188   Вызывает UE_LOGF(LogStreaming, Display, "BulkData_SerializeBulkData: %f", BulkData_SerializeBulkData)
189   Вызывает UE_LOGF(LogStreaming, Display, "EndLoad: %f", EndLoad)
190   Вызывает UE_LOGF(LogStreaming, Display, "FTextureReference_InitRHI: %f", FTextureReference_InitRHI)
191   Вызывает UE_LOGF(LogStreaming, Display, "FShaderMapPointerTable_LoadFromArchive: %f", FShaderMapPointerTable_LoadFromArchive)
192   Вызывает UE_LOGF(LogStreaming, Display, "FShaderLibraryInstance_PreloadShaderMap: %f", FShaderLibraryInstance_PreloadShaderMap)
193   Вызывает UE_LOGF(LogStreaming, Display, "LoadShaderResource_Internal: %f", LoadShaderResource_Internal)
194   Вызывает UE_LOGF(LogStreaming, Display, "LoadShaderResource_AddOrDeleteResource: %f", LoadShaderResource_AddOrDeleteResource)
195   Вызывает UE_LOGF(LogStreaming, Display, "FShaderCodeLibrary_LoadResource: %f", FShaderCodeLibrary_LoadResource)
196   Вызывает UE_LOGF(LogStreaming, Display, "FMaterialShaderMapId_Serialize: %f", FMaterialShaderMapId_Serialize)
197   Вызывает UE_LOGF(LogStreaming, Display, "FMaterialShaderMapLayoutCache_CreateLayout: %f", FMaterialShaderMapLayoutCache_CreateLayout)
198   Вызывает UE_LOGF(LogStreaming, Display, "FMaterialShaderMap_IsComplete: %f", FMaterialShaderMap_IsComplete)
199   Вызывает UE_LOGF(LogStreaming, Display, "FMaterialShaderMap_Serialize: %f", FMaterialShaderMap_Serialize)
200   Вызывает UE_LOGF(LogStreaming, Display, "FMaterialResourceProxyReader_Initialize: %f", FMaterialResourceProxyReader_Initialize)
201   Вызывает UE_LOGF(LogStreaming, Display, "FSkeletalMeshVertexClothBuffer_InitRHI: %f", FSkeletalMeshVertexClothBuffer_InitRHI)
202   Вызывает UE_LOGF(LogStreaming, Display, "FSkinWeightVertexBuffer_InitRHI: %f", FSkinWeightVertexBuffer_InitRHI)
203   Вызывает UE_LOGF(LogStreaming, Display, "FStaticMeshVertexBuffer_InitRHI: %f", FStaticMeshVertexBuffer_InitRHI)
204   Вызывает UE_LOGF(LogStreaming, Display, "FStreamableTextureResource_InitRHI: %f", FStreamableTextureResource_InitRHI)
205   Вызывает UE_LOGF(LogStreaming, Display, "FShaderLibraryInstance_PreloadShader: %f", FShaderLibraryInstance_PreloadShader)
206   Вызывает UE_LOGF(LogStreaming, Display, "FShaderMapResource_SharedCode_InitRHI: %f", FShaderMapResource_SharedCode_InitRHI)
207   Вызывает UE_LOGF(LogStreaming, Display, "FStaticMeshInstanceBuffer_InitRHI: %f", FStaticMeshInstanceBuffer_InitRHI)
208   Вызывает UE_LOGF(LogStreaming, Display, "FInstancedStaticMeshVertexFactory_InitRHI: %f", FInstancedStaticMeshVertexFactory_InitRHI)
209   Вызывает UE_LOGF(LogStreaming, Display, "FLocalVertexFactory_InitRHI: %f", FLocalVertexFactory_InitRHI)
210   Вызывает UE_LOGF(LogStreaming, Display, "FLocalVertexFactory_InitRHI_CreateLocalVFUniformBuffer: %f", FLocalVertexFactory_InitRHI_CreateLocalVFUniformBuffer)
211   Вызывает UE_LOGF(LogStreaming, Display, "FSinglePrimitiveStructuredBuffer_InitRHI: %f", FSinglePrimitiveStructuredBuffer_InitRHI)
212   Вызывает UE_LOGF(LogStreaming, Display, "FColorVertexBuffer_InitRHI: %f", FColorVertexBuffer_InitRHI)
213   Вызывает UE_LOGF(LogStreaming, Display, "FFMorphTargetVertexInfoBuffers_InitRHI: %f", FFMorphTargetVertexInfoBuffers_InitRHI)
214   Вызывает UE_LOGF(LogStreaming, Display, "FSlateTexture2DRHIRef_InitDynamicRHI: %f", FSlateTexture2DRHIRef_InitDynamicRHI)
215   Вызывает UE_LOGF(LogStreaming, Display, "FLightmapResourceCluster_InitRHI: %f", FLightmapResourceCluster_InitRHI)
216   Вызывает UE_LOGF(LogStreaming, Display, "UMaterialExpression_Serialize: %f", UMaterialExpression_Serialize)
217   Вызывает UE_LOGF(LogStreaming, Display, "UMaterialExpression_PostLoad: %f", UMaterialExpression_PostLoad)
218   Вызывает UE_LOGF(LogStreaming, Display, "FSlateTextureRenderTarget2DResource_InitDynamicRHI: %f", FSlateTextureRenderTarget2DResource_InitDynamicRHI)
219   Вызывает UE_LOGF(LogStreaming, Display, "VerifyGlobalShaders: %f", VerifyGlobalShaders)
220   Вызывает UE_LOGF(LogStreaming, Display, "FLandscapeVertexBuffer_InitRHI: %f", FLandscapeVertexBuffer_InitRHI)
223   Вызывает UE_LOGF(LogStreaming, Display, "-------------------------------------------------")
```

<a id="sym-1201442"></a>

## FLoadTimeTracker::ResetRawLoadTimes

Source/Runtime/Core/Private/ProfilingDebugging/LoadTimeTracker.cpp, строка 229 · function

```
void FLoadTimeTracker::ResetRawLoadTimes()
```

AST · строки 229–375

```
231 Ветка препроцессора — #if ENABLE_LOADTIME_RAW_TIMINGS
232   Записывает в CreateAsyncPackagesFromQueueTime значение 0.0
233   Записывает в ProcessAsyncLoadingTime значение 0.0
234   Записывает в ProcessLoadedPackagesTime значение 0.0
235   Записывает в SerializeTaggedPropertiesTime значение 0.0
236   Записывает в CreateLinkerTime значение 0.0
237   Записывает в FinishLinkerTime значение 0.0
238   Записывает в CreateImportsTime значение 0.0
239   Записывает в CreateExportsTime значение 0.0
240   Записывает в PreLoadObjectsTime значение 0.0
241   Записывает в PostLoadObjectsTime значение 0.0
242   Записывает в PostLoadDeferredObjectsTime значение 0.0
243   Записывает в FinishObjectsTime значение 0.0
244   Записывает в MaterialPostLoad значение 0.0
245   Записывает в MaterialInstancePostLoad значение 0.0
246   Записывает в SerializeInlineShaderMaps значение 0.0
247   Записывает в MaterialSerializeTime значение 0.0
248   Записывает в MaterialInstanceSerializeTime значение 0.0
249   Записывает в AsyncLoadingTime значение 0.0
250   Записывает в CreateMetaDataTime значение 0.0
252   Записывает в LinkerLoad_CreateLoader значение 0.0
253   Записывает в LinkerLoad_SerializePackageFileSummary значение 0.0
254   Записывает в LinkerLoad_SerializeNameMap значение 0.0
255   Записывает в LinkerLoad_SerializeGatherableTextDataMap значение 0.0
256   Записывает в LinkerLoad_SerializeImportMap значение 0.0
257   Записывает в LinkerLoad_SerializeExportMap значение 0.0
258   Записывает в LinkerLoad_FixupImportMap значение 0.0
259   Записывает в LinkerLoad_FixupExportMap значение 0.0
260   Записывает в LinkerLoad_SerializeMetaData значение 0.0
261   Записывает в LinkerLoad_SerializeDependsMap значение 0.0
262   Записывает в LinkerLoad_SerializePreloadDependencies значение 0.0
263   Записывает в LinkerLoad_CreateExportHash значение 0.0
264   Записывает в LinkerLoad_FindExistingExports значение 0.0
265   Записывает в LinkerLoad_FinalizeCreation значение 0.0
267   Записывает в Package_FinishLinker значение 0.0
268   Записывает в Package_LoadImports значение 0.0
269   Записывает в Package_CreateImports значение 0.0
270   Записывает в Package_CreateLinker значение 0.0
271   Записывает в Package_CreateExports значение 0.0
272   Записывает в Package_PreLoadObjects значение 0.0
273   Записывает в Package_ExternalReadDependencies значение 0.0
274   Записывает в Package_PostLoadObjects значение 0.0
275   Записывает в Package_Tick значение 0.0
276   Записывает в Package_CreateAsyncPackagesFromQueue значение 0.0
277   Записывает в Package_CreateMetaData значение 0.0
278   Записывает в Package_EventIOWait значение 0.0
280   Записывает в Package_Temp1 значение 0.0
281   Записывает в Package_Temp2 значение 0.0
282   Записывает в Package_Temp3 значение 0.0
283   Записывает в Package_Temp4 значение 0.0
285   Записывает в Graph_AddNode значение 0.0
286   Записывает в Graph_AddNodeCnt значение 0
288   Записывает в Graph_AddArc значение 0.0
289   Записывает в Graph_AddArcCnt значение 0
291   Записывает в Graph_RemoveNode значение 0.0
292   Записывает в Graph_RemoveNodeCnt значение 0
294   Записывает в Graph_RemoveNodeFire значение 0.0
295   Записывает в Graph_RemoveNodeFireCnt значение 0
297   Записывает в Graph_DoneAddingPrerequistesFireIfNone значение 0.0
298   Записывает в Graph_DoneAddingPrerequistesFireIfNoneCnt значение 0
300   Записывает в Graph_DoneAddingPrerequistesFireIfNoneFire значение 0.0
301   Записывает в Graph_DoneAddingPrerequistesFireIfNoneFireCnt значение 0
303   Записывает в Graph_Misc значение 0.0
304   Записывает в Graph_MiscCnt значение 0
306   Записывает в TickAsyncLoading_ProcessLoadedPackages значение 0.0
308   Записывает в LinkerLoad_SerializeNameMap_ProcessingEntries значение 0.0
310   Записывает в FFileCacheHandle_AcquireSlotAndReadLine значение 0.0
311   Записывает в FFileCacheHandle_PreloadData значение 0.0
312   Записывает в FFileCacheHandle_ReadData значение 0.0
314   Записывает в FTypeLayoutDesc_Find значение 0.0
316   Записывает в FMemoryImageResult_ApplyPatchesFromArchive значение 0.0
317   Записывает в LoadImports_Event значение 0.0
318   Записывает в StartPrecacheRequests значение 0.0
319   Записывает в MakeNextPrecacheRequestCurrent значение 0.0
320   Записывает в FlushPrecacheBuffer значение 0.0
321   Записывает в ProcessImportsAndExports_Event значение 0.0
322   Записывает в CreateLinker_CreatePackage значение 0.0
323   Записывает в CreateLinker_SetFlags значение 0.0
324   Записывает в CreateLinker_FindLinker значение 0.0
325   Записывает в CreateLinker_GetRedirectedName значение 0.0
326   Записывает в CreateLinker_MassagePath значение 0.0
327   Записывает в CreateLinker_DoesExist значение 0.0
328   Записывает в CreateLinker_MissingPackage значение 0.0
329   Записывает в CreateLinker_CreateLinkerAsync значение 0.0
330   Записывает в FPackageName_DoesPackageExist значение 0.0
331   Записывает в PreLoadAndSerialize значение 0.0
332   Записывает в PostLoad значение 0.0
333   Записывает в LinkerLoad_ReconstructImportAndExportMap значение 0.0
334   Записывает в LinkerLoad_PopulateInstancingContext значение 0.0
335   Записывает в LinkerLoad_VerifyImportInner значение 0.0
336   Записывает в LinkerLoad_LoadAllObjects значение 0.0
337   Записывает в UObject_Serialize значение 0.0
338   Записывает в BulkData_Serialize значение 0.0
339   Записывает в BulkData_SerializeBulkData значение 0.0
340   Записывает в EndLoad значение 0.0
341   Записывает в FTextureReference_InitRHI значение 0.0
342   Записывает в FShaderMapPointerTable_LoadFromArchive значение 0.0
343   Записывает в FShaderLibraryInstance_PreloadShaderMap значение 0.0
344   Записывает в LoadShaderResource_Internal значение 0.0
345   Записывает в LoadShaderResource_AddOrDeleteResource значение 0.0
346   Записывает в FShaderCodeLibrary_LoadResource значение 0.0
347   Записывает в FMaterialShaderMapId_Serialize значение 0.0
348   Записывает в FMaterialShaderMapLayoutCache_CreateLayout значение 0.0
349   Записывает в FMaterialShaderMap_IsComplete значение 0.0
350   Записывает в FMaterialShaderMap_Serialize значение 0.0
351   Записывает в FMaterialResourceProxyReader_Initialize значение 0.0
352   Записывает в FSkeletalMeshVertexClothBuffer_InitRHI значение 0.0
353   Записывает в FSkinWeightVertexBuffer_InitRHI значение 0.0
354   Записывает в FStaticMeshVertexBuffer_InitRHI значение 0.0
355   Записывает в FStreamableTextureResource_InitRHI значение 0.0
356   Записывает в FShaderLibraryInstance_PreloadShader значение 0.0
357   Записывает в FShaderMapResource_SharedCode_InitRHI значение 0.0
358   Записывает в FStaticMeshInstanceBuffer_InitRHI значение 0.0
359   Записывает в FInstancedStaticMeshVertexFactory_InitRHI значение 0.0
360   Записывает в FLocalVertexFactory_InitRHI значение 0.0
361   Записывает в FLocalVertexFactory_InitRHI_CreateLocalVFUniformBuffer значение 0.0
362   Записывает в FSinglePrimitiveStructuredBuffer_InitRHI значение 0.0
363   Записывает в FColorVertexBuffer_InitRHI значение 0.0
364   Записывает в FFMorphTargetVertexInfoBuffers_InitRHI значение 0.0
365   Записывает в FSlateTexture2DRHIRef_InitDynamicRHI значение 0.0
366   Записывает в FLightmapResourceCluster_InitRHI значение 0.0
367   Записывает в UMaterialExpression_Serialize значение 0.0
368   Записывает в UMaterialExpression_PostLoad значение 0.0
369   Записывает в FSlateTextureRenderTarget2DResource_InitDynamicRHI значение 0.0
370   Записывает в VerifyGlobalShaders значение 0.0
371   Записывает в FLandscapeVertexBuffer_InitRHI значение 0.0
```

<a id="sym-1201443"></a>

## FLoadTimeTracker::StartAccumulatedLoadTimes

Source/Runtime/Core/Private/ProfilingDebugging/LoadTimeTracker.cpp, строка 377 · function

```
void FLoadTimeTracker::StartAccumulatedLoadTimes()
```

AST · строки 377–381

```
379 Записывает в bAccumulating значение true
380 Вызывает AccumulatedTimeInfo.Empty()
```

<a id="sym-1201444"></a>

## FLoadTimeTracker::StopAccumulatedLoadTimes

Source/Runtime/Core/Private/ProfilingDebugging/LoadTimeTracker.cpp, строка 383 · function

```
void FLoadTimeTracker::StopAccumulatedLoadTimes()
```

AST · строки 383–412

```
385 Записывает в bAccumulating значение false
387 Вызывает UE_LOGF(LogLoad, Log, "------------- Accumulated Load times -------------")
389 Цикл — for(auto Itr0 = AccumulatedTimeInfo.CreateConstIterator(); Itr0; ++Itr0)
391   Объявляет — double TotalTime = 0.0;
392   Объявляет — uint64 TotalCount = 0;
394   Объявляет — const FString KeyName = Itr0.Key().ToString();
395   Вызывает UE_LOGF(LogLoad, Log, "------------- %ls Times ------------", *KeyName)
396   Вызывает UE_LOGF(LogLoad, Log, "Name Time Count")
398   Цикл — for(auto Itr1 = Itr0.Value().TimeInfo.CreateConstIterator(); Itr1; ++Itr1)
400     Объявляет — const FString InstanceName = Itr1.Key().ToString();
401     Объявляет — const double& LoadTime = Itr1.Value().Time;
402     Объявляет — const uint64& Count = Itr1.Value().Count;
404     Обновляет TotalTime операцией += с LoadTime
405     Обновляет TotalCount операцией += с Count
406     Вызывает UE_LOGF(LogLoad, Log, "%ls %f %llu", *InstanceName, LoadTime, Count)
409   Вызывает UE_LOGF(LogLoad, Log, "Total%ls %f %llu", *KeyName, TotalTime, TotalCount)
410   Вызывает UE_LOGF(LogLoad, Log, "------------------------------------")
```

<a id="sym-1201445"></a>

## MemoryTrace_InitTags

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 23 · prototype

```
UE_TRACE_CHANNEL_DEFINE (MemAllocChannel,"Traces memory allocations and displays them in the Memory Insights Profiler. Optional callstack data is associated using Module + Callstack channels. Optional asset metadata is associated using Metadata + AssetMetadata channels.",true)void MemoryTrace_InitTags(FMalloc *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 401](symbols-1202.md#sym-1201479)

<a id="sym-1201446"></a>

## MemoryTrace_EnableTracePump

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 24 · prototype

```
void MemoryTrace_EnableTracePump()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201485)

<a id="sym-1201447"></a>

## MemoryTrace_InitMemoryProbe

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 27 · prototype

```
void MemoryTrace_InitMemoryProbe()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201448)

<a id="sym-1201448"></a>

## MemoryTrace_InitMemoryProbe

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 29 · function

```
void MemoryTrace_InitMemoryProbe()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1201449"></a>

## UE::Trace::Update

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 61 · prototype

```
void UE::Trace::Update()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 486](symbols-1202.md#sym-1201486) · [строка 1080](symbols-1202.md#sym-1201902)

<a id="sym-1201450"></a>

## UE_TRACE_EVENT_FIELD

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 67 · prototype

```
Memory,Init,NoSync|Important UE_TRACE_EVENT_FIELD(uint64,PageSize)
```

[Одноимённые определения макроса](macros.md#macro-1992)

<a id="sym-1201451"></a>

## FMallocWrapper::FMallocWrapper

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 185 · prototype

```
FMallocWrapper::FMallocWrapper(FMalloc * InMalloc)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201469)

<a id="sym-1201452"></a>

## FMallocWrapper::GetActualAlignment

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 195 · prototype

```
uint32 FMallocWrapper::GetActualAlignment(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201470)

<a id="sym-1201453"></a>

## FMallocWrapper::Malloc

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 197 · prototype

```
void * FMallocWrapper::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201471)

<a id="sym-1201454"></a>

## FMallocWrapper::Realloc

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 198 · prototype

```
void * FMallocWrapper::Realloc(void * PrevAddress,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201472)

<a id="sym-1201455"></a>

## FMallocWrapper::Free

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 199 · prototype

```
void FMallocWrapper::Free(void * Address)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201473)

<a id="sym-1201456"></a>

## FMallocWrapper::IsInternallyThreadSafe

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 200 · function

```
bool FMallocWrapper::IsInternallyThreadSafe() const
```

Возвращает результат InnerMalloc->IsInternallyThreadSafe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает InnerMalloc->IsInternallyThreadSafe()
```

<a id="sym-1201457"></a>

## FMallocWrapper::UpdateStats

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 201 · function

```
void FMallocWrapper::UpdateStats()
```

Передаёт управление InnerMalloc->UpdateStats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 201–201

```
201 Вызывает InnerMalloc->UpdateStats()
```

<a id="sym-1201458"></a>

## FMallocWrapper::GetAllocatorStats

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 202 · function

```
void FMallocWrapper::GetAllocatorStats(FGenericMemoryStats & Out)
```

Передаёт управление InnerMalloc->GetAllocatorStats с аргументами Out. Сам вызов записан как отдельная инструкция.

AST · строки 202–202

```
202 Вызывает InnerMalloc->GetAllocatorStats(Out)
```

<a id="sym-1201459"></a>

## FMallocWrapper::DumpAllocatorStats

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 203 · function

```
void FMallocWrapper::DumpAllocatorStats(FOutputDevice & Ar)
```

Передаёт управление InnerMalloc->DumpAllocatorStats с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 203–203

```
203 Вызывает InnerMalloc->DumpAllocatorStats(Ar)
```

<a id="sym-1201460"></a>

## FMallocWrapper::ValidateHeap

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 204 · function

```
bool FMallocWrapper::ValidateHeap()
```

Возвращает результат InnerMalloc->ValidateHeap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает InnerMalloc->ValidateHeap()
```

<a id="sym-1201461"></a>

## FMallocWrapper::GetAllocationSize

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 205 · function

```
bool FMallocWrapper::GetAllocationSize(void * Address,SIZE_T & SizeOut)
```

Возвращает результат InnerMalloc->GetAllocationSize с аргументами Address, SizeOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает InnerMalloc->GetAllocationSize(Address, SizeOut)
```

<a id="sym-1201462"></a>

## FMallocWrapper::SetupTLSCachesOnCurrentThread

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 206 · function

```
void FMallocWrapper::SetupTLSCachesOnCurrentThread()
```

Возвращает результат InnerMalloc->SetupTLSCachesOnCurrentThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает InnerMalloc->SetupTLSCachesOnCurrentThread()
```

<a id="sym-1201463"></a>

## FMallocWrapper::MarkTLSCachesAsUsedOnCurrentThread

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 207 · function

```
void FMallocWrapper::MarkTLSCachesAsUsedOnCurrentThread()
```

Передаёт управление InnerMalloc->MarkTLSCachesAsUsedOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 207–207

```
207 Вызывает InnerMalloc->MarkTLSCachesAsUsedOnCurrentThread()
```

<a id="sym-1201464"></a>

## FMallocWrapper::MarkTLSCachesAsUnusedOnCurrentThread

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 208 · function

```
void FMallocWrapper::MarkTLSCachesAsUnusedOnCurrentThread()
```

Передаёт управление InnerMalloc->MarkTLSCachesAsUnusedOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 208–208

```
208 Вызывает InnerMalloc->MarkTLSCachesAsUnusedOnCurrentThread()
```

<a id="sym-1201465"></a>

## FMallocWrapper::OnMallocInitialized

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 209 · function

```
void FMallocWrapper::OnMallocInitialized()
```

Передаёт управление InnerMalloc->OnMallocInitialized без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 209–209

```
209 Вызывает InnerMalloc->OnMallocInitialized()
```

<a id="sym-1201466"></a>

## FMallocWrapper::OnPreFork

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 210 · function

```
void FMallocWrapper::OnPreFork()
```

Передаёт управление InnerMalloc->OnPreFork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 210–210

```
210 Вызывает InnerMalloc->OnPreFork()
```

<a id="sym-1201467"></a>

## FMallocWrapper::OnPostFork

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 211 · function

```
void FMallocWrapper::OnPostFork()
```

Передаёт управление InnerMalloc->OnPostFork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 211–211

```
211 Вызывает InnerMalloc->OnPostFork()
```

<a id="sym-1201468"></a>

## FMallocWrapper::GetDescriptiveName

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 212 · function

```
const TCHAR * FMallocWrapper::GetDescriptiveName()
```

Возвращает результат InnerMalloc->GetDescriptiveName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает InnerMalloc->GetDescriptiveName()
```

<a id="sym-1201469"></a>

## FMallocWrapper::FMallocWrapper

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 218 · function

```
FMallocWrapper::FMallocWrapper(FMalloc * InMalloc)
```

AST · строки 218–221

```
219 Инициализирует — : InnerMalloc(InMalloc)
220 Пустое тело функции.
```

<a id="sym-1201470"></a>

## FMallocWrapper::GetActualAlignment

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 224 · function

```
uint32 FMallocWrapper::GetActualAlignment(SIZE_T Size,uint32 Alignment)
```

AST · строки 224–229

```
227 Объявляет — uint32 DefaultAlignment = 8 << uint32(Size >= 16);
228 Возвращает (Alignment < DefaultAlignment) ? DefaultAlignment : Alignment
```

<a id="sym-1201471"></a>

## FMallocWrapper::Malloc

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 232 · function

```
void * FMallocWrapper::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 232–240

```
234 Объявляет — uint32 ActualAlignment = GetActualAlignment(Size, Alignment);
235 Объявляет — void* Address = InnerMalloc->Malloc(Size, Alignment);
237 Вызывает MemoryTrace_Alloc((uint64)Address, Size, ActualAlignment)
239 Возвращает Address
```

<a id="sym-1201472"></a>

## FMallocWrapper::Realloc

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 243 · function

```
void * FMallocWrapper::Realloc(void * PrevAddress,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 243–259

```
246 Если (PrevAddress == nullptr)
248   Возвращает Malloc(NewSize, Alignment)
251 Вызывает MemoryTrace_ReallocFree((uint64)PrevAddress)
253 Объявляет — void* RetAddress = InnerMalloc->Realloc(PrevAddress, NewSize, Alignment);
255 Записывает в Alignment значение GetActualAlignment(NewSize, Alignment)
256 Вызывает MemoryTrace_ReallocAlloc((uint64)RetAddress, NewSize, Alignment)
258 Возвращает RetAddress
```

<a id="sym-1201473"></a>

## FMallocWrapper::Free

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 262 · function

```
void FMallocWrapper::Free(void * Address)
```

AST · строки 262–274

```
264 Если (Address == nullptr)
266   Завершает вызов без значения
269 Вызывает MemoryTrace_Free((uint64)Address)
271 Объявляет — void* InnerAddress = Address;
273 Возвращает InnerMalloc->Free(InnerAddress)
```

<a id="sym-1201474"></a>

## FUndestructed::Construct

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 282 · function

```
void FUndestructed::Construct(ArgTypes...Args)
```

AST · строки 282–286

```
284 Операция — ::new (Buffer) T(Args...)
285 Записывает в bIsConstructed значение true
```

<a id="sym-1201475"></a>

## FUndestructed::IsConstructed

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 288 · function

```
bool FUndestructed::IsConstructed() const
```

AST · строки 288–291

```
290 Возвращает bIsConstructed
```

<a id="sym-1201476"></a>

## FUndestructed::operator &

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 293 · function

```
T * FUndestructed::operator &()
```

AST · строки 293–293

```
293 Возвращает (T*)Buffer
```

<a id="sym-1201477"></a>

## FUndestructed::operator ->

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 294 · function

```
T * FUndestructed::operator ->()
```

AST · строки 294–294

```
294 Возвращает (T*)Buffer
```

<a id="sym-1201478"></a>

## MemoryTrace_ShouldEnable

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 306 · function

```
EMemoryTraceInit MemoryTrace_ShouldEnable(int32 ArgC,const ArgCharType * const * ArgV)
```

AST · строки 306–374

```
308 Объявляет — EMemoryTraceInit Mode = EMemoryTraceInit::Disabled;
310 Цикл — for (int32 ArgIndex = 1; ArgIndex < ArgC; ArgIndex++)
312   Объявляет — const ArgCharType* Arg = ArgV[ArgIndex];
313   Объявляет — TStringView<ArgCharType> ArgView(Arg);
318   Объявляет — int32 ArgStart = INDEX_NONE;
319   Цикл с условием — while (ArgView.FindChar(CHARTEXT(ArgCharType, '-'), ArgStart))
321     Вызывает ArgView.RightChopInline(ArgStart)
323     Объявляет — int32 SpacePos = INDEX_NONE;
324     Вызывает ArgView.FindChar(CHARTEXT(ArgCharType, ' '), SpacePos)
325     Объявляет — TStringView<ArgCharType> SubArg = (SpacePos == INDEX_NONE) ? ArgView : ArgView.Left(SpacePos);
327     Если (SubArg.Left(7).Equals(CHARTEXTVIEW(ArgCharType, "-trace="), ESearchCase::IgnoreCase))
329       Объявляет — TStringView<ArgCharType> ChannelsOrPresets = SubArg.RightChop(7);
331       Цикл с условием — while (!ChannelsOrPresets.IsEmpty())
333         Объявляет — int32 CommaPos = INDEX_NONE;
334         Вызывает ChannelsOrPresets.FindChar(CHARTEXT(ArgCharType, ','), CommaPos)
335         Объявляет — TStringView<ArgCharType> Channel = (CommaPos == INDEX_NONE) ? ChannelsOrPresets : ChannelsOrPresets.Left(CommaPos);
337         Если (Channel.Equals(CHARTEXTVIEW(ArgCharType, "memalloc"), ESearchCase::IgnoreCase))
339           Обновляет Mode операцией |= с EMemoryTraceInit::AllocEvents
341           Обновляет Mode операцией |= с EMemoryTraceInit::Tags
343         Иначе
343           Если (Channel.Equals(CHARTEXTVIEW(ArgCharType, "callstack"), ESearchCase::IgnoreCase))
345             Обновляет Mode операцией |= с EMemoryTraceInit::Callstacks
347           Иначе
347             Если (Channel.Equals(CHARTEXTVIEW(ArgCharType, "memtag"), ESearchCase::IgnoreCase))
351             Иначе
351               Если (Channel.Equals(CHARTEXTVIEW(ArgCharType, "probing"), ESearchCase::IgnoreCase))
353                 Обновляет Mode операцией |= с EMemoryTraceInit::Probing
355               Иначе
355                 Если (Channel.Equals(CHARTEXTVIEW(ArgCharType, "memory"), ESearchCase::IgnoreCase))
357                   Обновляет Mode операцией |= с EMemoryTraceInit::Full
359                 Иначе
359                   Если (Channel.Equals(CHARTEXTVIEW(ArgCharType, "memory_light"), ESearchCase::IgnoreCase))
361                     Обновляет Mode операцией |= с EMemoryTraceInit::Light
364         Вызывает ChannelsOrPresets.RightChopInline(Channel.Len() + 1)
369     Вызывает ArgView.RightChopInline(FMath::Max(SubArg.Len(),1))
373 Возвращает Mode
```

<a id="sym-1201479"></a>

## MemoryTrace_CreateInternal

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 377 · function

```
FMalloc * MemoryTrace_CreateInternal(FMalloc * InMalloc,EMemoryTraceInit Mode)
```

AST · строки 377–416

```
381 Если (!EnumHasAnyFlags(Mode, EMemoryTraceInit::AllocEvents))
383   Возвращает InMalloc
393 Вызывает atexit([]() { MemoryTrace_EnableTracePump(); })
395 Вызывает GTraceMalloc.Construct(InMalloc)
399 Если (EnumHasAnyFlags(Mode, EMemoryTraceInit::Tags))
401   Вызывает MemoryTrace_InitTags(&GTraceMalloc)
403 Если (EnumHasAnyFlags(Mode, EMemoryTraceInit::Callstacks))
405   Вызывает CallstackTrace_Create(&GTraceMalloc)
407 Если (EnumHasAnyFlags(Mode, EMemoryTraceInit::Probing))
409   Вызывает MemoryTrace_InitMemoryProbe()
412 Объявляет — static FUndestructed<FMallocWrapper> SMallocWrapper;
413 Вызывает SMallocWrapper.Construct(InMalloc)
415 Возвращает &SMallocWrapper
```

<a id="sym-1201480"></a>

## MemoryTrace_CreateInternal::__anon04d748780202

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 393 · function

```
MemoryTrace_CreateInternal::__anon04d748780202()
```

Лямбда AST · строки 393–393

```
393 Захват лямбды — []
393 Вызывает MemoryTrace_EnableTracePump()
```

<a id="sym-1201481"></a>

## MemoryTrace_CreateInternal

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 419 · function

```
FMalloc * MemoryTrace_CreateInternal(FMalloc * InMalloc,int32 ArgC,const WIDECHAR * const * ArgV)
```

AST · строки 419–423

```
421 Объявляет — const EMemoryTraceInit Mode = MemoryTrace_ShouldEnable(ArgC, ArgV);
422 Возвращает MemoryTrace_CreateInternal(InMalloc, Mode)
```

<a id="sym-1201482"></a>

## MemoryTrace_CreateInternal

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 426 · function

```
FMalloc * MemoryTrace_CreateInternal(FMalloc * InMalloc,int32 ArgC,const ANSICHAR * const * ArgV)
```

AST · строки 426–430

```
428 Объявляет — const EMemoryTraceInit Mode = MemoryTrace_ShouldEnable(ArgC, ArgV);
429 Возвращает MemoryTrace_CreateInternal(InMalloc, Mode)
```

<a id="sym-1201483"></a>

## MemoryTrace_Initialize

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 433 · function

```
void MemoryTrace_Initialize()
```

AST · строки 433–460

```
436 Записывает в GTraceAllowed значение true
438 Объявляет — const FPlatformMemoryConstants& MemoryConstants = FPlatformMemory::GetConstants();
440 Операция — UE_TRACE_LOG(Memory, Init, MemAllocChannel) << Init.PageSize(MemoryConstants.PageSize) << Init.MarkerPeriod(MarkerSamplePeriod + 1) << Init.Version(MemoryTraceVersion) << Init.MinAlignment(uint8(MIN_ALIGNMENT)) << Init.SizeShift(uint8(SizeShift))
447 Объявляет — const HeapId SystemRootHeap = MemoryTrace_RootHeapSpec(TEXT("System memory"));
448 Вызывает check(SystemRootHeap == EMemoryTraceRootHeap::SystemMemory)
449 Объявляет — const HeapId VideoRootHeap = MemoryTrace_RootHeapSpec(TEXT("Video memory"));
450 Вызывает check(VideoRootHeap == EMemoryTraceRootHeap::VideoMemory)
452 Операция — static_assert((1 << SizeShift) - 1 <= MIN_ALIGNMENT, "Not enough bits to pack size fields");
454 Ветка препроцессора — #if !UE_MEMORY_TRACE_LATE_INIT
458   Вызывает CallstackTrace_Initialize()
```

<a id="sym-1201484"></a>

## MemoryTrace_IsActive

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 463 · function

```
bool MemoryTrace_IsActive()
```

AST · строки 463–466

```
465 Возвращает GTraceAllowed
```

<a id="sym-1201485"></a>

## MemoryTrace_EnableTracePump

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 469 · function

```
void MemoryTrace_EnableTracePump()
```

Выполняет присваивание GDoPumpTrace из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 469–472

```
471 Записывает в GDoPumpTrace значение true
```

<a id="sym-1201486"></a>

## MemoryTrace_UpdateInternal

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 475 · function

```
void MemoryTrace_UpdateInternal()
```

AST · строки 475–488

```
477 Объявляет — const uint32 TheCount = GMarkerCounter.fetch_add(1, std::memory_order_relaxed);
478 Если ((TheCount & MarkerSamplePeriod) == 0)
480   Операция — UE_TRACE_LOG(Memory, Marker, MemAllocChannel) << Marker.Cycle(FPlatformTime::Cycles64())
484 Если (GDoPumpTrace)
486   Вызывает UE::Trace::Update()
```

<a id="sym-1201487"></a>

## MemoryTrace_Alloc

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 491 · function

```
void MemoryTrace_Alloc(uint64 Address,uint64 Size,uint32 Alignment,HeapId RootHeap,uint32 ExternalCallstackId)
```

AST · строки 491–539

```
493 Если (!GTraceAllowed)
495   Завершает вызов без значения
498 Вызывает checkSlow(RootHeap < 16)
500 Объявляет — const uint32 AlignmentPow2 = uint32(FPlatformMath::CountTrailingZeros(Alignment));
501 Объявляет — const uint32 Alignment_SizeLower = (AlignmentPow2 << SizeShift) | uint32(Size & ((1 << SizeShift) - 1));
502 Объявляет — const uint32 CallstackId = ExternalCallstackId ? ExternalCallstackId : GDoNotAllocateInTrace ? 0 : CallstackTrace_GetCurrentId();
504 Выбор ветви — switch (RootHeap)
506   Ветка EMemoryTraceRootHeap::SystemMemory
508     Операция — UE_TRACE_LOG(Memory, AllocSystem, MemAllocChannel) << AllocSystem.Address(uint64(Address)) << AllocSystem.CallstackId(CallstackId) << AllocSystem.Size(uint32(Size >> SizeShift)) << AllocSystem.AlignmentPow2_SizeLower(uint8(Alignment_SizeLower))
513     Выходит из ближайшего цикла или switch — break;
516   Ветка EMemoryTraceRootHeap::VideoMemory
518     Операция — UE_TRACE_LOG(Memory, AllocVideo, MemAllocChannel) << AllocVideo.Address(uint64(Address)) << AllocVideo.CallstackId(CallstackId) << AllocVideo.Size(uint32(Size >> SizeShift)) << AllocVideo.AlignmentPow2_SizeLower(uint8(Alignment_SizeLower))
523     Выходит из ближайшего цикла или switch — break;
526   Ветка default
528     Операция — UE_TRACE_LOG(Memory, Alloc, MemAllocChannel) << Alloc.Address(uint64(Address)) << Alloc.CallstackId(CallstackId) << Alloc.Size(uint32(Size >> SizeShift)) << Alloc.AlignmentPow2_SizeLower(uint8(Alignment_SizeLower)) << Alloc.RootHeap(uint8(RootHeap))
534     Выходит из ближайшего цикла или switch — break;
538 Вызывает MemoryTrace_UpdateInternal()
```

<a id="sym-1201488"></a>

## MemoryTrace_Free

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 542 · function

```
void MemoryTrace_Free(uint64 Address,HeapId RootHeap,uint32 ExternalCallstackId)
```

AST · строки 542–580

```
544 Если (!GTraceAllowed)
546   Завершает вызов без значения
549 Вызывает checkSlow(RootHeap < 16)
551 Объявляет — const uint32 CallstackId = ExternalCallstackId ? ExternalCallstackId : GDoNotAllocateInTrace ? 0 : CallstackTrace_GetCurrentId();
553 Выбор ветви — switch (RootHeap)
555   Ветка EMemoryTraceRootHeap::SystemMemory
557     Операция — UE_TRACE_LOG(Memory, FreeSystem, MemAllocChannel) << FreeSystem.Address(uint64(Address)) << FreeSystem.CallstackId(CallstackId)
560     Выходит из ближайшего цикла или switch — break;
562   Ветка EMemoryTraceRootHeap::VideoMemory
564     Операция — UE_TRACE_LOG(Memory, FreeVideo, MemAllocChannel) << FreeVideo.Address(uint64(Address)) << FreeVideo.CallstackId(CallstackId)
567     Выходит из ближайшего цикла или switch — break;
569   Ветка default
571     Операция — UE_TRACE_LOG(Memory, Free, MemAllocChannel) << Free.Address(uint64(Address)) << Free.CallstackId(CallstackId) << Free.RootHeap(uint8(RootHeap))
575     Выходит из ближайшего цикла или switch — break;
579 Вызывает MemoryTrace_UpdateInternal()
```

<a id="sym-1201489"></a>

## MemoryTrace_ReallocAlloc

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 583 · function

```
void MemoryTrace_ReallocAlloc(uint64 Address,uint64 Size,uint32 Alignment,HeapId RootHeap,uint32 ExternalCallstackId)
```

AST · строки 583–621

```
585 Если (!GTraceAllowed)
587   Завершает вызов без значения
590 Вызывает checkSlow(RootHeap < 16)
592 Объявляет — const uint32 AlignmentPow2 = uint32(FPlatformMath::CountTrailingZeros(Alignment));
593 Объявляет — const uint32 Alignment_SizeLower = (AlignmentPow2 << SizeShift) | uint32(Size & ((1 << SizeShift) - 1));
594 Объявляет — const uint32 CallstackId = ExternalCallstackId ? ExternalCallstackId : GDoNotAllocateInTrace ? 0 : CallstackTrace_GetCurrentId();
596 Выбор ветви — switch (RootHeap)
598   Ветка EMemoryTraceRootHeap::SystemMemory
600     Операция — UE_TRACE_LOG(Memory, ReallocAllocSystem, MemAllocChannel) << ReallocAllocSystem.Address(uint64(Address)) << ReallocAllocSystem.CallstackId(CallstackId) << ReallocAllocSystem.Size(uint32(Size >> SizeShift)) << ReallocAllocSystem.AlignmentPow2_SizeLower(uint8(Alignment_SizeLower))
605     Выходит из ближайшего цикла или switch — break;
608   Ветка default
610     Операция — UE_TRACE_LOG(Memory, ReallocAlloc, MemAllocChannel) << ReallocAlloc.Address(uint64(Address)) << ReallocAlloc.CallstackId(CallstackId) << ReallocAlloc.Size(uint32(Size >> SizeShift)) << ReallocAlloc.AlignmentPow2_SizeLower(uint8(Alignment_SizeLower)) << ReallocAlloc.RootHeap(uint8(RootHeap))
616     Выходит из ближайшего цикла или switch — break;
620 Вызывает MemoryTrace_UpdateInternal()
```

<a id="sym-1201490"></a>

## MemoryTrace_ReallocFree

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 624 · function

```
void MemoryTrace_ReallocFree(uint64 Address,HeapId RootHeap,uint32 ExternalCallstackId)
```

AST · строки 624–656

```
626 Если (!GTraceAllowed)
628   Завершает вызов без значения
631 Вызывает checkSlow(RootHeap < 16)
633 Объявляет — const uint32 CallstackId = ExternalCallstackId ? ExternalCallstackId : GDoNotAllocateInTrace ? 0 : CallstackTrace_GetCurrentId();
635 Выбор ветви — switch (RootHeap)
637   Ветка EMemoryTraceRootHeap::SystemMemory
639     Операция — UE_TRACE_LOG(Memory, ReallocFreeSystem, MemAllocChannel) << ReallocFreeSystem.Address(uint64(Address)) << ReallocFreeSystem.CallstackId(CallstackId)
642     Выходит из ближайшего цикла или switch — break;
645   Ветка default
647     Операция — UE_TRACE_LOG(Memory, ReallocFree, MemAllocChannel) << ReallocFree.Address(uint64(Address)) << ReallocFree.CallstackId(CallstackId) << ReallocFree.RootHeap(uint8(RootHeap))
651     Выходит из ближайшего цикла или switch — break;
655 Вызывает MemoryTrace_UpdateInternal()
```

<a id="sym-1201491"></a>

## MemoryTrace_UpdateAlloc

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 659 · function

```
void MemoryTrace_UpdateAlloc(uint64 Address,HeapId RootHeap,uint32 ExternalCallstackId)
```

AST · строки 659–676

```
661 Если (!GTraceAllowed)
663   Завершает вызов без значения
666 Вызывает checkSlow(RootHeap < 16)
668 Объявляет — const uint32 CallstackId = ExternalCallstackId ? ExternalCallstackId : GDoNotAllocateInTrace ? 0 : CallstackTrace_GetCurrentId();
670 Операция — UE_TRACE_LOG(Memory, UpdateAlloc, MemAllocChannel) << UpdateAlloc.Address(uint64(Address)) << UpdateAlloc.CallstackId(CallstackId) << UpdateAlloc.RootHeap(uint8(RootHeap))
675 Вызывает MemoryTrace_UpdateInternal()
```

<a id="sym-1201492"></a>

## MemoryTrace_SwapOp

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 679 · function

```
void MemoryTrace_SwapOp(uint64 PageAddress,EMemoryTraceSwapOperation SwapOperation,uint32 CompressedSize,uint32 CallstackId)
```

AST · строки 679–693

```
681 Если (!GTraceAllowed)
683   Завершает вызов без значения
686 Операция — UE_TRACE_LOG(Memory, MemorySwapOp, MemAllocChannel) << MemorySwapOp.Address(PageAddress) << MemorySwapOp.CallstackId(CallstackId) << MemorySwapOp.CompressedSize(CompressedSize) << MemorySwapOp.SwapOp((uint8)SwapOperation)
692 Вызывает MemoryTrace_UpdateInternal()
```

<a id="sym-1201493"></a>

## MemoryTrace_HeapSpec

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 696 · function

```
HeapId MemoryTrace_HeapSpec(HeapId ParentId,const TCHAR * Name,EMemoryTraceHeapFlags Flags)
```

AST · строки 696–716

```
698 Если (!GTraceAllowed)
700   Возвращает 0
703 Объявляет — static std::atomic<HeapId> HeapIdCount(EMemoryTraceRootHeap::EndReserved + 1);
704 Объявляет — const HeapId Id = HeapIdCount.fetch_add(1);
705 Объявляет — const uint32 NameLen = FCString::Strlen(Name);
706 Объявляет — const uint32 DataSize = NameLen * sizeof(TCHAR);
707 Вызывает check(ParentId < Id)
709 Операция — UE_TRACE_LOG(Memory, HeapSpec, MemAllocChannel, DataSize) << HeapSpec.Id(Id) << HeapSpec.ParentId(ParentId) << HeapSpec.Name(Name, NameLen) << HeapSpec.Flags(uint16(Flags))
715 Возвращает Id
```

<a id="sym-1201494"></a>

## MemoryTrace_RootHeapSpec

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 719 · function

```
HeapId MemoryTrace_RootHeapSpec(const TCHAR * Name,EMemoryTraceHeapFlags Flags)
```

AST · строки 719–740

```
721 Если (!GTraceAllowed)
723   Возвращает 0
726 Объявляет — static std::atomic<HeapId> RootHeapCount(0);
727 Объявляет — const HeapId Id = RootHeapCount.fetch_add(1);
728 Вызывает check(Id <= EMemoryTraceRootHeap::EndReserved)
730 Объявляет — const uint32 NameLen = FCString::Strlen(Name);
731 Объявляет — const uint32 DataSize = NameLen * sizeof(TCHAR);
733 Операция — UE_TRACE_LOG(Memory, HeapSpec, MemAllocChannel, DataSize) << HeapSpec.Id(Id) << HeapSpec.ParentId(HeapId(~0)) << HeapSpec.Name(Name, NameLen) << HeapSpec.Flags(uint16(EMemoryTraceHeapFlags::Root|Flags))
739 Возвращает Id
```

<a id="sym-1201495"></a>

## MemoryTrace_MarkAllocAsHeap

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 743 · function

```
void MemoryTrace_MarkAllocAsHeap(uint64 Address,HeapId Heap,EMemoryTraceHeapAllocationFlags Flags,uint32 ExternalCallstackId)
```

AST · строки 743–757

```
745 Если (!GTraceAllowed)
747   Завершает вызов без значения
750 Объявляет — const uint32 CallstackId = ExternalCallstackId ? ExternalCallstackId : GDoNotAllocateInTrace ? 0 : CallstackTrace_GetCurrentId();
752 Операция — UE_TRACE_LOG(Memory, HeapMarkAlloc, MemAllocChannel) << HeapMarkAlloc.Address(uint64(Address)) << HeapMarkAlloc.CallstackId(CallstackId) << HeapMarkAlloc.Flags(uint16(EMemoryTraceHeapAllocationFlags::Heap | Flags)) << HeapMarkAlloc.Heap(Heap)
```

<a id="sym-1201496"></a>

## MemoryTrace_UnmarkAllocAsHeap

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 760 · function

```
void MemoryTrace_UnmarkAllocAsHeap(uint64 Address,HeapId Heap,uint32 ExternalCallstackId)
```

AST · строки 760–774

```
762 Если (!GTraceAllowed)
764   Завершает вызов без значения
767 Объявляет — const uint32 CallstackId = ExternalCallstackId ? ExternalCallstackId : GDoNotAllocateInTrace ? 0 : CallstackTrace_GetCurrentId();
770 Операция — UE_TRACE_LOG(Memory, HeapUnmarkAlloc, MemAllocChannel) << HeapUnmarkAlloc.Address(uint64(Address)) << HeapUnmarkAlloc.CallstackId(CallstackId) << HeapUnmarkAlloc.Heap(Heap)
```

<a id="sym-1201497"></a>

## MemoryTrace_GetAllocator

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 777 · function

```
FMalloc * MemoryTrace_GetAllocator()
```

AST · строки 777–784

```
779 Если (GTraceMalloc.IsConstructed())
781   Возвращает &GTraceMalloc
783 Возвращает nullptr
```

<a id="sym-1201498"></a>

## FTraceMalloc::FTraceMalloc

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 798 · function

```
FTraceMalloc::FTraceMalloc(FMalloc * InMalloc)
```

Выполняет присваивание WrappedMalloc из InMalloc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 798–801

```
800 Записывает в WrappedMalloc значение InMalloc
```

<a id="sym-1201499"></a>

## FTraceMalloc::~FTraceMalloc

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 804 · function

```
FTraceMalloc::~FTraceMalloc()
```

AST · строки 804–806

```
805 Пустое тело функции.
```

<a id="sym-1201500"></a>

## FTraceMalloc::Malloc

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 809 · function

```
void * FTraceMalloc::Malloc(SIZE_T Count,uint32 Alignment)
```

AST · строки 809–836

```
811 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
812   Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
813   Вызывает UE_MEMSCOPE(TRACE_TAG)
815   Объявляет — void* NewPtr;
817   Объявляет — TGuardValue<bool> _(GDoNotAllocateInTrace, true);
818   Записывает в NewPtr значение WrappedMalloc->Malloc(Count, Alignment)
821   Объявляет — const uint64 Size = Count;
822   Объявляет — const uint32 AlignmentPow2 = uint32(FPlatformMath::CountTrailingZeros(Alignment));
823   Объявляет — const uint32 Alignment_SizeLower = (AlignmentPow2 << SizeShift) | uint32(Size & ((1 << SizeShift) - 1));
825   Операция — UE_TRACE_LOG(Memory, Alloc, MemAllocChannel) << Alloc.Address(uint64(NewPtr)) << Alloc.CallstackId(0) << Alloc.Size(uint32(Size >> SizeShift)) << Alloc.AlignmentPow2_SizeLower(uint8(Alignment_SizeLower)) << Alloc.RootHeap(uint8(EMemoryTraceRootHeap::SystemMemory))
832   Возвращает NewPtr
833   Ветка препроцессора — #else
834     Возвращает WrappedMalloc->Malloc(Count, Alignment)
```

<a id="sym-1201501"></a>

## FTraceMalloc::Realloc

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 839 · function

```
void * FTraceMalloc::Realloc(void * Original,SIZE_T Count,uint32 Alignment)
```

AST · строки 839–870

```
841 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
842   Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
843   Вызывает UE_MEMSCOPE(TRACE_TAG)
845   Операция — UE_TRACE_LOG(Memory, ReallocFree, MemAllocChannel) << ReallocFree.Address(uint64(Original)) << ReallocFree.RootHeap(uint8(EMemoryTraceRootHeap::SystemMemory))
849   Объявляет — void* NewPtr;
851   Объявляет — TGuardValue<bool> _(GDoNotAllocateInTrace, true);
852   Записывает в NewPtr значение WrappedMalloc->Realloc(Original, Count, Alignment)
855   Объявляет — const uint64 Size = Count;
856   Объявляет — const uint32 AlignmentPow2 = uint32(FPlatformMath::CountTrailingZeros(Alignment));
857   Объявляет — const uint32 Alignment_SizeLower = (AlignmentPow2 << SizeShift) | uint32(Size & ((1 << SizeShift) - 1));
859   Операция — UE_TRACE_LOG(Memory, ReallocAlloc, MemAllocChannel) << ReallocAlloc.Address(uint64(NewPtr)) << ReallocAlloc.CallstackId(0) << ReallocAlloc.Size(uint32(Size >> SizeShift)) << ReallocAlloc.AlignmentPow2_SizeLower(uint8(Alignment_SizeLower)) << ReallocAlloc.RootHeap(uint8(EMemoryTraceRootHeap::SystemMemory))
866   Возвращает NewPtr
867   Ветка препроцессора — #else
868     Возвращает WrappedMalloc->Realloc(Original, Count, Alignment)
```

<a id="sym-1201502"></a>

## FTraceMalloc::Free

Source/Runtime/Core/Private/ProfilingDebugging/MemoryTrace.cpp, строка 873 · function

```
void FTraceMalloc::Free(void * Original)
```

AST · строки 873–887

```
875 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
876   Операция — UE_TRACE_LOG(Memory, Free, MemAllocChannel) << Free.Address(uint64(Original)) << Free.RootHeap(uint8(EMemoryTraceRootHeap::SystemMemory))
881   Объявляет — TGuardValue<bool> _(GDoNotAllocateInTrace, true);
882   Вызывает WrappedMalloc->Free(Original)
884   Ветка препроцессора — #else
885     Вызывает WrappedMalloc->Free(Original)
```

<a id="sym-1201503"></a>

## UE_TRACE_EVENT_DEFINE

Source/Runtime/Core/Private/ProfilingDebugging/MetadataTrace.cpp, строка 10 · prototype

```
UE_TRACE_EVENT_DEFINE(MetadataStack,ClearScope)
```

[Одноимённые определения макроса](macros.md#macro-1991)

<a id="sym-1201504"></a>

## UE_TRACE_EVENT_DEFINE

Source/Runtime/Core/Private/ProfilingDebugging/MetadataTrace.cpp, строка 11 · prototype

```
UE_TRACE_EVENT_DEFINE(MetadataStack,SaveStack)
```

[Одноимённые определения макроса](macros.md#macro-1991)

<a id="sym-1201505"></a>

## UE_TRACE_EVENT_DEFINE

Source/Runtime/Core/Private/ProfilingDebugging/MetadataTrace.cpp, строка 12 · prototype

```
UE_TRACE_EVENT_DEFINE(MetadataStack,RestoreStack)
```

[Одноимённые определения макроса](macros.md#macro-1991)

<a id="sym-1201506"></a>

## AtomicMetadataCounter

Source/Runtime/Core/Private/ProfilingDebugging/MetadataTrace.cpp, строка 16 · function

```
UE_AUTORTFM_ALWAYS_OPEN uint32 AtomicMetadataCounter()
```

AST · строки 16–20

```
18 Объявляет — static std::atomic_uint32_t Counter(1);
19 Возвращает Counter.fetch_add(1u)
```

<a id="sym-1201507"></a>

## FMetadataTrace::SaveStack

Source/Runtime/Core/Private/ProfilingDebugging/MetadataTrace.cpp, строка 23 · function

```
uint32 FMetadataTrace::SaveStack()
```

AST · строки 23–29

```
25 Объявляет — const uint32 Id = AtomicMetadataCounter();
26 Операция — UE_TRACE_LOG(MetadataStack, SaveStack, MetadataChannel) << SaveStack.Id(Id)
28 Возвращает Id
```

<a id="sym-1201508"></a>

## FMetadataRestoreScope::FMetadataRestoreScope

Source/Runtime/Core/Private/ProfilingDebugging/MetadataTrace.cpp, строка 32 · function

```
FMetadataRestoreScope::FMetadataRestoreScope(uint32 SavedMetadataIdentifier)
```

AST · строки 32–38

```
34 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MetadataChannel) & (SavedMetadataIdentifier != 0))
36   Вызывает ActivateScope(SavedMetadataIdentifier)
```

<a id="sym-1201509"></a>

## FMetadataRestoreScope::~FMetadataRestoreScope

Source/Runtime/Core/Private/ProfilingDebugging/MetadataTrace.cpp, строка 41 · function

```
FMetadataRestoreScope::~FMetadataRestoreScope()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1201510"></a>

## FMetadataRestoreScope::ActivateScope

Source/Runtime/Core/Private/ProfilingDebugging/MetadataTrace.cpp, строка 46 · function

```
void FMetadataRestoreScope::ActivateScope(uint32 InStackId)
```

AST с фрагментами · строки 46–56

```
48 Если (auto LogScope = FMetadataStackRestoreStackFields::LogScopeType::ScopedEnter<FMetadataStackRestoreStackFields>())
50   Если (const auto& __restrict MemoryScope = *(FMetadataStackRestoreStackFields*)(&LogScope))
52     Вызывает Inner.SetActive()
53     Обновляет LogScope операцией += с LogScope << MemoryScope.Id(InStackId)
```

<a id="sym-1201511"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPlatformEvents,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1201512"></a>

## __anona3cbdd910111::FHandleScope::FHandleScope

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 26 · function

```
__anona3cbdd910111::FHandleScope::FHandleScope(HANDLE InHandle)
```

AST · строки 26–28

```
27 Инициализирует — : Handle(InHandle)
28 Пустое тело функции.
```

<a id="sym-1201513"></a>

## __anona3cbdd910111::FHandleScope::FHandleScope

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 30 · function

```
__anona3cbdd910111::FHandleScope::FHandleScope()
```

AST · строки 30–32

```
31 Инициализирует — : Handle(INVALID_HANDLE_VALUE)
32 Пустое тело функции.
```

<a id="sym-1201514"></a>

## __anona3cbdd910111::FHandleScope::~FHandleScope

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 34 · function

```
__anona3cbdd910111::FHandleScope::~FHandleScope()
```

Передаёт управление CloseHandle с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает CloseHandle(Handle)
```

<a id="sym-1201515"></a>

## __anona3cbdd910111::FHandleScope::operator HANDLE

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 39 · function

```
__anona3cbdd910111::FHandleScope::operator HANDLE() const
```

Границы Ctags · строки 39–39

```
39 Возвращает Handle
```

<a id="sym-1201516"></a>

## __anona3cbdd910111::FPlatformEvents::FPlatformEvents

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 47 · prototype

```
__anona3cbdd910111::FPlatformEvents::FPlatformEvents(uint32 SamplingIntervalUsec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1201517"></a>

## __anona3cbdd910111::FPlatformEvents::~FPlatformEvents

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 48 · prototype

```
__anona3cbdd910111::FPlatformEvents::~FPlatformEvents()
```

Реализация для этой записи пока не установлена.

<a id="sym-1201518"></a>

## __anona3cbdd910111::FPlatformEvents::CanEnable

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 50 · prototype

```
bool __anona3cbdd910111::FPlatformEvents::CanEnable(FPlatformEventsTrace::EEventType Event,const TCHAR ** OutReason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1201519"></a>

## __anona3cbdd910111::FPlatformEvents::Enable

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 51 · prototype

```
void __anona3cbdd910111::FPlatformEvents::Enable(FPlatformEventsTrace::EEventType Event)
```

Реализация для этой записи пока не установлена.

<a id="sym-1201520"></a>

## __anona3cbdd910111::FPlatformEvents::Disable

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 52 · prototype

```
void __anona3cbdd910111::FPlatformEvents::Disable(FPlatformEventsTrace::EEventType Event)
```

Реализация для этой записи пока не установлена.

<a id="sym-1201521"></a>

## __anona3cbdd910111::FPlatformEvents::Run

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 55 · prototype

```
uint32 __anona3cbdd910111::FPlatformEvents::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-1201522"></a>

## __anona3cbdd910111::FPlatformEvents::Stop

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 56 · prototype

```
void __anona3cbdd910111::FPlatformEvents::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1201523"></a>

## __anona3cbdd910111::FPlatformEvents::StartETW

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 58 · prototype

```
bool __anona3cbdd910111::FPlatformEvents::StartETW()
```

Реализация для этой записи пока не установлена.

<a id="sym-1201524"></a>

## __anona3cbdd910111::FPlatformEvents::StopETW

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 59 · prototype

```
void __anona3cbdd910111::FPlatformEvents::StopETW()
```

Реализация для этой записи пока не установлена.

<a id="sym-1201525"></a>

## __anona3cbdd910111::FPlatformEvents::TraceEventCallback

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 61 · prototype

```
void WINAPI __anona3cbdd910111::FPlatformEvents::TraceEventCallback(PEVENT_RECORD Event)
```

Реализация для этой записи пока не установлена.

<a id="sym-1201526"></a>

## FPlatformEvents::TraceEventCallback

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 132 · function

```
void FPlatformEvents::TraceEventCallback(PEVENT_RECORD Event)
```

AST · строки 132–235

```
134 Объявляет — int Opcode = Event->EventHeader.EventDescriptor.Opcode;
135 Если (Opcode == FContextSwitchEvent::Type)
137   Объявляет — const FContextSwitchEvent* Payload = (const FContextSwitchEvent*)Event->UserData;
140   Объявляет — constexpr uint32 UserDataSizeOld = sizeof(FContextSwitchEvent) - 4;
141   Объявляет — constexpr uint32 UserDataSizeNew = sizeof(FContextSwitchEvent);
142   Если (Payload == nullptr || (Event->UserDataLength != UserDataSizeOld && Event->UserDataLength != UserDataSizeNew))
146     Завершает вызов без значения
149   Объявляет — uint8 CoreNumber = Event->BufferContext.ProcessorNumber;
151   Объявляет — uint64 StartTime = GPlatformEvents->ContexSwitchStart[CoreNumber];
152   Объявляет — uint64 EndTime = Event->EventHeader.TimeStamp.QuadPart;
154   Если (StartTime != 0)
156     Объявляет — uint32 ThreadId = Payload->OldThreadId;
158     Если (ThreadId != 0)
160       Вызывает FPlatformEventsTrace::OutputContextSwitch(StartTime, EndTime, ThreadId, CoreNumber)
162       Объявляет — bool bAlreadyAdded = false;
163       Вызывает GPlatformEvents->ThreadNameSet.Add(ThreadId, &bAlreadyAdded)
164       Если (!bAlreadyAdded)
166         Объявляет — WCHAR Name[4096];
167         Объявляет — DWORD NameLen = 0;
168         Объявляет — uint32 ProcessId = 0;
170         Объявляет — HANDLE ThreadHandle = ::OpenThread(THREAD_QUERY_LIMITED_INFORMATION, false, ThreadId);
171         Если (ThreadHandle)
173           Записывает в ProcessId значение ::GetProcessIdOfThread(ThreadHandle)
174           Вызывает ::CloseHandle(ThreadHandle)
178         Если (ProcessId && ProcessId != CurrentProcessId)
180           Объявляет — HANDLE ProcessHandle = ::OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, ProcessId);
181           Если (ProcessHandle)
183             Записывает в NameLen значение sizeof(Name) / sizeof(*Name)
184             Если (::QueryFullProcessImageNameW(ProcessHandle, 0, Name, &NameLen) == 0)
187               Записывает в NameLen значение 0
189             Вызывает ::CloseHandle(ProcessHandle)
192           Вызывает FPlatformEventsTrace::OutputThreadName(ThreadId, ProcessId, Name, NameLen)
198   Записывает в GPlatformEvents->ContexSwitchStart[CoreNumber] значение EndTime
200 Иначе
200   Если (Opcode == FStackWalkEvent::Type)
202     Объявляет — const FStackWalkEvent* Payload = (const FStackWalkEvent*)Event->UserData;
203     Если (Payload == nullptr || Payload->ProcessId != CurrentProcessId || Event->UserDataLength < sizeof(FStackWalkEvent))
207       Завершает вызов без значения
210     Объявляет — uint32 Count = (Event->UserDataLength - sizeof(FStackWalkEvent)) / sizeof(uint64);
220     Объявляет — bool bValid = false;
221     Цикл — for (uint32 Index = 0; Index < Count; Index++)
223       Объявляет — uint64 Address = Payload->Stack[Index];
224       Если ((Address >> 63) == 0)
226         Записывает в bValid значение true
227         Выходит из ближайшего цикла или switch — break;
230     Если (bValid)
232       Вызывает FPlatformEventsTrace::OutputStackSample(Payload->TimeStamp, Payload->ThreadId, Payload->Stack, Count)
```

<a id="sym-1201527"></a>

## FPlatformEvents::FPlatformEvents

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 239 · function

```
FPlatformEvents::FPlatformEvents(uint32 SamplingIntervalUsec)
```

AST · строки 239–247

```
240 Инициализирует — : ReadyEvent(EEventMode::ManualReset) , SamplingIntervalUsec(SamplingIntervalUsec)
243 Вызывает ZeroMemory(ContexSwitchStart, sizeof(ContexSwitchStart))
244 Записывает в CurrentProcessId значение ::GetCurrentProcessId()
246 Вызывает ReadyEvent->Trigger()
```

<a id="sym-1201528"></a>

## FPlatformEvents::~FPlatformEvents

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 251 · function

```
FPlatformEvents::~FPlatformEvents()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает Stop()
```

<a id="sym-1201529"></a>

## FPlatformEvents::CanEnable

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 257 · function

```
bool FPlatformEvents::CanEnable(FPlatformEventsTrace::EEventType Event,const TCHAR ** OutReason)
```

AST · строки 257–307

```
261 Объявляет — static const TCHAR* ErrProcAccess = TEXT("Cannot access process.");
262 Объявляет — static const TCHAR* ErrProcRights = TEXT("Process does not have privileges to start event tracing.");
264 Ветка препроцессора — #if PLATFORM_WINDOWS
265   Объявляет — FHandleScope CurrentProcToken;
266   Если (!::OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &CurrentProcToken.Handle))
268     Если (OutReason)
270       Записывает в *OutReason значение ErrProcAccess
272     Вызывает UE_LOGF(LogCore, Log, "Unable to enable platform events: %ls", ErrProcAccess)
273     Возвращает false
277   Объявляет — TOKEN_ELEVATION ElevationToken;
278   Объявляет — DWORD ReturnSize = 0;
279   Если (!::GetTokenInformation(CurrentProcToken, TokenElevation, &ElevationToken, sizeof(TOKEN_ELEVATION), &ReturnSize))
281     Если (OutReason)
283       Записывает в *OutReason значение ErrProcAccess
285     Вызывает UE_LOGF(LogCore, Log, "Unable to enable platform events: %ls", ErrProcAccess)
286     Возвращает false
292   Если (ElevationToken.TokenIsElevated /* || in perf log users */)
294     Возвращает true
297   Если (OutReason)
299     Записывает в *OutReason значение ErrProcRights
302   Вызывает UE_LOGF(LogCore, Log, "Unable to enable platform events: %ls", ErrProcRights)
303   Возвращает false
304   Ветка препроцессора — #else
305     Возвращает true
```

<a id="sym-1201530"></a>

## FPlatformEvents::Enable

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 311 · function

```
void FPlatformEvents::Enable(FPlatformEventsTrace::EEventType Event)
```

AST · строки 311–361

```
313 Если (bStarting)
316   Вызывает ReadyEvent->Wait(MAX_uint32)
319 Если (bError)
322   Завершает вызов без значения
325 Если ((EnabledEvents & Event) != FPlatformEventsTrace::EEventType::None)
328   Завершает вызов без значения
331 Если (TraceHandle == INVALID_PROCESSTRACE_HANDLE)
334   Вызывает ReadyEvent->Reset()
335   Записывает в bError значение false
336   Записывает в bStarting значение true
337   Записывает в Thread значение FRunnableThread::Create(this, TEXT("PlatformEvents"), 0, TPri_Normal)
339 Иначе
343   Объявляет — EVENT_TRACE_PROPERTIES* Properties = &Trace.Properties;
344   Если (Event == FPlatformEventsTrace::EEventType::ContextSwitch)
346     Обновляет Properties->EnableFlags операцией |= с EVENT_TRACE_FLAG_CSWITCH
348   Иначе
348     Если (Event == FPlatformEventsTrace::EEventType::StackSampling)
350       Обновляет Properties->EnableFlags операцией |= с EVENT_TRACE_FLAG_PROFILE
353   Объявляет — ULONG Status = ::ControlTraceW(NULL, KERNEL_LOGGER_NAMEW, Properties, EVENT_TRACE_CONTROL_UPDATE);
354   Если (Status != ERROR_SUCCESS)
356     Вызывает UE_LOGF(LogPlatformEvents, Error, "Unable to update ETW trace: 0x%08x", Status)
360 Вызывает EnumAddFlags(EnabledEvents, Event)
```

<a id="sym-1201531"></a>

## FPlatformEvents::Disable

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 365 · function

```
void FPlatformEvents::Disable(FPlatformEventsTrace::EEventType Event)
```

AST · строки 365–413

```
367 Если (bStarting)
370   Вызывает ReadyEvent->Wait(MAX_uint32)
373 Если (TraceHandle == INVALID_PROCESSTRACE_HANDLE)
376   Завершает вызов без значения
379 Если ((EnabledEvents & Event) == FPlatformEventsTrace::EEventType::None)
382   Завершает вызов без значения
385 Вызывает EnumRemoveFlags(EnabledEvents, Event)
387 Если (EnabledEvents == FPlatformEventsTrace::EEventType::None)
390   Вызывает Stop()
392 Иначе
396   Объявляет — EVENT_TRACE_PROPERTIES* Properties = &Trace.Properties;
397   Если (Event == FPlatformEventsTrace::EEventType::ContextSwitch)
399     Обновляет Properties->EnableFlags операцией &= с ~EVENT_TRACE_FLAG_CSWITCH
401   Иначе
401     Если (Event == FPlatformEventsTrace::EEventType::StackSampling)
403       Обновляет Properties->EnableFlags операцией &= с ~EVENT_TRACE_FLAG_PROFILE
406   Вызывает ReadyEvent->Wait(MAX_uint32)
407   Объявляет — ULONG Status = ::ControlTraceW(NULL, KERNEL_LOGGER_NAMEW, Properties, EVENT_TRACE_CONTROL_UPDATE);
408   Если (Status != ERROR_SUCCESS)
410     Вызывает UE_LOGF(LogPlatformEvents, Error, "Unable to update ETW trace: 0x%08x", Status)
```

<a id="sym-1201532"></a>

## FPlatformEvents::Run

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 417 · function

```
uint32 FPlatformEvents::Run()
```

AST · строки 417–438

```
419 Если (StartETW())
421   Вызывает ReadyEvent->Trigger()
422   Записывает в bStarting значение false
427   Вызывает ::ProcessTrace(&TraceHandle, 1, NULL, NULL)
429 Иначе
432   Вызывает StopETW()
433   Записывает в bError значение true
434   Записывает в bStarting значение false
435   Вызывает ReadyEvent->Trigger()
437 Возвращает 0
```

<a id="sym-1201533"></a>

## FPlatformEvents::Stop

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 442 · function

```
void FPlatformEvents::Stop()
```

AST · строки 442–456

```
447 Вызывает ReadyEvent->Wait(MAX_uint32)
449 Если (Thread)
451   Вызывает StopETW()
452   Вызывает Thread->WaitForCompletion()
455 Вызывает ThreadNameSet.Empty()
```

<a id="sym-1201534"></a>

## FPlatformEvents::StartETW

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 460 · function

```
bool FPlatformEvents::StartETW()
```

AST · строки 460–601

```
464 Объявляет — static const GUID ETW_PerfInfoGuid = { 0xce1dbfb4, 0x137e, 0x4da6, { 0x87, 0xb0, 0x3f, 0x59, 0xaa, 0x10, 0x2c, 0xbc } };
465 Объявляет — static const GUID ETW_SystemTraceControlGuid = { 0x9e814aad, 0x3204, 0x11d2, { 0x9a, 0x82, 0x00, 0x60, 0x08, 0xa8, 0x69, 0x39 } };
467 Объявляет — TRACEHANDLE Session;
469 Объявляет — SYSTEM_INFO SysInfo;
470 Вызывает GetSystemInfo(&SysInfo)
472 Объявляет — EVENT_TRACE_PROPERTIES* Properties = &Trace.Properties;
476 Вызывает ZeroMemory(Properties, sizeof(*Properties))
477 Записывает в Properties->Wnode.BufferSize значение sizeof(Trace)
478 Записывает в Properties->Wnode.Guid значение ETW_SystemTraceControlGuid
479 Записывает в Properties->LogFileMode значение EVENT_TRACE_REAL_TIME_MODE
480 Записывает в Properties->LoggerNameOffset значение sizeof(Trace.Properties)
481 Вызывает ::ControlTraceW(NULL, KERNEL_LOGGER_NAMEW, Properties, EVENT_TRACE_CONTROL_STOP)
486 Объявляет — HANDLE Token;
487 Если (::OpenProcessToken(::GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &Token))
489   Объявляет — LUID Luid;
490   Если (::LookupPrivilegeValue(NULL, SE_SYSTEM_PROFILE_NAME, &Luid))
492     Объявляет — TOKEN_PRIVILEGES TokenPrivileges;
493     Записывает в TokenPrivileges.PrivilegeCount значение 1
494     Записывает в TokenPrivileges.Privileges[0].Luid значение Luid
495     Записывает в TokenPrivileges.Privileges[0].Attributes значение SE_PRIVILEGE_ENABLED
496     Если (!::AdjustTokenPrivileges(Token, 0, &TokenPrivileges, sizeof(TokenPrivileges), NULL, NULL))
498       Объявляет — uint32 Error = ::GetLastError();
499       Вызывает UE_LOGF(LogPlatformEvents, Warning, "Cannot enable profile privilege for process: 0x%08x", Error)
502   Вызывает ::CloseHandle(Token)
508 Операция — typedef struct { ULONG Source; ULONG Interval; } MOCK_TRACE_PROFILE_INTERVAL;
517 Объявляет — MOCK_TRACE_PROFILE_INTERVAL Interval;
518 Записывает в Interval.Source значение 0
519 Записывает в Interval.Interval значение FMath::Clamp<ULONG>(10 * SamplingIntervalUsec, 1221, 10000000)
521 Объявляет — ULONG Status = ::TraceSetInformation(NULL, TraceSampledProfileIntervalInfo, &Interval, sizeof(Interval));
522 Если (Status != ERROR_SUCCESS)
524   Вызывает UE_LOGF(LogPlatformEvents, Warning, "Unable to set ETW sampling interval: 0x%08x", Status)
529 Вызывает ZeroMemory(Properties, sizeof(*Properties))
530 Записывает в Properties->Wnode.BufferSize значение sizeof(Trace)
531 Записывает в Properties->Wnode.Guid значение ETW_SystemTraceControlGuid
536 Записывает в Properties->Wnode.ClientContext значение 1
538 Записывает в Properties->Wnode.Flags значение WNODE_FLAG_TRACED_GUID
539 Записывает в Properties->BufferSize значение 256
540 Записывает в Properties->MinimumBuffers значение 4 * SysInfo.dwNumberOfProcessors
541 Записывает в Properties->MaximumBuffers значение Properties->MinimumBuffers + 20
542 Записывает в Properties->LogFileMode значение EVENT_TRACE_REAL_TIME_MODE | EVENT_TRACE_SYSTEM_LOGGER_MODE
543 Записывает в Properties->LoggerNameOffset значение offsetof(FTrace, SessionName)
544 Записывает в Properties->FlushTimer значение 1
545 Записывает в Properties->EnableFlags значение 0
547 Если ((EnabledEvents & FPlatformEventsTrace::EEventType::ContextSwitch) != FPlatformEventsTrace::EEventType::None)
549   Обновляет Properties->EnableFlags операцией |= с EVENT_TRACE_FLAG_CSWITCH
551 Если ((EnabledEvents & FPlatformEventsTrace::EEventType::StackSampling) != FPlatformEventsTrace::EEventType::None)
553   Обновляет Properties->EnableFlags операцией |= с EVENT_TRACE_FLAG_PROFILE
558 Объявляет — ULONG Status = ::StartTraceW(&Session, KERNEL_LOGGER_NAMEW, Properties);
559 Если (Status == ERROR_ACCESS_DENIED)
561   Вызывает UE_LOGF(LogPlatformEvents, Error, "Administrator rights required for ETW")
562   Возвращает false
564 Иначе
564   Если (Status != ERROR_SUCCESS)
566     Вызывает UE_LOGF(LogPlatformEvents, Warning, "Unable to start ETW trace: 0x%08x", Status)
567     Возвращает false
574 Объявляет — CLASSIC_EVENT_ID Events[] = { { ETW_PerfInfoGuid, 0x2e } };
576 Объявляет — ULONG Status = ::TraceSetInformation(Session, TraceStackTracingInfo, Events, sizeof(Events));
577 Если (Status != ERROR_SUCCESS)
579   Вызывает UE_LOGF(LogPlatformEvents, Error, "Cannot enable stack tracing for ETW: 0x%08x", Status)
580   Возвращает false
586 Объявляет — EVENT_TRACE_LOGFILEW LogFile;
587 Вызывает ZeroMemory(&LogFile, sizeof(LogFile))
588 Записывает в LogFile.LoggerName значение (LPWSTR)KERNEL_LOGGER_NAMEW
589 Записывает в LogFile.ProcessTraceMode значение PROCESS_TRACE_MODE_EVENT_RECORD | PROCESS_TRACE_MODE_RAW_TIMESTAMP | PROCESS_TRACE_MODE_REAL_TIME
590 Записывает в LogFile.EventRecordCallback значение &TraceEventCallback
592 Записывает в TraceHandle значение ::OpenTraceW(&LogFile)
593 Если (TraceHandle == INVALID_PROCESSTRACE_HANDLE)
595   Вызывает UE_LOGF(LogPlatformEvents, Error, "Cannot open ETW trace")
596   Возвращает false
600 Возвращает true
```

<a id="sym-1201535"></a>

## FPlatformEvents::StopETW

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 605 · function

```
void FPlatformEvents::StopETW()
```

AST · строки 605–617

```
608 Вызывает ::ControlTraceW(0, KERNEL_LOGGER_NAMEW, &Trace.Properties, EVENT_TRACE_CONTROL_STOP)
610 Если (TraceHandle != INVALID_PROCESSTRACE_HANDLE)
614   Вызывает ::CloseTrace(TraceHandle)
615   Записывает в TraceHandle значение INVALID_PROCESSTRACE_HANDLE
```

<a id="sym-1201536"></a>

## FPlatformEventsTrace::Init

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 621 · function

```
void FPlatformEventsTrace::Init(uint32 SamplingIntervalUsec)
```

AST · строки 621–626

```
623 Вызывает FPlatformEventsTrace::OutputSettings(SamplingIntervalUsec)
625 Записывает в GPlatformEvents значение new FPlatformEvents(SamplingIntervalUsec)
```

<a id="sym-1201537"></a>

## FPlatformEventsTrace::CanEnable

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 628 · function

```
bool FPlatformEventsTrace::CanEnable(FPlatformEventsTrace::EEventType Event,const TCHAR ** OutReason)
```

AST · строки 628–635

```
630 Если (GPlatformEvents)
632   Возвращает GPlatformEvents->CanEnable(Event, OutReason)
634 Возвращает false
```

<a id="sym-1201538"></a>

## FPlatformEventsTrace::Enable

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 637 · function

```
void FPlatformEventsTrace::Enable(FPlatformEventsTrace::EEventType Event)
```

AST · строки 637–643

```
639 Если (GPlatformEvents)
641   Вызывает GPlatformEvents->Enable(Event)
```

<a id="sym-1201539"></a>

## FPlatformEventsTrace::Disable

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 645 · function

```
void FPlatformEventsTrace::Disable(FPlatformEventsTrace::EEventType Event)
```

AST · строки 645–651

```
647 Если (GPlatformEvents)
649   Вызывает GPlatformEvents->Disable(Event)
```

<a id="sym-1201540"></a>

## FPlatformEventsTrace::Stop

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/EventTracingForWindows.cpp, строка 653 · function

```
void FPlatformEventsTrace::Stop()
```

AST · строки 653–660

```
655 Если (GPlatformEvents)
657   Операция — delete GPlatformEvents
658   Записывает в GPlatformEvents значение nullptr
```

<a id="sym-1201541"></a>

## AddressToId

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 92 · function

```
uint32 AddressToId(UPTRINT Address)
```

Возвращает результат uint32 с аргументами Address >> 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает uint32(Address >> 16)
```

<a id="sym-1201542"></a>

## IdToAddress

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 97 · function

```
UPTRINT IdToAddress(uint32 Id)
```

AST · строки 97–100

```
99 Возвращает static_cast<uint32>(UPTRINT(Id) << 16)
```

<a id="sym-1201543"></a>

## FIdPredicate::operator () 

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 104 · function

```
bool FIdPredicate::operator () (uint32 Id,const T & Item) const
```

Результат определяет оператор < для левого операнда Id и правого операнда Item.Id.

AST · строки 104–104

```
104 Возвращает Id < Item.Id
```

<a id="sym-1201544"></a>

## FIdPredicate::operator () 

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 105 · function

```
bool FIdPredicate::operator () (const T & Item,uint32 Id) const
```

Результат определяет оператор < для левого операнда Item.Id и правого операнда Id.

AST · строки 105–105

```
105 Возвращает Item.Id < Id
```

<a id="sym-1201545"></a>

## FBacktracer::FBacktracer

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 146 · prototype

```
FBacktracer::FBacktracer(FMalloc * InMalloc)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187333) · [вариант 2](symbols-1195.md#sym-1194414) · [вариант 3](symbols-1202.md#sym-1201559) · [вариант 4](symbols-1202.md#sym-1201578) · [вариант 5](symbols-1202.md#sym-1201989)

<a id="sym-1201546"></a>

## FBacktracer::~FBacktracer

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 147 · prototype

```
FBacktracer::~FBacktracer()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187334) · [вариант 2](symbols-1195.md#sym-1194415) · [вариант 3](symbols-1202.md#sym-1201560) · [вариант 4](symbols-1202.md#sym-1201579) · [вариант 5](symbols-1202.md#sym-1201990)

<a id="sym-1201547"></a>

## FBacktracer::Get

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 148 · prototype

```
FBacktracer * FBacktracer::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187335) · [вариант 2](symbols-1195.md#sym-1194416) · [вариант 3](symbols-1202.md#sym-1201561) · [вариант 4](symbols-1202.md#sym-1201580) · [вариант 5](symbols-1202.md#sym-1201991)

<a id="sym-1201548"></a>

## FBacktracer::AddModule

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 149 · prototype

```
void FBacktracer::AddModule(UPTRINT Base,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201576)

<a id="sym-1201549"></a>

## FBacktracer::RemoveModule

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 150 · prototype

```
void FBacktracer::RemoveModule(UPTRINT Base)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201577)

<a id="sym-1201550"></a>

## FBacktracer::GetBacktraceId

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 151 · prototype

```
uint32 FBacktracer::GetBacktraceId(UPTRINT ProgCounter,const UPTRINT * StackPtr,uint32 FrameSkip=1)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201569)

<a id="sym-1201551"></a>

## FBacktracer::FFunctionLookupSetEntry::GetKey

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 188 · function

```
uint64 FBacktracer::FFunctionLookupSetEntry::GetKey() const
```

AST · строки 188–188

```
188 Возвращает Data.load(std::memory_order_relaxed) & 0xffffffffffffull
```

<a id="sym-1201552"></a>

## FBacktracer::FFunctionLookupSetEntry::GetValue

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 189 · function

```
int32 FBacktracer::FFunctionLookupSetEntry::GetValue() const
```

AST · строки 189–189

```
189 Возвращает static_cast<int64>(Data.load(std::memory_order_relaxed)) >> 48
```

<a id="sym-1201553"></a>

## FBacktracer::FFunctionLookupSetEntry::IsEmpty

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 190 · function

```
bool FBacktracer::FFunctionLookupSetEntry::IsEmpty() const
```

AST · строки 190–190

```
190 Возвращает Data.load(std::memory_order_relaxed) == 0
```

<a id="sym-1201554"></a>

## FBacktracer::FFunctionLookupSetEntry::SetKeyValue

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 191 · function

```
void FBacktracer::FFunctionLookupSetEntry::SetKeyValue(uint64 Key,int32 Value)
```

AST · строки 191–194

```
193 Вызывает Data.store(Key | (static_cast<int64>(Value) << 48), std::memory_order_relaxed)
```

<a id="sym-1201555"></a>

## FBacktracer::FFunctionLookupSetEntry::KeyHash

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 195 · function

```
uint32 FBacktracer::FFunctionLookupSetEntry::KeyHash(uint64 Key)
```

AST · строки 195–206

```
198 Записывает в Key значение (~Key) + (Key << 21)
199 Записывает в Key значение Key ^ (Key >> 24)
200 Записывает в Key значение Key * 265
201 Записывает в Key значение Key ^ (Key >> 14)
202 Записывает в Key значение Key * 21
203 Записывает в Key значение Key ^ (Key >> 28)
204 Записывает в Key значение Key + (Key << 31)
205 Возвращает static_cast<uint32>(Key)
```

<a id="sym-1201556"></a>

## FBacktracer::FFunctionLookupSetEntry::ClearEntries

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 207 · function

```
void FBacktracer::FFunctionLookupSetEntry::ClearEntries(FFunctionLookupSetEntry * Entries,int32 EntryCount)
```

AST · строки 207–210

```
209 Вызывает memset(Entries, 0, EntryCount * sizeof(FFunctionLookupSetEntry))
```

<a id="sym-1201557"></a>

## FBacktracer::ReplaceModule

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 214 · prototype

```
void FBacktracer::ReplaceModule(TArrayView<FModule> ModulesView,FModule & Module,void (* FreeFunc)(void *,void *),void * FreeParam)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201562)

<a id="sym-1201558"></a>

## FBacktracer::LookupFunction

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 215 · prototype

```
const FFunction * FBacktracer::LookupFunction(UPTRINT Address,FLookupState & State) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1201559"></a>

## FBacktracer::FBacktracer

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 237 · function

```
FBacktracer::FBacktracer(FMalloc * InMalloc)
```

Внешние ветви препроцессора по исходному тексту

```
#if defined(PLATFORM_SUPPORTS_TRACE_WIN32_CALLSTACK) && UE_CALLSTACK_TRACE_ENABLED
#if UE_CALLSTACK_TRACE_USE_UNWIND_TABLES
```

AST · строки 237–252

```
238 Инициализирует — : Malloc(InMalloc) , CallstackTracer(InMalloc) #if BACKTRACE_LOCK_FREE , FunctionLookups(InMalloc)
244 Ветка препроцессора — #if BACKTRACE_LOCK_FREE
245   Вызывает FunctionLookups.Reserve(512 * 1024)
247 Записывает в ModulesCapacity значение 8
248 Записывает в ModulesNum значение 0
249 Записывает в Modules значение (FModule*)Malloc->Malloc(sizeof(FModule) * ModulesCapacity)
251 Записывает в Instance значение this
```

<a id="sym-1201560"></a>

## FBacktracer::~FBacktracer

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 255 · function

```
FBacktracer::~FBacktracer()
```

Внешние ветви препроцессора по исходному тексту

```
#if defined(PLATFORM_SUPPORTS_TRACE_WIN32_CALLSTACK) && UE_CALLSTACK_TRACE_ENABLED
#if UE_CALLSTACK_TRACE_USE_UNWIND_TABLES
```

AST · строки 255–262

```
257 Объявляет — TArrayView<FModule> ModulesView(Modules, ModulesNum);
258 Перебор — for (FModule& Module : ModulesView)
260   Вызывает Malloc->Free(Module.Functions)
```

<a id="sym-1201561"></a>

## FBacktracer::Get

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 265 · function

```
FBacktracer * FBacktracer::Get()
```

Внешние ветви препроцессора по исходному тексту

```
#if defined(PLATFORM_SUPPORTS_TRACE_WIN32_CALLSTACK) && UE_CALLSTACK_TRACE_ENABLED
#if UE_CALLSTACK_TRACE_USE_UNWIND_TABLES
```

AST · строки 265–268

```
267 Возвращает Instance
```

<a id="sym-1201562"></a>

## FBacktracer::ReplaceModule

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 271 · function

```
void FBacktracer::ReplaceModule(TArrayView<FModule> ModulesView,FModule & Module,void (* FreeFunc)(void *,void *),void * FreeParam)
```

AST · строки 271–306

```
275 Объявляет — FModule& Existing = ModulesView[0];
279 Если (Module.Id == Existing.Id && Module.IdSize == Existing.IdSize && Module.NumFunctions == Existing.NumFunctions)
283   Вызывает FreeFunc(Module.Functions, FreeParam)
284   Завершает вызов без значения
289 Вызывает FreeFunc(Existing.Functions, FreeParam)
290 Записывает в Existing значение Module
292 Объявляет — uint32 IdEnd = Module.Id + Module.IdSize;
293 Перебор — for (FModule& Iter : ModulesView.Mid(1))
295   Если (Iter.Id >= IdEnd)
297     Выходит из ближайшего цикла или switch — break;
300   Вызывает FreeFunc(Iter.Functions, FreeParam)
302   Записывает в Iter.Id значение 0
303   Записывает в Iter.IdSize значение 0
304   Записывает в Iter.Functions значение nullptr
```

<a id="sym-1201563"></a>

## FBacktracer::AddModule

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 309 · function

```
void FBacktracer::AddModule(UPTRINT ModuleBase,const TCHAR * Name)
```

AST с фрагментами · строки 309–614

```
311 Объявляет — const auto* DosHeader = (IMAGE_DOS_HEADER*)ModuleBase;
312 Объявляет — const auto* NtHeader = (IMAGE_NT_HEADERS*)(ModuleBase + DosHeader->e_lfanew);
313 Объявляет — const IMAGE_FILE_HEADER* FileHeader = &(NtHeader->FileHeader);
315 Если (!GFullBacktraces)
317   Объявляет — FStringView NameView(Name);
318   Если (!NameView.EndsWith(TEXTVIEW(".exe")) && CallstackTrace_FilterModule(NameView))
320     Завершает вызов без значения
324 Объявляет — const auto* DataDirectories = NtHeader->OptionalHeader.DataDirectory;
325 Объявляет — const auto* ExceptionDirectory = &DataDirectories[IMAGE_DIRECTORY_ENTRY_EXCEPTION];
327 Если (UPTRINT(&(NtHeader->OptionalHeader)) + FileHeader->SizeOfOptionalHeader < UPTRINT(ExceptionDirectory + 1))
330   Завершает вызов без значения
333 Если (ExceptionDirectory->VirtualAddress == 0 || ExceptionDirectory->Size == 0)
335   Завершает вызов без значения
338 Объявляет — uint32 NumSections = FileHeader->NumberOfSections;
339 Объявляет — const auto* Sections = (IMAGE_SECTION_HEADER*)(UPTRINT(&(NtHeader->OptionalHeader)) + FileHeader->SizeOfOptionalHeader);
341 Объявляет — const RUNTIME_FUNCTION* FunctionTables = nullptr;
342 Объявляет — uint32 NumFunctions = 0;
344 Цикл — for (uint32 i = 0; i < NumSections; ++i)
346   Объявляет — const IMAGE_SECTION_HEADER* Section = Sections + i;
347   Объявляет — uint64 SectionAddress = Section->VirtualAddress;
348   Объявляет — uint64 SectionSize = Section->Misc.VirtualSize;
351   Если (ExceptionDirectory->VirtualAddress >= SectionAddress && ExceptionDirectory->VirtualAddress < SectionAddress + SectionSize)
354     Если ((uint64)ExceptionDirectory->VirtualAddress + ExceptionDirectory->Size <= SectionAddress + SectionSize)
356       Записывает в FunctionTables значение (RUNTIME_FUNCTION*)(ModuleBase + ExceptionDirectory->VirtualAddress)
357       Записывает в NumFunctions значение uint32(ExceptionDirectory->Size) / sizeof(RUNTIME_FUNCTION)
358       Выходит из ближайшего цикла или switch — break;
362     Завершает вызов без значения
366 Если (!FunctionTables || NumFunctions == 0)
368   Завершает вызов без значения
372 Объявляет — auto* OutTable = (FFunction*)Malloc->Malloc(sizeof(FFunction) * NumFunctions);
373 Объявляет — FFunction* OutTableCursor = OutTable;
376 Объявляет — uint32 NumFpFuncs = 0;
377 Цикл — for (uint32 i = 0; i < NumFunctions; ++i)
379   Объявляет — const RUNTIME_FUNCTION* FunctionTable = FunctionTables + i;
381   Объявляет — UPTRINT UnwindInfoAddr = ModuleBase + FunctionTable->UnwindInfoAddress;
382   Объявляет — const auto* UnwindInfo = (FUnwindInfo*)UnwindInfoAddr;
387   Если (UnwindInfoAddr & 1)
389     Объявляет — const RUNTIME_FUNCTION* Redirect = (RUNTIME_FUNCTION*)(UnwindInfoAddr & ~1);
390     Записывает в UnwindInfo значение (FUnwindInfo*)(ModuleBase + Redirect->UnwindInfoAddress)
396   Цикл с условием — while (UnwindInfo->Flags & UNW_FLAG_CHAININFO)
398     Объявляет — uint32 CodeStep = (UnwindInfo->NumUnwindCodes + 1) & ~1;
399     Объявляет — const void* OuterAddr = (FUnwindCode*)(UnwindInfo + 1) + CodeStep;
400     Объявляет — const RUNTIME_FUNCTION* Outer = (RUNTIME_FUNCTION*)OuterAddr;
401     Записывает в UnwindInfo значение (FUnwindInfo*)(ModuleBase + Outer->UnwindInfoAddress)
405   Если (uint32 Version = UnwindInfo->Version; Version != 1 && Version != 2)
407     Переходит к следующей итерации — continue;
410   Объявляет — int32 FpInfo = 0;
411   Объявляет — int32 RspBias = 0;
413   Ветка препроцессора — #if BACKTRACE_DBGLVL >= 2
414     Объявляет — uint32 PrologVerify = UnwindInfo->PrologBytes;
417   Объявляет — const auto* Code = (FUnwindCode*)(UnwindInfo + 1);
418   Объявляет — const auto* EndCode = Code + UnwindInfo->NumUnwindCodes;
419   Объявляет — bool bEncounteredUnknownOpCode = false;
420   Цикл с условием — while (Code < EndCode && !bEncounteredUnknownOpCode)
422     Ветка препроцессора — #if BACKTRACE_DBGLVL >= 2
423       Если (Code->OpCode != UWOP_EPILOG)
426         Если (Code->PrologOffset > PrologVerify)
428           Вызывает PLATFORM_BREAK()
430         Записывает в PrologVerify значение Code->PrologOffset
434     Выбор ветви — switch (Code->OpCode)
436       Ветка UWOP_PUSH_NONVOL
437         Обновляет RspBias операцией += с 8
438         Обновляет Code операцией += с 1
439         Выходит из ближайшего цикла или switch — break;
441       Ветка UWOP_ALLOC_LARGE
442         Если (Code->OpInfo)
444           Обновляет RspBias операцией += с *(uint32*)(Code->Params)
445           Обновляет Code операцией += с 3
447         Иначе
449           Обновляет RspBias операцией += с Code->Params[0] * 8
450           Обновляет Code операцией += с 2
452         Выходит из ближайшего цикла или switch — break;
454       Ветка UWOP_ALLOC_SMALL
455         Обновляет RspBias операцией += с (Code->OpInfo * 8) + 8
456         Обновляет Code операцией += с 1
457         Выходит из ближайшего цикла или switch — break;
459       Ветка UWOP_SET_FPREG
479         Операция — NumFpFuncs++
480         Обновляет FpInfo операцией |= с 0x80000000 | (uint32(UnwindInfo->FrameReg) << 27) | (uint32(UnwindInfo->FrameRspBias) << 23)
481         Обновляет Code операцией += с 1
482         Выходит из ближайшего цикла или switch — break;
484       Ветка UWOP_PUSH_MACHFRAME
485         Записывает в RspBias значение Code->OpInfo ? 48 : 40
486         Обновляет Code операцией += с 1
487         Выходит из ближайшего цикла или switch — break;
489       Ветка UWOP_EPILOG
493         Обновляет Code операцией += с 2
494         Выходит из ближайшего цикла или switch — break;
496       Ветка UWOP_SAVE_NONVOL
496         Обновляет Code операцией += с 2
496         Выходит из ближайшего цикла или switch — break;
497       Ветка UWOP_SAVE_NONVOL_FAR
497         Обновляет Code операцией += с 3
497         Выходит из ближайшего цикла или switch — break;
498       Ветка UWOP_SAVE_XMM128
498         Обновляет Code операцией += с 2
498         Выходит из ближайшего цикла или switch — break;
499       Ветка UWOP_SAVE_XMM128_FAR
499         Обновляет Code операцией += с 3
499         Выходит из ближайшего цикла или switch — break;
500       Ветка UWOP_SPARE_CODE
500         Обновляет Code операцией += с 3
500         Выходит из ближайшего цикла или switch — break;
502       Ветка default
503       Ветка препроцессора — #if BACKTRACE_DBGLVL >= 2
504         Вызывает PLATFORM_BREAK()
506       Записывает в bEncounteredUnknownOpCode значение true
507       Выходит из ближайшего цикла или switch — break;
511   Обновляет RspBias операцией /= с sizeof(void*)
512   Обновляет RspBias операцией += с 1
513   Обновляет RspBias операцией |= с FpInfo
515   Записывает в *OutTableCursor значение { .Id = FunctionTable->BeginAddress, .RspBias = RspBias, .End = FunctionTable->EndAddress, #if BACKTRACE_DBGLVL >= 2 .UnwindInfo = UnwindInfo, #endif }
524   Операция — ++OutTableCursor
527 Объявляет — UPTRINT ModuleSize = NtHeader->OptionalHeader.SizeOfImage;
528 Обновляет ModuleSize операцией += с 0xffff
530 Объявляет — FModule Module = { AddressToId(ModuleBase), AddressToId(ModuleSize), uint32(UPTRINT(OutTableCursor - OutTable)), #if BACKTRACE_DBGLVL >= 1 uint16(NumFpFuncs), #endif OutTable, };
540 Операция — struct FDeferredFrees { enum : uint32 { Max = 8 }; void* Addresses[Max]; uint32 Num = 0; void Defer(void* Addr) { if (Num < Max) Addresses[Num++] = Addr; } }
548 Объявляет — FDeferredFrees DeferredFrees;
549 Операция — ON_SCOPE_EXIT { for (uint32 i = 0; i < DeferredFrees.Num; ++i) { Malloc->Free(DeferredFrees.Addresses[i]); } }
558 Объявляет — FScopeLock _(&Lock);
560 Операция — ON_SCOPE_EXIT { // For ease of early outs and logical paragraphs, we'll sort out the // way out of the locked scope. auto Predicate = [] (const FModule& A, const FModule& B) { return A.Id < B.Id; }; Algo::Sort(TArrayView<FModule>(Modules, ModulesNum), Predicate); }
571 Объявляет — TArrayView<FModule> ModulesView(Modules, ModulesNum);
572 Объявляет — int32 Index = Algo::UpperBound(ModulesView, Module.Id, FIdPredicate()) - 1;
573 Если (Index >= 0)
575   Объявляет — auto FreeThunk = [] (void* AddrToFree, void* Param) { ((FDeferredFrees*)Param)->Defer(AddrToFree); };
581   Записывает в ModulesView значение ModulesView.Mid(Index)
585   Объявляет — uint32 IdEnd = ModulesView[0].Id + ModulesView[0].IdSize;
586   Если (Module.Id < IdEnd)
588     Вызывает ReplaceModule(ModulesView, Module, FreeThunk, &DeferredFrees)
589     Завершает вызов без значения
594   Записывает в ModulesView значение ModulesView.Mid(1)
595   Если (!ModulesView.IsEmpty() && (Module.Id + Module.IdSize) > ModulesView[0].Id)
597     Вызывает ReplaceModule(ModulesView, Module, FreeThunk, &DeferredFrees)
598     Завершает вызов без значения
602 Если (ModulesNum + 1 > ModulesCapacity)
604   Обновляет ModulesCapacity операцией += с 32
605   Записывает в Modules значение (FModule*)Malloc->Realloc(Modules, sizeof(FModule) * ModulesCapacity)
607 Записывает в Modules[ModulesNum++] значение Module
610 Ветка препроцессора — #if BACKTRACE_DBGLVL >= 1
611   Обновляет NumFpTruncations операцией += с NumFpFuncs
612   Обновляет TotalFunctions операцией += с NumFunctions
```

<a id="sym-1201564"></a>

## FBacktracer::AddModule::FDeferredFrees::Defer

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 545 · function

```
void FBacktracer::AddModule::FDeferredFrees::Defer(void * Addr)
```

AST · строки 545–545

```
545 Если (Num < Max)
545   Записывает в Addresses[Num++] значение Addr
```

<a id="sym-1201565"></a>

## FBacktracer::AddModule::__anon34a729210302

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 565 · function

```
FBacktracer::AddModule::__anon34a729210302()
```

Лямбда AST · строки 565–567

```
564 Захват лямбды — []
566 Возвращает A.Id < B.Id
```

<a id="sym-1201566"></a>

## FBacktracer::AddModule::__anon34a729210402

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 576 · function

```
FBacktracer::AddModule::__anon34a729210402(void* AddrToFree, void* Param)
```

Лямбда AST · строки 576–578

```
575 Захват лямбды — []
577 Вызывает ((FDeferredFrees*)Param)->Defer(AddrToFree)
```

<a id="sym-1201567"></a>

## FBacktracer::RemoveModule

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 617 · function

```
void FBacktracer::RemoveModule(UPTRINT ModuleBase)
```

AST · строки 617–662

```
626 Ветка препроцессора — #if defined PLATFORM_WINDOWS
627   Завершает вызов без значения
628   Ветка препроцессора — #else
630     Объявляет — FScopeLock _(&Lock);
632     Объявляет — uint32 ModuleId = AddressToId(ModuleBase);
633     Объявляет — TArrayView<FModule> ModulesView(Modules, ModulesNum);
634     Объявляет — int32 Index = Algo::LowerBound(ModulesView, ModuleId, FIdPredicate());
635     Если (Index >= ModulesNum)
637       Завершает вызов без значения
640     Объявляет — const FModule& Module = Modules[Index];
641     Если (Module.Id != ModuleId)
643       Завершает вызов без значения
646     Ветка препроцессора — #if BACKTRACE_DBGLVL >= 1
647       Обновляет NumFpTruncations операцией -= с Module.NumFpTypes
648       Обновляет TotalFunctions операцией -= с Module.NumFunctions
653     Вызывает Malloc->Free(Module.Functions)
655     Цикл — for (SIZE_T i = Index; i < ModulesNum; i++)
657       Записывает в Modules[i] значение Modules[i + 1]
660     Операция — --ModulesNum
```

<a id="sym-1201568"></a>

## FBacktracer::LookupFunction

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 665 · function

```
const FBacktracer::FFunction * FBacktracer::LookupFunction(UPTRINT Address,FLookupState & State) const
```

AST · строки 665–723

```
670 Объявляет — FIdPredicate IdPredicate;
673 Объявляет — uint32 AddressId = AddressToId(Address);
674 Если ((AddressId - State.Module.Id) >= State.Module.IdSize)
676   Объявляет — TArrayView<FModule> ModulesView(Modules, ModulesNum);
677   Объявляет — uint32 Index = Algo::UpperBound(ModulesView, AddressId, IdPredicate);
678   Если (Index == 0)
680     Возвращает nullptr
683   Записывает в State.Module значение Modules[Index - 1]
687 Объявляет — const FModule* Module = &(State.Module);
688 Если ((AddressId - Module->Id) >= Module->IdSize)
690   Возвращает nullptr
695 Объявляет — uint32 FuncId = uint32(Address - IdToAddress(Module->Id));
696 Объявляет — TArrayView<FFunction> FuncsView(Module->Functions, Module->NumFunctions);
697 Объявляет — uint32 Index = Algo::UpperBound(FuncsView, FuncId, IdPredicate);
698 Если (Index == 0)
700   Возвращает nullptr
703 Объявляет — const FFunction* Function = Module->Functions + (Index - 1);
704 Если (FuncId >= Function->End)
708   Объявляет — static FFunction NoFrameFunction = { .RspBias = 1, };
711   Возвращает &NoFrameFunction
714 Ветка препроцессора — #if BACKTRACE_DBGLVL >= 2
715   Если ((FuncId - Function->Id) >= Function->End - Function->Id)
717     Вызывает PLATFORM_BREAK()
718     Возвращает nullptr
722 Возвращает Function
```

<a id="sym-1201569"></a>

## FBacktracer::GetBacktraceId

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 726 · function

```
uint32 FBacktracer::GetBacktraceId(UPTRINT ProgCounter,const UPTRINT * StackPointer,uint32 FrameSkip)
```

AST · строки 726–890

```
728 Объявляет — FLookupState LookupState = {};
729 Объявляет — uint64 Frames[UE_CALLSTACK_TRACE_MAX_FRAMES];
731 Ветка препроцессора — #if BACKTRACE_DBGLVL >= 3
732   Объявляет — UPTRINT TruthBacktrace[1024];
733   Объявляет — uint32 NumTruth = RtlCaptureStackBackTrace(0, 1024, (void**)TruthBacktrace, nullptr);
734   Объявляет — UPTRINT* TruthCursor = TruthBacktrace;
735   Цикл — for (; *TruthCursor != *StackPointer; ++TruthCursor)
735     Операция — ;
738 Ветка препроцессора — #if BACKTRACE_DBGLVL >= 2
739   Объявляет — struct { void* Sp; void* Ip; const FFunction* Function; } Backtrace[1024] = {};
740   Объявляет — uint32 NumBacktrace = 0;
743 Объявляет — uint64 BacktraceHash = 0;
744 Объявляет — uint32 FrameIdx = 0;
746 Объявляет — auto AddFrame = [&] (int32 RspBias) { StackPointer += RspBias; ProgCounter = StackPointer[-1]; if (ProgCounter == 0) { return false; } if (FrameSkip != 0) { --FrameSkip; return true; } // This is a simple order-dependent LCG. Should be sufficient enough BacktraceHash += ProgCounter; BacktraceHash *= 0x30be8efa499c249dull; Frames[FrameIdx++] = ProgCounter; return FrameIdx < UE_ARRAY_COUNT(Frames); };
769 Ветка препроцессора — #if BACKTRACE_LOCK_FREE
771   Объявляет — bool Locked = false;
772   Ветка препроцессора — #else
773     Объявляет — FScopeLock _(&Lock);
775 Цикл с условием — while (true)
777   Объявляет — UPTRINT RetAddr = ProgCounter;
779   Ветка препроцессора — #if BACKTRACE_LOCK_FREE
780     Объявляет — int32 RspBias;
781     Объявляет — bool bIsAlreadyInTable;
782     Вызывает FunctionLookups.Find(RetAddr, &RspBias, &bIsAlreadyInTable)
783     Если (bIsAlreadyInTable)
785       Если (RspBias < 0)
787         Выходит из ближайшего цикла или switch — break;
789       Иначе
789         Если (!AddFrame(RspBias))
791           Выходит из ближайшего цикла или switch — break;
793       Переходит к следующей итерации — continue;
795     Если (!Locked)
797       Вызывает Lock.Lock()
798       Записывает в Locked значение true
805       Если (bReentranceCheck)
807         Выходит из ближайшего цикла или switch — break;
812   Объявляет — const FFunction* Function = LookupFunction(RetAddr, LookupState);
813   Если (Function == nullptr)
815     Ветка препроцессора — #if BACKTRACE_LOCK_FREE
818       Если (GModulesAreInitialized)
820         Объявляет — TGuardValue<bool> ReentranceGuard(bReentranceCheck, true);
821         Вызывает FunctionLookups.Emplace(RetAddr, -1)
824     Выходит из ближайшего цикла или switch — break;
827   Ветка препроцессора — #if BACKTRACE_LOCK_FREE
831     Объявляет — int32 StoreBias = Function->RspBias < 0 ? -1 : Function->RspBias;
832     Объявляет — TGuardValue<bool> ReentranceGuard(bReentranceCheck, true);
833     Вызывает FunctionLookups.Emplace(RetAddr, StoreBias)
837   Ветка препроцессора — #if BACKTRACE_DBGLVL >= 2
838     Если (NumBacktrace < 1024)
840       Записывает в Backtrace[NumBacktrace++] значение { StackPointer, (void*)RetAddr, Function, }
848   Если (Function->RspBias < 0)
852     Ветка препроцессора — #if BACKTRACE_DBGLVL >= 1
853       Операция — NumFpTruncations++
855     Выходит из ближайшего цикла или switch — break;
858   Если (!AddFrame(Function->RspBias))
860     Выходит из ближайшего цикла или switch — break;
865 Объявляет — FCallstackTracer::FBacktraceEntry BacktraceEntry;
866 Записывает в BacktraceEntry.Hash значение BacktraceHash
867 Записывает в BacktraceEntry.FrameCount значение FrameIdx
868 Записывает в BacktraceEntry.Frames значение Frames
870 Ветка препроцессора — #if BACKTRACE_DBGLVL >= 3
871   Цикл — for (uint32 i = 0; i < NumBacktrace; ++i)
873     Если ((void*)TruthCursor[i] != Backtrace[i].Ip)
875       Вызывает PLATFORM_BREAK()
876       Выходит из ближайшего цикла или switch — break;
881 Ветка препроцессора — #if BACKTRACE_LOCK_FREE
882   Если (Locked)
884     Вызывает Lock.Unlock()
889 Возвращает CallstackTracer.AddCallstack(BacktraceEntry)
```

<a id="sym-1201570"></a>

## FBacktracer::GetBacktraceId::__anon34a729210602

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 747 · function

```
FBacktracer::GetBacktraceId::__anon34a729210602(int32 RspBias)
```

Лямбда AST · строки 747–767

```
746 Захват лямбды — [&]
748 Обновляет StackPointer операцией += с RspBias
749 Записывает в ProgCounter значение StackPointer[-1]
750 Если (ProgCounter == 0)
752   Возвращает false
755 Если (FrameSkip != 0)
757   Операция — --FrameSkip
758   Возвращает true
762 Обновляет BacktraceHash операцией += с ProgCounter
763 Обновляет BacktraceHash операцией *= с 0x30be8efa499c249dull
765 Записывает в Frames[FrameIdx++] значение ProgCounter
766 Возвращает FrameIdx < UE_ARRAY_COUNT(Frames)
```

<a id="sym-1201571"></a>

## FBacktracer::FBacktracer

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 898 · prototype

```
FBacktracer::FBacktracer(FMalloc * InMalloc)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187333) · [вариант 2](symbols-1195.md#sym-1194414) · [вариант 3](symbols-1202.md#sym-1201559) · [вариант 4](symbols-1202.md#sym-1201578) · [вариант 5](symbols-1202.md#sym-1201989)

<a id="sym-1201572"></a>

## FBacktracer::~FBacktracer

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 899 · prototype

```
FBacktracer::~FBacktracer()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187334) · [вариант 2](symbols-1195.md#sym-1194415) · [вариант 3](symbols-1202.md#sym-1201560) · [вариант 4](symbols-1202.md#sym-1201579) · [вариант 5](symbols-1202.md#sym-1201990)

<a id="sym-1201573"></a>

## FBacktracer::Get

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 900 · prototype

```
FBacktracer * FBacktracer::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187335) · [вариант 2](symbols-1195.md#sym-1194416) · [вариант 3](symbols-1202.md#sym-1201561) · [вариант 4](symbols-1202.md#sym-1201580) · [вариант 5](symbols-1202.md#sym-1201991)

<a id="sym-1201574"></a>

## FBacktracer::GetBacktraceId

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 901 · prototype

```
uint32 FBacktracer::GetBacktraceId(const void * AddressOfReturnAddress,uint32 FrameSkip)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201581)

<a id="sym-1201575"></a>

## FBacktracer::GetBacktraceId

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 902 · prototype

```
uint32 FBacktracer::GetBacktraceId(uint64 ReturnAddress,uint32 FrameSkip)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201582)

<a id="sym-1201576"></a>

## FBacktracer::AddModule

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 903 · function

```
void FBacktracer::AddModule(UPTRINT Base,const TCHAR * Name)
```

AST · строки 903–903

```
903 Пустое тело функции.
```

<a id="sym-1201577"></a>

## FBacktracer::RemoveModule

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 904 · function

```
void FBacktracer::RemoveModule(UPTRINT Base)
```

AST · строки 904–904

```
904 Пустое тело функции.
```

<a id="sym-1201578"></a>

## FBacktracer::FBacktracer

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 916 · function

```
FBacktracer::FBacktracer(FMalloc * InMalloc)
```

Внешние ветви препроцессора по исходному тексту

```
#if defined(PLATFORM_SUPPORTS_TRACE_WIN32_CALLSTACK) && UE_CALLSTACK_TRACE_ENABLED
#if UE_CALLSTACK_TRACE_USE_UNWIND_TABLES → #else // UE_CALLSTACK_TRACE_USE_UNWIND_TABLES
```

AST · строки 916–921

```
917 Инициализирует — : Malloc(InMalloc) , CallstackTracer(InMalloc)
920 Записывает в Instance значение this
```

<a id="sym-1201579"></a>

## FBacktracer::~FBacktracer

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 924 · function

```
FBacktracer::~FBacktracer()
```

Внешние ветви препроцессора по исходному тексту

```
#if defined(PLATFORM_SUPPORTS_TRACE_WIN32_CALLSTACK) && UE_CALLSTACK_TRACE_ENABLED
#if UE_CALLSTACK_TRACE_USE_UNWIND_TABLES → #else // UE_CALLSTACK_TRACE_USE_UNWIND_TABLES
```

AST · строки 924–926

```
925 Пустое тело функции.
```

<a id="sym-1201580"></a>

## FBacktracer::Get

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 929 · function

```
FBacktracer * FBacktracer::Get()
```

Внешние ветви препроцессора по исходному тексту

```
#if defined(PLATFORM_SUPPORTS_TRACE_WIN32_CALLSTACK) && UE_CALLSTACK_TRACE_ENABLED
#if UE_CALLSTACK_TRACE_USE_UNWIND_TABLES → #else // UE_CALLSTACK_TRACE_USE_UNWIND_TABLES
```

AST · строки 929–932

```
931 Возвращает Instance
```

<a id="sym-1201581"></a>

## FBacktracer::GetBacktraceId

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 935 · function

```
uint32 FBacktracer::GetBacktraceId(const void * AddressOfReturnAddress,uint32 FrameSkip)
```

AST · строки 935–939

```
937 Объявляет — const uint64 ReturnAddress = *(const uint64*)AddressOfReturnAddress;
938 Возвращает GetBacktraceId(ReturnAddress, FrameSkip)
```

<a id="sym-1201582"></a>

## FBacktracer::GetBacktraceId

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 942 · function

```
uint32 FBacktracer::GetBacktraceId(uint64 ReturnAddress,uint32 FrameSkip)
```

AST · строки 942–995

```
944 Ветка препроцессора — #if !UE_BUILD_SHIPPING
945   Объявляет — uint64 StackFrames[UE_CALLSTACK_TRACE_MAX_FRAMES];
946   Объявляет — int32 NumStackFrames = FPlatformStackWalk::CaptureStackBackTrace(StackFrames, UE_ARRAY_COUNT(StackFrames));
947   Если (NumStackFrames > 0)
949     Объявляет — FCallstackTracer::FBacktraceEntry BacktraceEntry;
950     Объявляет — uint64 BacktraceId = 0;
951     Объявляет — uint32 FrameIdx = 0;
952     Объявляет — bool bUseAddress = false;
953     Цикл — for (int32 Index = 0; Index < NumStackFrames; Index++)
955       Если (!bUseAddress)
958         Если (StackFrames[Index] == (uint64)ReturnAddress)
960           Записывает в bUseAddress значение true
963       Если (bUseAddress || NumStackFrames == 1)
965         Объявляет — uint64 RetAddr = StackFrames[Index];
966         Записывает в StackFrames[FrameIdx++] значение RetAddr
969         Обновляет BacktraceId операцией += с RetAddr
970         Обновляет BacktraceId операцией *= с 0x30be8efa499c249dull
975     Записывает в BacktraceEntry.Hash значение BacktraceId
977     Если (FrameIdx > FrameSkip)
979       Записывает в BacktraceEntry.FrameCount значение FrameIdx - FrameSkip
980       Записывает в BacktraceEntry.Frames значение StackFrames + FrameSkip
982     Иначе
984       Записывает в BacktraceEntry.FrameCount значение FrameIdx
985       Записывает в BacktraceEntry.Frames значение StackFrames
990     Возвращает CallstackTracer.AddCallstack(BacktraceEntry)
994 Возвращает 0
```

<a id="sym-1201583"></a>

## Modules_Create

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 999 · prototype

```
void Modules_Create(FMalloc *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1022](symbols-1202.md#sym-1201586)

<a id="sym-1201584"></a>

## Modules_Subscribe

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 1000 · prototype

```
void Modules_Subscribe(void (*)(bool,void *,const TCHAR *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1023](symbols-1202.md#sym-1201586)

<a id="sym-1201585"></a>

## Modules_Initialize

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 1001 · prototype

```
void Modules_Initialize()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 140](symbols-1188.md#sym-1187340) · [строка 130](symbols-1195.md#sym-1194421) · [строка 1036](symbols-1202.md#sym-1201588) · [строка 141](symbols-1202.md#sym-1201995)

<a id="sym-1201586"></a>

## CallstackTrace_CreateInternal

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 1004 · function

```
void CallstackTrace_CreateInternal(FMalloc * Malloc)
```

AST · строки 1004–1031

```
1007 Если (FBacktracer::Get() != nullptr)
1009   Завершает вызов без значения
1013 Объявляет — void* Alloc = Malloc->Malloc(sizeof(FBacktracer), alignof(FBacktracer));
1014 Операция — new (Alloc) FBacktracer(Malloc)
1016 Объявляет — const TCHAR* CmdLine = ::GetCommandLineW();
1017 Если (const TCHAR* TraceArg = FCString::Stristr(CmdLine, TEXT("-tracefullcallstacks")))
1019   Записывает в GFullBacktraces значение true
1022 Вызывает Modules_Create(Malloc)
1023 Вызывает Modules_Subscribe( [] (bool bLoad, void* Module, const TCHAR* Name) { bLoad ? FBacktracer::Get()->AddModule(UPTRINT(Module), Name) //-V522 : FBacktracer::Get()->RemoveModule(UPTRINT(Module)); } )
```

<a id="sym-1201587"></a>

## CallstackTrace_CreateInternal::__anon34a729210702

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 1025 · function

```
CallstackTrace_CreateInternal::__anon34a729210702(bool bLoad, void* Module, const TCHAR* Name)
```

Лямбда AST · строки 1025–1029

```
1024 Захват лямбды — []
1026 Операция — bLoad ? FBacktracer::Get()->AddModule(UPTRINT(Module), Name) //-V522 : FBacktracer::Get()->RemoveModule(UPTRINT(Module))
```

<a id="sym-1201588"></a>

## CallstackTrace_InitializeInternal

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 1034 · function

```
void CallstackTrace_InitializeInternal()
```

AST · строки 1034–1038

```
1036 Вызывает Modules_Initialize()
1037 Записывает в GModulesAreInitialized значение true
```

<a id="sym-1201589"></a>

## CallstackTrace_FilterModule

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 1042 · function

```
bool CallstackTrace_FilterModule(FStringView ModuleName)
```

AST · строки 1042–1045

```
1044 Возвращает !ModuleName.Contains(TEXTVIEW("Binaries")) && ModuleName.Contains(TEXTVIEW("ThirdParty"))
```

<a id="sym-1201590"></a>

## CallstackTrace_GetStackFrame

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 1049 · function

```
FORCENOINLINE const UPTRINT * CallstackTrace_GetStackFrame()
```

AST · строки 1049–1070

```
1053 Ветка препроцессора — #if defined(__clang__)
1058   Операция — enum { Bias = 2 }
1059   Возвращает (UPTRINT*)__builtin_frame_address(0) + Bias
1061   Ветка препроцессора — #elif defined(_MSC_VER)
1064     Операция — enum { Bias = 1 }
1065     Возвращает (UPTRINT*)_AddressOfReturnAddress() + Bias
1067     Ветка препроцессора — #else
1068       Возвращает nullptr
```

<a id="sym-1201591"></a>

## CallstackTrace_GetCurrentId_Private

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 1073 · function

```
FORCENOINLINE uint32 CallstackTrace_GetCurrentId_Private()
```

AST · строки 1073–1108

```
1075 Объявляет — FBacktracer* Instance = FBacktracer::Get();
1076 Если (Instance == nullptr)
1078   Возвращает 0
1083 Объявляет — const uint32 FrameSkip = 1;
1085 Ветка препроцессора — #if UE_CALLSTACK_TRACE_USE_UNWIND_TABLES
1087   Объявляет — const UPTRINT* StackPtr = CallstackTrace_GetStackFrame();
1088   Если (StackPtr == nullptr)
1090     Возвращает 0
1094   Объявляет — UPTRINT ProgCounter = UPTRINT(&CallstackTrace_GetCurrentId_Private);
1095   Возвращает Instance->GetBacktraceId(ProgCounter, StackPtr, FrameSkip)
1097   Ветка препроцессора — #else
1099     Объявляет — void* StackAddress = PLATFORM_RETURN_ADDRESS_FOR_CALLSTACKTRACING();
1101     Ветка препроцессора — #if PLATFORM_USE_CALLSTACK_ADDRESS_POINTER
1102       Возвращает Instance->GetBacktraceId(StackAddress, FrameSkip)
1103       Ветка препроцессора — #else
1104         Возвращает Instance->GetBacktraceId((uint64)StackAddress, FrameSkip)
```

<a id="sym-1201592"></a>

## CallstackTrace_GetCurrentId

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsCallstackTrace.cpp, строка 1111 · function

```
uint32 CallstackTrace_GetCurrentId()
```

AST · строки 1111–1119

```
1113 Если (!UE_TRACE_CHANNELEXPR_IS_ENABLED(CallstackChannel))
1115   Возвращает 0
1118 Возвращает CallstackTrace_GetCurrentId_Private()
```

<a id="sym-1201593"></a>

## MemoryTrace_CreateInternal

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 33 · prototype

```
FMalloc * MemoryTrace_CreateInternal(FMalloc *,int32,const WIDECHAR * const *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 30](symbols-1188.md#sym-1187404)

<a id="sym-1201594"></a>

## FAddrPack::FAddrPack

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 38 · prototype

```
FAddrPack::FAddrPack()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1201595"></a>

## FAddrPack::FAddrPack

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 39 · function

```
FAddrPack::FAddrPack(UPTRINT Addr,uint16 Value)
```

Передаёт управление Set с аргументами Addr, Value. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает Set(Addr, Value)
```

<a id="sym-1201596"></a>

## FAddrPack::Set

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 40 · function

```
void FAddrPack::Set(UPTRINT Addr,uint16 Value)
```

AST · строки 40–40

```
40 Записывает в Inner значение uint64(Addr) | (uint64(Value) << 48ull)
```

<a id="sym-1201597"></a>

## FVirtualWinApiHooks::Initialize

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 51 · prototype

```
void FVirtualWinApiHooks::Initialize(bool bInLight)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201617)

<a id="sym-1201598"></a>

## FVirtualWinApiHooks::FVirtualWinApiHooks

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 54 · prototype

```
FVirtualWinApiHooks::FVirtualWinApiHooks()
```

Реализация для этой записи пока не установлена.

<a id="sym-1201599"></a>

## FVirtualWinApiHooks::VmAlloc

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 56 · prototype

```
LPVOID WINAPI FVirtualWinApiHooks::VmAlloc(LPVOID Address,SIZE_T Size,DWORD Type,DWORD Protect)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201618)

<a id="sym-1201600"></a>

## FVirtualWinApiHooks::VmAllocEx

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 57 · prototype

```
LPVOID WINAPI FVirtualWinApiHooks::VmAllocEx(HANDLE Process,LPVOID Address,SIZE_T Size,DWORD Type,DWORD Protect)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201620)

<a id="sym-1201601"></a>

## FVirtualWinApiHooks::VmAlloc2

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 59 · prototype

```
PVOID WINAPI FVirtualWinApiHooks::VmAlloc2(HANDLE Process,PVOID BaseAddress,SIZE_T Size,ULONG AllocationType,ULONG PageProtection,MEM_EXTENDED_PARAMETER * ExtendedParameters,ULONG ParameterCount)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201622)

<a id="sym-1201602"></a>

## FVirtualWinApiHooks::PVOID

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 61 · prototype

```
FVirtualWinApiHooks::PVOID(WINAPI * VmAlloc2Orig)
```

Явное объявление · строки 61–61

```
61 Объявляет указатель на функцию в поле VmAlloc2Orig. Тип результата — PVOID. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-1201603"></a>

## FVirtualWinApiHooks::VmAlloc2

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 64 · prototype

```
LPVOID WINAPI FVirtualWinApiHooks::VmAlloc2(HANDLE Process,LPVOID BaseAddress,SIZE_T Size,ULONG AllocationType,ULONG PageProtection,void * ExtendedParameters,ULONG ParameterCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1201604"></a>

## FVirtualWinApiHooks::LPVOID

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 66 · prototype

```
FVirtualWinApiHooks::LPVOID(WINAPI * VmAlloc2Orig)
```

Явное объявление · строки 66–66

```
66 Объявляет указатель на функцию в поле VmAlloc2Orig. Тип результата — LPVOID. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-1201605"></a>

## FVirtualWinApiHooks::VmFree

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 69 · prototype

```
BOOL WINAPI FVirtualWinApiHooks::VmFree(LPVOID Address,SIZE_T Size,DWORD Type)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201619)

<a id="sym-1201606"></a>

## FVirtualWinApiHooks::VmFreeEx

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 70 · prototype

```
BOOL WINAPI FVirtualWinApiHooks::VmFreeEx(HANDLE Process,LPVOID Address,SIZE_T Size,DWORD Type)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201621)

<a id="sym-1201607"></a>

## FVirtualWinApiHooks::LPVOID

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 71 · prototype

```
FVirtualWinApiHooks::LPVOID(WINAPI * VmAllocOrig)
```

Явное объявление · строки 71–71

```
71 Объявляет указатель на функцию в поле VmAllocOrig. Тип результата — LPVOID. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-1201608"></a>

## FVirtualWinApiHooks::LPVOID

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 72 · prototype

```
FVirtualWinApiHooks::LPVOID(WINAPI * VmAllocExOrig)
```

Явное объявление · строки 72–72

```
72 Объявляет указатель на функцию в поле VmAllocExOrig. Тип результата — LPVOID. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-1201609"></a>

## FVirtualWinApiHooks::BOOL

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 73 · prototype

```
FVirtualWinApiHooks::BOOL(WINAPI * VmFreeOrig)
```

Явное объявление · строки 73–73

```
73 Объявляет указатель на функцию в поле VmFreeOrig. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-1201610"></a>

## FVirtualWinApiHooks::BOOL

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 74 · prototype

```
FVirtualWinApiHooks::BOOL(WINAPI * VmFreeExOrig)
```

Явное объявление · строки 74–74

```
74 Объявляет указатель на функцию в поле VmFreeExOrig. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-1201611"></a>

## LPVOID

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 80 · prototype

```
LPVOID(WINAPI * FVirtualWinApiHooks::VmAllocOrig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1201612"></a>

## LPVOID

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 81 · prototype

```
LPVOID(WINAPI * FVirtualWinApiHooks::VmAllocExOrig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1201613"></a>

## PVOID

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 83 · prototype

```
PVOID(WINAPI * FVirtualWinApiHooks::VmAlloc2Orig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1201614"></a>

## LPVOID

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 85 · prototype

```
LPVOID(WINAPI * FVirtualWinApiHooks::VmAlloc2Orig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1201615"></a>

## BOOL

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 87 · prototype

```
BOOL(WINAPI * FVirtualWinApiHooks::VmFreeOrig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1201616"></a>

## BOOL

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 88 · prototype

```
BOOL(WINAPI * FVirtualWinApiHooks::VmFreeExOrig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1201617"></a>

## FVirtualWinApiHooks::Initialize

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 91 · function

```
void FVirtualWinApiHooks::Initialize(bool bInLight)
```

AST · строки 91–144

```
93 Записывает в bLight значение bInLight
98 Вызывает DetourTransactionBegin()
99 Вызывает DetourUpdateThread(GetCurrentThread())
101 Записывает в VmFreeOrig значение VirtualFree
102 Вызывает DetourAttach(&VmFreeOrig, &FVirtualWinApiHooks::VmFree)
104 Записывает в VmFreeExOrig значение VirtualFreeEx
105 Вызывает DetourAttach(&VmFreeExOrig, &FVirtualWinApiHooks::VmFreeEx)
107 Ветка препроцессора — #if PLATFORM_WINDOWS
108   Ветка препроцессора — #if (NTDDI_VERSION >= NTDDI_WIN10_RS4)
110     Записывает в VmAlloc2Orig значение VirtualAlloc2
111     Вызывает DetourAttach(&VmAlloc2Orig, &FVirtualWinApiHooks::VmAlloc2)
113     Ветка препроцессора — #else // NTDDI_VERSION
115       Записывает в VmAlloc2Orig значение nullptr
116       Объявляет — HINSTANCE DllInstance;
117       Записывает в DllInstance значение LoadLibrary(TEXT("kernelbase.dll"))
118       Если (DllInstance != NULL)
120         Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS VmAlloc2Orig = (FnVirtualAlloc2)GetProcAddress(DllInstance, "VirtualAlloc2");
122         Объявляет — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS FreeLibrary(DllInstance);
125       Если (VmAlloc2Orig)
127         Вызывает DetourAttach(&VmAlloc2Orig, &FVirtualWinApiHooks::VmAlloc2)
133 Записывает в VmAllocExOrig значение VirtualAllocEx
134 Вызывает DetourAttach(&VmAllocExOrig, &FVirtualWinApiHooks::VmAllocEx)
136 Записывает в VmAllocOrig значение VirtualAlloc
137 Вызывает DetourAttach(&VmAllocOrig, &FVirtualWinApiHooks::VmAlloc)
139 Объявляет — LONG Result = DetourTransactionCommit();
140 Если (Result != NO_ERROR)
142   Вызывает UE_LOGF(LogMemory, Warning, "Memory trace failed to install hooks. Detours returned 0x%08x", Result)
```

<a id="sym-1201618"></a>

## FVirtualWinApiHooks::VmAlloc

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 147 · function

```
LPVOID WINAPI FVirtualWinApiHooks::VmAlloc(LPVOID Address,SIZE_T Size,DWORD Type,DWORD Protect)
```

AST · строки 147–161

```
149 Объявляет — LPVOID Ret = VmAllocOrig(Address, Size, Type, Protect);
153 Если (Ret != nullptr && ((Type & MEM_RESERVE) || ((Type & MEM_COMMIT) && Address == nullptr)))
156   Вызывает MemoryTrace_Alloc((uint64)Ret, Size, 0, EMemoryTraceRootHeap::SystemMemory)
157   Вызывает MemoryTrace_MarkAllocAsHeap((uint64)Ret, EMemoryTraceRootHeap::SystemMemory)
160 Возвращает Ret
```

<a id="sym-1201619"></a>

## FVirtualWinApiHooks::VmFree

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 164 · function

```
BOOL WINAPI FVirtualWinApiHooks::VmFree(LPVOID Address,SIZE_T Size,DWORD Type)
```

AST · строки 164–173

```
166 Если (Type & MEM_RELEASE)
168   Вызывает MemoryTrace_UnmarkAllocAsHeap((uint64)Address, EMemoryTraceRootHeap::SystemMemory)
169   Вызывает MemoryTrace_Free((uint64)Address, EMemoryTraceRootHeap::SystemMemory)
172 Возвращает VmFreeOrig(Address, Size, Type)
```

<a id="sym-1201620"></a>

## FVirtualWinApiHooks::VmAllocEx

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 176 · function

```
LPVOID WINAPI FVirtualWinApiHooks::VmAllocEx(HANDLE Process,LPVOID Address,SIZE_T Size,DWORD Type,DWORD Protect)
```

AST · строки 176–188

```
178 Объявляет — LPVOID Ret = VmAllocExOrig(Process, Address, Size, Type, Protect);
180 Если (Process == GetCurrentProcess() && Ret != nullptr && ((Type & MEM_RESERVE) || ((Type & MEM_COMMIT) && Address == nullptr)))
183   Вызывает MemoryTrace_Alloc((uint64)Ret, Size, 0, EMemoryTraceRootHeap::SystemMemory)
184   Вызывает MemoryTrace_MarkAllocAsHeap((uint64)Ret, EMemoryTraceRootHeap::SystemMemory)
187 Возвращает Ret
```

<a id="sym-1201621"></a>

## FVirtualWinApiHooks::VmFreeEx

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 191 · function

```
BOOL WINAPI FVirtualWinApiHooks::VmFreeEx(HANDLE Process,LPVOID Address,SIZE_T Size,DWORD Type)
```

AST · строки 191–200

```
193 Если (Process == GetCurrentProcess() && (Type & MEM_RELEASE))
195   Вызывает MemoryTrace_UnmarkAllocAsHeap((uint64)Address, EMemoryTraceRootHeap::SystemMemory)
196   Вызывает MemoryTrace_Free((uint64)Address, EMemoryTraceRootHeap::SystemMemory)
199 Возвращает VmFreeExOrig(Process, Address, Size, Type)
```

<a id="sym-1201622"></a>

## FVirtualWinApiHooks::VmAlloc2

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 204 · function

```
PVOID WINAPI FVirtualWinApiHooks::VmAlloc2(HANDLE Process,PVOID BaseAddress,SIZE_T Size,ULONG Type,ULONG PageProtection,MEM_EXTENDED_PARAMETER * ExtendedParameters,ULONG ParameterCount)
```

AST · строки 204–221

```
211 Объявляет — LPVOID Ret = VmAlloc2Orig(Process, BaseAddress, Size, Type, PageProtection, ExtendedParameters, ParameterCount);
213 Если (Process == GetCurrentProcess() && Ret != nullptr && ((Type & MEM_RESERVE) || ((Type & MEM_COMMIT) && BaseAddress == nullptr)))
216   Вызывает MemoryTrace_Alloc((uint64)Ret, Size, 0, EMemoryTraceRootHeap::SystemMemory)
217   Вызывает MemoryTrace_MarkAllocAsHeap((uint64)Ret, EMemoryTraceRootHeap::SystemMemory)
220 Возвращает Ret
```

<a id="sym-1201623"></a>

## MemoryTrace_Create

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsMemoryTrace.cpp, строка 225 · function

```
FMalloc * MemoryTrace_Create(FMalloc * InMalloc)
```

AST · строки 225–243

```
227 Объявляет — bool bEnabled = false;
229 Объявляет — int ArgC = 0;
230 Объявляет — const WIDECHAR* CmdLine = ::GetCommandLineW();
231 Объявляет — const WIDECHAR* const* ArgV = ::CommandLineToArgvW(CmdLine, &ArgC);
232 Объявляет — FMalloc* OutMalloc = MemoryTrace_CreateInternal(InMalloc, ArgC, ArgV);
233 Вызывает ::LocalFree(HLOCAL(ArgV))
235 Если (OutMalloc != InMalloc)
237   Ветка препроцессора — #if defined(PLATFORM_SUPPORTS_TRACE_WIN32_VIRTUAL_MEMORY_HOOKS)
238     Вызывает FVirtualWinApiHooks::Initialize(false)
242 Возвращает OutMalloc
```

<a id="sym-1201624"></a>

## FNtDllFunction::FNtDllFunction

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 21 · function

```
FNtDllFunction::FNtDllFunction(const char * Name)
```

AST · строки 21–26

```
23 Объявляет — HMODULE NtDll = LoadLibraryW(L"ntdll.dll");
24 Вызывает check(NtDll)
25 Записывает в Addr значение GetProcAddress(NtDll, Name)
```

<a id="sym-1201625"></a>

## FNtDllFunction::operator () 

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 29 · function

```
unsigned int FNtDllFunction::operator () (ArgTypes...Args)
```

AST · строки 29–33

```
31 Операция — typedef unsigned int (NTAPI *Prototype)(ArgTypes...);
32 Возвращает (Prototype((void*)Addr))(Args...)
```

<a id="sym-1201626"></a>

## FModuleTrace::FModuleTrace

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 43 · prototype

```
FModuleTrace::FModuleTrace(FMalloc * InMalloc)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201634)

<a id="sym-1201627"></a>

## FModuleTrace::~FModuleTrace

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 44 · prototype

```
FModuleTrace::~FModuleTrace()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201635)

<a id="sym-1201628"></a>

## FModuleTrace::Get

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 45 · prototype

```
FModuleTrace * FModuleTrace::Get()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201636)

<a id="sym-1201629"></a>

## FModuleTrace::Initialize

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 46 · prototype

```
void FModuleTrace::Initialize()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201637)

<a id="sym-1201630"></a>

## FModuleTrace::Subscribe

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 47 · prototype

```
void FModuleTrace::Subscribe(SubscribeFunc Function)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201639)

<a id="sym-1201631"></a>

## FModuleTrace::OnDllLoaded

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 50 · prototype

```
void FModuleTrace::OnDllLoaded(const UNICODE_STRING & Name,UPTRINT Base)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201641)

<a id="sym-1201632"></a>

## FModuleTrace::OnDllUnloaded

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 51 · prototype

```
void FModuleTrace::OnDllUnloaded(UPTRINT Base)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201642)

<a id="sym-1201633"></a>

## FModuleTrace::OnDllNotification

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 52 · prototype

```
void FModuleTrace::OnDllNotification(unsigned int Reason,const void * DataPtr)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201640)

<a id="sym-1201634"></a>

## FModuleTrace::FModuleTrace

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 63 · function

```
FModuleTrace::FModuleTrace(FMalloc * InMalloc)
```

Выполняет присваивание Instance из this. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в Instance значение this
```

<a id="sym-1201635"></a>

## FModuleTrace::~FModuleTrace

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 69 · function

```
FModuleTrace::~FModuleTrace()
```

AST · строки 69–76

```
71 Если (CallbackCookie)
73   Объявляет — FNtDllFunction UnregisterFunc("LdrUnregisterDllNotification");
74   Вызывает UnregisterFunc(CallbackCookie)
```

<a id="sym-1201636"></a>

## FModuleTrace::Get

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 79 · function

```
FModuleTrace * FModuleTrace::Get()
```

AST · строки 79–82

```
81 Возвращает Instance
```

<a id="sym-1201637"></a>

## FModuleTrace::Initialize

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 85 · function

```
void FModuleTrace::Initialize()
```

AST с фрагментами · строки 85–125

```
87 Объявляет — using namespace UE::Trace;
89 Записывает в ProgramHeapId значение MemoryTrace_HeapSpec(SystemMemory, TEXT("Module"), EMemoryTraceHeapFlags::None)
91 Операция — UE_TRACE_LOG(Diagnostics, ModuleInit, ModuleChannel, sizeof(char) * 3) << ModuleInit.SymbolFormat("pdb", 3) << ModuleInit.ModuleBaseShift(uint8(0))
96 Объявляет — auto Thunk = [] (ULONG Reason, const void* Data, void* Context) { auto* Self = (FModuleTrace*)Context; Self->OnDllNotification(Reason, Data); };
102 Операция — typedef void (CALLBACK *ThunkType)(ULONG, const void*, void*);
103 Объявляет — auto ThunkImpl = ThunkType(Thunk);
105 Объявляет — FNtDllFunction RegisterFunc("LdrRegisterDllNotification");
106 Вызывает RegisterFunc(0, ThunkImpl, this, &CallbackCookie)
109 Объявляет — const TEB* ThreadEnvBlock = NtCurrentTeb();
110 Объявляет — const PEB* ProcessEnvBlock = ThreadEnvBlock->ProcessEnvironmentBlock;
111 Объявляет — const LIST_ENTRY* ModuleIter = ProcessEnvBlock->Ldr->InMemoryOrderModuleList.Flink;
112 Объявляет — const LIST_ENTRY* ModuleIterEnd = ModuleIter->Blink;
113 Тело цикла — do
115   Объявляет — const auto& ModuleData = *(LDR_DATA_TABLE_ENTRY*)(ModuleIter - 1);
116   Если (ModuleData.DllBase == 0)
118     Выходит из ближайшего цикла или switch — break;
121   Вызывает OnDllLoaded(ModuleData.FullDllName, UPTRINT(ModuleData.DllBase))
122   Записывает в ModuleIter значение ModuleIter->Flink
113 Условие продолжения — (ModuleIter != ModuleIterEnd)
```

<a id="sym-1201638"></a>

## FModuleTrace::Initialize::__anon3ca379de0102

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 97 · function

```
FModuleTrace::Initialize::__anon3ca379de0102(ULONG Reason, const void* Data, void* Context)
```

Лямбда AST · строки 97–100

```
96 Захват лямбды — []
98 Объявляет — auto* Self = (FModuleTrace*)Context;
99 Вызывает Self->OnDllNotification(Reason, Data)
```

<a id="sym-1201639"></a>

## FModuleTrace::Subscribe

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 128 · function

```
void FModuleTrace::Subscribe(SubscribeFunc Function)
```

Передаёт управление Subscribers.Add с аргументами Function. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает Subscribers.Add(Function)
```

<a id="sym-1201640"></a>

## FModuleTrace::OnDllNotification

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 134 · function

```
void FModuleTrace::OnDllNotification(unsigned int Reason,const void * DataPtr)
```

AST · строки 134–156

```
136 Операция — enum { LDR_DLL_NOTIFICATION_REASON_LOADED = 1, LDR_DLL_NOTIFICATION_REASON_UNLOADED = 2, }
142 Операция — struct FNotificationData { uint32 Flags; const UNICODE_STRING& FullPath; const UNICODE_STRING& BaseName; UPTRINT Base; }
149 Объявляет — const auto& Data = *(FNotificationData*)DataPtr;
151 Выбор ветви — switch (Reason)
153   Ветка LDR_DLL_NOTIFICATION_REASON_LOADED
153     Вызывает OnDllLoaded(Data.FullPath, Data.Base)
153     Выходит из ближайшего цикла или switch — break;
154   Ветка LDR_DLL_NOTIFICATION_REASON_UNLOADED
154     Вызывает OnDllUnloaded(Data.Base)
154     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1201641"></a>

## FModuleTrace::OnDllLoaded

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 159 · function

```
void FModuleTrace::OnDllLoaded(const UNICODE_STRING & Name,UPTRINT Base)
```

AST · строки 159–219

```
161 Объявляет — const auto* DosHeader = (IMAGE_DOS_HEADER*)Base;
162 Объявляет — const auto* NtHeaders = (IMAGE_NT_HEADERS*)(Base + DosHeader->e_lfanew);
163 Объявляет — const IMAGE_OPTIONAL_HEADER& OptionalHeader = NtHeaders->OptionalHeader;
164 Объявляет — TArray<uint8, TFixedAllocator<20>> ImageId;
167 Объявляет — const IMAGE_DATA_DIRECTORY& DebugInfoEntry = OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_DEBUG];
168 Объявляет — const auto* DebugEntries = (IMAGE_DEBUG_DIRECTORY*)(Base + DebugInfoEntry.VirtualAddress);
169 Цикл — for (uint32 i = 0, n = DebugInfoEntry.Size / sizeof(DebugEntries[0]); i < n; ++i)
171   Объявляет — const IMAGE_DEBUG_DIRECTORY& Entry = DebugEntries[i];
172   Если (Entry.Type == IMAGE_DEBUG_TYPE_CODEVIEW)
174     Операция — struct FCodeView7 { uint32 Signature; uint32 Guid[4]; uint32 Age; }
181     Если (Entry.SizeOfData < sizeof(FCodeView7))
183       Переходит к следующей итерации — continue;
186     Объявляет — const auto* CodeView7 = (FCodeView7*)(Base + Entry.AddressOfRawData);
187     Если (CodeView7->Signature != 'SDSR')
189       Переходит к следующей итерации — continue;
192     Вызывает ImageId.Append((uint8*)&CodeView7->Guid, sizeof(uint32) * 4)
193     Вызывает ImageId.Append((uint8*)&CodeView7->Age, sizeof(uint32))
194     Выходит из ближайшего цикла или switch — break;
199 Операция — UE_TRACE_LOG(Diagnostics, ModuleLoad, ModuleChannel, Name.Length + ImageId.Num()) << ModuleLoad.Name(Name.Buffer, Name.Length / 2) << ModuleLoad.Base(uint64(Base)) << ModuleLoad.Size(OptionalHeader.SizeOfImage) << ModuleLoad.ImageId(ImageId.GetData(), ImageId.Num())
205 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
207   Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
208   Вызывает LLM(UE_MEMSCOPE(ELLMTag::ProgramSize))
209   Вызывает MemoryTrace_Alloc(Base, OptionalHeader.SizeOfImage, 4 * 1024, EMemoryTraceRootHeap::SystemMemory)
210   Вызывает MemoryTrace_MarkAllocAsHeap(Base, ProgramHeapId)
211   Вызывает MemoryTrace_Alloc(Base, OptionalHeader.SizeOfImage, 4 * 1024, EMemoryTraceRootHeap::SystemMemory)
215 Перебор — for (SubscribeFunc Subscriber : Subscribers)
217   Вызывает Subscriber(true, (void*)Base, Name.Buffer)
```

<a id="sym-1201642"></a>

## FModuleTrace::OnDllUnloaded

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 222 · function

```
void FModuleTrace::OnDllUnloaded(UPTRINT Base)
```

AST · строки 222–237

```
224 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
225   Вызывает MemoryTrace_Free(Base, EMemoryTraceRootHeap::SystemMemory)
226   Вызывает MemoryTrace_UnmarkAllocAsHeap(Base, ProgramHeapId)
227   Вызывает MemoryTrace_Free(Base, EMemoryTraceRootHeap::SystemMemory)
230 Операция — UE_TRACE_LOG(Diagnostics, ModuleUnload, ModuleChannel) << ModuleUnload.Base(uint64(Base))
233 Перебор — for (SubscribeFunc Subscriber : Subscribers)
235   Вызывает Subscriber(false, (void*)Base, nullptr)
```

<a id="sym-1201643"></a>

## Modules_Create

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 242 · function

```
void Modules_Create(FMalloc * Malloc)
```

AST · строки 242–250

```
244 Если (FModuleTrace::Get() != nullptr)
246   Завершает вызов без значения
249 Объявляет — static FModuleTrace Instance(Malloc);
```

<a id="sym-1201644"></a>

## Modules_Initialize

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 253 · function

```
void Modules_Initialize()
```

AST · строки 253–259

```
255 Если (FModuleTrace* Instance = FModuleTrace::Get())
257   Вызывает Instance->Initialize()
```

<a id="sym-1201645"></a>

## Modules_Subscribe

Source/Runtime/Core/Private/ProfilingDebugging/Microsoft/WindowsModuleDiagnostics.cpp, строка 262 · function

```
void Modules_Subscribe(void (* Function)(bool,void *,const TCHAR *))
```

AST · строки 262–268

```
264 Если (FModuleTrace* Instance = FModuleTrace::Get())
266   Вызывает Instance->Subscribe(Function)
```

<a id="sym-1201646"></a>

## UE_TRACE_EVENT_FIELD

Source/Runtime/Core/Private/ProfilingDebugging/MiscTrace.cpp, строка 15 · function

```
UE_TRACE_EVENT_FIELD(const void *,BookmarkPoint)
```

Границы Ctags · строки 15–88

```
79 Объявляет — uint16 FileNameLen = uint16(strlen(File));
80 Объявляет — uint16 FormatStringLen = uint16(FCString::Strlen(Format));
82 Объявляет — uint32 DataSize = (FileNameLen * sizeof(ANSICHAR)) + (FormatStringLen * sizeof(TCHAR));
83 Операция — UE_TRACE_LOG(Misc, BookmarkSpec, BookmarkChannel, DataSize) << BookmarkSpec.BookmarkPoint(BookmarkPoint) << BookmarkSpec.Line(Line) << BookmarkSpec.FormatString(Format, FormatStringLen) << BookmarkSpec.FileName(File, FileNameLen)
```

<a id="sym-1201647"></a>

## FMiscTrace::OutputBeginRegion

Source/Runtime/Core/Private/ProfilingDebugging/MiscTrace.cpp, строка 90 · function

```
void FMiscTrace::OutputBeginRegion(const TCHAR * RegionName,const TCHAR * Category)
```

AST · строки 90–96

```
92 Операция — UE_TRACE_LOG(Misc, RegionBegin, RegionChannel) << RegionBegin.Cycle(FPlatformTime::Cycles64()) << RegionBegin.RegionName(RegionName) << RegionBegin.Category(Category == nullptr ? TEXT("") : Category)
```

<a id="sym-1201648"></a>

## FMiscTrace::OutputBeginRegionWithId

Source/Runtime/Core/Private/ProfilingDebugging/MiscTrace.cpp, строка 98 · function

```
uint64 FMiscTrace::OutputBeginRegionWithId(const TCHAR * RegionName,const TCHAR * Category)
```

AST · строки 98–106

```
100 Объявляет — const uint64 CycleAndId = FPlatformTime::Cycles64();
101 Операция — UE_TRACE_LOG(Misc, RegionBeginWithId, RegionChannel) << RegionBeginWithId.CycleAndId(CycleAndId) << RegionBeginWithId.RegionName(RegionName) << RegionBeginWithId.Category(Category == nullptr ? TEXT("") : Category)
105 Возвращает CycleAndId
```

<a id="sym-1201649"></a>

## FMiscTrace::OutputEndRegion

Source/Runtime/Core/Private/ProfilingDebugging/MiscTrace.cpp, строка 108 · function

```
void FMiscTrace::OutputEndRegion(const TCHAR * RegionName)
```

AST · строки 108–113

```
110 Операция — UE_TRACE_LOG(Misc, RegionEnd, RegionChannel) << RegionEnd.Cycle(FPlatformTime::Cycles64()) << RegionEnd.RegionName(RegionName)
```

<a id="sym-1201650"></a>

## FMiscTrace::OutputEndRegionWithId

Source/Runtime/Core/Private/ProfilingDebugging/MiscTrace.cpp, строка 115 · function

```
void FMiscTrace::OutputEndRegionWithId(uint64 RegionId)
```

AST · строки 115–120

```
117 Операция — UE_TRACE_LOG(Misc, RegionEndWithId, RegionChannel) << RegionEndWithId.Cycle(FPlatformTime::Cycles64()) << RegionEndWithId.RegionId(RegionId)
```

<a id="sym-1201651"></a>

## FMiscTrace::OutputBookmarkInternal

Source/Runtime/Core/Private/ProfilingDebugging/MiscTrace.cpp, строка 122 · function

```
void FMiscTrace::OutputBookmarkInternal(const void * BookmarkPoint,uint32 CallstackId,uint16 EncodedFormatArgsSize,uint8 * EncodedFormatArgs)
```

AST · строки 122–125

```
124 Вызывает OutputBookmarkInternalCycles(FPlatformTime::Cycles64(), BookmarkPoint, CallstackId, EncodedFormatArgsSize, EncodedFormatArgs)
```

<a id="sym-1201652"></a>

## FMiscTrace::OutputBookmarkInternalCycles

Source/Runtime/Core/Private/ProfilingDebugging/MiscTrace.cpp, строка 127 · function

```
void FMiscTrace::OutputBookmarkInternalCycles(uint64 Cycles,const void * BookmarkPoint,uint32 CallstackId,uint16 EncodedFormatArgsSize,uint8 * EncodedFormatArgs)
```

AST · строки 127–134

```
129 Операция — UE_TRACE_LOG(Misc, Bookmark, BookmarkChannel) << Bookmark.Cycle(Cycles) << Bookmark.BookmarkPoint(BookmarkPoint) << Bookmark.FormatArgs(EncodedFormatArgs, EncodedFormatArgsSize) << Bookmark.CallstackId(CallstackId)
```

<a id="sym-1201653"></a>

## FMiscTrace::OutputBeginFrame

Source/Runtime/Core/Private/ProfilingDebugging/MiscTrace.cpp, строка 136 · function

```
void FMiscTrace::OutputBeginFrame(ETraceFrameType FrameType)
```

AST · строки 136–147

```
138 Если (!UE_TRACE_MINIMAL_CHANNELEXPR_IS_ENABLED(FrameChannel))
140   Завершает вызов без значения
143 Объявляет — uint64 Cycle = FPlatformTime::Cycles64();
144 Операция — UE_TRACE_MINIMAL_LOG(Misc, BeginFrame, FrameChannel) << BeginFrame.Cycle(Cycle) << BeginFrame.FrameType((uint8)FrameType)
```

<a id="sym-1201654"></a>

## FMiscTrace::OutputEndFrame

Source/Runtime/Core/Private/ProfilingDebugging/MiscTrace.cpp, строка 149 · function

```
void FMiscTrace::OutputEndFrame(ETraceFrameType FrameType)
```

AST · строки 149–160

```
151 Если (!UE_TRACE_MINIMAL_CHANNELEXPR_IS_ENABLED(FrameChannel))
153   Завершает вызов без значения
156 Объявляет — uint64 Cycle = FPlatformTime::Cycles64();
157 Операция — UE_TRACE_MINIMAL_LOG(Misc, EndFrame, FrameChannel) << EndFrame.Cycle(Cycle) << EndFrame.FrameType((uint8)FrameType)
```

<a id="sym-1201655"></a>

## FMiscTrace::OutputScreenshot

Source/Runtime/Core/Private/ProfilingDebugging/MiscTrace.cpp, строка 162 · function

```
void FMiscTrace::OutputScreenshot(const TCHAR * Name,uint64 Cycle,uint32 Width,uint32 Height,TArray64<uint8> Data)
```

AST · строки 162–196

```
164 Объявляет — static std::atomic<uint32> ScreenshotId = 0;
166 Объявляет — const uint32 DataSize = (uint32) Data.Num();
167 Объявляет — const uint32 MaxChunkSize = TNumericLimits<uint16>::Max();
168 Объявляет — uint32 ChunkNum = (DataSize + MaxChunkSize - 1) / MaxChunkSize;
170 Объявляет — uint32 Id = ScreenshotId.fetch_add(1);
171 Операция — UE_TRACE_LOG(Misc, ScreenshotHeader, ScreenshotChannel) << ScreenshotHeader.Id(Id) << ScreenshotHeader.Name(Name, uint16(FCString::Strlen(Name))) << ScreenshotHeader.Cycle(Cycle) << ScreenshotHeader.Width(Width) << ScreenshotHeader.Height(Height) << ScreenshotHeader.TotalChunkNum(ChunkNum) << ScreenshotHeader.Size(DataSize)
180 Объявляет — uint32 RemainingSize = DataSize;
181 Цикл — for (uint32 Index = 0; Index < ChunkNum; ++Index)
183   Объявляет — uint16 Size = (uint16) FMath::Min(RemainingSize, MaxChunkSize);
185   Объявляет — uint8* ChunkData = Data.GetData() + MaxChunkSize * Index;
186   Операция — UE_TRACE_LOG(Misc, ScreenshotChunk, ScreenshotChannel) << ScreenshotChunk.Id(Id) << ScreenshotChunk.ChunkNum(Index) << ScreenshotChunk.Size(Size) << ScreenshotChunk.Data(ChunkData, Size)
192   Обновляет RemainingSize операцией -= с Size
195 Вызывает check(RemainingSize == 0)
```

<a id="sym-1201656"></a>

## FMiscTrace::ShouldTraceScreenshot

Source/Runtime/Core/Private/ProfilingDebugging/MiscTrace.cpp, строка 198 · function

```
bool FMiscTrace::ShouldTraceScreenshot()
```

Возвращает результат UE_TRACE_CHANNELEXPR_IS_ENABLED с аргументами ScreenshotChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает UE_TRACE_CHANNELEXPR_IS_ENABLED(ScreenshotChannel)
```

<a id="sym-1201657"></a>

## FMiscTrace::ShouldTraceBookmark

Source/Runtime/Core/Private/ProfilingDebugging/MiscTrace.cpp, строка 203 · function

```
bool FMiscTrace::ShouldTraceBookmark()
```

Возвращает результат UE_TRACE_CHANNELEXPR_IS_ENABLED с аргументами BookmarkChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает UE_TRACE_CHANNELEXPR_IS_ENABLED(BookmarkChannel)
```

<a id="sym-1201658"></a>

## FMiscTrace::ShouldTraceRegion

Source/Runtime/Core/Private/ProfilingDebugging/MiscTrace.cpp, строка 208 · function

```
bool FMiscTrace::ShouldTraceRegion()
```

Возвращает результат UE_TRACE_CHANNELEXPR_IS_ENABLED с аргументами RegionChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает UE_TRACE_CHANNELEXPR_IS_ENABLED(RegionChannel)
```

<a id="sym-1201659"></a>

## FCSChannel::OnToggle

Source/Runtime/Core/Private/ProfilingDebugging/PlatformEvents.cpp, строка 11 · function

```
bool FCSChannel::OnToggle(bool bNewState,const TCHAR ** OutReason)
```

AST · строки 11–18

```
13 Ветка препроцессора — #if PLATFORM_SUPPORTS_PLATFORM_EVENTS
14   Возвращает FPlatformEventsTrace::CanEnable(FPlatformEventsTrace::EEventType::ContextSwitch, OutReason)
15   Ветка препроцессора — #else
16     Возвращает false
```

<a id="sym-1201660"></a>

## FCSChannel::OnToggled

Source/Runtime/Core/Private/ProfilingDebugging/PlatformEvents.cpp, строка 19 · function

```
void FCSChannel::OnToggled(bool bNewState)
```

AST · строки 19–31

```
21 Ветка препроцессора — #if PLATFORM_SUPPORTS_PLATFORM_EVENTS
22   Если (bNewState)
24     Вызывает FPlatformEventsTrace::Enable(FPlatformEventsTrace::EEventType::ContextSwitch)
26   Иначе
28     Вызывает FPlatformEventsTrace::Disable(FPlatformEventsTrace::EEventType::ContextSwitch)
```

<a id="sym-1201661"></a>

## FSSChannel::OnToggle

Source/Runtime/Core/Private/ProfilingDebugging/PlatformEvents.cpp, строка 36 · function

```
bool FSSChannel::OnToggle(bool bNewState,const TCHAR ** OutReason)
```

AST · строки 36–43

```
38 Ветка препроцессора — #if PLATFORM_SUPPORTS_PLATFORM_EVENTS
39   Возвращает FPlatformEventsTrace::CanEnable(FPlatformEventsTrace::EEventType::StackSampling, OutReason)
40   Ветка препроцессора — #else
41     Возвращает false
```

<a id="sym-1201662"></a>

## FSSChannel::OnToggled

Source/Runtime/Core/Private/ProfilingDebugging/PlatformEvents.cpp, строка 44 · function

```
void FSSChannel::OnToggled(bool bNewState)
```

AST · строки 44–56

```
46 Ветка препроцессора — #if PLATFORM_SUPPORTS_PLATFORM_EVENTS
47   Если (bNewState)
49     Вызывает FPlatformEventsTrace::Enable(FPlatformEventsTrace::EEventType::StackSampling)
51   Иначе
53     Вызывает FPlatformEventsTrace::Disable(FPlatformEventsTrace::EEventType::StackSampling)
```

<a id="sym-1201663"></a>

## UE_TRACE_EVENT_FIELD

Source/Runtime/Core/Private/ProfilingDebugging/PlatformEvents.cpp, строка 67 · function

```
UE_TRACE_EVENT_FIELD(uint32,SamplingInterval)
```

Границы Ctags · строки 67–104

```
101 Объявляет — bool bShouldTrace = UE_TRACE_CHANNELEXPR_IS_ENABLED(StackSamplingChannel) || UE_TRACE_CHANNELEXPR_IS_ENABLED(ContextSwitchChannel);
102 Операция — UE_TRACE_LOG(PlatformEvent, Settings, bShouldTrace) << Settings.SamplingInterval(SamplingIntervalUsec)
```

<a id="sym-1201664"></a>

## FPlatformEventsTrace::OutputContextSwitch

Source/Runtime/Core/Private/ProfilingDebugging/PlatformEvents.cpp, строка 108 · function

```
void FPlatformEventsTrace::OutputContextSwitch(uint64 StartTime,uint64 EndTime,uint32 ThreadId,uint8 CoreNumber)
```

AST · строки 108–115

```
110 Операция — UE_TRACE_LOG(PlatformEvent, ContextSwitch, ContextSwitchChannel) << ContextSwitch.StartTime(StartTime) << ContextSwitch.EndTime(EndTime) << ContextSwitch.ThreadId(ThreadId) << ContextSwitch.CoreNumber(CoreNumber)
```

<a id="sym-1201665"></a>

## FPlatformEventsTrace::OutputStackSample

Source/Runtime/Core/Private/ProfilingDebugging/PlatformEvents.cpp, строка 119 · function

```
void FPlatformEventsTrace::OutputStackSample(uint64 Time,uint32 ThreadId,const uint64 * Addresses,uint32 AddressCount)
```

AST · строки 119–125

```
121 Операция — UE_TRACE_LOG(PlatformEvent, StackSample, StackSamplingChannel) << StackSample.Time(Time) << StackSample.ThreadId(ThreadId) << StackSample.Addresses(Addresses, AddressCount)
```

<a id="sym-1201666"></a>

## FPlatformEventsTrace::OutputThreadName

Source/Runtime/Core/Private/ProfilingDebugging/PlatformEvents.cpp, строка 129 · function

```
void FPlatformEventsTrace::OutputThreadName(uint32 ThreadId,uint32 ProcessId,const TCHAR * Name,uint32 NameLen)
```

AST · строки 129–136

```
131 Объявляет — bool bShouldTrace = UE_TRACE_CHANNELEXPR_IS_ENABLED(StackSamplingChannel) || UE_TRACE_CHANNELEXPR_IS_ENABLED(ContextSwitchChannel);
132 Операция — UE_TRACE_LOG(PlatformEvent, ThreadName, bShouldTrace) << ThreadName.ThreadId(ThreadId) << ThreadName.ProcessId(ProcessId) << ThreadName.Name(Name, NameLen)
```

<a id="sym-1201667"></a>

## FPlatformEventsTrace::GetEvent

Source/Runtime/Core/Private/ProfilingDebugging/PlatformEvents.cpp, строка 140 · function

```
FPlatformEventsTrace::EEventType FPlatformEventsTrace::GetEvent(const FString & Name)
```

AST · строки 140–154

```
142 Если (Name == TEXT("contextswitch"))
144   Возвращает FPlatformEventsTrace::EEventType::ContextSwitch
146 Иначе
146   Если (Name == TEXT("stacksampling"))
148     Возвращает FPlatformEventsTrace::EEventType::StackSampling
150   Иначе
152     Возвращает FPlatformEventsTrace::EEventType::None
```

<a id="sym-1201668"></a>

## FPlatformEventsTrace::OnTraceChannelUpdated

Source/Runtime/Core/Private/ProfilingDebugging/PlatformEvents.cpp, строка 158 · function

```
void FPlatformEventsTrace::OnTraceChannelUpdated(const FString & ChannelName,bool bIsEnabled)
```

AST · строки 158–173

```
160 Объявляет — FPlatformEventsTrace::EEventType Event = FPlatformEventsTrace::GetEvent(ChannelName.Replace(TEXT("Channel"), TEXT("")));
162 Если (Event != FPlatformEventsTrace::EEventType::None)
164   Если (bIsEnabled)
166     Вызывает FPlatformEventsTrace::Enable(Event)
168   Иначе
170     Вызывает FPlatformEventsTrace::Disable(Event)
```

<a id="sym-1201669"></a>

## FPlatformEventsTrace::PostInit

Source/Runtime/Core/Private/ProfilingDebugging/PlatformEvents.cpp, строка 177 · function

```
void FPlatformEventsTrace::PostInit()
```

AST · строки 177–188

```
179 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(ContextSwitchChannel))
181   Вызывает Enable(FPlatformEventsTrace::EEventType::ContextSwitch)
184 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(StackSamplingChannel))
186   Вызывает Enable(FPlatformEventsTrace::EEventType::StackSampling)
```

<a id="sym-1201670"></a>

## FPlatformFileTrace::BeginOpen

Source/Runtime/Core/Private/ProfilingDebugging/PlatformFileTrace.cpp, строка 88 · function

```
void FPlatformFileTrace::BeginOpen(const TCHAR * Path)
```

AST · строки 88–94

```
90 Объявляет — int32 PathLength = FCString::Strlen(Path);
91 Операция — UE_TRACE_LOG(PlatformFile, BeginOpen, FileChannel) << BeginOpen.Cycle(FPlatformTime::Cycles64()) << BeginOpen.Path(Path, PathLength)
```

<a id="sym-1201671"></a>

## FPlatformFileTrace::EndOpen

Source/Runtime/Core/Private/ProfilingDebugging/PlatformFileTrace.cpp, строка 96 · function

```
void FPlatformFileTrace::EndOpen(uint64 FileHandle)
```

AST · строки 96–109

```
98 Операция — UE_TRACE_LOG(PlatformFile, EndOpen, FileChannel) << EndOpen.Cycle(FPlatformTime::Cycles64()) << EndOpen.FileHandle(FileHandle)
101 Ветка препроцессора — #if PLATFORMFILETRACE_DEBUG_ENABLED
103   Объявляет — FScopeLock OpenHandlesScopeLock(&OpenHandlesLock);
104   Операция — ++OpenHandles.FindOrAdd(FileHandle, 0)
106   Ветка препроцессора — #else
107     Операция — ++OpenFileHandleCount
```

<a id="sym-1201672"></a>

## FPlatformFileTrace::FailOpen

Source/Runtime/Core/Private/ProfilingDebugging/PlatformFileTrace.cpp, строка 111 · function

```
void FPlatformFileTrace::FailOpen(const TCHAR * Path)
```

AST · строки 111–116

```
113 Операция — UE_TRACE_LOG(PlatformFile, EndOpen, FileChannel) << EndOpen.Cycle(FPlatformTime::Cycles64()) << EndOpen.FileHandle(uint64(-1))
```

<a id="sym-1201673"></a>

## FPlatformFileTrace::BeginReOpen

Source/Runtime/Core/Private/ProfilingDebugging/PlatformFileTrace.cpp, строка 118 · function

```
void FPlatformFileTrace::BeginReOpen(uint64 OldFileHandle)
```

AST · строки 118–123

```
120 Операция — UE_TRACE_LOG(PlatformFile, BeginReOpen, FileChannel) << BeginReOpen.Cycle(FPlatformTime::Cycles64()) << BeginReOpen.OldFileHandle(OldFileHandle)
```

<a id="sym-1201674"></a>

## FPlatformFileTrace::EndReOpen

Source/Runtime/Core/Private/ProfilingDebugging/PlatformFileTrace.cpp, строка 125 · function

```
void FPlatformFileTrace::EndReOpen(uint64 NewFileHandle)
```

AST · строки 125–138

```
127 Операция — UE_TRACE_LOG(PlatformFile, EndReOpen, FileChannel) << EndReOpen.Cycle(FPlatformTime::Cycles64()) << EndReOpen.NewFileHandle(NewFileHandle)
130 Ветка препроцессора — #if PLATFORMFILETRACE_DEBUG_ENABLED
132   Объявляет — FScopeLock OpenHandlesScopeLock(&OpenHandlesLock);
133   Операция — ++OpenHandles.FindOrAdd(NewFileHandle, 0)
135   Ветка препроцессора — #else
136     Операция — ++OpenFileHandleCount
```

<a id="sym-1201675"></a>

## FPlatformFileTrace::BeginClose

Source/Runtime/Core/Private/ProfilingDebugging/PlatformFileTrace.cpp, строка 140 · function

```
void FPlatformFileTrace::BeginClose(uint64 FileHandle)
```

AST · строки 140–145

```
142 Операция — UE_TRACE_LOG(PlatformFile, BeginClose, FileChannel) << BeginClose.Cycle(FPlatformTime::Cycles64()) << BeginClose.FileHandle(FileHandle)
```

<a id="sym-1201676"></a>

## FPlatformFileTrace::EndClose

Source/Runtime/Core/Private/ProfilingDebugging/PlatformFileTrace.cpp, строка 147 · function

```
void FPlatformFileTrace::EndClose(uint64 FileHandle)
```

AST · строки 147–175

```
149 Операция — UE_TRACE_LOG(PlatformFile, EndClose, FileChannel) << EndClose.Cycle(FPlatformTime::Cycles64())
151 Ветка препроцессора — #if PLATFORMFILETRACE_DEBUG_ENABLED
152   Объявляет — bool bUnderflow = false;
154   Объявляет — FScopeLock OpenHandlesScopeLock(&OpenHandlesLock);
155   Объявляет — int32& OpenCount = OpenHandles.FindOrAdd(FileHandle, 0);
156   Операция — --OpenCount
157   Если (OpenCount <= 0)
159     Записывает в bUnderflow значение OpenCount < 0
160     Вызывает OpenHandles.Remove(FileHandle)
163   Если (bUnderflow)
165     Вызывает UE_LOGF(LogCore, Error, "FPlatformFileTrace Close without an Open: FileHandle %llu.", FileHandle)
167   Ветка препроцессора — #else
168     Объявляет — int32 NewValue = --OpenFileHandleCount;
169     Если (NewValue == -1)
171       Вызывает UE_LOGF(LogCore, Error, "FPlatformFileTrace Close without an Open")
172       Операция — ++OpenFileHandleCount
```

<a id="sym-1201677"></a>

## FPlatformFileTrace::FailClose

Source/Runtime/Core/Private/ProfilingDebugging/PlatformFileTrace.cpp, строка 177 · function

```
void FPlatformFileTrace::FailClose(uint64 FileHandle)
```

AST · строки 177–181

```
179 Операция — UE_TRACE_LOG(PlatformFile, EndClose, FileChannel) << EndClose.Cycle(FPlatformTime::Cycles64())
```

<a id="sym-1201678"></a>

## FPlatformFileTrace::BeginRead

Source/Runtime/Core/Private/ProfilingDebugging/PlatformFileTrace.cpp, строка 183 · function

```
void FPlatformFileTrace::BeginRead(uint64 ReadHandle,uint64 FileHandle,uint64 Offset,uint64 Size)
```

AST · строки 183–191

```
185 Операция — UE_TRACE_LOG(PlatformFile, BeginRead, FileChannel) << BeginRead.Cycle(FPlatformTime::Cycles64()) << BeginRead.ReadHandle(ReadHandle) << BeginRead.FileHandle(FileHandle) << BeginRead.Offset(Offset) << BeginRead.Size(Size)
```

<a id="sym-1201679"></a>

## FPlatformFileTrace::EndRead

Source/Runtime/Core/Private/ProfilingDebugging/PlatformFileTrace.cpp, строка 193 · function

```
void FPlatformFileTrace::EndRead(uint64 ReadHandle,uint64 SizeRead)
```

AST · строки 193–199

```
195 Операция — UE_TRACE_LOG(PlatformFile, EndRead, FileChannel) << EndRead.Cycle(FPlatformTime::Cycles64()) << EndRead.ReadHandle(ReadHandle) << EndRead.SizeRead(SizeRead)
```

<a id="sym-1201680"></a>

## FPlatformFileTrace::BeginWrite

Source/Runtime/Core/Private/ProfilingDebugging/PlatformFileTrace.cpp, строка 201 · function

```
void FPlatformFileTrace::BeginWrite(uint64 WriteHandle,uint64 FileHandle,uint64 Offset,uint64 Size)
```

AST · строки 201–209

```
203 Операция — UE_TRACE_LOG(PlatformFile, BeginWrite, FileChannel) << BeginWrite.Cycle(FPlatformTime::Cycles64()) << BeginWrite.WriteHandle(WriteHandle) << BeginWrite.FileHandle(FileHandle) << BeginWrite.Offset(Offset) << BeginWrite.Size(Size)
```

<a id="sym-1201681"></a>

## FPlatformFileTrace::EndWrite

Source/Runtime/Core/Private/ProfilingDebugging/PlatformFileTrace.cpp, строка 211 · function

```
void FPlatformFileTrace::EndWrite(uint64 WriteHandle,uint64 SizeWritten)
```

AST · строки 211–217

```
213 Операция — UE_TRACE_LOG(PlatformFile, EndWrite, FileChannel) << EndWrite.Cycle(FPlatformTime::Cycles64()) << EndWrite.WriteHandle(WriteHandle) << EndWrite.SizeWritten(SizeWritten)
```

<a id="sym-1201682"></a>

## FPlatformFileTrace::GetOpenFileHandleCount

Source/Runtime/Core/Private/ProfilingDebugging/PlatformFileTrace.cpp, строка 219 · function

```
uint32 FPlatformFileTrace::GetOpenFileHandleCount()
```

AST · строки 219–226

```
221 Ветка препроцессора — #if PLATFORMFILETRACE_DEBUG_ENABLED
222   Возвращает OpenHandles.Num()
223   Ветка препроцессора — #else
224     Возвращает OpenFileHandleCount
```

<a id="sym-1201683"></a>

## GetChangeListNumberForPerfTesting

Source/Runtime/Core/Private/ProfilingDebugging/ProfilingHelpers.cpp, строка 34 · function

```
int32 GetChangeListNumberForPerfTesting()
```

AST · строки 34–50

```
36 Объявляет — int32 Retval = FEngineVersion::Current().GetChangelist();
39 Объявляет — int32 FromCommandLine = 0;
40 Вызывает FParse::Value( FCommandLine::Get(), TEXT("-gABC="), FromCommandLine )
44 Если ( FromCommandLine != 0 )
46   Записывает в Retval значение FromCommandLine
49 Возвращает Retval
```

<a id="sym-1201684"></a>

## IsValidCPPIdentifier

Source/Runtime/Core/Private/ProfilingDebugging/ProfilingHelpers.cpp, строка 53 · function

```
bool IsValidCPPIdentifier(const FString & In)
```

AST · строки 53–78

```
55 Объявляет — bool bFirstChar = true;
57 Перебор — for (auto& Char : In)
59   Если (!bFirstChar && Char >= TCHAR('0') && Char <= TCHAR('9'))
62     Переходит к следующей итерации — continue;
65   Записывает в bFirstChar значение false
67   Если (Char == TCHAR('_') || (Char >= TCHAR('a') && Char <= TCHAR('z')) || (Char >= TCHAR('A') && Char <= TCHAR('Z')))
71     Переходит к следующей итерации — continue;
74   Возвращает false
77 Возвращает true
```

<a id="sym-1201685"></a>

## GetBuildNameForPerfTesting

Source/Runtime/Core/Private/ProfilingDebugging/ProfilingHelpers.cpp, строка 80 · function

```
FString GetBuildNameForPerfTesting()
```

AST · строки 80–103

```
82 Объявляет — FString BuildName;
84 Если (FParse::Value(FCommandLine::Get(), TEXT("-BuildName="), BuildName))
87   Если (!IsValidCPPIdentifier(BuildName))
89     Вызывает UE_LOGF(LogInit, Error, "The name specified by -BuildName=<name> is not valid (needs to follow C++ identifier rules)")
90     Вызывает BuildName.Empty()
94 Если (BuildName.IsEmpty())
97   Объявляет — int32 ChangeListNumber = GetChangeListNumberForPerfTesting();
99   Записывает в BuildName значение FString::Printf(TEXT("CL%d"), ChangeListNumber)
102 Возвращает BuildName
```

<a id="sym-1201686"></a>

## SendDataToPCViaUnrealConsole

Source/Runtime/Core/Private/ProfilingDebugging/ProfilingHelpers.cpp, строка 112 · function

```
void SendDataToPCViaUnrealConsole(const FString & NotifyType,const FString & FullFileName)
```

AST · строки 112–122

```
114 Объявляет — const FString AbsoluteFilename = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead( *FullFileName );
116 Вызывает UE_LOGF( LogProfilingDebugging, Warning, "SendDataToPCViaUnrealConsole %ls%ls", *NotifyType, *AbsoluteFilename )
118 Объявляет — const FString NotifyString = NotifyType + AbsoluteFilename + LINE_TERMINATOR;
121 Вызывает FMsg::SendNotificationString( *NotifyString )
```

<a id="sym-1201687"></a>

## CreateProfileFilename

Source/Runtime/Core/Private/ProfilingDebugging/ProfilingHelpers.cpp, строка 125 · function

```
FString CreateProfileFilename(const FString & InFileExtension,bool bIncludeDateForDirectoryName)
```

AST · строки 125–128

```
127 Возвращает CreateProfileFilename(TEXT(""), InFileExtension, bIncludeDateForDirectoryName)
```

<a id="sym-1201688"></a>

## CreateProfileFilename

Source/Runtime/Core/Private/ProfilingDebugging/ProfilingHelpers.cpp, строка 137 · function

```
FString CreateProfileFilename(const FString & InFilename,const FString & InFileExtension,bool bIncludeDateForDirectoryName)
```

AST · строки 137–216

```
139 Объявляет — FString Retval;
142 Объявляет — FString MapNameStr;
144 Ветка препроцессора — #if WITH_ENGINE
145   Если (GGetMapNameDelegate.IsBound())
147     Записывает в MapNameStr значение GGetMapNameDelegate.Execute()
149   Иначе
151     Записывает в MapNameStr значение TEXT( "LoadTimeFile" )
155 Объявляет — const FString PlatformStr(FPlatformProperties::PlatformName());
158 Объявляет — static bool bSetProfilingSessionFolderName = false;
159 Объявляет — static FString ProfilingSessionFolderName;
162 Объявляет — FString FolderName;
163 Если ( bSetProfilingSessionFolderName == false )
166   Записывает в FolderName значение FString::Printf(TEXT("%s-%s-%s"), *MapNameStr, *PlatformStr, *FDateTime::Now().ToString(TEXT("%m.%d-%H.%M.%S")))
167   Вызывает FolderName.RightInline(MaxFilenameLen, EAllowShrinking::No)
169   Записывает в ProfilingSessionFolderName значение FolderName
170   Записывает в bSetProfilingSessionFolderName значение true
172 Иначе
174   Записывает в FolderName значение ProfilingSessionFolderName
179 Объявляет — FString FolderNameOfProfileNoDate = FString::Printf( TEXT("%s-%s-%i"), *MapNameStr, *PlatformStr, GetChangeListNumberForPerfTesting() );
180 Вызывает FolderNameOfProfileNoDate.RightInline(MaxFilenameLen, EAllowShrinking::No)
183 Объявляет — FString NameOfProfile;
184 Если (InFilename.IsEmpty())
186   Записывает в NameOfProfile значение FString::Printf(TEXT("%s-%s-%s"), *MapNameStr, *PlatformStr, *FDateTime::Now().ToString(TEXT("%d-%H.%M.%S")))
188 Иначе
190   Записывает в NameOfProfile значение InFilename
192 Вызывает NameOfProfile.RightInline(MaxFilenameLen, EAllowShrinking::No)
194 Ветка препроцессора — #if WITH_SERVER_CODE
195   Объявляет — FString FileNameWithExtension = FString::Printf(TEXT("Pid%d_%s%s"), FPlatformProcess::GetCurrentProcessId(), *NameOfProfile, *InFileExtension);
196   Ветка препроцессора — #else
197     Объявляет — FString FileNameWithExtension = FString::Printf(TEXT("%s%s"), *NameOfProfile, *InFileExtension);
200 Вызывает FileNameWithExtension.RightInline(MaxFilenameLen, EAllowShrinking::No)
202 Объявляет — FString Filename;
203 Если ( bIncludeDateForDirectoryName == true )
205   Записывает в Filename значение FolderName / FileNameWithExtension
207 Иначе
209   Записывает в Filename значение FolderNameOfProfileNoDate / FileNameWithExtension
213 Записывает в Retval значение Filename
215 Возвращает Retval
```

<a id="sym-1201689"></a>

## CreateProfileDirectoryAndFilename

Source/Runtime/Core/Private/ProfilingDebugging/ProfilingHelpers.cpp, строка 220 · function

```
FString CreateProfileDirectoryAndFilename(const FString & InSubDirectoryName,const FString & InFileExtension)
```

AST · строки 220–253

```
222 Объявляет — FString MapNameStr;
223 Ветка препроцессора — #if WITH_ENGINE
224   Вызывает check(GGetMapNameDelegate.IsBound())
225   Записывает в MapNameStr значение GGetMapNameDelegate.Execute()
227 Объявляет — const FString PlatformStr(FPlatformProperties::PlatformName());
231 Объявляет — const FString PathName = (FPaths::ProfilingDir() + InSubDirectoryName + TEXT("/"));
232 Вызывает IFileManager::Get().MakeDirectory( *PathName )
236 Объявляет — FString NameOfProfile = FString::Printf(TEXT("%s-%s-%s"), *MapNameStr, *PlatformStr, *FDateTime::Now().ToString(TEXT("%m.%d-%H.%M")));
237 Вызывает NameOfProfile.RightInline(MaxFilenameLen, EAllowShrinking::No)
239 Вызывает IFileManager::Get().MakeDirectory( *(PathName+NameOfProfile) )
244 Объявляет — FString FileNameWithExtension = FString::Printf( TEXT("%s%s"), *NameOfProfile, *InFileExtension );
245 Вызывает FileNameWithExtension.LeftInline(MaxFilenameLen, EAllowShrinking::No)
249 Объявляет — FString Filename = PathName / NameOfProfile / FileNameWithExtension;
252 Возвращает Filename
```

<a id="sym-1201690"></a>

## FResourceSizeEx::FResourceSizeEx

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 10 · function

```
FResourceSizeEx::FResourceSizeEx()
```

AST · строки 10–13

```
11 Инициализирует — : ResourceSizeMode(EResourceSizeMode::Exclusive)
12 Пустое тело функции.
```

<a id="sym-1201691"></a>

## FResourceSizeEx::FResourceSizeEx

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 16 · function

```
FResourceSizeEx::FResourceSizeEx(const EResourceSizeMode::Type InResourceSizeMode)
```

AST · строки 16–19

```
17 Инициализирует — : ResourceSizeMode(InResourceSizeMode)
18 Пустое тело функции.
```

<a id="sym-1201692"></a>

## FResourceSizeEx::FResourceSizeEx

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 21 · function

```
FResourceSizeEx::FResourceSizeEx(const EResourceSizeMode::Type InResourceSizeMode,const SIZE_T InDedicatedSystemMemoryBytes,const SIZE_T InDedicatedVideoMemoryBytes)
```

AST · строки 21–26

```
22 Инициализирует — : ResourceSizeMode(InResourceSizeMode)
24 Вызывает DedicatedSystemMemoryBytesMap.Add(TEXT("Untracked Memory"), InDedicatedSystemMemoryBytes)
25 Вызывает DedicatedVideoMemoryBytesMap.Add(TEXT("Untracked Memory"), InDedicatedVideoMemoryBytes)
```

<a id="sym-1201693"></a>

## FResourceSizeEx::FResourceSizeEx

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 28 · function

```
FResourceSizeEx::FResourceSizeEx(const EResourceSizeMode::Type InResourceSizeMode,const SIZE_T InUnknownMemoryBytes)
```

AST · строки 28–32

```
29 Инициализирует — : ResourceSizeMode(InResourceSizeMode)
31 Вызывает UnknownMemoryBytesMap.Add(TEXT("Untracked Memory"), InUnknownMemoryBytes)
```

<a id="sym-1201694"></a>

## FResourceSizeEx::LogSummary

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 34 · function

```
void FResourceSizeEx::LogSummary(FOutputDevice & Ar) const
```

AST · строки 34–57

```
36 Объявляет — auto PrintPair = [&Ar](const TPair<FName, SIZE_T>& Pair) { Ar.Logf( TEXT("%140s %15.2f"), *Pair.Key.ToString(), static_cast<double>(Pair.Value) / 1024.0 ); };
45 Перебор — for (const TPair<FName, SIZE_T>& Pair : DedicatedSystemMemoryBytesMap)
47   Вызывает PrintPair(Pair)
49 Перебор — for (const TPair<FName, SIZE_T>& Pair : DedicatedVideoMemoryBytesMap)
51   Вызывает PrintPair(Pair)
53 Перебор — for (const TPair<FName, SIZE_T>& Pair : UnknownMemoryBytesMap)
55   Вызывает PrintPair(Pair)
```

<a id="sym-1201695"></a>

## FResourceSizeEx::LogSummary::__anon96ef70130102

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 37 · function

```
FResourceSizeEx::LogSummary::__anon96ef70130102(const TPair<FName, SIZE_T>& Pair)
```

Лямбда AST · строки 37–43

```
36 Захват лямбды — [&Ar]
38 Вызывает Ar.Logf( TEXT("%140s %15.2f"), *Pair.Key.ToString(), static_cast<double>(Pair.Value) / 1024.0 )
```

<a id="sym-1201696"></a>

## FResourceSizeEx::GetResourceSizeMode

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 59 · function

```
EResourceSizeMode::Type FResourceSizeEx::GetResourceSizeMode() const
```

AST · строки 59–62

```
61 Возвращает ResourceSizeMode
```

<a id="sym-1201697"></a>

## FResourceSizeEx::AddDedicatedSystemMemoryBytes

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 64 · function

```
FResourceSizeEx & FResourceSizeEx::AddDedicatedSystemMemoryBytes(const FName & Tag,const SIZE_T InMemoryBytes)
```

Границы Ctags · строки 64–69

```
66 Объявляет — SIZE_T& CurrentSize = DedicatedSystemMemoryBytesMap.FindOrAdd(Tag);
67 Обновляет CurrentSize операцией += с InMemoryBytes
68 Возвращает *this
```

<a id="sym-1201698"></a>

## FResourceSizeEx::AddDedicatedSystemMemoryBytes

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 71 · function

```
FResourceSizeEx & FResourceSizeEx::AddDedicatedSystemMemoryBytes(const SIZE_T InMemoryBytes)
```

Границы Ctags · строки 71–76

```
73 Объявляет — SIZE_T& CurrentSize = DedicatedSystemMemoryBytesMap.FindOrAdd(TEXT("Untracked Memory"));
74 Обновляет CurrentSize операцией += с InMemoryBytes
75 Возвращает *this
```

<a id="sym-1201699"></a>

## FResourceSizeEx::GetDedicatedSystemMemoryBytes

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 78 · function

```
SIZE_T FResourceSizeEx::GetDedicatedSystemMemoryBytes() const
```

AST · строки 78–85

```
80 Объявляет — SIZE_T Sum = 0;
81 Объявляет — TArray<SIZE_T> Values;
82 Вызывает DedicatedSystemMemoryBytesMap.GenerateValueArray(Values)
83 Перебор — for (const SIZE_T s : Values)
83   Обновляет Sum операцией += с s
84 Возвращает Sum
```

<a id="sym-1201700"></a>

## FResourceSizeEx::AddDedicatedVideoMemoryBytes

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 87 · function

```
FResourceSizeEx & FResourceSizeEx::AddDedicatedVideoMemoryBytes(const FName & Tag,const SIZE_T InMemoryBytes)
```

Границы Ctags · строки 87–92

```
89 Объявляет — SIZE_T& CurrentSize = DedicatedVideoMemoryBytesMap.FindOrAdd(Tag);
90 Обновляет CurrentSize операцией += с InMemoryBytes
91 Возвращает *this
```

<a id="sym-1201701"></a>

## FResourceSizeEx::AddDedicatedVideoMemoryBytes

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 94 · function

```
FResourceSizeEx & FResourceSizeEx::AddDedicatedVideoMemoryBytes(const SIZE_T InMemoryBytes)
```

Границы Ctags · строки 94–99

```
96 Объявляет — SIZE_T& CurrentSize = DedicatedVideoMemoryBytesMap.FindOrAdd(TEXT("Untracked Memory"));
97 Обновляет CurrentSize операцией += с InMemoryBytes
98 Возвращает *this
```

<a id="sym-1201702"></a>

## FResourceSizeEx::GetDedicatedVideoMemoryBytes

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 101 · function

```
SIZE_T FResourceSizeEx::GetDedicatedVideoMemoryBytes() const
```

AST · строки 101–108

```
103 Объявляет — SIZE_T Sum = 0;
104 Объявляет — TArray<SIZE_T> Values;
105 Вызывает DedicatedVideoMemoryBytesMap.GenerateValueArray(Values)
106 Перебор — for (const SIZE_T s : Values)
106   Обновляет Sum операцией += с s
107 Возвращает Sum
```

<a id="sym-1201703"></a>

## FResourceSizeEx::AddUnknownMemoryBytes

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 110 · function

```
FResourceSizeEx & FResourceSizeEx::AddUnknownMemoryBytes(const FName & Tag,const SIZE_T InMemoryBytes)
```

Границы Ctags · строки 110–115

```
112 Объявляет — SIZE_T& CurrentSize = UnknownMemoryBytesMap.FindOrAdd(Tag);
113 Обновляет CurrentSize операцией += с InMemoryBytes
114 Возвращает *this
```

<a id="sym-1201704"></a>

## FResourceSizeEx::AddUnknownMemoryBytes

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 117 · function

```
FResourceSizeEx & FResourceSizeEx::AddUnknownMemoryBytes(const SIZE_T InMemoryBytes)
```

Границы Ctags · строки 117–122

```
119 Объявляет — SIZE_T& CurrentSize = UnknownMemoryBytesMap.FindOrAdd(TEXT("Untracked Memory"));
120 Обновляет CurrentSize операцией += с InMemoryBytes
121 Возвращает *this
```

<a id="sym-1201705"></a>

## FResourceSizeEx::GetUnknownMemoryBytes

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 124 · function

```
SIZE_T FResourceSizeEx::GetUnknownMemoryBytes() const
```

AST · строки 124–131

```
126 Объявляет — SIZE_T Sum = 0;
127 Объявляет — TArray<SIZE_T> Values;
128 Вызывает UnknownMemoryBytesMap.GenerateValueArray(Values)
129 Перебор — for (const SIZE_T s : Values)
129   Обновляет Sum операцией += с s
130 Возвращает Sum
```

<a id="sym-1201706"></a>

## FResourceSizeEx::GetTotalMemoryBytes

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 133 · function

```
SIZE_T FResourceSizeEx::GetTotalMemoryBytes() const
```

AST · строки 133–136

```
135 Возвращает GetDedicatedSystemMemoryBytes() + GetDedicatedVideoMemoryBytes() + GetUnknownMemoryBytes()
```

<a id="sym-1201707"></a>

## FResourceSizeEx::operator +=

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 138 · function

```
FResourceSizeEx & FResourceSizeEx::operator +=(const FResourceSizeEx & InRHS)
```

Границы Ctags · строки 138–158

```
140 Вызывает ensureAlwaysMsgf(ResourceSizeMode == InRHS.ResourceSizeMode, TEXT("The two resource sizes use different counting modes. The result of adding them together may be incorrect."))
142 Перебор — for (const TPair<FName, SIZE_T>& Pair : InRHS.DedicatedSystemMemoryBytesMap)
144   Обновляет DedicatedSystemMemoryBytesMap.FindOrAdd(Pair.Key) операцией += с Pair.Value
147 Перебор — for (const TPair<FName, SIZE_T>& Pair : InRHS.DedicatedVideoMemoryBytesMap)
149   Обновляет DedicatedVideoMemoryBytesMap.FindOrAdd(Pair.Key) операцией += с Pair.Value
152 Перебор — for (const TPair<FName, SIZE_T>& Pair : InRHS.UnknownMemoryBytesMap)
154   Обновляет UnknownMemoryBytesMap.FindOrAdd(Pair.Key) операцией += с Pair.Value
157 Возвращает *this
```

<a id="sym-1201708"></a>

## operator +

Source/Runtime/Core/Private/ProfilingDebugging/ResourceSize.cpp, строка 160 · function

```
FResourceSizeEx operator +(FResourceSizeEx InLHS,const FResourceSizeEx & InRHS)
```

AST · строки 160–164

```
162 Обновляет InLHS операцией += с InRHS
163 Возвращает InLHS
```

<a id="sym-1201709"></a>

## FScopedDebugInfo::FScopedDebugInfo

Source/Runtime/Core/Private/ProfilingDebugging/ScopedDebugInfo.cpp, строка 15 · function

```
FScopedDebugInfo::FScopedDebugInfo(int32 InNumReplacedOuterCalls)
```

AST · строки 15–21

```
15 Инициализирует — : NumReplacedOuterCalls(InNumReplacedOuterCalls), NextOuterInfo((FScopedDebugInfo*)FPlatformTLS::GetTlsValue(GThreadDebugInfoTLSID))
20 Вызывает FPlatformTLS::SetTlsValue(GThreadDebugInfoTLSID,this)
```

<a id="sym-1201710"></a>

## FScopedDebugInfo::~FScopedDebugInfo

Source/Runtime/Core/Private/ProfilingDebugging/ScopedDebugInfo.cpp, строка 23 · function

```
FScopedDebugInfo::~FScopedDebugInfo()
```

AST · строки 23–30

```
25 Объявляет — FScopedDebugInfo* CurrentInnermostDebugInfo = (FScopedDebugInfo*)FPlatformTLS::GetTlsValue(GThreadDebugInfoTLSID);
26 Вызывает check(CurrentInnermostDebugInfo == this)
29 Вызывает FPlatformTLS::SetTlsValue(GThreadDebugInfoTLSID,NextOuterInfo)
```

<a id="sym-1201711"></a>

## FScopedDebugInfo::GetDebugInfoStack

Source/Runtime/Core/Private/ProfilingDebugging/ScopedDebugInfo.cpp, строка 32 · function

```
FScopedDebugInfo * FScopedDebugInfo::GetDebugInfoStack()
```

AST · строки 32–35

```
34 Возвращает (FScopedDebugInfo*)FPlatformTLS::GetTlsValue(GThreadDebugInfoTLSID)
```

<a id="sym-1201712"></a>

## UE::SpatialTrace::Private::GetNextPointSpecId

Source/Runtime/Core/Private/ProfilingDebugging/SpatialTrace.cpp, строка 74 · function

```
uint32 UE::SpatialTrace::Private::GetNextPointSpecId()
```

AST · строки 74–78

```
76 Объявляет — static std::atomic<uint32> NextPointSpecId = 1;
77 Возвращает NextPointSpecId.fetch_add(1)
```

<a id="sym-1201713"></a>

## UE::SpatialTrace::Private::TracePointSpec

Source/Runtime/Core/Private/ProfilingDebugging/SpatialTrace.cpp, строка 80 · function

```
uint32 UE::SpatialTrace::Private::TracePointSpec(FStringView Name,EPointComponentFlags ComponentMask)
```

AST · строки 80–95

```
82 Если (!UE_TRACE_CHANNELEXPR_IS_ENABLED(SpatialChannel))
84   Возвращает InvalidPointSpecId
87 Объявляет — const uint32 SpecId = GetNextPointSpecId();
89 Операция — UE_TRACE_MINIMAL_LOG(Spatial, PointSpec, SpatialChannel, static_cast<uint32>(Name.NumBytes())) << PointSpec.Id(SpecId) << PointSpec.Name(GetData(Name), GetNum(Name)) << PointSpec.Mask((uint8)ComponentMask)
94 Возвращает SpecId
```

<a id="sym-1201714"></a>

## UE::SpatialTrace::Private::TracePointSet

Source/Runtime/Core/Private/ProfilingDebugging/SpatialTrace.cpp, строка 97 · function

```
void UE::SpatialTrace::Private::TracePointSet(uint32 SpecId,EPointComponentFlags SpecComponentMask,EPointComponentFlags ChangedComponentMask,const FPointDataView & ComponentData)
```

AST · строки 97–158

```
99 Если (!UE_TRACE_CHANNELEXPR_IS_ENABLED(SpatialChannel))
101   Завершает вызов без значения
104 Операция — #define UE_TRACE_MINIMAL_SPATIAL_LOG(LoggerName, EventName, ChannelsExpr, ...) \ UE_TRACE_MINIMAL_LOG(LoggerName, EventName, ChannelsExpr, ##__VA_ARGS__) \ << EventName.Cycle(FPlatformTime::Cycles64()) \ << EventName.SpecId(SpecId)
109 Объявляет — const EPointComponentFlags EventComponentMask = UE_TRACE_SPATIAL_COMPONENT_DELTAS ? ChangedComponentMask : SpecComponentMask;
110 Выбор ветви — switch (EventComponentMask)
112   Ветка EPointComponentFlags::Position
113     Операция — UE_TRACE_MINIMAL_SPATIAL_LOG(Spatial, SetPointPos, SpatialChannel) << SetPointPos.Pos(&ComponentData.Position->X, 3)
115     Выходит из ближайшего цикла или switch — break;
117   Ветка EPointComponentFlags::Velocity
118     Операция — UE_TRACE_MINIMAL_SPATIAL_LOG(Spatial, SetPointVel, SpatialChannel) << SetPointVel.Vel(&ComponentData.Velocity->X, 3)
120     Выходит из ближайшего цикла или switch — break;
122   Ветка EPointComponentFlags::Direction
123     Операция — UE_TRACE_MINIMAL_SPATIAL_LOG(Spatial, SetPointDir, SpatialChannel) << SetPointDir.Dir(&ComponentData.Direction->X, 3)
125     Выходит из ближайшего цикла или switch — break;
127   Ветка EPointComponentFlags::Position | EPointComponentFlags::Velocity
128     Операция — UE_TRACE_MINIMAL_SPATIAL_LOG(Spatial, SetPointPosVel, SpatialChannel) << SetPointPosVel.Pos(&ComponentData.Position->X, 3) << SetPointPosVel.Vel(&ComponentData.Velocity->X, 3)
131     Выходит из ближайшего цикла или switch — break;
133   Ветка EPointComponentFlags::Position | EPointComponentFlags::Direction
134     Операция — UE_TRACE_MINIMAL_SPATIAL_LOG(Spatial, SetPointPosDir, SpatialChannel) << SetPointPosDir.Pos(&ComponentData.Position->X, 3) << SetPointPosDir.Dir(&ComponentData.Direction->X, 3)
137     Выходит из ближайшего цикла или switch — break;
139   Ветка EPointComponentFlags::Velocity | EPointComponentFlags::Direction
140     Операция — UE_TRACE_MINIMAL_SPATIAL_LOG(Spatial, SetPointVelDir, SpatialChannel) << SetPointVelDir.Vel(&ComponentData.Velocity->X, 3) << SetPointVelDir.Dir(&ComponentData.Direction->X, 3)
143     Выходит из ближайшего цикла или switch — break;
145   Ветка EPointComponentFlags::Position | EPointComponentFlags::Velocity | EPointComponentFlags::Direction
146     Операция — UE_TRACE_MINIMAL_SPATIAL_LOG(Spatial, SetPointPosVelDir, SpatialChannel) << SetPointPosVelDir.Pos(&ComponentData.Position->X, 3) << SetPointPosVelDir.Vel(&ComponentData.Velocity->X, 3) << SetPointPosVelDir.Dir(&ComponentData.Direction->X, 3)
150     Выходит из ближайшего цикла или switch — break;
152   Ветка default
153     Вызывает checkNoEntry()
154     Выходит из ближайшего цикла или switch — break;
157 Операция — #undef UE_TRACE_MINIMAL_SPATIAL_LOG
```

<a id="sym-1201715"></a>

## UE::SpatialTrace::Private::GetOrCreatePointSpecId

Source/Runtime/Core/Private/ProfilingDebugging/SpatialTrace.cpp, строка 160 · function

```
TTuple<uint32,bool> UE::SpatialTrace::Private::GetOrCreatePointSpecId(std::atomic<uint32> & InOutSpecId,FStringView Name,EPointComponentFlags ComponentMask)
```

AST · строки 160–178

```
162 Объявляет — const uint32 CurrentId = InOutSpecId.load(std::memory_order_relaxed);
163 Если (CurrentId != InvalidPointSpecId)
165   Возвращает MakeTuple(CurrentId, false)
168 Объявляет — const uint32 NewSpecId = TracePointSpec(Name, ComponentMask);
169 Объявляет — uint32 Expected = InvalidPointSpecId;
170 Если (InOutSpecId.compare_exchange_strong(Expected, NewSpecId, std::memory_order_relaxed))
172   Возвращает MakeTuple(NewSpecId, true)
174 Иначе
176   Возвращает MakeTuple(Expected, false)
```

<a id="sym-1201716"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY(LogStall)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1201717"></a>

## UE::FStallDetectorRunnable::FStallDetectorRunnable

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 78 · prototype

```
UE::FStallDetectorRunnable::FStallDetectorRunnable()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201723)

<a id="sym-1201718"></a>

## UE::FStallDetectorRunnable::Run

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 81 · prototype

```
uint32 UE::FStallDetectorRunnable::Run()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201724)

Комментарий исходника

```
FRunnable implementation
```

<a id="sym-1201719"></a>

## UE::FStallDetectorRunnable::Stop

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 82 · function

```
void UE::FStallDetectorRunnable::Stop()
```

Выполняет присваивание StopThread из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в StopThread значение true
```

<a id="sym-1201720"></a>

## UE::FStallDetectorRunnable::Exit

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 86 · function

```
void UE::FStallDetectorRunnable::Exit()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает Stop()
```

<a id="sym-1201721"></a>

## UE::FStallDetectorRunnable::GetStartedThread

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 91 · function

```
bool UE::FStallDetectorRunnable::GetStartedThread() const
```

Возвращает результат StartedThread.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает StartedThread.load(std::memory_order_relaxed)
```

<a id="sym-1201722"></a>

## UE::FStallDetectorRunnable::GetClock

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 97 · function

```
FThreadHeartBeatClock & UE::FStallDetectorRunnable::GetClock()
```

Границы Ctags · строки 97–100

```
99 Возвращает Clock
```

<a id="sym-1201723"></a>

## UE::FStallDetectorRunnable::FStallDetectorRunnable

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 116 · function

```
UE::FStallDetectorRunnable::FStallDetectorRunnable()
```

Границы Ctags · строки 116–123

```
122 Пустое тело функции.
```

<a id="sym-1201724"></a>

## UE::FStallDetectorRunnable::Run

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 125 · function

```
uint32 UE::FStallDetectorRunnable::Run()
```

Границы Ctags · строки 125–238

```
127 Цикл с условием — while (!StopThread)
129   Ветка препроцессора — #if STALL_DETECTOR_HEART_BEAT_CLOCK
130     Вызывает Clock.Tick()
134   Записывает в StartedThread значение true
137   Объявляет — double Seconds = FStallDetector::Seconds();
140   Если (Seconds != InvalidSeconds)
142     Объявляет — bool bDisableReporting = UE_BUILD_DEBUG;
143     Ветка препроцессора — #if !STALL_DETECTOR_DEBUG
144       Записывает в bDisableReporting значение bDisableReporting || FPlatformMisc::IsDebuggerPresent()
147     Объявляет — TArray<FDetectedStall> DetectedStalls;
148     Объявляет — FScopeLock ScopeLock(&StallScopesSection);
151     Если (GIsCriticalError)
153       Выходит из ближайшего цикла или switch — break;
156     Перебор — for (FStallDetector* Detector : StallScopes)
158       Если (Detector->bTriggered)
160         Переходит к следующей итерации — continue;
163       Объявляет — double OverageSeconds = Detector->Check(false, Seconds);
164       Если (OverageSeconds > 0.0 && !FPlatformMisc::IsDebuggerPresent())
166         Объявляет — TArray<uint64> Backtrace;
167         Вызывает Backtrace.AddUninitialized(StallDetectorMaxBacktraceEntries)
168         Объявляет — int32 NumStackEntries = FPlatformStackWalk::CaptureThreadStackBackTrace(Detector->ThreadId, Backtrace.GetData(), Backtrace.Num());
169         Вызывает Backtrace.SetNum(NumStackEntries)
172         Вызывает DetectedStalls.Emplace(FDetectedStall{ bDisableReporting ? EStallDetectorReportingMode::Disabled : Detector->Stats.ReportingMode, MoveTemp(Backtrace), Detector->ThreadId, Detector->Stats.Name, Detector->Stats.BudgetSeconds, OverageSeconds, Detector->UniqueID, Detector->Stats.bReported })
183         Записывает в Detector->bTriggered значение true
184         Записывает в Detector->Stats.bReported значение true
189     Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [DetectedStalls = MoveTemp(DetectedStalls)]() { // Determine reporting requirements for each detected stall for (const FDetectedStall& Stall : DetectedStalls) { bool bSendReport = false; switch (Stall.ReportingMode) { case EStallDetectorReportingMode::First: bSendReport = !Stall.bReported; break; case EStallDetectorReportingMode::Always: bSendReport = true; break; default: break; } if (bSendReport) { FStallDetectorStats::TotalReportedCount.Increment(); const int NumStackFramesToIgnore = 0; UE_LOGF(LogStall, Log, "Stall detector '%ls' exceeded budget of %fs, reporting...", Stall.Name, Stall.BudgetSeconds); double ReportSeconds = FPlatformTime::Seconds(); ReportStall(Stall.Name, Stall.ThreadId); ReportSeconds = FPlatformTime::Seconds() - ReportSeconds; UE_LOGF(LogStall, Log, "Stall detector '%ls' report submitted, and took %fs", Stall.Name, ReportSeconds); } else if (ForceStallDetectedLog || Stall.ReportingMode != EStallDetectorReportingMode::Disabled) { UE_LOGF(LogStall, Log, "Stall detector '%ls' exceeded budget of %fs", Stall.Name, Stall.BudgetSeconds); } } // Fire external notifications // for (const FDetectedStall& Stall : DetectedStalls) { FStallDetector::StallDetected.Broadcast(FStallDetectedParams{ Stall.Name, Stall.ThreadId, Stall.UniqueId, Stall.Backtrace }); } })
234   Вызывает FPlatformProcess::SleepNoStats(0.005f)
237 Возвращает 0
```

<a id="sym-1201725"></a>

## UE::FStallDetectorRunnable::Run::__anon38b0508a0102

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 189 · function

```
UE::FStallDetectorRunnable::Run::__anon38b0508a0102()
```

Лямбда AST · строки 189–230

```
189 Захват лямбды — [DetectedStalls = MoveTemp(DetectedStalls)]
191 Перебор — for (const FDetectedStall& Stall : DetectedStalls)
193   Объявляет — bool bSendReport = false;
194   Выбор ветви — switch (Stall.ReportingMode)
196     Ветка EStallDetectorReportingMode::First
197       Записывает в bSendReport значение !Stall.bReported
198       Выходит из ближайшего цикла или switch — break;
200     Ветка EStallDetectorReportingMode::Always
201       Записывает в bSendReport значение true
202       Выходит из ближайшего цикла или switch — break;
204     Ветка default
205       Выходит из ближайшего цикла или switch — break;
208   Если (bSendReport)
210     Вызывает FStallDetectorStats::TotalReportedCount.Increment()
211     Объявляет — const int NumStackFramesToIgnore = 0;
212     Вызывает UE_LOGF(LogStall, Log, "Stall detector '%ls' exceeded budget of %fs, reporting...", Stall.Name, Stall.BudgetSeconds)
213     Объявляет — double ReportSeconds = FPlatformTime::Seconds();
214     Вызывает ReportStall(Stall.Name, Stall.ThreadId)
215     Записывает в ReportSeconds значение FPlatformTime::Seconds() - ReportSeconds
216     Вызывает UE_LOGF(LogStall, Log, "Stall detector '%ls' report submitted, and took %fs", Stall.Name, ReportSeconds)
218   Иначе
218     Если (ForceStallDetectedLog || Stall.ReportingMode != EStallDetectorReportingMode::Disabled)
220       Вызывает UE_LOGF(LogStall, Log, "Stall detector '%ls' exceeded budget of %fs", Stall.Name, Stall.BudgetSeconds)
226 Перебор — for (const FDetectedStall& Stall : DetectedStalls)
228   Вызывает FStallDetector::StallDetected.Broadcast(FStallDetectedParams{ Stall.Name, Stall.ThreadId, Stall.UniqueId, Stall.Backtrace })
```

<a id="sym-1201726"></a>

## UE::FStallDetectorStats::FStallDetectorStats

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 249 · function

```
UE::FStallDetectorStats::FStallDetectorStats(const TCHAR * InName,const double InBudgetSeconds,const EStallDetectorReportingMode InReportingMode)
```

Границы Ctags · строки 249–272

```
270 Объявляет — FScopeLock ScopeLock(&StallDetectorStatsCritical);
271 Вызывает StallDetectorStats.Add(this)
```

<a id="sym-1201727"></a>

## UE::FStallDetectorStats::~FStallDetectorStats

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 274 · function

```
UE::FStallDetectorStats::~FStallDetectorStats()
```

Границы Ctags · строки 274–279

```
277 Объявляет — FScopeLock ScopeLock(&StallDetectorStatsCritical);
278 Вызывает StallDetectorStats.Remove(this)
```

<a id="sym-1201728"></a>

## UE::FStallDetectorStats::OnStallCompleted

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 281 · function

```
void UE::FStallDetectorStats::OnStallCompleted(double InOverageSeconds)
```

Границы Ctags · строки 281–287

```
284 Объявляет — FScopeLock StatsLock(&StatsSection);
285 Вызывает TriggerCount.Increment()
286 Вызывает OverageSeconds.Add(InOverageSeconds)
```

<a id="sym-1201729"></a>

## UE::FStallDetectorStats::TabulateStats

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 289 · function

```
void UE::FStallDetectorStats::TabulateStats(TArray<TabulatedResult> & TabulatedResults)
```

Границы Ctags · строки 289–316

```
291 Вызывает TabulatedResults.Empty()
293 Объявляет — TArray<TabulatedResult> StatsArray;
295 Объявляет — FScopeLock ScopeLock(&StallDetectorStatsCritical);
296 Перебор — for (const UE::FStallDetectorStats* StallStats : StallDetectorStats)
298   Если (StallStats->TriggerCount.Get() && StallStats->ReportingMode != UE::EStallDetectorReportingMode::Disabled)
301     Объявляет — FScopeLock Lock(&StallStats->StatsSection);
302     Вызывает StatsArray.Emplace(TabulatedResult{ StallStats->Name, StallStats->BudgetSeconds, StallStats->TriggerCount.Get(), StallStats->OverageSeconds.Get(), 0.0 })
303     Записывает в StatsArray.Last().OverageRatio значение (StallStats->OverageSeconds.Get() / (double)StallStats->TriggerCount.Get()) / StallStats->BudgetSeconds
308 Если (!StatsArray.IsEmpty())
310   Вызывает Algo::SortBy( StatsArray, [](const TabulatedResult& Result) { return Result.OverageRatio; }, TGreater<double>{})
314   Записывает в TabulatedResults значение MoveTemp(StatsArray)
```

<a id="sym-1201730"></a>

## UE::FStallDetectorStats::TabulateStats::__anon38b0508a0202

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 312 · function

```
UE::FStallDetectorStats::TabulateStats::__anon38b0508a0202(const TabulatedResult& Result)
```

Лямбда AST · строки 312–312

```
312 Захват лямбды — []
312 Возвращает Result.OverageRatio
```

<a id="sym-1201731"></a>

## UE::FStallDetectorStats::TabulateStats::__anon38b0508a0302

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 313 · function

```
UE::FStallDetectorStats::TabulateStats::__anon38b0508a0302(const TabulatedResult& Result)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1201731)

<a id="sym-1201732"></a>

## UE::FStallTimer::FStallTimer

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 323 · function

```
UE::FStallTimer::FStallTimer()
```

Границы Ctags · строки 323–328

```
327 Пустое тело функции.
```

<a id="sym-1201733"></a>

## UE::FStallTimer::Reset

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 330 · function

```
void UE::FStallTimer::Reset(const double InSeconds,const double InRemainingSeconds)
```

Границы Ctags · строки 330–336

```
332 Объявляет — FScopeLock ScopeLock(&Section);
334 Записывает в LastCheckSeconds значение InSeconds
335 Записывает в RemainingSeconds значение InRemainingSeconds
```

<a id="sym-1201734"></a>

## UE::FStallTimer::Check

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 338 · function

```
void UE::FStallTimer::Check(const double InSeconds,double & OutDeltaSeconds,double & OutOverageSeconds)
```

Границы Ctags · строки 338–362

```
340 Записывает в OutDeltaSeconds значение 0.0
341 Записывает в OutOverageSeconds значение 0.0
343 Объявляет — FScopeLock ScopeLock(&Section);
346 Если (LastCheckSeconds == InvalidSeconds)
348   Завершает вызов без значения
352 Записывает в OutDeltaSeconds значение InSeconds - LastCheckSeconds
355 Записывает в LastCheckSeconds значение InSeconds
358 Обновляет RemainingSeconds операцией -= с OutDeltaSeconds
361 Записывает в OutOverageSeconds значение -RemainingSeconds
```

<a id="sym-1201735"></a>

## UE::FStallTimer::Pause

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 364 · function

```
void UE::FStallTimer::Pause(const double InSeconds)
```

Границы Ctags · строки 364–376

```
366 Объявляет — FScopeLock ScopeLock(&Section);
368 Если (++PauseCount == 1 && ensure(LastCheckSeconds != InvalidSeconds))
371   Обновляет RemainingSeconds операцией -= с InSeconds - LastCheckSeconds
374   Записывает в LastCheckSeconds значение InvalidSeconds
```

<a id="sym-1201736"></a>

## UE::FStallTimer::Resume

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 378 · function

```
void UE::FStallTimer::Resume(const double InSeconds)
```

Границы Ctags · строки 378–390

```
380 Объявляет — FScopeLock ScopeLock(&Section);
382 Если (--PauseCount == 0)
385   Вызывает ensure(LastCheckSeconds == InvalidSeconds)
388   Записывает в LastCheckSeconds значение InSeconds
```

<a id="sym-1201737"></a>

## ThreadLocalSlotAcquire::ThreadLocalSlotAcquire

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 401 · function

```
ThreadLocalSlotAcquire::ThreadLocalSlotAcquire()
```

AST · строки 401–405

```
403 Записывает в Slot значение FPlatformTLS::AllocTlsSlot()
404 Вызывает FPlatformTLS::SetTlsValue(Slot, nullptr)
```

<a id="sym-1201738"></a>

## ThreadLocalSlotAcquire::~ThreadLocalSlotAcquire

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 407 · function

```
ThreadLocalSlotAcquire::~ThreadLocalSlotAcquire()
```

AST · строки 407–411

```
409 Вызывает FPlatformTLS::FreeTlsSlot(Slot)
410 Записывает в Slot значение FPlatformTLS::InvalidTlsSlot
```

<a id="sym-1201739"></a>

## ThreadLocalSlotAcquire::GetSlot

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 413 · function

```
uint32 ThreadLocalSlotAcquire::GetSlot()
```

AST · строки 413–416

```
415 Возвращает Slot
```

<a id="sym-1201740"></a>

## UE::StallDetector::Private::RegisterSlowTaskHandlers

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 433 · prototype

```
void UE::StallDetector::Private::RegisterSlowTaskHandlers()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201761)

<a id="sym-1201741"></a>

## UE::StallDetector::Private::UnregisterSlowTaskHandlers

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 434 · prototype

```
void UE::StallDetector::Private::UnregisterSlowTaskHandlers()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201762)

<a id="sym-1201742"></a>

## UE::FStallDetector::FStallDetector

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 437 · function

```
UE::FStallDetector::FStallDetector(FStallDetectorStats & InStats)
```

Границы Ctags · строки 437–470

```
448 Записывает в Parent значение static_cast<FStallDetector*>(FPlatformTLS::GetTlsValue(ThreadLocalSlot.GetSlot()))
451 Вызывает FPlatformTLS::SetTlsValue(ThreadLocalSlot.GetSlot(), this)
454 Объявляет — double Seconds = FStallDetector::Seconds();
455 Если (Seconds != InvalidSeconds)
458   Записывает в ThreadId значение FPlatformTLS::GetCurrentThreadId()
461   Вызывает Timer.Reset(Seconds, InStats.BudgetSeconds)
464   Записывает в bStarted значение true
468 Объявляет — FScopeLock ScopeLock(&StallScopesSection);
469 Вызывает StallScopes.Add(this)
```

<a id="sym-1201743"></a>

## UE::FStallDetector::~FStallDetector

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 472 · function

```
UE::FStallDetector::~FStallDetector()
```

Границы Ctags · строки 472–505

```
476 Объявляет — FScopeLock ScopeLock(&StallScopesSection);
477 Вызывает StallScopes.Remove(this)
481 Объявляет — double Seconds = FStallDetector::Seconds();
484 Если (Seconds != InvalidSeconds && bStarted && !bPersistent)
486   Объявляет — double OverageSeconds = Check(true, Seconds);
488   Если (OverageSeconds > 0.0)
490     Ветка препроцессора — #if STALL_DETECTOR_DEBUG
491       Объявляет — FString OverageString = FString::Printf(TEXT("[FStallDetector] [%s] Overage of %f\n"), Stats.Name, OverageSeconds);
492       Вызывает FPlatformMisc::LocalPrint(OverageString.GetCharArray().GetData())
494     Если (Stats.ReportingMode != EStallDetectorReportingMode::Disabled)
496       Вызывает UE_LOGF(LogStall, Log, "Stall detector '%ls' complete in %fs (%fs overbudget)", Stats.Name, Stats.BudgetSeconds + OverageSeconds, OverageSeconds)
498     Вызывает Stats.OnStallCompleted(OverageSeconds)
499     Вызывает StallCompleted.Broadcast(FStallCompletedParams{ ThreadId, Stats.Name, Stats.BudgetSeconds, OverageSeconds, UniqueID, bTriggered })
504 Вызывает FPlatformTLS::SetTlsValue(ThreadLocalSlot.GetSlot(), Parent)
```

<a id="sym-1201744"></a>

## UE::FStallDetector::Check

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 507 · function

```
double UE::FStallDetector::Check(bool bFinalCheck,double InCheckSeconds)
```

Границы Ctags · строки 507–525

```
510 Вызывает check(InCheckSeconds != InvalidSeconds)
517 Объявляет — double DeltaSeconds;
518 Объявляет — double OverageSeconds;
519 Вызывает Timer.Check(InCheckSeconds, DeltaSeconds, OverageSeconds)
520 Если (OverageSeconds > 0.0)
522   Вызывает Stats.TotalTriggeredCount.Increment()
524 Возвращает OverageSeconds
```

<a id="sym-1201745"></a>

## UE::FStallDetector::CheckAndReset

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 527 · function

```
void UE::FStallDetector::CheckAndReset()
```

Границы Ctags · строки 527–566

```
529 Объявляет — double CheckSeconds = FStallDetector::Seconds();
530 Если (CheckSeconds == InvalidSeconds)
532   Завершает вызов без значения
536 Объявляет — FScopeLock ScopeLock(&StallScopesSection);
538 Объявляет — bool bExceeded = false;
540 Если (!bPersistent)
542   Записывает в bPersistent значение true
544 Иначе
547   Объявляет — double OverageSeconds = Check(true, CheckSeconds);
548   Если (OverageSeconds > 0.0)
550     Ветка препроцессора — #if STALL_DETECTOR_DEBUG
551       Объявляет — FString OverageString = FString::Printf(TEXT("[FStallDetector] [%s] Persistent stall detector overage of %f\n"), Stats.Name, OverageSeconds);
552       Вызывает FPlatformMisc::LocalPrint(OverageString.GetCharArray().GetData())
554     Если (Stats.ReportingMode != EStallDetectorReportingMode::Disabled)
556       Вызывает UE_LOGF(LogStall, Log, "Stall detector '%ls' complete in %fs (%fs overbudget)", Stats.Name, Stats.BudgetSeconds + OverageSeconds, OverageSeconds)
558     Вызывает Stats.OnStallCompleted(OverageSeconds)
559     Вызывает StallCompleted.Broadcast(FStallCompletedParams{ ThreadId, Stats.Name, Stats.BudgetSeconds, OverageSeconds, UniqueID, bTriggered })
563 Вызывает Timer.Reset(CheckSeconds, Stats.BudgetSeconds)
564 Записывает в bTriggered значение false
565 Записывает в UniqueID значение UIDGenerator.IncrementExchange()
```

<a id="sym-1201746"></a>

## UE::FStallDetector::Pause

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 568 · function

```
void UE::FStallDetector::Pause(const double InSeconds)
```

Границы Ctags · строки 568–574

```
571 Вызывает check(InSeconds != InvalidSeconds)
573 Вызывает Timer.Pause(InSeconds)
```

<a id="sym-1201747"></a>

## UE::FStallDetector::Resume

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 576 · function

```
void UE::FStallDetector::Resume(const double InSeconds)
```

Границы Ctags · строки 576–582

```
579 Вызывает check(InSeconds != InvalidSeconds)
581 Вызывает Timer.Resume(InSeconds)
```

<a id="sym-1201748"></a>

## UE::FStallDetector::Seconds

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 584 · function

```
double UE::FStallDetector::Seconds()
```

Границы Ctags · строки 584–614

```
586 Объявляет — double Result = InvalidSeconds;
588 Если (FStallDetector::IsRunning())
590   Ветка препроцессора — #if STALL_DETECTOR_HEART_BEAT_CLOCK
591     Записывает в Result значение StallDetectorRunnable->GetClock().Seconds()
592     Ветка препроцессора — #else
593       Записывает в Result значение FPlatformTime::Seconds()
596   Ветка препроцессора — #if STALL_DETECTOR_DEBUG
597     Объявляет — static double ClockStartSeconds = Result;
598     Объявляет — static double PlatformStartSeconds = FPlatformTime::Seconds();
599     Объявляет — double ClockDelta = Result - ClockStartSeconds;
600     Объявляет — double PlatformDelta = FPlatformTime::Seconds() - PlatformStartSeconds;
601     Объявляет — double Drift = PlatformDelta - ClockDelta;
602     Объявляет — static double LastDrift = Drift;
603     Объявляет — double DriftDelta = Drift - LastDrift;
604     Если (DriftDelta > 0.001)
606       Объявляет — FString ResultString = FString::Printf(TEXT("[FStallDetector] Thread %5d / Platform: %f / Clock: %f / Drift: %f (%f)\n"), FPlatformTLS::GetCurrentThreadId(), PlatformDelta, ClockDelta, Drift, DriftDelta);
607       Вызывает FPlatformMisc::LocalPrint(ResultString.GetCharArray().GetData())
608       Записывает в LastDrift значение Drift
613 Возвращает Result
```

<a id="sym-1201749"></a>

## UE::FStallDetector::Startup

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 616 · function

```
void UE::FStallDetector::Startup()
```

Границы Ctags · строки 616–647

```
618 Вызывает check(InitCount >= 0)
619 Если (++InitCount == 1)
621   Вызывает UE_LOGF(LogStall, Log, "Startup...")
623   Вызывает check(FPlatformTime::GetSecondsPerCycle() > 0.0)
626   Записывает в StallDetectorRunnable значение new FStallDetectorRunnable()
628   Если (FPlatformProcess::SupportsMultithreading())
630     Если (StallDetectorThread == nullptr)
632       Записывает в StallDetectorThread значение FRunnableThread::Create(StallDetectorRunnable, TEXT("StallDetectorThread"))
633       Вызывает check(StallDetectorThread)
636       Цикл с условием — while (!StallDetectorRunnable->GetStartedThread())
638         Вызывает FPlatformProcess::YieldThread()
641       Вызывает StallDetector::Private::RegisterSlowTaskHandlers()
645   Вызывает UE_LOGF(LogStall, Log, "Startup complete.")
```

<a id="sym-1201750"></a>

## UE::FStallDetector::Shutdown

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 649 · function

```
void UE::FStallDetector::Shutdown()
```

Границы Ctags · строки 649–666

```
651 Если (--InitCount == 0)
653   Вызывает UE_LOGF(LogStall, Log, "Shutdown...")
655   Вызывает StallDetector::Private::UnregisterSlowTaskHandlers()
657   Операция — delete StallDetectorThread
658   Записывает в StallDetectorThread значение nullptr
660   Операция — delete StallDetectorRunnable
661   Записывает в StallDetectorRunnable значение nullptr
663   Вызывает UE_LOGF(LogStall, Log, "Shutdown complete.")
665 Вызывает check(InitCount >= 0)
```

<a id="sym-1201751"></a>

## UE::FStallDetector::IsRunning

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 668 · function

```
bool UE::FStallDetector::IsRunning()
```

Результат определяет оператор > для левого операнда InitCount и правого операнда 0.

Границы Ctags · строки 668–671

```
670 Возвращает InitCount > 0
```

<a id="sym-1201752"></a>

## UE::FStallDetectorPause::FStallDetectorPause

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 673 · function

```
UE::FStallDetectorPause::FStallDetectorPause()
```

Границы Ctags · строки 673–689

```
677 Объявляет — double Seconds = FStallDetector::Seconds();
678 Если (Seconds == InvalidSeconds)
680   Завершает вызов без значения
683 Записывает в bPaused значение true
685 Цикл — for (FStallDetector* Current = static_cast<FStallDetector*>(FPlatformTLS::GetTlsValue(ThreadLocalSlot.GetSlot())); Current; Current = Current->GetParent())
687   Вызывает Current->Pause(Seconds)
```

<a id="sym-1201753"></a>

## UE::FStallDetectorPause::~FStallDetectorPause

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 691 · function

```
UE::FStallDetectorPause::~FStallDetectorPause()
```

Границы Ctags · строки 691–707

```
694 Объявляет — double Seconds = FStallDetector::Seconds();
695 Если (Seconds == InvalidSeconds)
697   Завершает вызов без значения
700 Если (bPaused)
702   Цикл — for (FStallDetector* Current = static_cast<FStallDetector*>(FPlatformTLS::GetTlsValue(ThreadLocalSlot.GetSlot())); Current; Current = Current->GetParent())
704     Вызывает Current->Resume(Seconds)
```

<a id="sym-1201754"></a>

## UE::FStallDetectorPause::IsPaused

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 709 · function

```
bool UE::FStallDetectorPause::IsPaused() const
```

Границы Ctags · строки 709–712

```
711 Возвращает bPaused
```

<a id="sym-1201755"></a>

## UE::StallDetector::Private::FSlowTaskStallDetectorPause::FSlowTaskStallDetectorPause

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 729 · prototype

```
UE::StallDetector::Private::FSlowTaskStallDetectorPause::FSlowTaskStallDetectorPause(FSlowTaskStallDetectorPause * InParent)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201757)

<a id="sym-1201756"></a>

## UE::StallDetector::Private::FSlowTaskStallDetectorPause::GetParent

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 730 · prototype

```
FSlowTaskStallDetectorPause * UE::StallDetector::Private::FSlowTaskStallDetectorPause::GetParent() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201758)

<a id="sym-1201757"></a>

## UE::StallDetector::Private::FSlowTaskStallDetectorPause::FSlowTaskStallDetectorPause

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 735 · function

```
UE::StallDetector::Private::FSlowTaskStallDetectorPause::FSlowTaskStallDetectorPause(FSlowTaskStallDetectorPause * InParent)
```

AST · строки 735–739

```
736 Инициализирует — : FStallDetectorPause() , Parent(InParent)
738 Пустое тело функции.
```

<a id="sym-1201758"></a>

## UE::StallDetector::Private::FSlowTaskStallDetectorPause::GetParent

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 741 · function

```
FSlowTaskStallDetectorPause * UE::StallDetector::Private::FSlowTaskStallDetectorPause::GetParent() const
```

AST · строки 741–744

```
743 Возвращает Parent
```

<a id="sym-1201759"></a>

## UE::StallDetector::Private::HandleSlowTaskStart

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 746 · function

```
void UE::StallDetector::Private::HandleSlowTaskStart(const FText & TaskName)
```

AST · строки 746–751

```
748 Объявляет — FSlowTaskStallDetectorPause* Parent = static_cast<FSlowTaskStallDetectorPause*>(FPlatformTLS::GetTlsValue(SlowTaskPauseSlot.GetSlot()));
749 Объявляет — FSlowTaskStallDetectorPause* PauseState = new FSlowTaskStallDetectorPause(Parent);
750 Вызывает FPlatformTLS::SetTlsValue(SlowTaskPauseSlot.GetSlot(), PauseState)
```

<a id="sym-1201760"></a>

## UE::StallDetector::Private::HandleSlowTaskFinalize

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 753 · function

```
void UE::StallDetector::Private::HandleSlowTaskFinalize(const FText & TaskName,double DurationInSeconds)
```

AST · строки 753–759

```
755 Объявляет — FSlowTaskStallDetectorPause* PauseState = static_cast<FSlowTaskStallDetectorPause*>(FPlatformTLS::GetTlsValue(SlowTaskPauseSlot.GetSlot()));
756 Объявляет — FSlowTaskStallDetectorPause* Parent = ensure(PauseState) ? PauseState->GetParent() : nullptr;
757 Вызывает FPlatformTLS::SetTlsValue(SlowTaskPauseSlot.GetSlot(), Parent)
758 Операция — delete PauseState
```

<a id="sym-1201761"></a>

## UE::StallDetector::Private::RegisterSlowTaskHandlers

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 761 · function

```
void UE::StallDetector::Private::RegisterSlowTaskHandlers()
```

AST · строки 761–765

```
763 Записывает в GSlowTaskStartDelegate значение GWarn->OnStartSlowTask().AddStatic(&HandleSlowTaskStart)
764 Записывает в GSlowTaskFinalizedDelegate значение GWarn->OnFinalizeSlowTask().AddStatic(&HandleSlowTaskFinalize)
```

<a id="sym-1201762"></a>

## UE::StallDetector::Private::UnregisterSlowTaskHandlers

Source/Runtime/Core/Private/ProfilingDebugging/StallDetector.cpp, строка 767 · function

```
void UE::StallDetector::Private::UnregisterSlowTaskHandlers()
```

AST · строки 767–771

```
769 Вызывает GWarn->OnFinalizeSlowTask().Remove(GSlowTaskFinalizedDelegate)
770 Вызывает GWarn->OnStartSlowTask().Remove(GSlowTaskStartDelegate)
```

<a id="sym-1201763"></a>

## UE_TRACE_EVENT_DEFINE

Source/Runtime/Core/Private/ProfilingDebugging/StringTrace.cpp, строка 15 · prototype

```
UE_TRACE_EVENT_DEFINE(Strings,StaticString)
```

[Одноимённые определения макроса](macros.md#macro-1991)

<a id="sym-1201764"></a>

## UE_TRACE_EVENT_DEFINE

Source/Runtime/Core/Private/ProfilingDebugging/StringTrace.cpp, строка 16 · prototype

```
UE_TRACE_EVENT_DEFINE(Strings,FName)
```

[Одноимённые определения макроса](macros.md#macro-1991)

<a id="sym-1201765"></a>

## FStaticStringTracer::TraceString

Source/Runtime/Core/Private/ProfilingDebugging/StringTrace.cpp, строка 23 · function

```
UE::Trace::FEventRef64 FStaticStringTracer::TraceString(const ANSICHAR * InString)
```

AST · строки 23–35

```
25 Объявляет — FScopeLock _(&LookupLock);
26 Объявляет — uint64 Id = uint64(InString);
27 Объявляет — bool bAlreadyInSet = false;
28 Вызывает TracedAnsiStrings.FindOrAdd(Id, &bAlreadyInSet)
29 Если (!bAlreadyInSet)
31   Операция — UE_TRACE_LOG_DEFINITION(Strings, StaticString, Id, true) << StaticString.DisplayAnsi(InString, FCStringAnsi::Strlen(InString))
34 Возвращает UE::Trace::FEventRef64(Id, UE_TRACE_GET_DEFINITION_TYPE_ID(Strings, StaticString))
```

<a id="sym-1201766"></a>

## FStaticStringTracer::TraceString

Source/Runtime/Core/Private/ProfilingDebugging/StringTrace.cpp, строка 37 · function

```
UE::Trace::FEventRef64 FStaticStringTracer::TraceString(const TCHAR * InString)
```

AST · строки 37–49

```
39 Объявляет — FScopeLock _(&LookupLock);
40 Объявляет — uint64 Id = uint64(InString);
41 Объявляет — bool bAlreadyInSet = false;
42 Вызывает TracedWideStrings.FindOrAdd(Id, &bAlreadyInSet)
43 Если (!bAlreadyInSet)
45   Операция — UE_TRACE_LOG_DEFINITION(Strings, StaticString, Id, true) << StaticString.DisplayWide(InString, FCString::Strlen(InString))
48 Возвращает UE::Trace::FEventRef64(Id, UE_TRACE_GET_DEFINITION_TYPE_ID(Strings, StaticString))
```

<a id="sym-1201767"></a>

## FStaticStringTracer::TraceStringsOnConnection

Source/Runtime/Core/Private/ProfilingDebugging/StringTrace.cpp, строка 51 · function

```
void FStaticStringTracer::TraceStringsOnConnection()
```

AST · строки 51–68

```
53 Объявляет — FScopeLock _(&LookupLock);
56 Перебор — for(const uint64 Ptr : TracedWideStrings)
58   Объявляет — const TCHAR* String = (const TCHAR*) Ptr;
59   Операция — UE_TRACE_LOG_DEFINITION(Strings, StaticString, Ptr, true) << StaticString.DisplayWide(String, FCString::Strlen(String))
62 Перебор — for(const uint64 Ptr : TracedAnsiStrings)
64   Объявляет — const ANSICHAR* String = (const ANSICHAR*) Ptr;
65   Операция — UE_TRACE_LOG_DEFINITION(Strings, StaticString, Ptr, true) << StaticString.DisplayAnsi(String, FCStringAnsi::Strlen(String))
```

<a id="sym-1201768"></a>

## FStringTrace::GetNameRef

Source/Runtime/Core/Private/ProfilingDebugging/StringTrace.cpp, строка 76 · function

```
UE::Trace::FEventRef32 FStringTrace::GetNameRef(const FName & Name)
```

Возвращает результат FName::TraceName с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает FName::TraceName(Name)
```

<a id="sym-1201769"></a>

## FStringTrace::GetStaticStringRef

Source/Runtime/Core/Private/ProfilingDebugging/StringTrace.cpp, строка 82 · function

```
UE::Trace::FEventRef64 FStringTrace::GetStaticStringRef(const TCHAR * String)
```

Возвращает результат GStaticStringTracer.TraceString с аргументами String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает GStaticStringTracer.TraceString(String)
```

<a id="sym-1201770"></a>

## FStringTrace::GetStaticStringRef

Source/Runtime/Core/Private/ProfilingDebugging/StringTrace.cpp, строка 88 · function

```
UE::Trace::FEventRef64 FStringTrace::GetStaticStringRef(const ANSICHAR * String)
```

Возвращает результат GStaticStringTracer.TraceString с аргументами String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает GStaticStringTracer.TraceString(String)
```

<a id="sym-1201771"></a>

## FStringTrace::OnConnection

Source/Runtime/Core/Private/ProfilingDebugging/StringTrace.cpp, строка 94 · function

```
void FStringTrace::OnConnection()
```

AST · строки 94–98

```
96 Вызывает GStaticStringTracer.TraceStringsOnConnection()
97 Вызывает FName::TraceNamesOnConnection()
```

<a id="sym-1201772"></a>

## UE_TRACE_CHANNEL_EXTERN

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 20 · prototype

```
UE_TRACE_CHANNEL_EXTERN(MemAllocChannel)
```

[Одноимённые определения макроса](macros.md#macro-1989)

<a id="sym-1201773"></a>

## UE_TRACE_EVENT_FIELD

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 23 · prototype

```
Memory,TagSpec,Important|NoSync UE_TRACE_EVENT_FIELD(int32,Tag)
```

[Одноимённые определения макроса](macros.md#macro-1992)

<a id="sym-1201774"></a>

## FMemScope::FMemScope

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 44 · function

```
FMemScope::FMemScope()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-1201775"></a>

## FMemScope::FMemScope

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 48 · function

```
FMemScope::FMemScope(int32 InTag,bool bShouldActivate)
```

AST · строки 48–54

```
50 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MemAllocChannel) & bShouldActivate)
52   Вызывает ActivateScope(InTag)
```

<a id="sym-1201776"></a>

## FMemScope::FMemScope

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 57 · function

```
FMemScope::FMemScope(ELLMTag InTag,bool bShouldActivate)
```

AST · строки 57–63

```
59 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MemAllocChannel) & bShouldActivate)
61   Вызывает ActivateScope(static_cast<int32>(InTag))
```

<a id="sym-1201777"></a>

## FMemScope::FMemScope

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 66 · function

```
FMemScope::FMemScope(const FName & InName,bool bShouldActivate)
```

Передаёт управление SetTagAndActivate с аргументами InName, bShouldActivate. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает SetTagAndActivate(InName, bShouldActivate)
```

<a id="sym-1201778"></a>

## FMemScope::SetTagAndActivate

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 71 · function

```
void FMemScope::SetTagAndActivate(const FName & InName,bool bShouldActivate)
```

AST · строки 71–77

```
73 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MemAllocChannel) & bShouldActivate)
75   Вызывает ActivateScope(MemoryTrace_AnnounceFNameTag(InName))
```

<a id="sym-1201779"></a>

## FMemScope::FMemScope

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 80 · function

```
FMemScope::FMemScope(const UE::LLMPrivate::FTagData * TagData,bool bShouldActivate)
```

AST · строки 80–88

```
82 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
83   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MemAllocChannel) & bShouldActivate && TagData)
85     Вызывает ActivateScope(MemoryTrace_AnnounceFNameTag(TagData->GetName()))
```

<a id="sym-1201780"></a>

## FMemScope::ActivateScope

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 91 · function

```
void FMemScope::ActivateScope(int32 InTag)
```

AST с фрагментами · строки 91–104

```
93 Если (auto LogScope = FMemoryMemoryScopeFields::LogScopeType::ScopedEnter<FMemoryMemoryScopeFields>())
95   Если (const auto& __restrict MemoryScope = *(FMemoryMemoryScopeFields*)(&LogScope))
97     Вызывает Inner.SetActive()
98     Обновляет LogScope операцией += с LogScope << MemoryScope.Tag(InTag)
100     Записывает в PrevTag значение GActiveTag
101     Записывает в GActiveTag значение InTag
```

<a id="sym-1201781"></a>

## FMemScope::~FMemScope

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 107 · function

```
FMemScope::~FMemScope()
```

AST · строки 107–113

```
109 Если (Inner.bActive)
111   Записывает в GActiveTag значение PrevTag
```

<a id="sym-1201782"></a>

## FMemScopePtr::FMemScopePtr

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 116 · function

```
FMemScopePtr::FMemScopePtr(uint64 InPtr,HeapId InRootHeap)
```

AST с фрагментами · строки 116–131

```
118 Если (InPtr != 0 && TRACE_PRIVATE_CHANNELEXPR_IS_ENABLED(MemAllocChannel))
120   Если (auto LogScope = FMemoryMemoryScopePtrFields::LogScopeType::ScopedEnter<FMemoryMemoryScopePtrFields>())
122     Если (const auto& __restrict MemoryScope = *(FMemoryMemoryScopePtrFields*)(&LogScope))
124       Вызывает Inner.SetActive()
125       Обновляет LogScope операцией += с LogScope << MemoryScope.Ptr(InPtr) << MemoryScope.RootHeap(uint8(InRootHeap))
```

<a id="sym-1201783"></a>

## FMemScopePtr::~FMemScopePtr

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 134 · function

```
FMemScopePtr::~FMemScopePtr()
```

AST · строки 134–136

```
135 Пустое тело функции.
```

<a id="sym-1201784"></a>

## FTagTrace::FTagTrace

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 147 · prototype

```
FTagTrace::FTagTrace(FMalloc * InMalloc)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201800)

<a id="sym-1201785"></a>

## FTagTrace::AnnounceGenericTags

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 148 · prototype

```
void FTagTrace::AnnounceGenericTags() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201801)

<a id="sym-1201786"></a>

## FTagTrace::AnnounceLLMExtendedTags

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 149 · prototype

```
void FTagTrace::AnnounceLLMExtendedTags()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201803)

<a id="sym-1201787"></a>

## FTagTrace::AnnounceSpecialTags

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 150 · prototype

```
void FTagTrace::AnnounceSpecialTags() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201806)

<a id="sym-1201788"></a>

## FTagTrace::OnLLMInitialised

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 152 · prototype

```
void FTagTrace::OnLLMInitialised(UPTRINT pThis)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201802)

<a id="sym-1201789"></a>

## FTagTrace::OnAnnounceLLMExtendedTag

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 153 · prototype

```
void FTagTrace::OnAnnounceLLMExtendedTag(const UE::LLMPrivate::FTagData * LLMTag,UPTRINT pThis)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201804)

<a id="sym-1201790"></a>

## FTagTrace::AnnounceLLMExtendedTag

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 154 · prototype

```
int32 FTagTrace::AnnounceLLMExtendedTag(FLowLevelMemTracker & Tracker,const UE::LLMPrivate::FTagData * LLMTag)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201805)

<a id="sym-1201791"></a>

## FTagTrace::AnnounceCustomTag

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 156 · prototype

```
int32 FTagTrace::AnnounceCustomTag(int32 Tag,int32 ParentTag,const ANSICHAR * Display) const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201809)

<a id="sym-1201792"></a>

## FTagTrace::AnnounceFNameTag

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 167 · prototype

```
int32 FTagTrace::AnnounceFNameTag(FName UniqueName,int32 TagId,const TCHAR * DisplayName,TOptional<int32> ParentTagId)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201808)

Комментарий исходника

```
Send information about the given Tag to the trace if it has not already been sent.

@param UniqueName The uniquename of the tag, guaranteed unique across all other memtrace tags.
@param TagId The tag to use, or -1 to construct the Tag from UniqueName.
@param DisplayName Displaystring of the tag when viewing the trace, or nullptr to use UniqueName.
@param ParentTagId If set, the tag's parent tag, or -1 if the tag has no parent. If not set, ParentTag
       is calculated by looking for markers in the UniqueName.
@return The tag that ended up being used for the FName.
```

<a id="sym-1201793"></a>

## FTagTrace::GetFNameTagID

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 173 · function

```
int32 FTagTrace::GetFNameTagID(FName UniqueName)
```

AST · строки 173–176

```
175 Возвращает UniqueName.GetDisplayIndex().ToUnstableInt() + FNAME_INDEX_OFFSET
```

<a id="sym-1201794"></a>

## FTagTrace::FTagNameSetEntry::GetKey

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 182 · function

```
int32 FTagTrace::FTagNameSetEntry::GetKey() const
```

Возвращает результат Data.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает Data.load(std::memory_order_relaxed)
```

<a id="sym-1201795"></a>

## FTagTrace::FTagNameSetEntry::GetValue

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 183 · function

```
bool FTagTrace::FTagNameSetEntry::GetValue() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 183–183

```
183 Возвращает true
```

<a id="sym-1201796"></a>

## FTagTrace::FTagNameSetEntry::IsEmpty

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 184 · function

```
bool FTagTrace::FTagNameSetEntry::IsEmpty() const
```

AST · строки 184–184

```
184 Возвращает Data.load(std::memory_order_relaxed) == 0
```

<a id="sym-1201797"></a>

## FTagTrace::FTagNameSetEntry::SetKeyValue

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 185 · function

```
void FTagTrace::FTagNameSetEntry::SetKeyValue(int32 Key,bool Value)
```

Передаёт управление Data.store с аргументами Key, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 185–185

```
185 Вызывает Data.store(Key, std::memory_order_relaxed)
```

<a id="sym-1201798"></a>

## FTagTrace::FTagNameSetEntry::KeyHash

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 186 · function

```
uint32 FTagTrace::FTagNameSetEntry::KeyHash(int32 Key)
```

AST · строки 186–186

```
186 Возвращает static_cast<uint32>(Key)
```

<a id="sym-1201799"></a>

## FTagTrace::FTagNameSetEntry::ClearEntries

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 187 · function

```
void FTagTrace::FTagNameSetEntry::ClearEntries(FTagNameSetEntry * Entries,int32 EntryCount)
```

AST · строки 187–190

```
189 Вызывает memset(Entries, 0, EntryCount * sizeof(FTagNameSetEntry))
```

<a id="sym-1201800"></a>

## FTagTrace::FTagTrace

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 202 · function

```
FTagTrace::FTagTrace(FMalloc * InMalloc)
```

AST · строки 202–210

```
203 Инициализирует — : AnnouncedNames(InMalloc)
205 Записывает в Malloc значение InMalloc
206 Вызывает AnnouncedNames.Reserve(1024)
207 Вызывает AnnounceGenericTags()
208 Вызывает AnnounceSpecialTags()
209 Вызывает AnnounceLLMExtendedTags()
```

<a id="sym-1201801"></a>

## FTagTrace::AnnounceGenericTags

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 213 · function

```
void FTagTrace::AnnounceGenericTags() const
```

AST · строки 213–227

```
215 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
216   Операция — #define TRACE_TAG_SPEC(Enum,Str,Stat,Group,ParentTag)\ {\ const uint32 DisplayLen = FCStringAnsi::Strlen(Str);\ UE_TRACE_LOG(Memory, TagSpec, MemAllocChannel, DisplayLen * sizeof(ANSICHAR))\ << TagSpec.Tag((int32) ELLMTag::Enum)\ << TagSpec.Parent((int32) ParentTag)\ << TagSpec.Display(Str, DisplayLen);\ }
224   Вызывает LLM_ENUM_GENERIC_TAGS(TRACE_TAG_SPEC)
225   Операция — #undef TRACE_TAG_SPEC
```

<a id="sym-1201802"></a>

## FTagTrace::OnLLMInitialised

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 231 · function

```
void FTagTrace::OnLLMInitialised(UPTRINT pThis)
```

AST · строки 231–234

```
233 Вызывает reinterpret_cast<FTagTrace*>(pThis)->AnnounceLLMExtendedTags()
```

<a id="sym-1201803"></a>

## FTagTrace::AnnounceLLMExtendedTags

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 238 · function

```
void FTagTrace::AnnounceLLMExtendedTags()
```

AST · строки 238–259

```
240 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
244   Объявляет — FLowLevelMemTracker& Tracker = FLowLevelMemTracker::Get();
245   Если (!Tracker.IsInitialized())
247     Вызывает UE::LLMPrivate::FPrivateCallbacks::AddInitialisedCallback(FTagTrace::OnLLMInitialised, reinterpret_cast<UPTRINT>(this))
248     Завершает вызов без значения
252   Объявляет — TArray<const UE::LLMPrivate::FTagData*> Tags = Tracker.GetTrackedTags();
253   Перебор — for (const UE::LLMPrivate::FTagData* Tag : Tags)
255     Вызывает AnnounceLLMExtendedTag(Tracker, Tag)
257   Вызывает UE::LLMPrivate::FPrivateCallbacks::AddTagCreationCallback(FTagTrace::OnAnnounceLLMExtendedTag, reinterpret_cast<UPTRINT>(this))
```

<a id="sym-1201804"></a>

## FTagTrace::OnAnnounceLLMExtendedTag

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 263 · function

```
void FTagTrace::OnAnnounceLLMExtendedTag(const UE::LLMPrivate::FTagData * LLMTag,UPTRINT pThis)
```

AST · строки 263–267

```
265 Объявляет — FLowLevelMemTracker& Tracker = FLowLevelMemTracker::Get();
266 Вызывает reinterpret_cast<FTagTrace*>(pThis)->AnnounceLLMExtendedTag(Tracker, LLMTag)
```

<a id="sym-1201805"></a>

## FTagTrace::AnnounceLLMExtendedTag

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 270 · function

```
int32 FTagTrace::AnnounceLLMExtendedTag(FLowLevelMemTracker & Tracker,const UE::LLMPrivate::FTagData * LLMTag)
```

AST · строки 270–309

```
272 Объявляет — bool bEnumTag = Tracker.GetTagIsEnumTag(LLMTag);
273 Объявляет — ELLMTag EnumTag = ELLMTag::GenericTagCount;
274 Если (bEnumTag)
276   Записывает в EnumTag значение Tracker.GetTagClosestEnumTag(LLMTag)
277   Если (EnumTag < ELLMTag::GenericTagCount)
280     Возвращает static_cast<int32>(EnumTag)
285 Объявляет — FName UniqueName = Tracker.GetTagUniqueName(LLMTag);
286 Объявляет — int32 TagId = bEnumTag ? static_cast<int32>(EnumTag) : GetFNameTagID(UniqueName);
288 Если (!LLMTag->IsReportable())
290   Возвращает TagId
293 Объявляет — int32 ParentTagId = -1;
294 Объявляет — const UE::LLMPrivate::FTagData* ParentLLMTag = Tracker.GetTagParent(LLMTag);
295 Если (ParentLLMTag)
297   Записывает в ParentTagId значение AnnounceLLMExtendedTag(Tracker, ParentLLMTag)
300 Объявляет — TStringBuilder<FName::StringBufferSize+1> DisplayName;
301 Вызывает Tracker.GetTagDisplayPathName(LLMTag, DisplayName, FName::StringBufferSize)
302 Объявляет — const TCHAR* DisplayNamePtr = *DisplayName;
303 Если (DisplayName.Len() >= FName::StringBufferSize)
305   Записывает в DisplayNamePtr значение nullptr
308 Возвращает AnnounceFNameTag(UniqueName, TagId, DisplayNamePtr, TOptional<int32>(ParentTagId))
```

<a id="sym-1201806"></a>

## FTagTrace::AnnounceSpecialTags

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 314 · function

```
void FTagTrace::AnnounceSpecialTags() const
```

AST · строки 314–327

```
316 Объявляет — auto EmitTag = [](const TCHAR* DisplayString, int32 Tag, int32 ParentTag) { const int32 DisplayLen = FCString::Strlen(DisplayString); UE_TRACE_LOG(Memory, TagSpec, MemAllocChannel, DisplayLen * sizeof(ANSICHAR)) << TagSpec.Tag(Tag) << TagSpec.Parent(ParentTag) << TagSpec.Display(DisplayString, DisplayLen); };
325 Вызывает EmitTag(TEXT("Trace"), TRACE_TAG, -1)
```

<a id="sym-1201807"></a>

## FTagTrace::AnnounceSpecialTags::__anon1a65c27b0102

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 317 · function

```
FTagTrace::AnnounceSpecialTags::__anon1a65c27b0102(const TCHAR* DisplayString, int32 Tag, int32 ParentTag)
```

Лямбда AST · строки 317–323

```
316 Захват лямбды — []
318 Объявляет — const int32 DisplayLen = FCString::Strlen(DisplayString);
319 Операция — UE_TRACE_LOG(Memory, TagSpec, MemAllocChannel, DisplayLen * sizeof(ANSICHAR)) << TagSpec.Tag(Tag) << TagSpec.Parent(ParentTag) << TagSpec.Display(DisplayString, DisplayLen)
```

<a id="sym-1201808"></a>

## FTagTrace::AnnounceFNameTag

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 330 · function

```
int32 FTagTrace::AnnounceFNameTag(FName UniqueName,int32 TagId,const TCHAR * DisplayName,TOptional<int32> ParentTagId)
```

AST · строки 330–385

```
332 Если (TagId == -1)
334   Записывает в TagId значение GetFNameTagID(UniqueName)
338 Объявляет — bool bAlreadyInTable;
339 Вызывает AnnouncedNames.FindOrAdd(TagId, true, &bAlreadyInTable)
340 Если (bAlreadyInTable)
342   Возвращает TagId
346 Объявляет — ANSICHAR NameString[NAME_SIZE];
347 Объявляет — int32 DisplayNameLen = DisplayName == nullptr ? 0 : FCString::Strlen(DisplayName);
348 Записывает в DisplayNameLen значение DisplayNameLen + 1 > NAME_SIZE ? 0 : DisplayNameLen
349 Если (DisplayNameLen > 0)
351   Вызывает verify(FPlatformString::Convert(NameString, NAME_SIZE, DisplayName, DisplayNameLen + 1) != nullptr)
353 Иначе
355   Вызывает UniqueName.GetPlainANSIString(NameString)
358 Если (!ParentTagId.IsSet())
360   Записывает в ParentTagId значение -1
362   Если (DisplayNameLen > 0)
368     Вызывает UniqueName.GetPlainANSIString(NameString)
371   Объявляет — FAnsiStringView NameView(NameString);
372   Объявляет — int32 LeafStart;
373   Если (NameView.FindLastChar('/', LeafStart))
375     Объявляет — FName ParentName(NameView.Left(LeafStart));
376     Записывает в ParentTagId значение AnnounceFNameTag(ParentName, -1, nullptr, TOptional<int32>())
379   Если (DisplayNameLen > 0)
381     Вызывает verify(FPlatformString::Convert(NameString, NAME_SIZE, DisplayName, DisplayNameLen + 1) != nullptr)
384 Возвращает AnnounceCustomTag(TagId, *ParentTagId, NameString)
```

<a id="sym-1201809"></a>

## FTagTrace::AnnounceCustomTag

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 388 · function

```
int32 FTagTrace::AnnounceCustomTag(int32 Tag,int32 ParentTag,const ANSICHAR * Display) const
```

AST · строки 388–396

```
390 Объявляет — const uint32 DisplayLen = FCStringAnsi::Strlen(Display);
391 Операция — UE_TRACE_LOG(Memory, TagSpec, MemAllocChannel, DisplayLen * sizeof(ANSICHAR)) << TagSpec.Tag(Tag) << TagSpec.Parent(ParentTag) << TagSpec.Display(Display, DisplayLen)
395 Возвращает Tag
```

<a id="sym-1201810"></a>

## MemoryTrace_InitTags

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 402 · function

```
void MemoryTrace_InitTags(FMalloc * InMalloc)
```

AST · строки 402–408

```
404 Ветка препроцессора — #if UE_MEMORY_TAGS_TRACE_ENABLED && UE_TRACE_ENABLED
405   Записывает в GTagTrace значение (FTagTrace*)InMalloc->Malloc(sizeof(FTagTrace), alignof(FTagTrace))
406   Операция — new (GTagTrace) FTagTrace(InMalloc)
```

<a id="sym-1201811"></a>

## MemoryTrace_AnnounceCustomTag

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 411 · function

```
int32 MemoryTrace_AnnounceCustomTag(int32 Tag,int32 ParentTag,const TCHAR * Display)
```

AST · строки 411–421

```
413 Ветка препроцессора — #if UE_MEMORY_TAGS_TRACE_ENABLED && UE_TRACE_ENABLED
415   Если (GTagTrace)
417     Возвращает GTagTrace->AnnounceCustomTag(Tag, ParentTag, TCHAR_TO_ANSI(Display))
420 Возвращает -1
```

<a id="sym-1201812"></a>

## MemoryTrace_AnnounceFNameTag

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 424 · function

```
int32 MemoryTrace_AnnounceFNameTag(const FName & TagName)
```

AST · строки 424–433

```
426 Ветка препроцессора — #if UE_MEMORY_TAGS_TRACE_ENABLED && UE_TRACE_ENABLED
427   Если (GTagTrace)
429     Возвращает GTagTrace->AnnounceFNameTag(TagName, -1, nullptr, TOptional<int32>())
432 Возвращает -1
```

<a id="sym-1201813"></a>

## MemoryTrace_GetActiveTag

Source/Runtime/Core/Private/ProfilingDebugging/TagTrace.cpp, строка 436 · function

```
int32 MemoryTrace_GetActiveTag()
```

AST · строки 436–443

```
438 Ветка препроцессора — #if UE_MEMORY_TAGS_TRACE_ENABLED && UE_TRACE_ENABLED
439   Возвращает GActiveTag
440   Ветка препроцессора — #else
441     Возвращает -1
```

<a id="sym-1201814"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 110 · prototype

```
CSV_DEFINE_CATEGORY(Trace,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1201815"></a>

## LLM_DEFINE_TAG

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 113 · prototype

```
LLM_DEFINE_TAG(TraceLog)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1201816"></a>

## LLM_DEFINE_TAG

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 114 · prototype

```
LLM_DEFINE_TAG(TraceLog_BlockPool)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1201817"></a>

## LLM_DEFINE_TAG

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 115 · prototype

```
LLM_DEFINE_TAG(TraceLog_FixedBuffers)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1201818"></a>

## LLM_DEFINE_TAG

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 116 · prototype

```
LLM_DEFINE_TAG(TraceLog_SharedBuffers)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1201819"></a>

## LLM_DEFINE_TAG

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 117 · prototype

```
LLM_DEFINE_TAG(TraceLog_Cache)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1201820"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 123 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTrace,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1201821"></a>

## FTraceAuxiliaryImpl::GetDest

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 154 · prototype

```
FString FTraceAuxiliaryImpl::GetDest() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201910)

<a id="sym-1201822"></a>

## FTraceAuxiliaryImpl::IsConnected

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 155 · prototype

```
bool FTraceAuxiliaryImpl::IsConnected() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201911)

<a id="sym-1201823"></a>

## FTraceAuxiliaryImpl::IsConnected

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 156 · prototype

```
bool FTraceAuxiliaryImpl::IsConnected(FGuid & OutSessionGuid,FGuid & OutTraceGuid)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201912)

<a id="sym-1201824"></a>

## FTraceAuxiliaryImpl::GetConnectionType

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 157 · prototype

```
FTraceAuxiliary::EConnectionType FTraceAuxiliaryImpl::GetConnectionType() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201913)

<a id="sym-1201825"></a>

## FTraceAuxiliaryImpl::GetActiveChannelsString

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 158 · prototype

```
void FTraceAuxiliaryImpl::GetActiveChannelsString(FStringBuilderBase & String) const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201914)

<a id="sym-1201826"></a>

## FTraceAuxiliaryImpl::EnableChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 159 · prototype

```
void FTraceAuxiliaryImpl::EnableChannels(const TCHAR * ChannelList,const FTraceAuxiliary::FLogCategoryAlias & LogCategory)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201873)

<a id="sym-1201827"></a>

## FTraceAuxiliaryImpl::EnableChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 160 · prototype

```
void FTraceAuxiliaryImpl::EnableChannels(TConstArrayView<uint32> ChannelIds,TMap<uint32,FString> * OutReason)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201874)

<a id="sym-1201828"></a>

## FTraceAuxiliaryImpl::DisableChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 161 · prototype

```
void FTraceAuxiliaryImpl::DisableChannels(const TCHAR * ChannelList,const FTraceAuxiliary::FLogCategoryAlias & LogCategory)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201875)

<a id="sym-1201829"></a>

## FTraceAuxiliaryImpl::DisableChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 162 · prototype

```
void FTraceAuxiliaryImpl::DisableChannels(TConstArrayView<uint32> ChannelIds,TMap<uint32,FString> * OutReason)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201876)

<a id="sym-1201830"></a>

## FTraceAuxiliaryImpl::Connect

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 163 · prototype

```
bool FTraceAuxiliaryImpl::Connect(FTraceAuxiliary::EConnectionType Type,const TCHAR * Parameter,const FTraceAuxiliary::FLogCategoryAlias & LogCategory,uint16 SendFlags)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201883)

<a id="sym-1201831"></a>

## FTraceAuxiliaryImpl::ConnectRelay

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 164 · prototype

```
bool FTraceAuxiliaryImpl::ConnectRelay(UPTRINT Handle,UE::Trace::IoWriteFunc WriteFunc,UE::Trace::IoCloseFunc CloseFunc,uint16 SendFlags)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201884)

<a id="sym-1201832"></a>

## FTraceAuxiliaryImpl::InitSecure

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 166 · prototype

```
bool FTraceAuxiliaryImpl::InitSecure()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201885)

<a id="sym-1201833"></a>

## FTraceAuxiliaryImpl::ConnectSecure

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 167 · prototype

```
bool FTraceAuxiliaryImpl::ConnectSecure(FTraceAuxiliary::FSecureOptions & Options,uint16 SendFlags)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201886)

<a id="sym-1201834"></a>

## FTraceAuxiliaryImpl::GetSecureHost

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 168 · prototype

```
FString FTraceAuxiliaryImpl::GetSecureHost() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201887)

<a id="sym-1201835"></a>

## FTraceAuxiliaryImpl::GetSecurePort

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 169 · prototype

```
uint16 FTraceAuxiliaryImpl::GetSecurePort() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201888)

<a id="sym-1201836"></a>

## FTraceAuxiliaryImpl::Stop

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 171 · prototype

```
bool FTraceAuxiliaryImpl::Stop(const FTraceAuxiliary::FLogCategoryAlias & LogCategory)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201889)

<a id="sym-1201837"></a>

## FTraceAuxiliaryImpl::OnClosed

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 172 · prototype

```
void FTraceAuxiliaryImpl::OnClosed()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201890)

<a id="sym-1201838"></a>

## FTraceAuxiliaryImpl::FreezeReadOnlyChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 173 · prototype

```
void FTraceAuxiliaryImpl::FreezeReadOnlyChannels()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201891)

<a id="sym-1201839"></a>

## FTraceAuxiliaryImpl::ResumeChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 174 · prototype

```
void FTraceAuxiliaryImpl::ResumeChannels()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201892)

<a id="sym-1201840"></a>

## FTraceAuxiliaryImpl::PauseChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 175 · prototype

```
void FTraceAuxiliaryImpl::PauseChannels()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201893)

<a id="sym-1201841"></a>

## FTraceAuxiliaryImpl::IsPaused

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 176 · prototype

```
bool FTraceAuxiliaryImpl::IsPaused()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201894)

<a id="sym-1201842"></a>

## FTraceAuxiliaryImpl::EnableCommandlineChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 177 · prototype

```
void FTraceAuxiliaryImpl::EnableCommandlineChannels()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201895)

<a id="sym-1201843"></a>

## FTraceAuxiliaryImpl::EnableCommandlineChannelsPostInitialize

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 178 · prototype

```
void FTraceAuxiliaryImpl::EnableCommandlineChannelsPostInitialize()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201896)

<a id="sym-1201844"></a>

## FTraceAuxiliaryImpl::HasCommandlineChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 179 · prototype

```
bool FTraceAuxiliaryImpl::HasCommandlineChannels() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201897)

<a id="sym-1201845"></a>

## FTraceAuxiliaryImpl::SetTruncateFile

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 180 · prototype

```
void FTraceAuxiliaryImpl::SetTruncateFile(bool bTruncateFile)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201898)

<a id="sym-1201846"></a>

## FTraceAuxiliaryImpl::StartWorkerThread

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 181 · prototype

```
void FTraceAuxiliaryImpl::StartWorkerThread()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201916)

<a id="sym-1201847"></a>

## FTraceAuxiliaryImpl::StartEndFrameUpdate

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 182 · prototype

```
void FTraceAuxiliaryImpl::StartEndFrameUpdate()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201917)

<a id="sym-1201848"></a>

## FTraceAuxiliaryImpl::RegisterEndFrameCallbacks

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 183 · prototype

```
void FTraceAuxiliaryImpl::RegisterEndFrameCallbacks()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201920)

<a id="sym-1201849"></a>

## FTraceAuxiliaryImpl::WriteSnapshot

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 184 · prototype

```
bool FTraceAuxiliaryImpl::WriteSnapshot(const TCHAR * InFilePath,const FTraceAuxiliary::FLogCategoryAlias & LogCategory,uint32 MaxSize)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201908)

<a id="sym-1201850"></a>

## FTraceAuxiliaryImpl::SendSnapshot

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 185 · prototype

```
bool FTraceAuxiliaryImpl::SendSnapshot(const TCHAR * InHost,uint32 InPort,const FTraceAuxiliary::FLogCategoryAlias & LogCategory,uint32 MaxSize)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201909)

<a id="sym-1201851"></a>

## FTraceAuxiliaryImpl::AddCommandlineChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 186 · prototype

```
void FTraceAuxiliaryImpl::AddCommandlineChannels(const TCHAR * ChannelList)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201871)

<a id="sym-1201852"></a>

## FTraceAuxiliaryImpl::ResetCommandlineChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 187 · prototype

```
void FTraceAuxiliaryImpl::ResetCommandlineChannels()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201872)

<a id="sym-1201853"></a>

## FTraceAuxiliaryImpl::UpdateStats

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 188 · prototype

```
void FTraceAuxiliaryImpl::UpdateStats()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201903)

<a id="sym-1201854"></a>

## FTraceAuxiliaryImpl::EmitStats

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 189 · prototype

```
void FTraceAuxiliaryImpl::EmitStats(const UE::Trace::FStatistics & Stats)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201904)

<a id="sym-1201855"></a>

## FTraceAuxiliaryImpl::SetHasPanicked

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 190 · function

```
void FTraceAuxiliaryImpl::SetHasPanicked()
```

Выполняет присваивание bHasPanicked из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–190

```
190 Записывает в bHasPanicked значение true
```

<a id="sym-1201856"></a>

## FTraceAuxiliaryImpl::GetHasPanicked

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 191 · function

```
bool FTraceAuxiliaryImpl::GetHasPanicked()
```

AST · строки 191–191

```
191 Возвращает bHasPanicked
```

<a id="sym-1201857"></a>

## FTraceAuxiliaryImpl::IsParentProcessAndPreFork

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 194 · prototype

```
bool FTraceAuxiliaryImpl::IsParentProcessAndPreFork()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201869)

Комментарий исходника

```
True if this is parent process with forking requested before forking.
```

<a id="sym-1201858"></a>

## FTraceAuxiliaryImpl::ForEachChannel

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 209 · prototype

```
void FTraceAuxiliaryImpl::ForEachChannel(const TCHAR * ChannelList,bool bResolvePresets,T && Callable,Ts &&...Args)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201879)

<a id="sym-1201859"></a>

## FTraceAuxiliaryImpl::HashChannelName

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 210 · prototype

```
uint32 FTraceAuxiliaryImpl::HashChannelName(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201882)

<a id="sym-1201860"></a>

## FTraceAuxiliaryImpl::SendToHost

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 211 · prototype

```
bool FTraceAuxiliaryImpl::SendToHost(const TCHAR * Host,const FTraceAuxiliary::FLogCategoryAlias & LogCategory,uint16 SendFlags)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201899)

<a id="sym-1201861"></a>

## FTraceAuxiliaryImpl::WriteToFile

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 212 · prototype

```
bool FTraceAuxiliaryImpl::WriteToFile(const TCHAR * Path,const FTraceAuxiliary::FLogCategoryAlias & LogCategory,uint16 SendFlags)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201907)

<a id="sym-1201862"></a>

## FTraceAuxiliaryImpl::FinalizeFilePath

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 213 · prototype

```
bool FTraceAuxiliaryImpl::FinalizeFilePath(const TCHAR * InPath,FString & OutPath,const FTraceAuxiliary::FLogCategoryAlias & LogCategory)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201900)

<a id="sym-1201863"></a>

## FTraceAuxiliaryImpl::AddCommandlineChannel

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 214 · prototype

```
void FTraceAuxiliaryImpl::AddCommandlineChannel(const TCHAR * Name,const FTraceAuxiliary::FLogCategoryAlias & LogCategory)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201870)

<a id="sym-1201864"></a>

## FTraceAuxiliaryImpl::EmitDiagnostics

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 215 · prototype

```
void FTraceAuxiliaryImpl::EmitDiagnostics(const UE::Trace::FStatistics & Stats)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201905)

<a id="sym-1201865"></a>

## FTraceAuxiliaryImpl::OnGetOnScreenMessages

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 216 · prototype

```
void FTraceAuxiliaryImpl::OnGetOnScreenMessages(FCoreDelegates::FSeverityMessageMap & OutMessages)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201906)

<a id="sym-1201866"></a>

## FTraceAuxiliaryImpl::FrameBasedUpdate

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 217 · prototype

```
void FTraceAuxiliaryImpl::FrameBasedUpdate()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201902)

<a id="sym-1201867"></a>

## FTraceAuxiliaryImpl::EnableChannel

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 220 · prototype

```
bool FTraceAuxiliaryImpl::EnableChannel(ChannelType Channel,const FTraceAuxiliary::FLogCategoryAlias & LogCategory,FString * OutReason=nullptr)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201880)

<a id="sym-1201868"></a>

## FTraceAuxiliaryImpl::DisableChannel

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 222 · prototype

```
bool FTraceAuxiliaryImpl::DisableChannel(ChannelType Channel,const FTraceAuxiliary::FLogCategoryAlias & LogCategory,FString * OutReason=nullptr)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201881)

<a id="sym-1201869"></a>

## FTraceAuxiliaryImpl::IsParentProcessAndPreFork

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 274 · function

```
bool FTraceAuxiliaryImpl::IsParentProcessAndPreFork()
```

AST · строки 274–277

```
276 Возвращает FForkProcessHelper::IsForkRequested() && !FForkProcessHelper::IsForkedChildProcess()
```

<a id="sym-1201870"></a>

## FTraceAuxiliaryImpl::AddCommandlineChannel

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 280 · function

```
void FTraceAuxiliaryImpl::AddCommandlineChannel(const TCHAR * Name,const FTraceAuxiliary::FLogCategoryAlias & LogCategory)
```

AST · строки 280–298

```
282 Ветка препроцессора — #if UE_TRACEAUX_CMD_ARGS
283   Объявляет — uint32 Hash = HashChannelName(Name);
285   Если (CommandlineChannels.Find(Hash) != nullptr)
287     Завершает вызов без значения
290   Объявляет — FChannelEntry& Value = CommandlineChannels.Add(Hash, {});
291   Записывает в Value.Name значение Name
293   Если (IsConnected() && !Value.bActive)
295     Записывает в Value.bActive значение EnableChannel(*Value.Name, LogCategory)
```

<a id="sym-1201871"></a>

## FTraceAuxiliaryImpl::AddCommandlineChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 301 · function

```
void FTraceAuxiliaryImpl::AddCommandlineChannels(const TCHAR * ChannelList)
```

AST · строки 301–306

```
303 Ветка препроцессора — #if UE_TRACEAUX_CMD_ARGS
304   Вызывает ForEachChannel(ChannelList, true, &FTraceAuxiliaryImpl::AddCommandlineChannel, LogTrace)
```

<a id="sym-1201872"></a>

## FTraceAuxiliaryImpl::ResetCommandlineChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 309 · function

```
void FTraceAuxiliaryImpl::ResetCommandlineChannels()
```

AST · строки 309–314

```
311 Ветка препроцессора — #if UE_TRACEAUX_CMD_ARGS
312   Вызывает CommandlineChannels.Reset()
```

<a id="sym-1201873"></a>

## FTraceAuxiliaryImpl::EnableChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 317 · function

```
void FTraceAuxiliaryImpl::EnableChannels(const TCHAR * ChannelList,const FTraceAuxiliary::FLogCategoryAlias & LogCategory)
```

AST · строки 317–323

```
319 Если (ChannelList)
321   Вызывает ForEachChannel(ChannelList, true, &FTraceAuxiliaryImpl::EnableChannel<const TCHAR*>, LogCategory, nullptr)
```

<a id="sym-1201874"></a>

## FTraceAuxiliaryImpl::EnableChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 326 · function

```
void FTraceAuxiliaryImpl::EnableChannels(TConstArrayView<uint32> ChannelIds,TMap<uint32,FString> * OutReason)
```

AST · строки 326–337

```
328 Перебор — for (const auto ChannelId : ChannelIds)
330   Объявляет — FString DenyReason;
331   Вызывает EnableChannel(ChannelId, LogTrace, &DenyReason)
332   Если (OutReason && !DenyReason.IsEmpty())
334     Вызывает OutReason->Add(ChannelId, DenyReason)
```

<a id="sym-1201875"></a>

## FTraceAuxiliaryImpl::DisableChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 340 · function

```
void FTraceAuxiliaryImpl::DisableChannels(const TCHAR * ChannelList,const FTraceAuxiliary::FLogCategoryAlias & LogCategory)
```

AST · строки 340–353

```
342 Если (ChannelList)
344   Вызывает ForEachChannel(ChannelList, true, &FTraceAuxiliaryImpl::DisableChannel<const TCHAR*>, LogCategory, nullptr)
346 Иначе
349   Объявляет — TStringBuilder<128> EnabledChannels;
350   Вызывает GetActiveChannelsString(EnabledChannels)
351   Вызывает ForEachChannel(EnabledChannels.ToString(), true, &FTraceAuxiliaryImpl::DisableChannel<const TCHAR*>, LogCategory, nullptr)
```

<a id="sym-1201876"></a>

## FTraceAuxiliaryImpl::DisableChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 356 · function

```
void FTraceAuxiliaryImpl::DisableChannels(TConstArrayView<uint32> ChannelIds,TMap<uint32,FString> * OutReason)
```

AST · строки 356–367

```
358 Перебор — for (const auto ChannelId : ChannelIds)
360   Объявляет — FString DenyReason;
361   Вызывает DisableChannel(ChannelId, LogTrace, &DenyReason)
362   Если (OutReason && !DenyReason.IsEmpty())
364     Вызывает OutReason->Add(ChannelId, DenyReason)
```

<a id="sym-1201877"></a>

## ParseTokens

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 377 · function

```
void ParseTokens(FStringView ChannelList,bool bResolvePresets,TArray<FStringView> & OutTokens,bool bToOwnedStrings,TArray<FString> & OutOwnedTokens)
```

AST · строки 377–415

```
379 Вызывает UE::String::ParseTokens(ChannelList, TEXT(","), [&] (const FStringView& Token) { TCHAR Name[80]; const size_t ChannelNameSize = Token.CopyString(Name, UE_ARRAY_COUNT(Name) - 1); Name[ChannelNameSize] = '\0'; if (bResolvePresets) { FString ConfigChannelPreset; // Check against hard coded presets if (FCString::Stricmp(Name, GDefaultChannels.Name) == 0) { ParseTokens(GDefaultChannels.ChannelList, false, OutTokens, false, OutOwnedTokens); return; } else if (FCString::Stricmp(Name,GMemoryChannels.Name) == 0) { ParseTokens(GMemoryChannels.ChannelList, false, OutTokens, false, OutOwnedTokens); return; } else if (FCString::Stricmp(Name, GMemoryLightChannels.Name) == 0) { ParseTokens(GMemoryLightChannels.ChannelList, false, OutTokens, false, OutOwnedTokens); return; } // Check against data driven presets (if available) else if (GConfig && GConfig->GetString(TEXT("Trace.ChannelPresets"), Name, ConfigChannelPreset, GEngineIni)) { // Since ConfigChannelPreset is temporary string we need to output // those to the owned tokens ParseTokens(*ConfigChannelPreset, false, OutTokens, true, OutOwnedTokens); return; } } bToOwnedStrings ? OutOwnedTokens.Emplace(Token) : OutTokens.Add(Token); })
```

<a id="sym-1201878"></a>

## ParseTokens::__anonc29a8b770102

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 380 · function

```
ParseTokens::__anonc29a8b770102(const FStringView& Token)
```

Лямбда AST · строки 380–414

```
379 Захват лямбды — [&]
381 Объявляет — TCHAR Name[80];
382 Объявляет — const size_t ChannelNameSize = Token.CopyString(Name, UE_ARRAY_COUNT(Name) - 1);
383 Записывает в Name[ChannelNameSize] значение '\0'
385 Если (bResolvePresets)
387   Объявляет — FString ConfigChannelPreset;
389   Если (FCString::Stricmp(Name, GDefaultChannels.Name) == 0)
391     Вызывает ParseTokens(GDefaultChannels.ChannelList, false, OutTokens, false, OutOwnedTokens)
392     Завершает вызов без значения
394   Иначе
394     Если (FCString::Stricmp(Name,GMemoryChannels.Name) == 0)
396       Вызывает ParseTokens(GMemoryChannels.ChannelList, false, OutTokens, false, OutOwnedTokens)
397       Завершает вызов без значения
399     Иначе
399       Если (FCString::Stricmp(Name, GMemoryLightChannels.Name) == 0)
401         Вызывает ParseTokens(GMemoryLightChannels.ChannelList, false, OutTokens, false, OutOwnedTokens)
402         Завершает вызов без значения
405       Иначе
405         Если (GConfig && GConfig->GetString(TEXT("Trace.ChannelPresets"), Name, ConfigChannelPreset, GEngineIni))
409           Вызывает ParseTokens(*ConfigChannelPreset, false, OutTokens, true, OutOwnedTokens)
410           Завершает вызов без значения
413 Операция — bToOwnedStrings ? OutOwnedTokens.Emplace(Token) : OutTokens.Add(Token)
```

<a id="sym-1201879"></a>

## FTraceAuxiliaryImpl::ForEachChannel

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 419 · function

```
void FTraceAuxiliaryImpl::ForEachChannel(const TCHAR * ChannelList,bool bResolvePresets,T && Callable,Ts &&...Args)
```

AST · строки 419–437

```
421 Вызывает check(ChannelList)
422 Объявляет — TArray<FStringView> ExpandedChannels;
423 Объявляет — TArray<FString> ExpandedChannelStrings;
424 Вызывает ParseTokens(ChannelList, bResolvePresets, ExpandedChannels, false, ExpandedChannelStrings)
425 Перебор — for (const FStringView& Channel : ExpandedChannels)
427   Объявляет — TCHAR Name[80];
428   Объявляет — const size_t ChannelNameSize = Channel.TrimStartAndEnd().CopyString(Name, UE_ARRAY_COUNT(Name) - 1);
429   Записывает в Name[ChannelNameSize] значение '\0'
431   Вызывает Invoke(Callable, this, Name, std::forward<Ts>(Args)...)
433 Перебор — for (const FString& Channel : ExpandedChannelStrings)
435   Вызывает Invoke(Callable, this, *Channel, std::forward<Ts>(Args)...)
```

<a id="sym-1201880"></a>

## FTraceAuxiliaryImpl::EnableChannel

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 441 · function

```
bool FTraceAuxiliaryImpl::EnableChannel(ChannelType ChannelIdentifier,const FTraceAuxiliary::FLogCategoryAlias & LogCategory,FString * OutReason)
```

AST · строки 441–504

```
446 Объявляет — UE::Trace::FChannel* Channel = UE::Trace::FindChannel(ChannelIdentifier);
447 Если (!Channel)
449   Если (OutReason)
451     Объявляет — FString ChannelStr = LexToString(ChannelIdentifier);
452     Вызывает OutReason->Appendf(TEXT("Unknown channel %s"), *ChannelStr)
454   Возвращает false
460 Объявляет — TStringBuilder<64> ChannelName;
462 Объявляет — const ANSICHAR* ChannelNameA = nullptr;
463 Объявляет — const uint32 ChannelNameLen = Channel->GetName(&ChannelNameA);
464 Операция — ChannelName << FAnsiStringView(ChannelNameA, ChannelNameLen)
468 Если (bReadOnlyChannelsFrozen && Channel->IsReadOnly())
470   Если (!Channel->IsEnabled())
472     Вызывает UE_LOG_REF( LogCategory, Error, TEXT("Channel '%s' is read only. It is not allowed to manually enable this channel."), ChannelName.ToString() )
479   Возвращает Channel->IsEnabled()
482 Объявляет — const TCHAR* DenyReason = nullptr;
483 Объявляет — const bool bIsEnabled = Channel->Toggle(true, &DenyReason);
484 Если (DenyReason)
486   Если (OutReason)
488     Вызывает OutReason->Append(DenyReason)
490   Иначе
492     Вызывает UE_LOG_REF( LogCategory, Warning, TEXT("Cannot enable channel '%s': %s"), ChannelName.ToString(), DenyReason )
502 Вызывает UE_CLOGF(bIsEnabled, LogTrace, Verbose, "Enabled channel '%ls'.", ChannelName.ToString())
503 Возвращает bIsEnabled
```

<a id="sym-1201881"></a>

## FTraceAuxiliaryImpl::DisableChannel

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 508 · function

```
bool FTraceAuxiliaryImpl::DisableChannel(ChannelType ChannelIdentifier,const FTraceAuxiliary::FLogCategoryAlias & LogCategory,FString * OutReason)
```

AST · строки 508–566

```
512 Объявляет — UE::Trace::FChannel* Channel = UE::Trace::FindChannel(ChannelIdentifier);
513 Если (!Channel)
515   Если (OutReason)
517     Объявляет — FString ChannelStr = LexToString(ChannelIdentifier);
518     Вызывает OutReason->Appendf(TEXT("Unknown channel %s"), *ChannelStr)
520   Возвращает false
526 Объявляет — TStringBuilder<64> ChannelName;
528 Объявляет — const ANSICHAR* ChannelNameA = nullptr;
529 Объявляет — const uint32 ChannelNameLen = Channel->GetName(&ChannelNameA);
530 Операция — ChannelName << FAnsiStringView(ChannelNameA, ChannelNameLen)
534 Если (bReadOnlyChannelsFrozen && Channel->IsReadOnly())
536   Вызывает UE_LOG_REF( LogCategory, Error, TEXT("Channel '%s' is read only. It is not allowed to manually disable this channel."), ChannelName.ToString() )
542   Возвращает Channel->IsEnabled()
545 Объявляет — const TCHAR* DenyReason = nullptr;
546 Объявляет — const bool bIsEnabled = Channel->Toggle(false, &DenyReason);
547 Если (DenyReason)
549   Если (OutReason)
551     Вызывает OutReason->Append(DenyReason)
553   Иначе
555     Вызывает UE_LOG_REF( LogCategory, Warning, TEXT("Cannot disable channel '%s': %s"), ChannelName.ToString(), DenyReason )
564 Вызывает UE_CLOGF(!bIsEnabled, LogTrace, Verbose, "Disabled channel '%ls'.", ChannelName.ToString())
565 Возвращает bIsEnabled
```

<a id="sym-1201882"></a>

## FTraceAuxiliaryImpl::HashChannelName

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 569 · function

```
uint32 FTraceAuxiliaryImpl::HashChannelName(const TCHAR * Name)
```

AST · строки 569–578

```
571 Объявляет — uint32 Hash = 5381;
572 Цикл — for (const TCHAR* c = Name; *c; ++c)
574   Объявляет — uint32 LowerC = *c | 0x20;
575   Записывает в Hash значение ((Hash << 5) + Hash) + LowerC
577 Возвращает Hash
```

<a id="sym-1201883"></a>

## FTraceAuxiliaryImpl::Connect

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 581 · function

```
bool FTraceAuxiliaryImpl::Connect(FTraceAuxiliary::EConnectionType Type,const TCHAR * Parameter,const FTraceAuxiliary::FLogCategoryAlias & LogCategory,uint16 SendFlags)
```

AST · строки 581–647

```
583 Если (bHasPanicked)
585   Вызывает UE_LOG_REF(LogCategory, Warning, TEXT("Trace has panicked, cannot start new trace."))
586   Возвращает false
589 Если (UE::Trace::IsTracing())
591   Вызывает UE_LOG_REF(LogCategory, Warning, TEXT("Already tracing!"))
592   Возвращает true
595 Объявляет — bool bConnected = false;
596 Если (Type == FTraceAuxiliary::EConnectionType::Network)
598   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_SendToHost)
599   Записывает в bConnected значение SendToHost(Parameter, LogCategory, SendFlags)
600   Если (bConnected)
602     Вызывает UE_LOG_REF(LogCategory, Display, TEXT("Trace started (connected to trace server %s)."), *GetDest())
604   Иначе
606     Вызывает UE_LOG_REF(LogCategory, Error, TEXT("Trace failed to connect (trace host: %s)!"), Parameter ? Parameter : TEXT(""))
609 Иначе
609   Если (Type == FTraceAuxiliary::EConnectionType::File)
611     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_WriteToFile)
612     Записывает в bConnected значение WriteToFile(Parameter, LogCategory, SendFlags)
613     Если (bConnected)
615       Вызывает UE_LOG_REF(LogCategory, Display, TEXT("Trace started (writing to file \"%s\")."), *GetDest())
617     Иначе
619       Вызывает UE_LOG_REF(LogCategory, Error, TEXT("Trace failed to connect (file: \"%s\")!"), Parameter ? Parameter : TEXT(""))
622   Иначе
622     Если (Type == FTraceAuxiliary::EConnectionType::None)
624       Вызывает UE_LOG_REF(LogCategory, Log, TEXT("No trace connection. Tracing to in-memory cache."))
626     Иначе
628       Вызывает UE_LOG_REF(LogCategory, Error, TEXT("Unknown trace connection type (%u)!"), uint32(Type))
631 Если (bConnected)
633   Объявляет — FTraceAuxiliary::EConnectionType StartedType = FTraceAuxiliary::EConnectionType::None;
634   Объявляет — FString StartedDest;
637   Объявляет — FReadScopeLock _(CurrentTargetLock);
638   Записывает в StartedType значение CurrentTraceTarget.TraceType
639   Записывает в StartedDest значение CurrentTraceTarget.TraceDest
642   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_OnTraceStarted)
643   Вызывает FTraceAuxiliary::OnTraceStarted.Broadcast(StartedType, StartedDest)
646 Возвращает bConnected
```

<a id="sym-1201884"></a>

## FTraceAuxiliaryImpl::ConnectRelay

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 650 · function

```
bool FTraceAuxiliaryImpl::ConnectRelay(UPTRINT Handle,UE::Trace::IoWriteFunc WriteFunc,UE::Trace::IoCloseFunc CloseFunc,uint16 SendFlags)
```

AST · строки 650–687

```
652 Вызывает check(WriteFunc && CloseFunc)
653 Если (bHasPanicked)
655   Вызывает UE_LOGF(LogTrace, Warning, "Trace has panicked, cannot start new trace.")
656   Возвращает false
659 Если (UE::Trace::IsTracing())
661   Вызывает UE_LOGF(LogTrace, Warning, "Already tracing!")
662   Возвращает true
665 Объявляет — const bool bConnected = UE::Trace::RelayTo(Handle, WriteFunc, CloseFunc, SendFlags);
666 Если (bConnected)
668   Вызывает UE_LOGF(LogTrace, Display, "Trace started (connected to relay endpoint).")
670   Объявляет — FTraceAuxiliary::EConnectionType StartedType = FTraceAuxiliary::EConnectionType::Relay;
671   Объявляет — FString StartedDest = FString::Printf(TEXT("Relay endpoint (Handle: 0x%llx)"), Handle);
674   Объявляет — FWriteScopeLock _(CurrentTargetLock);
675   Записывает в CurrentTraceTarget.TraceType значение StartedType
676   Записывает в CurrentTraceTarget.TraceDest значение StartedDest
679   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_OnTraceStarted)
680   Вызывает FTraceAuxiliary::OnTraceStarted.Broadcast(StartedType, StartedDest)
682 Иначе
684   Вызывает UE_LOGF(LogTrace, Error, "Trace failed to connect relay endpoint!")
686 Возвращает bConnected
```

<a id="sym-1201885"></a>

## FTraceAuxiliaryImpl::InitSecure

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 693 · function

```
bool FTraceAuxiliaryImpl::InitSecure()
```

AST · строки 693–762

```
695 Если (!bSecureInit)
697   Объявляет — FString CAPath, PrivateKeyPath;
698   Объявляет — int32 SecurePortInt32 = 0;
699   Объявляет — bool bUsePreSharedKeys = false;
700   Если (GConfig)
702     Вызывает GConfig->GetString(TEXT("Trace"), TEXT("SecureCA"), CAPath, GEngineIni)
703     Вызывает GConfig->GetString(TEXT("Trace"), TEXT("SecureKey"), PrivateKeyPath, GEngineIni)
704     Вызывает GConfig->GetBool(TEXT("Trace"), TEXT("SecureUsePreSharedKeys"), bUsePreSharedKeys, GEngineIni)
705     Вызывает GConfig->GetInt(TEXT("Trace"), TEXT("SecurePort"), SecurePortInt32, GEngineIni)
708   Вызывает FParse::Value(FCommandLine::Get(), TEXT("-TraceSecureCA="), CAPath)
709   Вызывает FParse::Value(FCommandLine::Get(), TEXT("-TraceSecureKey="), PrivateKeyPath)
710   Вызывает FParse::Value(FCommandLine::Get(), TEXT("-TraceSecureHost="), SecureHost)
711   Вызывает FParse::Value(FCommandLine::Get(), TEXT("-TraceSecurePort="), SecurePortInt32)
712   Обновляет bUsePreSharedKeys операцией |= с FParse::Param(FCommandLine::Get(), TEXT("-TraceSecureUsePreSharedKeys"))
713   Объявляет — FAnsiString CAPathAnsi(CAPath);
714   Объявляет — FAnsiString PrivateKeyPathAnsi(PrivateKeyPath);
716   Вызывает UE_LOGF(LogTrace, Verbose, "Initializing secure trace.")
717   Объявляет — UE::Trace::FSecureTraceSettings Settings;
720   Если (SecureHost.IsEmpty())
722     Вызывает UE_LOGF(LogTrace, Display, "No secure host specified, public IP will be used.")
724   Если (SecurePortInt32 > 0 && SecurePortInt32 < UINT16_MAX)
726     Записывает в Settings.Port значение SecurePort = uint16(SecurePortInt32)
728   Иначе
730     Вызывает UE_LOGF(LogTrace, Display, "No secure port specified, system will assign port.")
731     Записывает в Settings.Port значение 0
735   Если (!CAPathAnsi.IsEmpty() && !PrivateKeyPathAnsi.IsEmpty())
738     Записывает в Settings.Mode значение UE::Trace::ESecureTraceMode::CertificateFile
739     Вызывает UE_LOGF(LogTrace, Verbose, "Using certificate '%s' and key '%s'", *CAPathAnsi, *PrivateKeyPathAnsi)
740     Записывает в Settings.CertificatePath значение *CAPathAnsi
741     Записывает в Settings.PrivateKeyPath значение *PrivateKeyPathAnsi
743   Иначе
743     Если (bUsePreSharedKeys)
745       Записывает в Settings.Mode значение UE::Trace::ESecureTraceMode::PreSharedKeys
746       Вызывает UE_LOGF(LogTrace, Verbose, "Secure trace mode: Using pre shared keys")
748     Иначе
750       Записывает в Settings.Mode значение UE::Trace::ESecureTraceMode::SelfSigned
751       Вызывает UE_LOGF(LogTrace, Verbose, "Secure trace mode: Using self signed certificate")
754   Если (!UE::Trace::SecureInitialize(Settings))
756     Вызывает UE_LOGF(LogTrace, Error, "Secure trace initialization failed.")
757     Возвращает false
759   Записывает в bSecureInit значение true
761 Возвращает true
```

<a id="sym-1201886"></a>

## FTraceAuxiliaryImpl::ConnectSecure

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 765 · function

```
bool FTraceAuxiliaryImpl::ConnectSecure(FTraceAuxiliary::FSecureOptions & InOptions,uint16 SendFlags)
```

AST · строки 765–806

```
767 Если (bHasPanicked)
769   Вызывает UE_LOGF(LogTrace, Warning, "Trace has panicked, cannot start new trace.")
770   Возвращает false
772 Объявляет — UE::Trace::FSecureTraceOptions SecureOptions;
773 Если (!InOptions.AuthorizationToken.IsEmpty())
778   Объявляет — FWriteScopeLock _(SecureAuthLock);
779   Если (!InitSecure())
781     Возвращает false
783   Записывает в SecureToken значение InOptions.AuthorizationToken
784   Записывает в SecureIdentity значение InOptions.Identity
785   Записывает в SecureOptions.AuthorizationTokenSize значение SecureToken.Num()
786   Записывает в SecureOptions.AuthorizationToken значение SecureToken.GetData()
787   Записывает в SecureOptions.Identity значение *SecureIdentity
789 Иначе
791   Записывает в SecureOptions.AuthorizationTokenSize значение 0u
792   Записывает в SecureOptions.AuthorizationToken значение nullptr
793   Записывает в SecureOptions.Identity значение nullptr
795 Записывает в SecureOptions.TimeoutMs значение uint32(InOptions.TimeoutSeconds * 1000)
797 Объявляет — const bool bSuccess = UE::Trace::SecureSendTo(SecureOptions, SendFlags);
798 Если (bSuccess)
800   Объявляет — FWriteScopeLock _(CurrentTargetLock);
801   Записывает в CurrentTraceTarget.TraceType значение FTraceAuxiliary::EConnectionType::SecureNetwork
802   Записывает в CurrentTraceTarget.TraceDest значение TEXT("Secure network trace")
805 Возвращает bSuccess
```

<a id="sym-1201887"></a>

## FTraceAuxiliaryImpl::GetSecureHost

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 809 · function

```
FString FTraceAuxiliaryImpl::GetSecureHost() const
```

AST · строки 809–813

```
811 Объявляет — FWriteScopeLock _(SecureAuthLock);
812 Возвращает SecureHost
```

<a id="sym-1201888"></a>

## FTraceAuxiliaryImpl::GetSecurePort

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 816 · function

```
uint16 FTraceAuxiliaryImpl::GetSecurePort() const
```

AST · строки 816–820

```
818 Объявляет — FWriteScopeLock _(SecureAuthLock);
819 Возвращает SecurePort
```

<a id="sym-1201889"></a>

## FTraceAuxiliaryImpl::Stop

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 825 · function

```
bool FTraceAuxiliaryImpl::Stop(const FTraceAuxiliary::FLogCategoryAlias & LogCategory)
```

AST · строки 825–860

```
827 Если (bHasPanicked)
829   Вызывает UE_LOG_REF(LogCategory, Warning, TEXT("Trace has panicked, cannot stop trace."))
830   Возвращает false
832 Если (IsParentProcessAndPreFork())
834   Возвращает false
837 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_Stop)
839 Если (!UE::Trace::Stop())
841   Возвращает false
844 Объявляет — FString StoppedDest;
845 Объявляет — FTraceAuxiliary::EConnectionType StoppedType = FTraceAuxiliary::EConnectionType::None;
846 Вызывает PausedPreset.Empty()
849 Объявляет — FWriteScopeLock _(CurrentTargetLock);
850 Записывает в StoppedType значение CurrentTraceTarget.TraceType
851 Записывает в CurrentTraceTarget.TraceType значение FTraceAuxiliary::EConnectionType::None
852 Записывает в StoppedDest значение CurrentTraceTarget.TraceDest
853 Вызывает CurrentTraceTarget.TraceDest.Reset()
856 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_OnTraceStopped)
857 Вызывает FTraceAuxiliary::OnTraceStopped.Broadcast(StoppedType, StoppedDest)
859 Возвращает true
```

<a id="sym-1201890"></a>

## FTraceAuxiliaryImpl::OnClosed

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 863 · function

```
void FTraceAuxiliaryImpl::OnClosed()
```

AST · строки 863–877

```
867 Объявляет — FWriteScopeLock _(CurrentTargetLock);
868 Записывает в CurrentTraceTarget.TraceType значение FTraceAuxiliary::EConnectionType::None
869 Вызывает CurrentTraceTarget.TraceDest.Reset()
871 Ветка препроцессора — #if UE_TRACE_ALLOW_SECURE_TRACING
873   Объявляет — FWriteScopeLock _(SecureAuthLock);
874   Вызывает SecureToken.Reset(0)
```

<a id="sym-1201891"></a>

## FTraceAuxiliaryImpl::FreezeReadOnlyChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 880 · function

```
void FTraceAuxiliaryImpl::FreezeReadOnlyChannels()
```

Выполняет присваивание bReadOnlyChannelsFrozen из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 880–883

```
882 Записывает в bReadOnlyChannelsFrozen значение true
```

<a id="sym-1201892"></a>

## FTraceAuxiliaryImpl::ResumeChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 886 · function

```
void FTraceAuxiliaryImpl::ResumeChannels()
```

AST · строки 886–892

```
889 Вызывает ForEachChannel(*PausedPreset, false, &FTraceAuxiliaryImpl::EnableChannel<const TCHAR*>, LogTrace, nullptr)
891 Вызывает PausedPreset.Empty()
```

<a id="sym-1201893"></a>

## FTraceAuxiliaryImpl::PauseChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 895 · function

```
void FTraceAuxiliaryImpl::PauseChannels()
```

AST · строки 895–906

```
897 Объявляет — TStringBuilder<128> EnabledChannels;
898 Вызывает GetActiveChannelsString(EnabledChannels)
902 Записывает в PausedPreset значение EnabledChannels.ToString()
905 Вызывает ForEachChannel(*PausedPreset, true, &FTraceAuxiliaryImpl::DisableChannel<const TCHAR*>, LogTrace, nullptr)
```

<a id="sym-1201894"></a>

## FTraceAuxiliaryImpl::IsPaused

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 909 · function

```
bool FTraceAuxiliaryImpl::IsPaused()
```

AST · строки 909–912

```
911 Возвращает !PausedPreset.IsEmpty()
```

<a id="sym-1201895"></a>

## FTraceAuxiliaryImpl::EnableCommandlineChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 915 · function

```
void FTraceAuxiliaryImpl::EnableCommandlineChannels()
```

AST · строки 915–931

```
917 Ветка препроцессора — #if UE_TRACEAUX_CMD_ARGS
918   Если (IsParentProcessAndPreFork())
920     Завершает вызов без значения
923   Перебор — for (auto& ChannelPair : CommandlineChannels)
925     Если (!ChannelPair.Value.bActive)
927       Записывает в ChannelPair.Value.bActive значение EnableChannel(*ChannelPair.Value.Name, LogTrace)
```

<a id="sym-1201896"></a>

## FTraceAuxiliaryImpl::EnableCommandlineChannelsPostInitialize

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 934 · function

```
void FTraceAuxiliaryImpl::EnableCommandlineChannelsPostInitialize()
```

AST · строки 934–943

```
936 Ветка препроцессора — #if UE_TRACEAUX_CMD_ARGS
937   Перебор — for (auto& ChannelPair : CommandlineChannels)
940     Записывает в ChannelPair.Value.bActive значение EnableChannel(*ChannelPair.Value.Name, LogTrace)
```

<a id="sym-1201897"></a>

## FTraceAuxiliaryImpl::HasCommandlineChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 946 · function

```
bool FTraceAuxiliaryImpl::HasCommandlineChannels() const
```

AST · строки 946–953

```
948 Ветка препроцессора — #if UE_TRACEAUX_CMD_ARGS
949   Возвращает !CommandlineChannels.IsEmpty()
950   Ветка препроцессора — #else
951     Возвращает false
```

<a id="sym-1201898"></a>

## FTraceAuxiliaryImpl::SetTruncateFile

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 956 · function

```
void FTraceAuxiliaryImpl::SetTruncateFile(bool bNewTruncateFileState)
```

Выполняет присваивание bTruncateFile из bNewTruncateFileState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 956–959

```
958 Записывает в bTruncateFile значение bNewTruncateFileState
```

<a id="sym-1201899"></a>

## FTraceAuxiliaryImpl::SendToHost

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 962 · function

```
bool FTraceAuxiliaryImpl::SendToHost(const TCHAR * InHost,const FTraceAuxiliary::FLogCategoryAlias & LogCategory,uint16 SendFlags)
```

AST · строки 962–987

```
964 Объявляет — FStringView HostView(InHost);
966 Объявляет — uint32 Port = 0;
967 Объявляет — int32 Separator = INDEX_NONE;
968 Если (HostView.FindChar(TEXT(':'), Separator))
970   Вызывает LexFromString(Port, HostView.RightChop(Separator + 1).GetData())
971   Вызывает HostView.LeftInline(Separator)
974 Объявляет — FString Host(HostView);
975 Если (!UE::Trace::SendTo(*Host, Port, SendFlags))
977   Вызывает UE_LOG_REF(LogCategory, Warning, TEXT("Unable to trace to host '%s'"), InHost)
978   Возвращает false
982 Объявляет — FWriteScopeLock _(CurrentTargetLock);
983 Записывает в CurrentTraceTarget.TraceType значение FTraceAuxiliary::EConnectionType::Network
984 Записывает в CurrentTraceTarget.TraceDest значение MoveTemp(InHost)
986 Возвращает true
```

<a id="sym-1201900"></a>

## FTraceAuxiliaryImpl::FinalizeFilePath

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 990 · function

```
bool FTraceAuxiliaryImpl::FinalizeFilePath(const TCHAR * InPath,FString & OutPath,const FTraceAuxiliary::FLogCategoryAlias & LogCategory)
```

AST с фрагментами · строки 990–1072

```
992 Объявляет — const FStringView Path(InPath);
995 Объявляет — auto GetDefaultName = [] { const FDateTime Now = FDateTime::Now(); #if PLATFORM_LINUX return Now.ToString(TEXT("%Y%m%d_%H%M%S_")).Appendf(TEXT("%06" INT64_X_FMT "_%06d.utrace"), (Now.GetTicks() % 10000000LL), FPlatformProcess::GetCurrentProcessId()); #else return Now.ToString(TEXT("%Y%m%d_%H%M%S_")).Appendf(TEXT("%06" INT64_X_FMT ".utrace"), (Now.GetTicks() % 10000000LL)); #endif };
1005 Если (Path.IsEmpty())
1007   Объявляет — const FString Name = GetDefaultName();
1008   Возвращает FinalizeFilePath(*Name, OutPath, LogCategory)
1011 Объявляет — FString WritePath;
1013 Если (FPathViews::IsRelativePath(Path))
1015   Записывает в WritePath значение FPaths::Combine(FPaths::ProfilingDir(), InPath)
1017 Ветка препроцессора — #if PLATFORM_WINDOWS
1019   Объявляет — else if (FPathViews::IsSeparator(Path[0]) && !(Path.Len() > 1 && FPathViews::IsSeparator(Path[1])))
1021   Записывает в WritePath значение FPaths::Combine(FPaths::ProfilingDir(), InPath)
1024 Операция — else { WritePath = InPath
```

<a id="sym-1201901"></a>

## FTraceAuxiliaryImpl::FinalizeFilePath::__anonc29a8b770202

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 996 · function

```
FTraceAuxiliaryImpl::FinalizeFilePath::__anonc29a8b770202
```

Лямбда AST с фрагментами · строки 996–1003

```
995 Захват лямбды — []
997 Объявляет — const FDateTime Now = FDateTime::Now();
998 Ветка препроцессора — #if PLATFORM_LINUX
999   Возвращает Now.ToString(TEXT("%Y%m%d_%H%M%S_")).Appendf(TEXT("%06" INT64_X_FMT "_%06d.utrace"), (Now.GetTicks() % 10000000LL), FPlatformProcess::GetCurrentProcessId())
1000   Ветка препроцессора — #else
1001     Возвращает Now.ToString(TEXT("%Y%m%d_%H%M%S_")).Appendf(TEXT("%06" INT64_X_FMT ".utrace"), (Now.GetTicks() % 10000000LL))
```

<a id="sym-1201902"></a>

## FTraceAuxiliaryImpl::FrameBasedUpdate

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1075 · function

```
void FTraceAuxiliaryImpl::FrameBasedUpdate()
```

AST · строки 1075–1097

```
1077 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_Trace_Update)
1079 Ветка препроцессора — #if TRACE_PRIVATE_ALLOW_TCP_CONTROL || TRACE_PRIVATE_FULL_ENABLED
1080   Вызывает UE::Trace::Update()
1081   Ветка препроцессора — #else
1082     Если (UE::Trace::IsTracing())
1084       Вызывает UE::Trace::Update()
1085       Завершает вызов без значения
1088     Объявляет — static uint8 FrameCounter = 0;
1089     Объявляет — static constexpr uint8 DrainFrameInterval = 10;
1091     Если (++FrameCounter >= DrainFrameInterval)
1093       Вызывает UE::Trace::Update()
1094       Записывает в FrameCounter значение 0
```

<a id="sym-1201903"></a>

## FTraceAuxiliaryImpl::UpdateStats

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1100 · function

```
void FTraceAuxiliaryImpl::UpdateStats()
```

AST · строки 1100–1108

```
1102 Ветка препроцессора — #if UE_TRACE_STATISTICS_ENABLED
1103   Объявляет — UE::Trace::FStatistics Stats;
1104   Вызывает UE::Trace::GetStatistics(Stats)
1105   Вызывает EmitStats(Stats)
1106   Вызывает EmitDiagnostics(Stats)
```

<a id="sym-1201904"></a>

## FTraceAuxiliaryImpl::EmitStats

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1111 · function

```
void FTraceAuxiliaryImpl::EmitStats(const UE::Trace::FStatistics & Stats)
```

AST · строки 1111–1140

```
1113 Ветка препроцессора — #if UE_TRACEAUX_EMIT_LLM_STATS && ENABLE_LOW_LEVEL_MEM_TRACKER
1114   Если (FLowLevelMemTracker::Get().IsEnabled())
1116     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_Stats_LLM)
1117     Вызывает FLowLevelMemTracker::Get().SetTagAmountForTracker(ELLMTracker::Default, LLM_TAG_NAME(TraceLog), ELLMTagSet::None, Stats.MemoryUsed, true)
1118     Вызывает FLowLevelMemTracker::Get().SetTagAmountForTracker(ELLMTracker::Default, LLM_TAG_NAME(TraceLog_BlockPool), ELLMTagSet::None, Stats.BlockPoolAllocated, true)
1119     Вызывает FLowLevelMemTracker::Get().SetTagAmountForTracker(ELLMTracker::Default, LLM_TAG_NAME(TraceLog_FixedBuffers), ELLMTagSet::None, Stats.FixedBufferAllocated, true)
1120     Вызывает FLowLevelMemTracker::Get().SetTagAmountForTracker(ELLMTracker::Default, LLM_TAG_NAME(TraceLog_SharedBuffers), ELLMTagSet::None, Stats.SharedBufferAllocated, true)
1121     Вызывает FLowLevelMemTracker::Get().SetTagAmountForTracker(ELLMTracker::Default, LLM_TAG_NAME(TraceLog_Cache), ELLMTagSet::None, Stats.CacheAllocated, true)
1125 Ветка препроцессора — #if UE_TRACEAUX_EMIT_CSV_STATS
1127   Объявляет — static bool bDoCsvStats = false;
1128   Если (IsConnected() || bDoCsvStats)
1130     Записывает в bDoCsvStats значение true
1132     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_Stats_CSV)
1133     Вызывает CSV_CUSTOM_STAT(Trace, MemoryUsedMb, double(Stats.MemoryUsed) / 1024.0 / 1024.0, ECsvCustomStatOp::Set)
1134     Вызывает CSV_CUSTOM_STAT(Trace, BlockPoolMb, double(Stats.BlockPoolAllocated) / 1024.0 / 1024.0, ECsvCustomStatOp::Set)
1135     Вызывает CSV_CUSTOM_STAT(Trace, FixedBuffersMb, double(Stats.FixedBufferAllocated) / 1024.0 / 1024.0, ECsvCustomStatOp::Set)
1136     Вызывает CSV_CUSTOM_STAT(Trace, SharedBuffersMb, double(Stats.SharedBufferAllocated) / 1024.0 / 1024.0, ECsvCustomStatOp::Set)
1137     Вызывает CSV_CUSTOM_STAT(Trace, CacheMb, double(Stats.CacheAllocated) / 1024.0 / 1024.0, ECsvCustomStatOp::Set)
```

<a id="sym-1201905"></a>

## FTraceAuxiliaryImpl::EmitDiagnostics

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1143 · function

```
void FTraceAuxiliaryImpl::EmitDiagnostics(const UE::Trace::FStatistics & Stats)
```

AST · строки 1143–1205

```
1145 Объявляет — static double LastUpdate = FPlatformTime::Seconds();
1146 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
1147 Объявляет — static uint64 LastSent = Stats.BytesSent;
1148 Объявляет — static uint64 LastTraced = Stats.BytesTraced;
1149 Объявляет — static uint64 LastEmitted = Stats.BytesEmitted;
1150 Объявляет — const double Delta = FMath::Clamp(CurrentTime - LastUpdate, UE_DOUBLE_SMALL_NUMBER, UE_DOUBLE_BIG_NUMBER);
1151 Объявляет — const double TracedPerSecond = double(Stats.BytesTraced - LastTraced) / Delta;
1152 Объявляет — const double SentPerSecond = double(Stats.BytesSent - LastSent) / Delta;
1153 Объявляет — const double EmittedPerSecond = double(Stats.BytesEmitted - LastEmitted) / Delta;
1155 Записывает в LastSent значение Stats.BytesSent
1156 Записывает в LastTraced значение Stats.BytesTraced
1157 Записывает в LastEmitted значение Stats.BytesEmitted
1158 Записывает в LastUpdate значение CurrentTime
1162 Объявляет — static uint32 Sticky = 0;
1163 Объявляет — constexpr uint32 Stickyness = 50;
1164 Объявляет — constexpr float BlockPoolUtilizationWarning = 0.8f;
1165 Объявляет — constexpr float BlockPoolGrowthWarning = 0.8f;
1166 Объявляет — const float BlockPoolFreeFraction = Stats.BlockPoolAllocatedBlocks ? float(Stats.BlockPoolFreeBlocks)/float(Stats.BlockPoolAllocatedBlocks) : 1.0f;
1167 Объявляет — const float BlockPoolUtilization = 1.0f - BlockPoolFreeFraction;
1168 Объявляет — const float BlockPoolGrowth = GInitializeDesc.BlockPoolMaxSize ? float(Stats.BlockPoolAllocated) / float(GInitializeDesc.BlockPoolMaxSize) : 0.0f;
1170 Если (BlockPoolGrowth > BlockPoolGrowthWarning && BlockPoolUtilization > BlockPoolUtilizationWarning)
1172   Записывает в Sticky значение Stickyness
1175 Если (Sticky)
1177   Объявляет — TStringBuilder<128> Diagnostic;
1178   Вызывает Diagnostic.Appendf(TEXT("Trace: Block pool %.2f %% full (Size: %.2f MiB, Max: %.2f MiB), Sending: %.2f MiB/s Emitting: %.2f Mib/s"), 100.0f * BlockPoolUtilization, float(Stats.BlockPoolAllocated) / (1024*1024), float(GInitializeDesc.BlockPoolMaxSize) / (1024*1024), SentPerSecond / (1024 * 1024), EmittedPerSecond / (1024 * 1024) )
1185   Записывает в Sticky значение FMath::Clamp(Sticky - 1, 0u, Stickyness)
1188   Объявляет — FWriteScopeLock _(DiagnosticsLock);
1189   Записывает в DiagnosticMessage значение Diagnostic.ToString()
1192   Если (!OnGetOnScreenMessageHandle.IsValid())
1194     Записывает в OnGetOnScreenMessageHandle значение FCoreDelegates::OnGetOnScreenMessages.AddRaw(this, &FTraceAuxiliaryImpl::OnGetOnScreenMessages)
1197 Иначе
1199   Если (!DiagnosticMessage.IsEmpty())
1201     Объявляет — FWriteScopeLock _(DiagnosticsLock);
1202     Вызывает DiagnosticMessage.Empty()
```

<a id="sym-1201906"></a>

## FTraceAuxiliaryImpl::OnGetOnScreenMessages

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1208 · function

```
void FTraceAuxiliaryImpl::OnGetOnScreenMessages(FCoreDelegates::FSeverityMessageMap & OutMessages)
```

AST · строки 1208–1217

```
1210 Объявляет — FReadScopeLock _(DiagnosticsLock);
1211 Если (DiagnosticMessage.IsEmpty())
1213   Завершает вызов без значения
1216 Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(DiagnosticMessage))
```

<a id="sym-1201907"></a>

## FTraceAuxiliaryImpl::WriteToFile

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1220 · function

```
bool FTraceAuxiliaryImpl::WriteToFile(const TCHAR * Path,const FTraceAuxiliary::FLogCategoryAlias & LogCategory,uint16 SendFlags)
```

AST · строки 1220–1247

```
1222 Объявляет — FString NativePath;
1223 Если (!FinalizeFilePath(Path, NativePath, LogCategory))
1225   Возвращает false
1228 Если (!UE::Trace::WriteTo(*NativePath, SendFlags))
1230   Если (FPathViews::Equals(NativePath, FStringView(Path)))
1232     Вызывает UE_LOG_REF(LogCategory, Warning, TEXT("Unable to trace to file '%s'"), *NativePath)
1234   Иначе
1236     Вызывает UE_LOG_REF(LogCategory, Warning, TEXT("Unable to trace to file '%s' (transformed from '%s')"), *NativePath, Path ? Path : TEXT("null"))
1238   Возвращает false
1242 Объявляет — FWriteScopeLock _(CurrentTargetLock);
1243 Записывает в CurrentTraceTarget.TraceType значение FTraceAuxiliary::EConnectionType::File
1244 Записывает в CurrentTraceTarget.TraceDest значение MoveTemp(NativePath)
1246 Возвращает true
```

<a id="sym-1201908"></a>

## FTraceAuxiliaryImpl::WriteSnapshot

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1250 · function

```
bool FTraceAuxiliaryImpl::WriteSnapshot(const TCHAR * InFilePath,const FTraceAuxiliary::FLogCategoryAlias & LogCategory,uint32 MaxTailSize)
```

AST · строки 1250–1276

```
1252 Объявляет — double StartTime = FPlatformTime::Seconds();
1254 Объявляет — FString NativePath;
1255 Если (!FinalizeFilePath(InFilePath, NativePath, LogCategory))
1257   Возвращает false
1260 Вызывает UE_LOG_REF(LogCategory, Log, TEXT("Writing trace snapshot to '%s'..."), *NativePath)
1262 Объявляет — const bool bResult = UE::Trace::WriteSnapshotTo(*NativePath, MaxTailSize);
1264 Если (bResult)
1266   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_OnSnapshotSaved)
1267   Вызывает FTraceAuxiliary::OnSnapshotSaved.Broadcast(FTraceAuxiliary::EConnectionType::File, NativePath)
1268   Вызывает UE_LOG_REF(LogCategory, Display, TEXT("Trace snapshot generated in %.3f seconds to \"%s\"."), FPlatformTime::Seconds() - StartTime, *NativePath)
1270 Иначе
1272   Вызывает UE_LOG_REF(LogCategory, Error, TEXT("Failed to trace snapshot to \"%s\"."), *NativePath)
1275 Возвращает bResult
```

<a id="sym-1201909"></a>

## FTraceAuxiliaryImpl::SendSnapshot

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1279 · function

```
bool FTraceAuxiliaryImpl::SendSnapshot(const TCHAR * InHost,uint32 InPort,const FTraceAuxiliary::FLogCategoryAlias & LogCategory,uint32 MaxTailSize)
```

AST · строки 1279–1305

```
1281 Объявляет — double StartTime = FPlatformTime::Seconds();
1284 Если (!InHost)
1286   Записывает в InHost значение TEXT("localhost")
1289 Вызывает UE_LOG_REF(LogCategory, Log, TEXT("Sending trace snapshot to '%s'..."), InHost)
1291 Объявляет — const bool bResult = UE::Trace::SendSnapshotTo(InHost, InPort, MaxTailSize);
1293 Если (bResult)
1295   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_OnSnapshotSaved)
1296   Вызывает FTraceAuxiliary::OnSnapshotSaved.Broadcast(FTraceAuxiliary::EConnectionType::Network, InHost)
1297   Вызывает UE_LOG_REF(LogCategory, Display, TEXT("Trace snapshot generated in %.3f seconds to \"%s\"."), FPlatformTime::Seconds() - StartTime, InHost)
1299 Иначе
1301   Вызывает UE_LOG_REF(LogCategory, Error, TEXT("Failed to trace snapshot to \"%s\"."), InHost)
1304 Возвращает bResult
```

<a id="sym-1201910"></a>

## FTraceAuxiliaryImpl::GetDest

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1308 · function

```
FString FTraceAuxiliaryImpl::GetDest() const
```

AST · строки 1308–1312

```
1310 Объявляет — FReadScopeLock _(CurrentTargetLock);
1311 Возвращает CurrentTraceTarget.TraceDest
```

<a id="sym-1201911"></a>

## FTraceAuxiliaryImpl::IsConnected

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1315 · function

```
bool FTraceAuxiliaryImpl::IsConnected() const
```

Возвращает результат UE::Trace::IsTracing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1315–1318

```
1317 Возвращает UE::Trace::IsTracing()
```

<a id="sym-1201912"></a>

## FTraceAuxiliaryImpl::IsConnected

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1321 · function

```
bool FTraceAuxiliaryImpl::IsConnected(FGuid & OutSessionGuid,FGuid & OutTraceGuid)
```

AST · строки 1321–1332

```
1323 Объявляет — uint32 SessionGuid[4];
1324 Объявляет — uint32 TraceGuid[4];
1325 Если (UE::Trace::IsTracingTo(SessionGuid, TraceGuid))
1327   Записывает в OutSessionGuid значение *(FGuid*)SessionGuid
1328   Записывает в OutTraceGuid значение *(FGuid*)TraceGuid
1329   Возвращает true
1331 Возвращает false
```

<a id="sym-1201913"></a>

## FTraceAuxiliaryImpl::GetConnectionType

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1335 · function

```
FTraceAuxiliary::EConnectionType FTraceAuxiliaryImpl::GetConnectionType() const
```

AST · строки 1335–1339

```
1337 Объявляет — FReadScopeLock _(CurrentTargetLock);
1338 Возвращает CurrentTraceTarget.TraceType
```

<a id="sym-1201914"></a>

## FTraceAuxiliaryImpl::GetActiveChannelsString

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1342 · function

```
void FTraceAuxiliaryImpl::GetActiveChannelsString(FStringBuilderBase & String) const
```

AST · строки 1342–1353

```
1344 Вызывает UE::Trace::EnumerateChannels([](const ANSICHAR* Name, bool bEnabled, void* User) { FStringBuilderBase& EnabledChannelsStr = *static_cast<FStringBuilderBase*>(User); if (bEnabled) { FAnsiStringView NameView = FAnsiStringView(Name).LeftChop(7); // Remove "Channel" suffix EnabledChannelsStr << NameView << TEXT(","); } }, &String)
```

<a id="sym-1201915"></a>

## FTraceAuxiliaryImpl::GetActiveChannelsString::__anonc29a8b770302

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1345 · function

```
FTraceAuxiliaryImpl::GetActiveChannelsString::__anonc29a8b770302(const ANSICHAR* Name, bool bEnabled, void* User)
```

Лямбда AST · строки 1345–1352

```
1344 Захват лямбды — []
1346 Объявляет — FStringBuilderBase& EnabledChannelsStr = *static_cast<FStringBuilderBase*>(User);
1347 Если (bEnabled)
1349   Объявляет — FAnsiStringView NameView = FAnsiStringView(Name).LeftChop(7);
1350   Операция — EnabledChannelsStr << NameView << TEXT(",")
```

<a id="sym-1201916"></a>

## FTraceAuxiliaryImpl::StartWorkerThread

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1356 · function

```
void FTraceAuxiliaryImpl::StartWorkerThread()
```

AST · строки 1356–1368

```
1358 Объявляет — const bool bIsForkSafe = !FForkProcessHelper::IsForkedChildProcess() || FForkProcessHelper::IsForkedMultithreadInstance();
1359 Объявляет — const bool bShouldStart = GWorkerThreadConfig == EWorkerThreadConfig::OnDemand && bIsForkSafe;
1360 Если (!bWorkerThreadStarted && bShouldStart)
1362   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_StartWorkerThread)
1364   Вызывает FCoreDelegates::OnEndFrame.Remove(EndFrameUpdateHandle)
1365   Вызывает UE::Trace::StartWorkerThread()
1366   Записывает в bWorkerThreadStarted значение true
```

<a id="sym-1201917"></a>

## FTraceAuxiliaryImpl::StartEndFrameUpdate

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1371 · function

```
void FTraceAuxiliaryImpl::StartEndFrameUpdate()
```

AST · строки 1371–1374

```
1373 Записывает в EndFrameUpdateHandle значение FCoreDelegates::OnEndFrame.AddStatic(&FTraceAuxiliaryImpl::FrameBasedUpdate)
```

<a id="sym-1201918"></a>

## TraceAuxiliaryOnTraceUpdateCallback

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1377 · function

```
void TraceAuxiliaryOnTraceUpdateCallback()
```

AST · строки 1377–1393

```
1382 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
1383   Если (!FLowLevelMemTracker::Get().IsConfigured())
1387     Завершает вызов без значения
1391 Вызывает GTraceAuxiliary.UpdateStats()
```

<a id="sym-1201919"></a>

## TraceAuxiliaryOnEndFrameCallback

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1396 · function

```
void TraceAuxiliaryOnEndFrameCallback()
```

AST · строки 1396–1405

```
1399 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_OnEndFrame_Stats)
1402 Вызывает UE::Trace::SetUpdateCallback(nullptr)
1404 Вызывает GTraceAuxiliary.UpdateStats()
```

<a id="sym-1201920"></a>

## FTraceAuxiliaryImpl::RegisterEndFrameCallbacks

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1408 · function

```
void FTraceAuxiliaryImpl::RegisterEndFrameCallbacks()
```

AST · строки 1408–1412

```
1411 Записывает в GEndFrameDelegateHandle значение FCoreDelegates::OnEndFrame.AddStatic(TraceAuxiliaryOnEndFrameCallback)
```

<a id="sym-1201921"></a>

## TraceAuxiliaryOnConnectionCallback

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1415 · function

```
void TraceAuxiliaryOnConnectionCallback()
```

AST · строки 1415–1420

```
1417 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_OnConnection)
1418 Вызывает GTraceAuxiliary.StartWorkerThread()
1419 Вызывает FTraceAuxiliary::OnConnection.Broadcast()
```

<a id="sym-1201922"></a>

## TraceAuxiliaryOnCloseCallback

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1423 · function

```
void TraceAuxiliaryOnCloseCallback()
```

AST · строки 1423–1428

```
1425 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_OnClosed)
1426 Вызывает GTraceAuxiliary.OnClosed()
1427 Вызывает FTraceAuxiliary::OnClosed.Broadcast()
```

<a id="sym-1201923"></a>

## TraceAuxiliaryOnMessageCallback

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1431 · function

```
void TraceAuxiliaryOnMessageCallback(const UE::Trace::FMessageEvent & Message)
```

AST · строки 1431–1480

```
1433 Операция — #define LOG_WITH_VERBOSITY(Verbosity, Text) \ UE_LOGF(LogTrace, Verbosity, "%ls", Text)
1436 Объявляет — TStringBuilder<128> LogStr;
1437 Если (Message.Description)
1439   Операция — LogStr << Message.Description
1441 Объявляет — const TCHAR* Msg = LogStr.ToString();
1443 Выбор ветви — switch (Message.Type)
1445   Ветка UE::Trace::EMessageType::VeryVerbose
1446     Вызывает LOG_WITH_VERBOSITY(VeryVerbose, Msg)
1447     Выходит из ближайшего цикла или switch — break;
1448   Ветка UE::Trace::EMessageType::Verbose
1449     Вызывает LOG_WITH_VERBOSITY(Verbose, Msg)
1450     Выходит из ближайшего цикла или switch — break;
1451   Ветка UE::Trace::EMessageType::Log
1452     Вызывает LOG_WITH_VERBOSITY(Log, Msg)
1453     Выходит из ближайшего цикла или switch — break;
1454   Ветка UE::Trace::EMessageType::Display
1455     Вызывает LOG_WITH_VERBOSITY(Display, Msg)
1456     Выходит из ближайшего цикла или switch — break;
1457   Ветка UE::Trace::EMessageType::PanicError
1458     Вызывает LOG_WITH_VERBOSITY(Warning, Msg)
1459     Вызывает GTraceAuxiliary.SetHasPanicked()
1460     Выходит из ближайшего цикла или switch — break;
1461   Ветка default
1463     Если (Message.Type > UE::Trace::EMessageType::FatalStart)
1465       Вызывает LOG_WITH_VERBOSITY(Fatal, Msg)
1467     Иначе
1467       Если (Message.Type > UE::Trace::EMessageType::ErrorStart)
1469         Вызывает LOG_WITH_VERBOSITY(Error, Msg)
1471       Иначе
1471         Если (Message.Type > UE::Trace::EMessageType::WarningStart)
1473           Вызывает LOG_WITH_VERBOSITY(Warning, Msg)
1476     Выходит из ближайшего цикла или switch — break;
1479 Операция — #undef LOG_WITH_VERBOSITY
```

<a id="sym-1201924"></a>

## TraceAuxiliaryOnScopeBeginCallback

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1483 · function

```
void TraceAuxiliaryOnScopeBeginCallback(const ANSICHAR * ScopeName)
```

AST · строки 1483–1488

```
1485 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
1486   Вызывает FCpuProfilerTrace::OutputBeginDynamicEvent(ScopeName)
```

<a id="sym-1201925"></a>

## TraceAuxiliaryOnScopeEndCallback

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1491 · function

```
void TraceAuxiliaryOnScopeEndCallback()
```

AST · строки 1491–1496

```
1493 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
1494   Вызывает FCpuProfilerTrace::OutputEndEvent()
```

<a id="sym-1201926"></a>

## TraceAuxiliarySetupInitFromConfig

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1499 · function

```
void TraceAuxiliarySetupInitFromConfig(UE::Trace::FInitializeDesc & OutDesc)
```

AST · строки 1499–1523

```
1501 Если (!GConfig)
1503   Завершает вызов без значения
1509 Объявляет — int32 SleepTimeConfig = 0;
1510 Если (GConfig->GetInt(GTraceConfigSection, TEXT("SleepTimeInMS"), SleepTimeConfig, GEngineIni))
1512   Если (SleepTimeConfig > 0)
1514     Записывает в OutDesc.ThreadSleepTimeInMS значение SleepTimeConfig
1518 Объявляет — int32 TailSizeBytesConfig = 0;
1519 Если (GConfig->GetInt(GTraceConfigSection, TEXT("TailSizeBytes"), TailSizeBytesConfig, GEngineIni))
1521   Записывает в OutDesc.TailSizeBytes значение TailSizeBytesConfig
```

<a id="sym-1201927"></a>

## TraceAuxiliaryConnectEpilogue

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1526 · function

```
void TraceAuxiliaryConnectEpilogue()
```

AST · строки 1526–1533

```
1529 Объявляет — TStringBuilder<128> Channels;
1530 Вызывает GTraceAuxiliary.GetActiveChannelsString(Channels)
1532 Вызывает UE_LOGF(LogConsoleResponse, Display, "Enabled channels: %ls", Channels.ToString())
```

<a id="sym-1201928"></a>

## TraceAuxiliarySend

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1536 · function

```
void TraceAuxiliarySend(const TArray<FString> & Args)
```

AST · строки 1536–1550

```
1538 Если (Args.Num() < 1)
1540   Вызывает UE_LOGF(LogConsoleResponse, Warning, "No host name given. Usage: Trace.Send <Host> [ChannelSet]")
1541   Завершает вызов без значения
1544 Объявляет — const TCHAR* Target = *Args[0];
1545 Объявляет — const TCHAR* Channels = Args.Num() > 1 ? *Args[1] : nullptr;
1546 Если (FTraceAuxiliary::Start(FTraceAuxiliary::EConnectionType::Network, Target, Channels, nullptr, LogConsoleResponse))
1548   Вызывает TraceAuxiliaryConnectEpilogue()
```

<a id="sym-1201929"></a>

## TraceAuxiliaryFile

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1553 · function

```
void TraceAuxiliaryFile(const TArray<FString> & Args)
```

AST · строки 1553–1588

```
1555 Объявляет — const TCHAR* Filepath = nullptr;
1556 Объявляет — const TCHAR* Channels = nullptr;
1558 Если (Args.Num() == 2)
1560   Записывает в Filepath значение *Args[0]
1561   Записывает в Channels значение *Args[1]
1563 Иначе
1563   Если (Args.Num() == 1)
1566     Если (FCString::Strchr(*Args[0], TEXT('/')) || FCString::Strchr(*Args[0], TEXT('\\')) || FCString::Strchr(*Args[0], TEXT('.')) || FCString::Strchr(*Args[0], TEXT(':')))
1571       Записывает в Filepath значение *Args[0]
1573     Иначе
1575       Записывает в Channels значение *Args[0]
1578   Иначе
1578     Если (Args.Num() > 2)
1580       Вызывает UE_LOGF(LogConsoleResponse, Warning, "Invalid arguments. Usage: Trace.File [Path] [ChannelSet]")
1581       Завершает вызов без значения
1584 Если (FTraceAuxiliary::Start(FTraceAuxiliary::EConnectionType::File, Filepath, Channels, nullptr, LogConsoleResponse))
1586   Вызывает TraceAuxiliaryConnectEpilogue()
```

<a id="sym-1201930"></a>

## TraceAuxiliaryStart

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1591 · function

```
void TraceAuxiliaryStart(const TArray<FString> & Args)
```

AST · строки 1591–1595

```
1593 Вызывает UE_LOGF(LogConsoleResponse, Warning, "'Trace.Start' is being deprecated in favor of 'Trace.File'.")
1594 Вызывает TraceAuxiliaryFile(Args)
```

<a id="sym-1201931"></a>

## TraceAuxiliaryStop

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1598 · function

```
void TraceAuxiliaryStop()
```

AST · строки 1598–1602

```
1600 Вызывает UE_LOGF(LogConsoleResponse, Display, "Tracing stopped.")
1601 Вызывает GTraceAuxiliary.Stop(LogConsoleResponse)
```

<a id="sym-1201932"></a>

## TraceAuxiliaryPause

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1605 · function

```
void TraceAuxiliaryPause()
```

AST · строки 1605–1609

```
1607 Вызывает UE_LOGF(LogConsoleResponse, Display, "Tracing paused.")
1608 Вызывает GTraceAuxiliary.PauseChannels()
```

<a id="sym-1201933"></a>

## TraceAuxiliaryResume

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1612 · function

```
void TraceAuxiliaryResume()
```

AST · строки 1612–1616

```
1614 Вызывает UE_LOGF(LogConsoleResponse, Display, "Tracing resumed.")
1615 Вызывает GTraceAuxiliary.ResumeChannels()
```

<a id="sym-1201934"></a>

## TraceAuxiliaryStatus

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1619 · function

```
void TraceAuxiliaryStatus()
```

AST · строки 1619–1721

```
1621 Вызывает UE_LOGF(LogConsoleResponse, Display, "Trace status ----------------------------------------------------------")
1622 Если (GTraceAuxiliary.GetHasPanicked())
1624   Вызывает UE_LOGF(LogConsoleResponse, Error, "Trace is in panic mode and no longer useable.")
1626 Иначе
1629   Объявляет — TStringBuilder<256> ConnectionStr;
1630   Объявляет — FGuid SessionGuid, TraceGuid;
1631   Если (GTraceAuxiliary.IsConnected(SessionGuid, TraceGuid))
1633     Объявляет — const FString Dest = GTraceAuxiliary.GetDest();
1634     Если (!Dest.IsEmpty())
1636       Вызывает ConnectionStr.Appendf(TEXT("Tracing to '%s', "), *Dest)
1637       Вызывает ConnectionStr.Appendf(TEXT("session %s trace %s"), *SessionGuid.ToString(), *TraceGuid.ToString())
1639     Иначе
1643       Записывает в ConnectionStr значение TEXT("Tracing to unknown target (externally set)")
1646   Иначе
1648     Записывает в ConnectionStr значение TEXT("Not tracing")
1650   Вызывает UE_LOGF(LogConsoleResponse, Display, "Connection: %ls", ConnectionStr.ToString())
1654 Объявляет — UE::Trace::FStatistics Stats;
1655 Вызывает UE::Trace::GetStatistics(Stats)
1656 Объявляет — constexpr double KiB = 1.0 / 1024.0;
1657 Объявляет — constexpr double MiB = KiB / 1024.0;
1658 Вызывает UE_LOGF(LogConsoleResponse, Display, "Memory Used: %.04f MiB", double(Stats.MemoryUsed) * MiB)
1660 Вызывает UE_LOGF(LogConsoleResponse, Display, "Block Pool: %.04f MiB", double(Stats.BlockPoolAllocated) * MiB)
1662 Вызывает UE_LOGF(LogConsoleResponse, Display, "Fixed Buffers: %.04f MiB", double(Stats.FixedBufferAllocated) * MiB)
1664 Вызывает UE_LOGF(LogConsoleResponse, Display, "Shared Buffers: %.04f MiB", double(Stats.SharedBufferAllocated) * MiB)
1666 Вызывает UE_LOGF(LogConsoleResponse, Display, "Important Events Cache: %.04f MiB (%.02f MiB used + %0.02f MiB unused | %0.02f MiB waste)", double(Stats.CacheAllocated) * MiB, double(Stats.CacheUsed) * MiB, double(Stats.CacheAllocated - Stats.CacheUsed) * MiB, double(Stats.CacheWaste) * MiB)
1671 Вызывает UE_LOGF(LogConsoleResponse, Display, "Thread Registry: %.04f KiB", double(Stats.ThreadRegistryAllocated) * KiB)
1673 Вызывает UE_LOGF(LogConsoleResponse, Display, "Emitted: %.02f MiB", double(Stats.BytesEmitted) * MiB)
1675 Вызывает UE_LOGF(LogConsoleResponse, Display, "Traced: %.02f MiB", double(Stats.BytesTraced) * MiB)
1677 Объявляет — int64 BytesEmittedNotTraced = int64(Stats.BytesEmitted) - int64(Stats.BytesTraced);
1678 Вызывает UE_LOGF(LogConsoleResponse, Display, "Emitted - Traced: %.02f MiB (%lli bytes)", double(BytesEmittedNotTraced) * MiB, BytesEmittedNotTraced)
1681 Вызывает UE_LOGF(LogConsoleResponse, Display, "Sent: %.02f MiB", double(Stats.BytesSent) * MiB)
1685 Объявляет — struct EnumerateType { TStringBuilder<512> ChannelsStr; uint32 Count = 0; #if WITH_EDITOR uint32 LineLen = 50; #else uint32 LineLen = 20; #endif void AddChannel(const FAnsiStringView& NameView) { if (Count++ > 0) { ChannelsStr << TEXT(", "); LineLen += 2; } if (LineLen + NameView.Len() > 100) { ChannelsStr << TEXT("\n    "); LineLen = 4; } ChannelsStr << NameView; LineLen += NameView.Len(); } } EnumerateUserData[2];
1711 Вызывает UE::Trace::EnumerateChannels([](const ANSICHAR* Name, bool bEnabled, void* User) { EnumerateType* EnumerateUser = static_cast<EnumerateType*>(User); FAnsiStringView NameView = FAnsiStringView(Name).LeftChop(7); // Remove "Channel" suffix EnumerateUser[bEnabled ? 0 : 1].AddChannel(NameView); }, EnumerateUserData)
1717 Вызывает UE_LOGF(LogConsoleResponse, Display, "Enabled channels: %ls", EnumerateUserData[0].Count == 0 ? TEXT("<none>") : EnumerateUserData[0].ChannelsStr.ToString())
1718 Вызывает UE_LOGF(LogConsoleResponse, Display, "Available channels: %ls", EnumerateUserData[1].ChannelsStr.ToString())
1720 Вызывает UE_LOGF(LogConsoleResponse, Display, "-----------------------------------------------------------------------")
```

<a id="sym-1201935"></a>

## TraceAuxiliaryStatus::EnumerateType::AddChannel

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1695 · function

```
void TraceAuxiliaryStatus::EnumerateType::AddChannel(const FAnsiStringView & NameView)
```

AST · строки 1695–1709

```
1697 Если (Count++ > 0)
1699   Операция — ChannelsStr << TEXT(", ")
1700   Обновляет LineLen операцией += с 2
1702 Если (LineLen + NameView.Len() > 100)
1704   Операция — ChannelsStr << TEXT("\n    ")
1705   Записывает в LineLen значение 4
1707 Операция — ChannelsStr << NameView
1708 Обновляет LineLen операцией += с NameView.Len()
```

<a id="sym-1201936"></a>

## TraceAuxiliaryStatus::__anonc29a8b770402

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1712 · function

```
TraceAuxiliaryStatus::__anonc29a8b770402(const ANSICHAR* Name, bool bEnabled, void* User)
```

Лямбда AST · строки 1712–1716

```
1711 Захват лямбды — []
1713 Объявляет — EnumerateType* EnumerateUser = static_cast<EnumerateType*>(User);
1714 Объявляет — FAnsiStringView NameView = FAnsiStringView(Name).LeftChop(7);
1715 Вызывает EnumerateUser[bEnabled ? 0 : 1].AddChannel(NameView)
```

<a id="sym-1201937"></a>

## TraceAuxiliaryEnableChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1724 · function

```
void TraceAuxiliaryEnableChannels(const TArray<FString> & Args)
```

AST · строки 1724–1736

```
1726 Если (Args.Num() == 0)
1728   Вызывает UE_LOGF(LogConsoleResponse, Warning, "Need to provide at least one channel.")
1729   Завершает вызов без значения
1731 Вызывает GTraceAuxiliary.EnableChannels(*Args[0], LogConsoleResponse)
1733 Объявляет — TStringBuilder<128> EnabledChannels;
1734 Вызывает GTraceAuxiliary.GetActiveChannelsString(EnabledChannels)
1735 Вызывает UE_LOGF(LogConsoleResponse, Display, "Enabled channels: %ls", EnabledChannels.ToString())
```

<a id="sym-1201938"></a>

## TraceAuxiliaryDisableChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1739 · function

```
void TraceAuxiliaryDisableChannels(const TArray<FString> & Args)
```

AST · строки 1739–1753

```
1741 Если (Args.Num() == 0)
1743   Вызывает GTraceAuxiliary.DisableChannels(nullptr, LogConsoleResponse)
1745 Иначе
1747   Вызывает GTraceAuxiliary.DisableChannels(*Args[0], LogConsoleResponse)
1750 Объявляет — TStringBuilder<128> EnabledChannels;
1751 Вызывает GTraceAuxiliary.GetActiveChannelsString(EnabledChannels)
1752 Вызывает UE_LOGF(LogConsoleResponse, Display, "Enabled channels: %ls", EnabledChannels.ToString())
```

<a id="sym-1201939"></a>

## TraceAuxiliarySnapshotFile

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1756 · function

```
void TraceAuxiliarySnapshotFile(const TArray<FString> & Args)
```

AST · строки 1756–1771

```
1758 Объявляет — const TCHAR* FilePath = nullptr;
1760 Если (Args.Num() == 1)
1762   Записывает в FilePath значение *Args[0]
1764 Иначе
1764   Если (Args.Num() > 1)
1766     Вызывает UE_LOGF(LogConsoleResponse, Warning, "Invalid arguments. Usage: Trace.SnapshotFile [Path]")
1767     Завершает вызов без значения
1770 Вызывает GTraceAuxiliary.WriteSnapshot(FilePath, LogConsoleResponse, 0)
```

<a id="sym-1201940"></a>

## TraceAuxiliarySnapshotSend

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1774 · function

```
void TraceAuxiliarySnapshotSend(const TArray<FString> & Args)
```

AST · строки 1774–1794

```
1776 Объявляет — const TCHAR* Host = nullptr;
1777 Объявляет — uint32 Port = 0;
1779 Если (Args.Num() >= 1)
1781   Записывает в Host значение *Args[0]
1783 Если (Args.Num() >= 2)
1785   Вызывает LexFromString(Port, *Args[1])
1787 Если (Args.Num() > 2)
1789   Вызывает UE_LOGF(LogConsoleResponse, Warning, "Invalid arguments. Usage: Trace.SnapshotSend <Host> <Port>")
1790   Завершает вызов без значения
1793 Вызывает GTraceAuxiliary.SendSnapshot(Host, Port, LogConsoleResponse, 0)
```

<a id="sym-1201941"></a>

## TraceBookmark

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1797 · function

```
void TraceBookmark(const TArray<FString> & Args)
```

AST · строки 1797–1800

```
1799 Вызывает TRACE_BOOKMARK(TEXT("%s"), Args.Num() ? *Args[0] : TEXT(""))
```

<a id="sym-1201942"></a>

## TraceRegionBegin

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1803 · function

```
void TraceRegionBegin(const TArray<FString> & Args)
```

AST · строки 1803–1809

```
1805 Если (Args.Num() > 0)
1807   Вызывает TRACE_BEGIN_REGION(*FString::Join(Args, TEXT(" ")), TEXT("ConsoleCommandRegion"))
```

<a id="sym-1201943"></a>

## TraceRegionEnd

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1812 · function

```
void TraceRegionEnd(const TArray<FString> & Args)
```

AST · строки 1812–1818

```
1814 Если (Args.Num() > 0)
1816   Вызывает TRACE_END_REGION(*FString::Join(Args, TEXT(" ")))
```

<a id="sym-1201944"></a>

## StartFromCommandlineArguments

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 1946 · function

```
bool StartFromCommandlineArguments(const TCHAR * CommandLine)
```

AST с фрагментами · строки 1946–2031

```
1948 Ветка препроцессора — #if UE_TRACE_ENABLED
1951   Объявляет — FString Channels;
1952   Если (FParse::Value(CommandLine, TEXT("-trace="), Channels, false))
1955   Иначе
1955     Если (FParse::Param(CommandLine, TEXT("trace")))
1957       Записывает в Channels значение GDefaultChannels.ChannelList
1959   Ветка препроцессора — #if WITH_EDITOR
1960     Операция — else { Channels = GDefaultChannels.ChannelList; }
1967   Объявляет — FTraceAuxiliary::EConnectionType Type = FTraceAuxiliary::EConnectionType::None;
1970   Объявляет — FTraceAuxiliary::FOptions Opts;
1971   Записывает в Opts.bTruncateFile значение FParse::Param(CommandLine, TEXT("tracefiletrunc"))
1972   Записывает в GTraceFileTimestamps значение FParse::Param(CommandLine, TEXT("tracefiletimestamps"))
1975   Объявляет — FString Parameter;
1976   Объявляет — const TCHAR* Target = nullptr;
1977   Если (FParse::Value(CommandLine, TEXT("-tracehost="), Parameter))
1979     Записывает в Type значение FTraceAuxiliary::EConnectionType::Network
1980     Записывает в Target значение *Parameter
1982   Иначе
1982     Если (FParse::Value(CommandLine, TEXT("-tracehost"), Parameter))
1984       Записывает в Type значение FTraceAuxiliary::EConnectionType::Network
1985       Записывает в Target значение TEXT("localhost")
1987     Иначе
1987       Если (FParse::Value(CommandLine, TEXT("-tracefile="), Parameter))
1989         Записывает в Type значение FTraceAuxiliary::EConnectionType::File
1990         Если (Parameter.IsEmpty())
1992           Вызывает UE_LOGF(LogTrace, Warning, "Empty parameter to 'tracefile' argument. Using default filename.")
1993           Записывает в Target значение nullptr
1995         Иначе
1997           Записывает в Target значение *Parameter
2000       Иначе
2000         Если (FParse::Param(CommandLine, TEXT("tracefile")))
2002           Записывает в Type значение FTraceAuxiliary::EConnectionType::File
2003           Записывает в Target значение nullptr
2007   Если (Type != FTraceAuxiliary::EConnectionType::None && Channels.IsEmpty())
2009     Записывает в Channels значение GDefaultChannels.ChannelList
2012   Если (Channels.IsEmpty())
2014     Возвращает false
2017   Если (!GTraceAutoStart)
2019     Вызывает GTraceAuxiliary.AddCommandlineChannels(*Channels)
2020     Возвращает false
2024   Возвращает FTraceAuxiliary::Start(Type, Target, *Channels, &Opts)
2026   Ветка препроцессора — #else // UE_TRACE_ENABLED
2028     Возвращает false
```

<a id="sym-1201945"></a>

## TraceAuxiliaryStartShared

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2041 · function

```
bool TraceAuxiliaryStartShared(const TCHAR * Channels,const FTraceAuxiliary::FOptions * Options,const FTraceAuxiliary::FLogCategoryAlias & LogCategory)
```

AST · строки 2041–2068

```
2043 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2044   Если (GTraceAuxiliary.IsParentProcessAndPreFork())
2046     Возвращает false
2049   Если (GTraceAuxiliary.IsConnected())
2051     Вызывает UE_LOG_REF(LogCategory, Error, TEXT("Unable to start trace, already tracing to %s"), *GTraceAuxiliary.GetDest())
2052     Возвращает false
2055   Если (Channels)
2057     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_EnableChannels)
2058     Вызывает UE_LOG_REF(LogCategory, Display, TEXT("Requested channels: '%s'"), Channels)
2059     Вызывает GTraceAuxiliary.ResetCommandlineChannels()
2060     Вызывает GTraceAuxiliary.AddCommandlineChannels(Channels)
2061     Вызывает GTraceAuxiliary.EnableCommandlineChannels()
2064   Возвращает true
2065   Ветка препроцессора — #else // UE_TRACE_MINIMAL_ENABLED
2066     Возвращает false
```

<a id="sym-1201946"></a>

## FTraceAuxiliary::Start

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2071 · function

```
bool FTraceAuxiliary::Start(EConnectionType Type,const TCHAR * Target,const TCHAR * Channels,FOptions * Options,const FLogCategoryAlias & LogCategory)
```

AST · строки 2071–2099

```
2073 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2075   Вызывает check(Type != EConnectionType::Relay)
2077   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_Start)
2079   Если (!TraceAuxiliaryStartShared(Channels, Options, LogCategory))
2081     Возвращает false
2084   Если (Options)
2087     Если (Options->bTruncateFile && Type == EConnectionType::File && Target != nullptr)
2089       Вызывает GTraceAuxiliary.SetTruncateFile(Options->bTruncateFile)
2093   Объявляет — uint16 SendFlags = (Options && Options->bExcludeTail) ? UE::Trace::FSendFlags::ExcludeTail : 0;
2095   Возвращает GTraceAuxiliary.Connect(Type, Target, LogCategory, SendFlags)
2096   Ветка препроцессора — #else // UE_TRACE_MINIMAL_ENABLED
2097     Возвращает false
```

<a id="sym-1201947"></a>

## FTraceAuxiliary::Relay

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2102 · function

```
bool FTraceAuxiliary::Relay(UPTRINT Handle,UE::Trace::IoWriteFunc WriteFunc,UE::Trace::IoCloseFunc CloseFunc,const TCHAR * Channels,const FOptions * Options)
```

AST · строки 2102–2118

```
2104 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2105   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_Relay)
2107   Если (!TraceAuxiliaryStartShared(Channels, Options, LogTrace))
2109     Возвращает false
2112   Объявляет — uint16 SendFlags = (Options && Options->bExcludeTail) ? UE::Trace::FSendFlags::ExcludeTail : 0;
2114   Возвращает GTraceAuxiliary.ConnectRelay(Handle, WriteFunc, CloseFunc, SendFlags)
2115   Ветка препроцессора — #else // UE_TRACE_MINIMAL_ENABLED
2116     Возвращает false
```

<a id="sym-1201948"></a>

## FTraceAuxiliary::StartSecure

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2123 · function

```
bool FTraceAuxiliary::StartSecure(FSecureOptions & SecureOptions,FOptions * Options,const TCHAR * Channels)
```

AST · строки 2123–2139

```
2125 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2126   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_Secure)
2128   Если (!TraceAuxiliaryStartShared(Channels, Options, LogTrace))
2130     Возвращает false
2133   Объявляет — uint16 SendFlags = (Options && Options->bExcludeTail) ? UE::Trace::FSendFlags::ExcludeTail : 0;
2135   Возвращает GTraceAuxiliary.ConnectSecure(SecureOptions, SendFlags)
2136   Ветка препроцессора — #else // UE_TRACE_MINIMAL_ENABLED
2137     Возвращает false
```

<a id="sym-1201949"></a>

## FTraceAuxiliary::GetSecureCertificate

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2142 · function

```
TArrayView<uint8> FTraceAuxiliary::GetSecureCertificate()
```

AST · строки 2142–2151

```
2144 Объявляет — uint8* Ptr;
2145 Объявляет — uint32 Size;
2146 Если (!UE::Trace::SecureGetSelfSignedCertificate(&Ptr, &Size))
2148   Возвращает TArrayView<uint8>()
2150 Возвращает TArrayView<uint8>(Ptr, Size)
```

<a id="sym-1201950"></a>

## FTraceAuxiliary::GetSecureHost

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2154 · function

```
FString FTraceAuxiliary::GetSecureHost()
```

Возвращает результат GTraceAuxiliary.GetSecureHost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2154–2157

```
2156 Возвращает GTraceAuxiliary.GetSecureHost()
```

<a id="sym-1201951"></a>

## FTraceAuxiliary::GetSecurePort

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2160 · function

```
uint16 FTraceAuxiliary::GetSecurePort()
```

Возвращает результат GTraceAuxiliary.GetSecurePort без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2160–2163

```
2162 Возвращает GTraceAuxiliary.GetSecurePort()
```

<a id="sym-1201952"></a>

## FTraceAuxiliary::Stop

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2168 · function

```
bool FTraceAuxiliary::Stop()
```

AST · строки 2168–2175

```
2170 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2171   Возвращает GTraceAuxiliary.Stop(LogTrace)
2172   Ветка препроцессора — #else
2173     Возвращает false
```

<a id="sym-1201953"></a>

## FTraceAuxiliary::Pause

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2178 · function

```
bool FTraceAuxiliary::Pause()
```

AST · строки 2178–2184

```
2180 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2181   Вызывает GTraceAuxiliary.PauseChannels()
2183 Возвращает true
```

<a id="sym-1201954"></a>

## FTraceAuxiliary::IsPaused

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2187 · function

```
bool FTraceAuxiliary::IsPaused()
```

AST · строки 2187–2194

```
2189 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2190   Возвращает GTraceAuxiliary.IsPaused()
2191   Ветка препроцессора — #else
2192     Возвращает false
```

<a id="sym-1201955"></a>

## FTraceAuxiliary::Resume

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2197 · function

```
bool FTraceAuxiliary::Resume()
```

AST · строки 2197–2203

```
2199 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2200   Вызывает GTraceAuxiliary.ResumeChannels()
2202 Возвращает true
```

<a id="sym-1201956"></a>

## FTraceAuxiliary::WriteSnapshot

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2206 · function

```
bool FTraceAuxiliary::WriteSnapshot(const TCHAR * InFilePath,uint32 MaxTailSize)
```

AST · строки 2206–2214

```
2208 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2209   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_WriteSnapshot)
2210   Возвращает GTraceAuxiliary.WriteSnapshot(InFilePath, LogTrace, MaxTailSize)
2211   Ветка препроцессора — #else
2212     Возвращает true
```

<a id="sym-1201957"></a>

## FTraceAuxiliary::SendSnapshot

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2217 · function

```
bool FTraceAuxiliary::SendSnapshot(const TCHAR * Host,uint32 Port,uint32 MaxTailSize)
```

AST · строки 2217–2225

```
2219 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2220   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_SendSnapshot)
2221   Возвращает GTraceAuxiliary.SendSnapshot(Host, Port, LogTrace, MaxTailSize)
2222   Ветка препроцессора — #else
2223     Возвращает true
```

<a id="sym-1201958"></a>

## TraceAuxiliaryAddPostForkCallback

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2229 · function

```
void TraceAuxiliaryAddPostForkCallback(const TCHAR * CommandLine)
```

AST · строки 2229–2253

```
2231 Если (GTraceAutoStart)
2233   Вызывает UE_LOGF(LogTrace, Display, "Trace not started in parent because forking is expected. Use -NoFakeForking to trace parent.")
2236 Вызывает checkf(!GOnPostForkHandle.IsValid(), TEXT("TraceAuxiliaryAddPostForkCallback should only be called once."))
2238 Записывает в GOnPostForkHandle значение FCoreDelegates::OnPostFork.AddLambda([](EForkProcessRole Role) { if (Role == EForkProcessRole::Child) { FString CmdLine = FCommandLine::Get(); FTraceAuxiliary::Initialize(*CmdLine); FTraceAuxiliary::TryAutoConnect(); // InitializePresets is needed in the regular startup phase since dynamically loaded modules can define // presets and channels and we need to enable those after modules have been loaded. In the case of forked // process all modules should already have been loaded. // FTraceAuxiliary::InitializePresets(*CmdLine); } })
```

<a id="sym-1201959"></a>

## TraceAuxiliaryAddPostForkCallback::__anonc29a8b770502

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2239 · function

```
TraceAuxiliaryAddPostForkCallback::__anonc29a8b770502(EForkProcessRole Role)
```

Лямбда AST · строки 2239–2252

```
2238 Захват лямбды — []
2240 Если (Role == EForkProcessRole::Child)
2242   Объявляет — FString CmdLine = FCommandLine::Get();
2244   Вызывает FTraceAuxiliary::Initialize(*CmdLine)
2245   Вызывает FTraceAuxiliary::TryAutoConnect()
```

<a id="sym-1201960"></a>

## UE_TRACE_EVENT_FIELD

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2259 · function

```
Diagnostics,Session2,NoSync|Important UE_TRACE_EVENT_FIELD(uint8,ConfigurationType)
```

Границы Ctags с фрагментами · строки 2259–2347

```
2278 Объявляет — constexpr int InstanceIdSize = 4;
2279 Объявляет — FGuid InstanceGuid = FApp::GetInstanceId();
2280 Объявляет — uint32 InstanceId[InstanceIdSize];
2281 Цикл — for (int Index = 0; Index < InstanceIdSize; ++Index)
2283   Записывает в InstanceId[Index] значение InstanceGuid[Index]
2286 Объявляет — const ANSICHAR* Platform = UE_STRINGIZE(UBT_COMPILED_PLATFORM);
2287 Объявляет — constexpr uint32 PlatformLen = UE_ARRAY_COUNT(UE_STRINGIZE(UBT_COMPILED_PLATFORM)) - 1;
2289 Объявляет — const ANSICHAR* AppName = UE_APP_NAME;
2290 Объявляет — constexpr uint32 AppNameLen = UE_ARRAY_COUNT(UE_APP_NAME) - 1;
2292 Объявляет — const TCHAR* ProjectName = TEXT("");
2293 Ветка препроцессора — #if IS_MONOLITHIC && !IS_PROGRAM
2294   Если (FApp::HasProjectName())
2296     Записывает в ProjectName значение FApp::GetProjectName()
2299 Объявляет — const uint32 ProjectNameLen = FCString::Strlen(ProjectName);
2301 Объявляет — const TCHAR* BuildVersion = BuildSettings::GetBuildVersion();
2302 Объявляет — const uint32 BuildVersionLen = FCString::Strlen(BuildVersion);
2304 Объявляет — const TCHAR* BranchName = BuildSettings::GetBranchName();
2305 Объявляет — const uint32 BranchNameLen = FCString::Strlen(BranchName);
2307 Объявляет — const TCHAR* EngineVersion = BuildSettings::GetEngineVersionString();
2308 Объявляет — const uint32 EngineVersionLen = FCString::Strlen(EngineVersion);
2310 Ветка препроцессора — #if UE_TRACEAUX_FULL
2311   Объявляет — const uint32 CommandLineLen = FCString::Strlen(CommandLine);
2313   Объявляет — const char* VFSPaths = BuildSettings::GetVfsPaths();
2314   Объявляет — const uint32 VFSPathsLen = FCStringAnsi::Strlen(VFSPaths);
2317 Объявляет — const uint32 DataSize = 0 + (InstanceIdSize * sizeof(uint32)) + (PlatformLen * sizeof(ANSICHAR)) + (AppNameLen * sizeof(ANSICHAR)) + (ProjectNameLen * sizeof(TCHAR)) + (BuildVersionLen * sizeof(TCHAR)) + (BranchNameLen * sizeof(TCHAR)) + (EngineVersionLen * sizeof(TCHAR))
2325 Ветка препроцессора — #if UE_TRACEAUX_FULL
2326   Операция — + (CommandLineLen * sizeof(TCHAR)) + (VFSPathsLen * sizeof(ANSICHAR))
2331   Операция — UE_TRACE_LOG(Diagnostics, Session2, UE::Trace::TraceLogChannel, DataSize) << Session2.ConfigurationType(uint8(FApp::GetBuildConfiguration())) << Session2.TargetType(uint8(FApp::GetBuildTargetType())) << Session2.Changelist(BuildSettings::GetCurrentChangelist()) << Session2.InstanceId(InstanceId, InstanceIdSize) << Session2.Platform(Platform, PlatformLen) << Session2.AppName(AppName, AppNameLen) << Session2.ProjectName(ProjectName, ProjectNameLen) << Session2.BuildVersion(BuildVersion, BuildVersionLen) << Session2.Branch(BranchName, BranchNameLen) << Session2.EngineVersion(EngineVersion, EngineVersionLen) #if UE_TRACEAUX_FULL << Session2.CommandLine(CommandLine, CommandLineLen) << Session2.VFSPaths(VFSPaths, VFSPathsLen)
2346 Операция — ;
```

<a id="sym-1201961"></a>

## FTraceAuxiliary::Initialize

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2351 · function

```
void FTraceAuxiliary::Initialize(const TCHAR * CommandLine)
```

AST · строки 2351–2544

```
2353 Объявляет — static bool bInitialized = false;
2354 Вызывает checkf(!bInitialized, TEXT("FTraceAuxiliary may only be initialized once."))
2355 Если (bInitialized)
2357   Завершает вызов без значения
2360 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_Init)
2361 Вызывает UE_MEMSCOPE(TRACE_TAG)
2363 Ветка препроцессора — #if UE_TRACE_SERVER_LAUNCH_ENABLED && UE_TRACE_SERVER_CONTROLS_ENABLED
2365   Если (!(FParse::Param(CommandLine, TEXT("notraceserver")) || FParse::Param(CommandLine, TEXT("buildmachine"))))
2367     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_Launch_UTS)
2368     Вызывает FTraceServerControls::Start()
2372 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2375   Вызывает UE::Trace::SetMessageCallback(&TraceAuxiliaryOnMessageCallback)
2377   Ветка препроцессора — #if UE_TRACEAUX_AUTOSTART
2378     Вызывает FParse::Bool(CommandLine, TEXT("-traceautostart="), GTraceAutoStart)
2379     Вызывает UE_LOGF(LogTrace, Verbose, "Trace auto start = %d.", GTraceAutoStart)
2382   Если (GTraceAuxiliary.IsParentProcessAndPreFork())
2384     Вызывает UE_LOGF(LogTrace, Log, "Trace initialization skipped for parent process (pre fork).")
2386     Вызывает GTraceAuxiliary.DisableChannels(nullptr, LogTrace)
2389     Вызывает TraceAuxiliaryAddPostForkCallback(CommandLine)
2390     Завершает вызов без значения
2394   Записывает в bInitialized значение true
2396   Вызывает UE_LOGF(LogTrace, Log, "Initializing trace...")
2400   Вызывает OutputDiagnostics(CommandLine)
2405   Объявляет — const bool bWasConnectedFromCmdLine = StartFromCommandlineArguments(CommandLine);
2409   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_InitialStats)
2410   Объявляет — UE::Trace::FStatistics Stats;
2411   Вызывает GTraceAuxiliary.EmitStats(Stats)
2415   Объявляет — UE::Trace::FInitializeDesc& Desc = GInitializeDesc;
2416   Если (FParse::Param(CommandLine, TEXT("tracescopes")))
2418     Записывает в Desc.OnScopeBeginFunc значение &TraceAuxiliaryOnScopeBeginCallback
2419     Записывает в Desc.OnScopeEndFunc значение &TraceAuxiliaryOnScopeEndCallback
2421   Ветка препроцессора — #if WITH_EDITOR
2422     Записывает в Desc.TailSizeBytes значение 32 << 20
2424   Вызывает TraceAuxiliarySetupInitFromConfig(Desc)
2426   Записывает в Desc.bUseImportantCache значение (FParse::Param(CommandLine, TEXT("tracenocache")) == false)
2427   Записывает в Desc.OnConnectionFunc значение &TraceAuxiliaryOnConnectionCallback
2428   Записывает в Desc.OnCloseFunc значение &TraceAuxiliaryOnCloseCallback
2429   Записывает в Desc.OnUpdateFunc значение &TraceAuxiliaryOnTraceUpdateCallback
2432   Если (!FGenericPlatformProcess::SupportsMultithreading() || FParse::Param(FCommandLine::Get(), TEXT("notracethreading")))
2434     Записывает в GWorkerThreadConfig значение EWorkerThreadConfig::Never
2435     Записывает в Desc.bUseWorkerThread значение false
2437   Иначе
2442     Записывает в Desc.bUseWorkerThread значение bWasConnectedFromCmdLine || UE_EDITOR || IS_PROGRAM
2443     Записывает в GWorkerThreadConfig значение Desc.bUseWorkerThread ? EWorkerThreadConfig::OnInit : EWorkerThreadConfig::OnDemand
2446   Если (!Desc.bUseWorkerThread)
2448     Вызывает GTraceAuxiliary.StartEndFrameUpdate()
2451   Объявляет — FGuid SessionGuid;
2452   Если (!FParse::Value(CommandLine, TEXT("-tracesessionguid="), SessionGuid))
2454     Записывает в SessionGuid значение FApp::GetSessionId()
2456   Вызывает FMemory::Memcpy((FGuid&)Desc.SessionGuid, SessionGuid)
2458   Если (FParse::Value(CommandLine, TEXT("-tracetailmb="), Desc.TailSizeBytes))
2460     Обновляет Desc.TailSizeBytes операцией <<= с 20
2463   Если (!FParse::Value(CommandLine, TEXT("-tracethreadsleeptime="), Desc.ThreadSleepTimeInMS))
2467     Объявляет — extern bool MemoryTrace_IsActive();
2468     Если (MemoryTrace_IsActive())
2470       Объявляет — int32 SleepTimeMs = 5;
2471       Если (GConfig)
2473         Вызывает GConfig->GetInt(GTraceConfigSection, TEXT("SleepTimeWhenMemoryTracingInMS"), SleepTimeMs, GEngineIni)
2476       Если (Desc.ThreadSleepTimeInMS)
2478         Записывает в SleepTimeMs значение FMath::Min<uint32>(Desc.ThreadSleepTimeInMS, SleepTimeMs)
2481       Записывает в Desc.ThreadSleepTimeInMS значение SleepTimeMs
2486   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UE::Trace::Initialize")
2488   Вызывает UE::Trace::Initialize(Desc)
2493   Вызывает GTraceAuxiliary.EnableCommandlineChannelsPostInitialize()
2495   Вызывает check(IsInGameThread())
2496   Вызывает UE::Trace::ThreadRegister(TEXT("GameThread"), FPlatformTLS::GetCurrentThreadId(), -1)
2499   Вызывает OnConnection.AddStatic(FStringTrace::OnConnection)
2502   Вызывает GTraceAuxiliary.RegisterEndFrameCallbacks()
2506   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_CallstackTrace_Create)
2510   Объявляет — FMalloc* TraceAllocator = MemoryTrace_GetAllocator();
2511   Вызывает CallstackTrace_Create(TraceAllocator ? TraceAllocator : (FMalloc*)UE::Private::GMalloc)
2514   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_CallstackTrace_Init)
2516   Вызывает CallstackTrace_Initialize()
2521   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_PlatformEventsTrace_Init)
2524   Объявляет — uint32 Microseconds = 125;
2525   Вызывает FParse::Value(CommandLine, TEXT("-samplinginterval="), Microseconds)
2526   Вызывает FPlatformEventsTrace::Init(Microseconds)
2527   Вызывает FPlatformEventsTrace::PostInit()
2530   Если (GTraceAutoStart)
2532     Вызывает FModuleManager::Get().OnModulesChanged().AddLambda([](FName Name, EModuleChangeReason Reason) { if (Reason == EModuleChangeReason::ModuleLoaded) { GTraceAuxiliary.EnableCommandlineChannels(); } })
2541   Вызывает GTraceAuxiliary.FreezeReadOnlyChannels()
2542   Вызывает UE_LOGF(LogTrace, Log, "Finished trace initialization.")
```

<a id="sym-1201962"></a>

## FTraceAuxiliary::Initialize::__anonc29a8b770602

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2533 · function

```
FTraceAuxiliary::Initialize::__anonc29a8b770602(FName Name, EModuleChangeReason Reason)
```

Лямбда AST · строки 2533–2538

```
2532 Захват лямбды — []
2534 Если (Reason == EModuleChangeReason::ModuleLoaded)
2536   Вызывает GTraceAuxiliary.EnableCommandlineChannels()
```

<a id="sym-1201963"></a>

## FTraceAuxiliary::InitializePresets

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2547 · function

```
void FTraceAuxiliary::InitializePresets(const TCHAR * CommandLine)
```

AST · строки 2547–2564

```
2549 Ветка препроцессора — #if UE_TRACE_ENABLED
2550   Если (GTraceAuxiliary.IsParentProcessAndPreFork() || !GTraceAutoStart)
2552     Завершает вызов без значения
2557   Объявляет — FString Parameter;
2558   Если (FParse::Value(CommandLine, TEXT("-trace="), Parameter, false))
2560     Вызывает GTraceAuxiliary.AddCommandlineChannels(*Parameter)
2561     Вызывает GTraceAuxiliary.EnableCommandlineChannels()
```

<a id="sym-1201964"></a>

## FTraceAuxiliary::Shutdown

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2567 · function

```
void FTraceAuxiliary::Shutdown()
```

AST · строки 2567–2579

```
2569 Ветка препроцессора — #if UE_TRACE_ENABLED
2570   Если (GTraceAuxiliary.IsParentProcessAndPreFork())
2572     Завершает вызов без значения
2577   Вызывает FPlatformEventsTrace::Stop()
```

<a id="sym-1201965"></a>

## FTraceAuxiliary::EnableCommandlineChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2582 · function

```
void FTraceAuxiliary::EnableCommandlineChannels()
```

AST · строки 2582–2587

```
2584 Ветка препроцессора — #if UE_TRACEAUX_CMD_ARGS
2585   Вызывает GTraceAuxiliary.EnableCommandlineChannels()
```

<a id="sym-1201966"></a>

## FTraceAuxiliary::EnableChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2589 · function

```
void FTraceAuxiliary::EnableChannels(TConstArrayView<uint32> ChannelIds,TMap<uint32,FString> * OutErrors)
```

AST · строки 2589–2594

```
2591 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2592   Вызывает GTraceAuxiliary.EnableChannels(ChannelIds, OutErrors)
```

<a id="sym-1201967"></a>

## FTraceAuxiliary::DisableChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2596 · function

```
void FTraceAuxiliary::DisableChannels(TConstArrayView<uint32> ChannelIds,TMap<uint32,FString> * OutErrors)
```

AST · строки 2596–2601

```
2598 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2599   Вызывает GTraceAuxiliary.DisableChannels(ChannelIds, OutErrors)
```

<a id="sym-1201968"></a>

## FTraceAuxiliary::EnableChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2603 · function

```
void FTraceAuxiliary::EnableChannels(const TCHAR * Channels)
```

AST · строки 2603–2608

```
2605 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2606   Вызывает GTraceAuxiliary.EnableChannels(Channels, LogTrace)
```

<a id="sym-1201969"></a>

## FTraceAuxiliary::DisableChannels

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2610 · function

```
void FTraceAuxiliary::DisableChannels(const TCHAR * Channels)
```

AST · строки 2610–2615

```
2612 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2613   Вызывает GTraceAuxiliary.DisableChannels(Channels, LogTrace)
```

<a id="sym-1201970"></a>

## FTraceAuxiliary::GetTraceDestinationString

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2617 · function

```
FString FTraceAuxiliary::GetTraceDestinationString()
```

AST · строки 2617–2624

```
2619 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2620   Возвращает GTraceAuxiliary.GetDest()
2621   Ветка препроцессора — #else
2622     Возвращает FString()
```

<a id="sym-1201971"></a>

## FTraceAuxiliary::IsConnected

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2626 · function

```
bool FTraceAuxiliary::IsConnected()
```

AST · строки 2626–2633

```
2628 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2629   Возвращает GTraceAuxiliary.IsConnected()
2630   Ветка препроцессора — #else
2631     Возвращает false
```

<a id="sym-1201972"></a>

## FTraceAuxiliary::IsConnected

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2635 · function

```
bool FTraceAuxiliary::IsConnected(FGuid & OutSessionGuid,FGuid & OutTraceGuid)
```

AST · строки 2635–2642

```
2637 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2638   Возвращает GTraceAuxiliary.IsConnected(OutSessionGuid, OutTraceGuid)
2639   Ветка препроцессора — #else
2640     Возвращает false
```

<a id="sym-1201973"></a>

## FTraceAuxiliary::GetConnectionType

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2644 · function

```
FTraceAuxiliary::EConnectionType FTraceAuxiliary::GetConnectionType()
```

AST · строки 2644–2651

```
2646 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2647   Возвращает GTraceAuxiliary.GetConnectionType()
2648   Ветка препроцессора — #else
2649     Возвращает FTraceAuxiliary::EConnectionType::None
```

<a id="sym-1201974"></a>

## FTraceAuxiliary::GetActiveChannelsString

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2653 · function

```
void FTraceAuxiliary::GetActiveChannelsString(FStringBuilderBase & String)
```

AST · строки 2653–2658

```
2655 Ветка препроцессора — #if UE_TRACE_ENABLED
2656   Вызывает GTraceAuxiliary.GetActiveChannelsString(String)
```

<a id="sym-1201975"></a>

## FTraceAuxiliary::Panic

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2660 · function

```
void FTraceAuxiliary::Panic()
```

Передаёт управление UE::Trace::Panic без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2660–2663

```
2662 Вызывает UE::Trace::Panic()
```

<a id="sym-1201976"></a>

## FTraceAuxiliary::GetInitializeDesc

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2665 · function

```
UE::Trace::FInitializeDesc const * FTraceAuxiliary::GetInitializeDesc()
```

AST · строки 2665–2672

```
2667 Ветка препроцессора — #if UE_TRACE_ENABLED
2668   Возвращает &GInitializeDesc
2669   Ветка препроцессора — #else
2670     Возвращает nullptr
```

<a id="sym-1201977"></a>

## FTraceAuxiliary::EnumerateFixedChannelPresets

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2674 · function

```
void FTraceAuxiliary::EnumerateFixedChannelPresets(PresetCallback Callback)
```

AST · строки 2674–2692

```
2676 Ветка препроцессора — #if UE_TRACE_ENABLED
2677   Если (Callback(GDefaultChannels) == EEnumerateResult::Stop)
2679     Завершает вызов без значения
2682   Если (Callback(GMemoryChannels) == EEnumerateResult::Stop)
2684     Завершает вызов без значения
2687   Если (Callback(GMemoryLightChannels) == EEnumerateResult::Stop)
2689     Завершает вызов без значения
```

<a id="sym-1201978"></a>

## FTraceAuxiliary::EnumerateChannelPresetsFromSettings

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2694 · function

```
void FTraceAuxiliary::EnumerateChannelPresetsFromSettings(PresetCallback Callback)
```

AST · строки 2694–2712

```
2696 Ветка препроцессора — #if UE_TRACE_ENABLED
2697   Объявляет — TArray<FString> PresetStrings;
2698   Вызывает GConfig->GetSection(TEXT("Trace.ChannelPresets"), PresetStrings, GEngineIni)
2700   Перебор — for (const FString& Item : PresetStrings)
2702     Объявляет — FString Key, Value;
2703     Вызывает Item.Split(TEXT("="), &Key, &Value)
2705     Объявляет — FChannelPreset Preset(*Key, *Value, false);
2706     Если (Callback(Preset) == EEnumerateResult::Stop)
2708       Завершает вызов без значения
```

<a id="sym-1201979"></a>

## FTraceAuxiliary::GetTraceSystemStatus

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2714 · function

```
FTraceAuxiliary::ETraceSystemStatus FTraceAuxiliary::GetTraceSystemStatus()
```

AST · строки 2714–2737

```
2716 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
2717   Объявляет — EConnectionType ConnectionType = GetConnectionType();
2718   Если (ConnectionType == EConnectionType::Network)
2720     Возвращает ETraceSystemStatus::TracingToServer
2722   Иначе
2722     Если (ConnectionType == EConnectionType::File)
2724       Возвращает ETraceSystemStatus::TracingToFile
2726     Иначе
2726       Если (ConnectionType == EConnectionType::Relay)
2728         Возвращает ETraceSystemStatus::TracingToCustomRelay
2730       Иначе
2732         Возвращает ETraceSystemStatus::Available
2734   Ветка препроцессора — #else
2735     Возвращает ETraceSystemStatus::NotAvailable
```

<a id="sym-1201980"></a>

## FTraceAuxiliary::TryAutoConnect

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2740 · function

```
void FTraceAuxiliary::TryAutoConnect()
```

AST · строки 2740–2771

```
2742 Ветка препроцессора — #if UE_TRACEAUX_AUTOSTART
2743   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTraceAux_TryAutoConnect)
2744   Ветка препроцессора — #if PLATFORM_WINDOWS
2745     Если (GTraceAutoStart && !IsConnected() && !GTraceAuxiliary.IsParentProcessAndPreFork())
2749       Объявляет — HANDLE KnownEvent = ::OpenEvent(EVENT_ALL_ACCESS, false, TEXT("Local\\UnrealInsightsAutoConnect"));
2750       Если (KnownEvent != nullptr)
2752         Вызывает UE_LOGF(LogTrace, Display, "Unreal Insights instance detected, auto-connecting to local trace server...")
2753         Вызывает GTraceAuxiliary.StartWorkerThread()
2754         Вызывает Start(EConnectionType::Network, TEXT("127.0.0.1"), GTraceAuxiliary.HasCommandlineChannels() ? nullptr : TEXT("default"), nullptr)
2755         Вызывает ::CloseHandle(KnownEvent)
2758     Ветка препроцессора — #elif PLATFORM_MAC || PLATFORM_LINUX
2759       Если (GTraceAutoStart && !IsConnected() && !GTraceAuxiliary.IsParentProcessAndPreFork())
2761         Объявляет — sem_t* AutoConnectSemaphore = sem_open("/UnrealInsightsAutoConnect", O_RDONLY);
2762         Если (AutoConnectSemaphore != SEM_FAILED)
2764           Вызывает UE_LOGF(LogTrace, Display, "Unreal Insights instance detected, auto-connecting to local trace server...")
2765           Вызывает Start(EConnectionType::Network, TEXT("127.0.0.1"), GTraceAuxiliary.HasCommandlineChannels() ? nullptr : TEXT("default"), nullptr)
2766           Вызывает sem_close(AutoConnectSemaphore)
```

<a id="sym-1201981"></a>

## LaunchTraceServerCommand

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2785 · function

```
bool LaunchTraceServerCommand(ELaunchTraceServerCommand Command,bool bAddSponsor)
```

AST · строки 2785–2873

```
2787 Объявляет — FString FilePath = FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries/Win64/UnrealTraceServer.exe"));
2788 Если (!FPaths::FileExists(FilePath))
2790   Вызывает UE_LOGF(LogCore, Display, "UTS: The Unreal Trace Server binary is not available ('%ls')", *FilePath)
2791   Возвращает false
2794 Объявляет — TWideStringBuilder<MAX_PATH + 32> CreateProcArgs;
2795 Операция — CreateProcArgs << TEXT("\"") << FilePath << TEXT("\"")
2796 Если (Command == ELaunchTraceServerCommand::Fork)
2798   Операция — CreateProcArgs << TEXT(" fork")
2800 Иначе
2800   Если (Command == ELaunchTraceServerCommand::Kill)
2802     Операция — CreateProcArgs << TEXT(" kill")
2804 Если (bAddSponsor)
2806   Операция — CreateProcArgs << TEXT(" --sponsor ") << FPlatformProcess::GetCurrentProcessId()
2809 Объявляет — uint32 CreateProcFlags = 0;
2810 Объявляет — JOBOBJECT_BASIC_LIMIT_INFORMATION JobLimits;
2811 Если (QueryInformationJobObject(NULL, JobObjectBasicLimitInformation, &JobLimits, sizeof(JOBOBJECT_BASIC_LIMIT_INFORMATION), NULL))
2813   Если (JobLimits.LimitFlags & JOB_OBJECT_LIMIT_BREAKAWAY_OK)
2815     Обновляет CreateProcFlags операцией |= с CREATE_BREAKAWAY_FROM_JOB
2818 Если (FParse::Param(FCommandLine::Get(), TEXT("traceshowstore")))
2820   Обновляет CreateProcFlags операцией |= с CREATE_NEW_CONSOLE
2822 Иначе
2824   Обновляет CreateProcFlags операцией |= с CREATE_NO_WINDOW
2827 Объявляет — STARTUPINFOW StartupInfo = { sizeof(STARTUPINFOW) };
2828 Объявляет — PROCESS_INFORMATION ProcessInfo = {};
2830 Объявляет — const BOOL bOk = CreateProcessW(nullptr, LPWSTR(*CreateProcArgs), nullptr, nullptr, false, CreateProcFlags, nullptr, nullptr, &StartupInfo, &ProcessInfo);
2833 Если (!bOk)
2835   Объявляет — DWORD LastError = GetLastError();
2836   Объявляет — TCHAR ErrorBuffer[1024];
2837   Вызывает FWindowsPlatformMisc::GetSystemErrorMessage(ErrorBuffer, UE_ARRAY_COUNT(ErrorBuffer), LastError)
2838   Вызывает UE_LOGF(LogCore, Warning, "UTS: Unable to launch the Unreal Trace Server with '%ls'. %ls Error: 0x%X (%u)", *CreateProcArgs, ErrorBuffer, LastError, LastError)
2839   Возвращает false
2842 Объявляет — bool bSuccess = false;
2843 Если (WaitForSingleObject(ProcessInfo.hProcess, 5000) == WAIT_TIMEOUT)
2845   Вызывает UE_LOGF(LogCore, Warning, "UTS: Timed out waiting for the Unreal Trace Server process to start")
2847 Иначе
2849   Объявляет — DWORD ExitCode = 0x0000'a9e0;
2850   Вызывает GetExitCodeProcess(ProcessInfo.hProcess, &ExitCode)
2851   Если (ExitCode)
2853     Вызывает UE_LOGF(LogCore, Warning, "UTS: Unreal Trace Server process returned an error (0x%08x)", ExitCode)
2855   Иначе
2857     Если (Command == ELaunchTraceServerCommand::Kill)
2859       Вызывает UE_LOGF(LogCore, Log, "UTS: Unreal Trace Server was stopped")
2861     Иначе
2863       Вызывает UE_LOGF(LogCore, Log, "UTS: Unreal Trace Server launched successfully")
2865     Записывает в bSuccess значение true
2869 Вызывает CloseHandle(ProcessInfo.hProcess)
2870 Вызывает CloseHandle(ProcessInfo.hThread)
2872 Возвращает bSuccess
```

<a id="sym-1201982"></a>

## LaunchTraceServerCommand

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2877 · function

```
bool LaunchTraceServerCommand(ELaunchTraceServerCommand Command,bool bAddSponsor)
```

AST · строки 2877–2963

```
2879 Ветка препроцессора — #if USING_THREAD_SANITISER
2881   Возвращает false
2882   Ветка препроцессора — #else // !USING_THREAD_SANITISER
2884     Объявляет — TAnsiStringBuilder<320> BinPath;
2885     Операция — BinPath << TCHAR_TO_UTF8(*FPaths::EngineDir())
2886     Ветка препроцессора — #if PLATFORM_UNIX
2887       Операция — BinPath << "Binaries/Linux/UnrealTraceServer"
2888       Ветка препроцессора — #elif PLATFORM_MAC
2889         Операция — BinPath << "Binaries/Mac/UnrealTraceServer"
2891     Вызывает BinPath.ToString()
2893     Если (access(*BinPath, F_OK) < 0)
2895       Вызывает UE_LOGF(LogCore, Display, "UTS: The Unreal Trace Server binary is not available ('%ls')", ANSI_TO_TCHAR(*BinPath))
2896       Возвращает false
2899     Объявляет — TAnsiStringBuilder<64> ForkArg;
2900     Объявляет — TAnsiStringBuilder<64> SponsorArg;
2901     Если (Command == ELaunchTraceServerCommand::Fork)
2903       Операция — ForkArg << "fork"
2905     Иначе
2905       Если (Command == ELaunchTraceServerCommand::Kill)
2907         Операция — ForkArg << "kill"
2909     Если (bAddSponsor)
2911       Операция — SponsorArg << "--sponsor=" << FPlatformProcess::GetCurrentProcessId()
2913     Вызывает ForkArg.ToString()
2914     Вызывает SponsorArg.ToString()
2916     Объявляет — pid_t UtsPid = fork();
2917     Если (UtsPid < 0)
2919       Вызывает UE_LOGF(LogCore, Warning, "UTS: Unable to fork (errno: %d)", errno)
2920       Возвращает false
2922     Иначе
2922       Если (UtsPid == 0)
2925         Объявляет — char* Args[] = { BinPath.GetData(), ForkArg.GetData(), SponsorArg.GetData(), nullptr };
2926         Объявляет — extern char** environ;
2927         Вызывает execve(*BinPath, Args, environ)
2928         Вызывает _exit(0x80 | (errno & 0x7f))
2932     Объявляет — int32 WaitStatus = 0;
2933     Тело цикла — do
2935       Объявляет — int32 WaitRet = waitpid(UtsPid, &WaitStatus, 0);
2936       Если (WaitRet < 0)
2938         Вызывает UE_LOGF(LogCore, Warning, "UTS: waitpid() error (errno: %d)", errno)
2939         Возвращает false
2933     Условие продолжения — (!WIFEXITED(WaitStatus))
2944     Объявляет — int32 UtsRet = WEXITSTATUS(WaitStatus);
2945     Если (UtsRet)
2947       Вызывает UE_LOGF(LogCore, Warning, "UTS: Unreal Trace Server process returned an error (0x%08x)", UtsRet)
2948       Возвращает false
2950     Иначе
2952       Если (Command == ELaunchTraceServerCommand::Kill)
2954         Вызывает UE_LOGF(LogCore, Log, "UTS: Unreal Trace Server was stopped")
2956       Иначе
2958         Вызывает UE_LOGF(LogCore, Log, "UTS: Unreal Trace Server launched successfully")
2960       Возвращает true
```

<a id="sym-1201983"></a>

## FTraceServerControls::Start

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2967 · function

```
bool FTraceServerControls::Start()
```

Возвращает результат LaunchTraceServerCommand с аргументами ELaunchTraceServerCommand::Fork, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2967–2970

```
2969 Возвращает LaunchTraceServerCommand(ELaunchTraceServerCommand::Fork, true)
```

<a id="sym-1201984"></a>

## FTraceServerControls::Stop

Source/Runtime/Core/Private/ProfilingDebugging/TraceAuxiliary.cpp, строка 2973 · function

```
bool FTraceServerControls::Stop()
```

Возвращает результат LaunchTraceServerCommand с аргументами ELaunchTraceServerCommand::Kill, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2973–2976

```
2975 Возвращает LaunchTraceServerCommand(ELaunchTraceServerCommand::Kill, false)
```

<a id="sym-1201985"></a>

## FBacktracer::FBacktracer

Source/Runtime/Core/Private/ProfilingDebugging/Unix/UnixCallstackTrace.cpp, строка 20 · prototype

```
FBacktracer::FBacktracer(FMalloc * InMalloc)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187333) · [вариант 2](symbols-1195.md#sym-1194414) · [вариант 3](symbols-1202.md#sym-1201559) · [вариант 4](symbols-1202.md#sym-1201578) · [вариант 5](symbols-1202.md#sym-1201989)

<a id="sym-1201986"></a>

## FBacktracer::~FBacktracer

Source/Runtime/Core/Private/ProfilingDebugging/Unix/UnixCallstackTrace.cpp, строка 21 · prototype

```
FBacktracer::~FBacktracer()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187334) · [вариант 2](symbols-1195.md#sym-1194415) · [вариант 3](symbols-1202.md#sym-1201560) · [вариант 4](symbols-1202.md#sym-1201579) · [вариант 5](symbols-1202.md#sym-1201990)

<a id="sym-1201987"></a>

## FBacktracer::Get

Source/Runtime/Core/Private/ProfilingDebugging/Unix/UnixCallstackTrace.cpp, строка 22 · prototype

```
FBacktracer * FBacktracer::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187335) · [вариант 2](symbols-1195.md#sym-1194416) · [вариант 3](symbols-1202.md#sym-1201561) · [вариант 4](symbols-1202.md#sym-1201580) · [вариант 5](symbols-1202.md#sym-1201991)

<a id="sym-1201988"></a>

## FBacktracer::GetBacktraceId

Source/Runtime/Core/Private/ProfilingDebugging/Unix/UnixCallstackTrace.cpp, строка 23 · prototype

```
uint32 FBacktracer::GetBacktraceId(void * ReturnAddress)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187337) · [вариант 2](symbols-1195.md#sym-1194418) · [вариант 3](symbols-1202.md#sym-1201992)

<a id="sym-1201989"></a>

## FBacktracer::FBacktracer

Source/Runtime/Core/Private/ProfilingDebugging/Unix/UnixCallstackTrace.cpp, строка 35 · function

```
FBacktracer::FBacktracer(FMalloc * InMalloc)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_CALLSTACK_TRACE_ENABLED
```

AST · строки 35–40

```
36 Инициализирует — : Malloc(InMalloc) , CallstackTracer(InMalloc)
39 Записывает в Instance значение this
```

<a id="sym-1201990"></a>

## FBacktracer::~FBacktracer

Source/Runtime/Core/Private/ProfilingDebugging/Unix/UnixCallstackTrace.cpp, строка 43 · function

```
FBacktracer::~FBacktracer()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_CALLSTACK_TRACE_ENABLED
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1201991"></a>

## FBacktracer::Get

Source/Runtime/Core/Private/ProfilingDebugging/Unix/UnixCallstackTrace.cpp, строка 48 · function

```
FBacktracer * FBacktracer::Get()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_CALLSTACK_TRACE_ENABLED
```

AST · строки 48–51

```
50 Возвращает Instance
```

<a id="sym-1201992"></a>

## FBacktracer::GetBacktraceId

Source/Runtime/Core/Private/ProfilingDebugging/Unix/UnixCallstackTrace.cpp, строка 62 · function

```
uint32 FBacktracer::GetBacktraceId(void * ReturnAddress)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_CALLSTACK_TRACE_ENABLED
```

AST · строки 62–117

```
64 Ветка препроцессора — #if !UE_BUILD_SHIPPING
65   Объявляет — uint64 StackFrames[UE_CALLSTACK_TRACE_MAX_FRAMES];
66   Ветка препроцессора — #if UE_CALLSTACK_TRACE_UNIX_USE_STACK_FRAMES_WALKING
70     Объявляет — uint32 NumStackFrames = FPlatformStackWalk::CaptureStackBackTraceViaFramePointerWalking(StackFrames, UE_ARRAY_COUNT(StackFrames));
71     Если (NumStackFrames < GMinFramesForFramePointerWalking)
73       Записывает в NumStackFrames значение FPlatformStackWalk::CaptureStackBackTrace(StackFrames, UE_ARRAY_COUNT(StackFrames))
75     Ветка препроцессора — #else
76       Объявляет — int32 NumStackFrames = FPlatformStackWalk::CaptureStackBackTrace(StackFrames, UE_ARRAY_COUNT(StackFrames));
78   Если (NumStackFrames > 0)
80     Объявляет — FCallstackTracer::FBacktraceEntry BacktraceEntry;
81     Объявляет — uint64 BacktraceId = 0;
82     Объявляет — uint32 FrameIdx = 0;
83     Объявляет — bool bUseAddress = false;
84     Цикл — for (int32 Index = 0; Index < NumStackFrames; Index++)
86       Если (!bUseAddress)
89         Если (StackFrames[Index] == (uint64)ReturnAddress)
91           Записывает в bUseAddress значение true
94       Если (bUseAddress || NumStackFrames == 1)
96         Объявляет — uint64 RetAddr = StackFrames[Index];
97         Записывает в StackFrames[FrameIdx++] значение RetAddr
100         Обновляет BacktraceId операцией += с RetAddr
101         Обновляет BacktraceId операцией *= с 0x30be8efa499c249dull
106     Записывает в BacktraceEntry.Hash значение BacktraceId
107     Записывает в BacktraceEntry.FrameCount значение FrameIdx
108     Записывает в BacktraceEntry.Frames значение StackFrames
112     Возвращает CallstackTracer.AddCallstack(BacktraceEntry)
116 Возвращает 0
```

<a id="sym-1201993"></a>

## Modules_Initialize

Source/Runtime/Core/Private/ProfilingDebugging/Unix/UnixCallstackTrace.cpp, строка 120 · prototype

```
void Modules_Initialize()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 140](symbols-1188.md#sym-1187340) · [строка 130](symbols-1195.md#sym-1194421) · [строка 1036](symbols-1202.md#sym-1201588) · [строка 141](symbols-1202.md#sym-1201995)

<a id="sym-1201994"></a>

## CallstackTrace_CreateInternal

Source/Runtime/Core/Private/ProfilingDebugging/Unix/UnixCallstackTrace.cpp, строка 123 · function

```
void CallstackTrace_CreateInternal(FMalloc * Malloc)
```

AST · строки 123–133

```
125 Если (FBacktracer::Get() != nullptr)
127   Завершает вызов без значения
131 Объявляет — void* Alloc = Malloc->Malloc(sizeof(FBacktracer), alignof(FBacktracer));
132 Операция — new (Alloc) FBacktracer(Malloc)
```

<a id="sym-1201995"></a>

## CallstackTrace_InitializeInternal

Source/Runtime/Core/Private/ProfilingDebugging/Unix/UnixCallstackTrace.cpp, строка 136 · function

```
void CallstackTrace_InitializeInternal()
```

AST · строки 136–144

```
138 Если (FBacktracer* Instance = FBacktracer::Get())
140   Ветка препроцессора — #if !UE_BUILD_SHIPPING
141     Вызывает Modules_Initialize()
```

<a id="sym-1201996"></a>

## CallstackTrace_GetCurrentId

Source/Runtime/Core/Private/ProfilingDebugging/Unix/UnixCallstackTrace.cpp, строка 147 · function

```
uint32 CallstackTrace_GetCurrentId()
```

AST · строки 147–161

```
149 Если (!UE_TRACE_CHANNELEXPR_IS_ENABLED(CallstackChannel))
151   Возвращает 0
154 Объявляет — void* ReturnAddress = PLATFORM_RETURN_ADDRESS_FOR_CALLSTACKTRACING();
155 Если (FBacktracer* Instance = FBacktracer::Get())
157   Возвращает Instance->GetBacktraceId(ReturnAddress)
160 Возвращает 0
```

<a id="sym-1201997"></a>

## MemoryTrace_CreateInternal

Source/Runtime/Core/Private/ProfilingDebugging/Unix/UnixMemoryTrace.cpp, строка 12 · prototype

```
FMalloc * MemoryTrace_CreateInternal(FMalloc *,int,const ANSICHAR * const *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 30](symbols-1188.md#sym-1187404)

<a id="sym-1201998"></a>

## MemoryTrace_Create

Source/Runtime/Core/Private/ProfilingDebugging/Unix/UnixMemoryTrace.cpp, строка 15 · function

```
FMalloc * MemoryTrace_Create(FMalloc * InMalloc)
```

AST · строки 15–46

```
17 Если (FILE* CmdLineFile = fopen("/proc/self/cmdline", "r"))
19   Объявляет — const char* ArgV[255] = {};
20   Объявляет — int32 ArgC = 0;
22   Объявляет — char * Arg = nullptr;
23   Объявляет — size_t Size = 0;
24   Цикл с условием — while (getdelim(&Arg, &Size, 0, CmdLineFile) != -1)
26     Записывает в ArgV[ArgC++] значение Arg
27     Записывает в Arg значение nullptr
29   Если (Arg != nullptr)
31     Вызывает free(Arg)
33   Вызывает fclose(CmdLineFile)
35   Объявляет — FMalloc* OutMalloc = MemoryTrace_CreateInternal(InMalloc, ArgC, ArgV);
38   Цикл с условием — while (ArgC > 0)
40     Вызывает free((void*)ArgV[--ArgC])
43   Возвращает OutMalloc
45 Возвращает InMalloc
```

<a id="sym-1201999"></a>

## Modules_Initialize

Source/Runtime/Core/Private/ProfilingDebugging/Unix/UnixModuleDiagnostics.cpp, строка 17 · function

```
void Modules_Initialize()
```

AST с фрагментами · строки 17–93

```
19 Ветка препроцессора — #if !UE_BUILD_SHIPPING
20   Объявляет — using namespace UE::Trace;
22   Объявляет — constexpr uint32 SizeOfSymbolFormatString = 5;
23   Операция — UE_TRACE_LOG(Diagnostics, ModuleInit, ModuleChannel, sizeof(ANSICHAR) * SizeOfSymbolFormatString) << ModuleInit.SymbolFormat("dwarf", SizeOfSymbolFormatString) << ModuleInit.ModuleBaseShift(uint8(0))
27   Объявляет — HeapId ProgramHeapId = MemoryTrace_HeapSpec(EMemoryTraceRootHeap::SystemMemory, TEXT("Program"), EMemoryTraceHeapFlags::NeverFrees);
29   Объявляет — auto IterateCallback = [](struct dl_phdr_info *Info, size_t /*size*/, void *Data) { int32 TotalMemSize = 0; uint64 RealBase = Info->dlpi_addr; bool bRealBaseSet = false; constexpr uint32 GNUSectionNameSize = 4; constexpr uint32 BuildIdSize = 20; uint8 BuildId[BuildIdSize] = {0}; FMemory::Memzero(BuildId, BuildIdSize); bool bBuildIdSet = false; for (int SectionIdx = 0; SectionIdx < Info->dlpi_phnum; SectionIdx++) { TotalMemSize += Info->dlpi_phdr[SectionIdx].p_memsz; uint64 Offset = Info->dlpi_addr + Info->dlpi_phdr[SectionIdx].p_vaddr; uint32 Type = Info->dlpi_phdr[SectionIdx].p_type; if (!bRealBaseSet && Type == PT_LOAD) { RealBase = Offset; bRealBaseSet = true; } if (!bBuildIdSet && Type == PT_NOTE) { ElfW(Nhdr)* Note = (ElfW(Nhdr)*)Offset; char* NoteName = (char*)Note + sizeof(ElfW(Nhdr)); uint8* NoteDesc = (uint8*)Note + sizeof(ElfW(Nhdr)) + Note->n_namesz; if (Note->n_namesz == GNUSectionNameSize && Note->n_type == NT_GNU_BUILD_ID && strcmp(NoteName, ELF_NOTE_GNU) == 0) { FMemory::Memcpy(BuildId, NoteDesc, FMath::Min(BuildIdSize, Note->n_descsz)); bBuildIdSet = true; } } } // Record the full path so things can be found later FString ImageName = FString(Info->dlpi_name); if (ImageName.IsEmpty()) { ImageName = FPlatformProcess::ExecutablePath(); } UE_TRACE_LOG(Diagnostics, ModuleLoad, ModuleChannel, sizeof(TCHAR) * ImageName.Len() + BuildIdSize) << ModuleLoad.Name(*ImageName, ImageName.Len()) << ModuleLoad.Base(RealBase) << ModuleLoad.Size(TotalMemSize) << ModuleLoad.ImageId(BuildId, BuildIdSize); #if UE_MEMORY_TRACE_ENABLED { UE_TRACE_METADATA_CLEAR_SCOPE(); LLM(UE_MEMSCOPE(ELLMTag::ProgramSize)); MemoryTrace_Alloc(RealBase, TotalMemSize, 1); HeapId ProgramHeapId = *(HeapId*)Data; MemoryTrace_MarkAllocAsHeap(RealBase, ProgramHeapId); MemoryTrace_Alloc(RealBase, TotalMemSize, 1); } #endif // UE_MEMORY_TRACE_ENABLED return 0; };
91   Вызывает dl_iterate_phdr(IterateCallback, &ProgramHeapId)
```

<a id="sym-1202000"></a>

## Modules_Initialize::__anon55794e450102

Source/Runtime/Core/Private/ProfilingDebugging/Unix/UnixModuleDiagnostics.cpp, строка 30 · function

```
Modules_Initialize::__anon55794e450102(struct dl_phdr_info *Info, size_t , void *Data)
```

Лямбда AST с фрагментами · строки 30–90

```
29 Захват лямбды — []
31 Объявляет — int32 TotalMemSize = 0;
32 Объявляет — uint64 RealBase = Info->dlpi_addr;
33 Объявляет — bool bRealBaseSet = false;
35 Объявляет — constexpr uint32 GNUSectionNameSize = 4;
36 Объявляет — constexpr uint32 BuildIdSize = 20;
37 Объявляет — uint8 BuildId[BuildIdSize] = {0};
38 Вызывает FMemory::Memzero(BuildId, BuildIdSize)
39 Объявляет — bool bBuildIdSet = false;
40 Цикл — for (int SectionIdx = 0; SectionIdx < Info->dlpi_phnum; SectionIdx++)
42   Обновляет TotalMemSize операцией += с Info->dlpi_phdr[SectionIdx].p_memsz
44   Объявляет — uint64 Offset = Info->dlpi_addr + Info->dlpi_phdr[SectionIdx].p_vaddr;
45   Объявляет — uint32 Type = Info->dlpi_phdr[SectionIdx].p_type;
47   Если (!bRealBaseSet && Type == PT_LOAD)
49     Записывает в RealBase значение Offset
50     Записывает в bRealBaseSet значение true
52   Если (!bBuildIdSet && Type == PT_NOTE)
54     Операция — ElfW(Nhdr)* Note = (ElfW(Nhdr)*)Offset
55     Объявляет — char* NoteName = (char*)Note + sizeof(ElfW(Nhdr));
56     Объявляет — uint8* NoteDesc = (uint8*)Note + sizeof(ElfW(Nhdr)) + Note->n_namesz;
57     Если (Note->n_namesz == GNUSectionNameSize && Note->n_type == NT_GNU_BUILD_ID && strcmp(NoteName, ELF_NOTE_GNU) == 0)
59       Вызывает FMemory::Memcpy(BuildId, NoteDesc, FMath::Min(BuildIdSize, Note->n_descsz))
60       Записывает в bBuildIdSet значение true
66 Объявляет — FString ImageName = FString(Info->dlpi_name);
67 Если (ImageName.IsEmpty())
69   Записывает в ImageName значение FPlatformProcess::ExecutablePath()
72 Операция — UE_TRACE_LOG(Diagnostics, ModuleLoad, ModuleChannel, sizeof(TCHAR) * ImageName.Len() + BuildIdSize) << ModuleLoad.Name(*ImageName, ImageName.Len()) << ModuleLoad.Base(RealBase) << ModuleLoad.Size(TotalMemSize) << ModuleLoad.ImageId(BuildId, BuildIdSize)
78 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
80   Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
81   Вызывает LLM(UE_MEMSCOPE(ELLMTag::ProgramSize))
82   Вызывает MemoryTrace_Alloc(RealBase, TotalMemSize, 1)
83   Объявляет — HeapId ProgramHeapId = *(HeapId*)Data;
84   Вызывает MemoryTrace_MarkAllocAsHeap(RealBase, ProgramHeapId)
85   Вызывает MemoryTrace_Alloc(RealBase, TotalMemSize, 1)
89 Возвращает 0
```

