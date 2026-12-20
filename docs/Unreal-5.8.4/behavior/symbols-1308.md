# Записи 1307001–1308000

[По модулям](README.md) · [Предыдущий том](symbols-1307.md) · [Следующий том](symbols-1309.md)

<a id="sym-1307001"></a>

## FAccumulatedParticlePerfStats_GT::Reset

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 27 · prototype

```
void FAccumulatedParticlePerfStats_GT::Reset()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342933)

<a id="sym-1307002"></a>

## FAccumulatedParticlePerfStats_GT::Tick

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 28 · prototype

```
void FAccumulatedParticlePerfStats_GT::Tick(FParticlePerfStats & Stats)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342934)

<a id="sym-1307003"></a>

## FAccumulatedParticlePerfStats_GT::GetTotalCycles

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 31 · function

```
uint64 FAccumulatedParticlePerfStats_GT::GetTotalCycles() const
```

Возвращает результат AccumulatedStats.GetTotalCycles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает AccumulatedStats.GetTotalCycles()
```

<a id="sym-1307004"></a>

## FAccumulatedParticlePerfStats_GT::GetTotalCycles_GTOnly

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 32 · function

```
uint64 FAccumulatedParticlePerfStats_GT::GetTotalCycles_GTOnly() const
```

Возвращает результат AccumulatedStats.GetTotalCycles_GTOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает AccumulatedStats.GetTotalCycles_GTOnly()
```

<a id="sym-1307005"></a>

## FAccumulatedParticlePerfStats_GT::GetPerFrameAvgCycles

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 35 · function

```
uint64 FAccumulatedParticlePerfStats_GT::GetPerFrameAvgCycles() const
```

AST · строки 35–35

```
35 Возвращает NumFrames > 0 ? AccumulatedStats.GetTotalCycles() / NumFrames : 0
```

<a id="sym-1307006"></a>

## FAccumulatedParticlePerfStats_GT::GetPerFrameAvgCycles_GTOnly

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 36 · function

```
uint64 FAccumulatedParticlePerfStats_GT::GetPerFrameAvgCycles_GTOnly() const
```

AST · строки 36–36

```
36 Возвращает NumFrames > 0 ? AccumulatedStats.GetTotalCycles_GTOnly() / NumFrames : 0
```

<a id="sym-1307007"></a>

## FAccumulatedParticlePerfStats_GT::GetPerFrameMaxCycles

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 38 · function

```
uint64 FAccumulatedParticlePerfStats_GT::GetPerFrameMaxCycles(int32 Index=0) const
```

Возвращает результат индексирования MaxPerFrameTotalCycles значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MaxPerFrameTotalCycles.

AST · строки 38–38

```
38 Возвращает MaxPerFrameTotalCycles[Index]
```

<a id="sym-1307008"></a>

## FAccumulatedParticlePerfStats_GT::GetPerFrameAvg

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 41 · function

```
float FAccumulatedParticlePerfStats_GT::GetPerFrameAvg() const
```

AST · строки 41–41

```
41 Возвращает float(FPlatformTime::ToMilliseconds64(GetPerFrameAvgCycles()) * 1000.0)
```

<a id="sym-1307009"></a>

## FAccumulatedParticlePerfStats_GT::GetPerFrameAvg_GTOnly

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 42 · function

```
float FAccumulatedParticlePerfStats_GT::GetPerFrameAvg_GTOnly() const
```

AST · строки 42–42

```
42 Возвращает float(FPlatformTime::ToMilliseconds64(GetPerFrameAvgCycles_GTOnly()) * 1000.0)
```

<a id="sym-1307010"></a>

## FAccumulatedParticlePerfStats_GT::GetPerFrameMax

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 44 · function

```
float FAccumulatedParticlePerfStats_GT::GetPerFrameMax(int32 Index=0) const
```

AST · строки 44–44

```
44 Возвращает float(FPlatformTime::ToMilliseconds64(GetPerFrameMaxCycles(Index)) * 1000.0)
```

<a id="sym-1307011"></a>

## FAccumulatedParticlePerfStats_GT::GetPerInstanceAvgCycles

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 47 · function

```
uint64 FAccumulatedParticlePerfStats_GT::GetPerInstanceAvgCycles() const
```

Возвращает результат AccumulatedStats.GetPerInstanceAvgCycles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает AccumulatedStats.GetPerInstanceAvgCycles()
```

<a id="sym-1307012"></a>

## FAccumulatedParticlePerfStats_GT::GetPerInstanceMaxCycles

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 49 · function

```
uint64 FAccumulatedParticlePerfStats_GT::GetPerInstanceMaxCycles(int32 Index=0) const
```

Возвращает результат индексирования MaxPerInstanceCycles значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MaxPerInstanceCycles.

AST · строки 49–49

```
49 Возвращает MaxPerInstanceCycles[Index]
```

<a id="sym-1307013"></a>

## FAccumulatedParticlePerfStats_GT::GetPerInstanceAvg

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 52 · function

```
float FAccumulatedParticlePerfStats_GT::GetPerInstanceAvg() const
```

AST · строки 52–52

```
52 Возвращает float(FPlatformTime::ToMilliseconds64(GetPerInstanceAvgCycles()) * 1000.0)
```

<a id="sym-1307014"></a>

## FAccumulatedParticlePerfStats_GT::GetPerInstanceAvg_GTOnly

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 53 · function

```
float FAccumulatedParticlePerfStats_GT::GetPerInstanceAvg_GTOnly() const
```

AST · строки 53–53

```
53 Возвращает float(FPlatformTime::ToMilliseconds64(AccumulatedStats.GetPerInstanceAvgCycles_GTOnly()) * 1000.0)
```

<a id="sym-1307015"></a>

## FAccumulatedParticlePerfStats_GT::GetPerInstanceMax

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 55 · function

```
float FAccumulatedParticlePerfStats_GT::GetPerInstanceMax(int32 Index=0) const
```

AST · строки 55–55

```
55 Возвращает float(FPlatformTime::ToMilliseconds64(GetPerInstanceMaxCycles(Index)) * 1000.0)
```

<a id="sym-1307016"></a>

## FAccumulatedParticlePerfStats_RT::FAccumulatedParticlePerfStats_RT

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 66 · prototype

```
FAccumulatedParticlePerfStats_RT::FAccumulatedParticlePerfStats_RT()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342935)

<a id="sym-1307017"></a>

## FAccumulatedParticlePerfStats_RT::Reset

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 67 · prototype

```
void FAccumulatedParticlePerfStats_RT::Reset()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342936)

<a id="sym-1307018"></a>

## FAccumulatedParticlePerfStats_RT::Tick

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 68 · prototype

```
void FAccumulatedParticlePerfStats_RT::Tick(FParticlePerfStats & Stats)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342937)

<a id="sym-1307019"></a>

## FAccumulatedParticlePerfStats_RT::GetTotalCycles

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 71 · function

```
uint64 FAccumulatedParticlePerfStats_RT::GetTotalCycles() const
```

Возвращает результат AccumulatedStats.GetTotalCycles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает AccumulatedStats.GetTotalCycles()
```

<a id="sym-1307020"></a>

## FAccumulatedParticlePerfStats_RT::GetPerFrameAvgCycles

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 74 · function

```
uint64 FAccumulatedParticlePerfStats_RT::GetPerFrameAvgCycles() const
```

AST · строки 74–74

```
74 Возвращает NumFrames > 0 ? AccumulatedStats.GetTotalCycles() / NumFrames : 0
```

<a id="sym-1307021"></a>

## FAccumulatedParticlePerfStats_RT::GetPerFrameMaxCycles

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 76 · function

```
uint64 FAccumulatedParticlePerfStats_RT::GetPerFrameMaxCycles(int32 Index=0) const
```

Возвращает результат индексирования MaxPerFrameTotalCycles значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MaxPerFrameTotalCycles.

AST · строки 76–76

```
76 Возвращает MaxPerFrameTotalCycles[Index]
```

<a id="sym-1307022"></a>

## FAccumulatedParticlePerfStats_RT::GetPerFrameAvg

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 79 · function

```
float FAccumulatedParticlePerfStats_RT::GetPerFrameAvg() const
```

AST · строки 79–79

```
79 Возвращает float(FPlatformTime::ToMilliseconds64(GetPerFrameAvgCycles()) * 1000.0)
```

<a id="sym-1307023"></a>

## FAccumulatedParticlePerfStats_RT::GetPerFrameMax

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 81 · function

```
float FAccumulatedParticlePerfStats_RT::GetPerFrameMax(int32 Index=0) const
```

AST · строки 81–81

```
81 Возвращает float(FPlatformTime::ToMilliseconds64(GetPerFrameMaxCycles(Index)) * 1000.0)
```

<a id="sym-1307024"></a>

## FAccumulatedParticlePerfStats_RT::GetPerInstanceAvgCycles

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 84 · function

```
uint64 FAccumulatedParticlePerfStats_RT::GetPerInstanceAvgCycles() const
```

Возвращает результат AccumulatedStats.GetPerInstanceAvgCycles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает AccumulatedStats.GetPerInstanceAvgCycles()
```

<a id="sym-1307025"></a>

## FAccumulatedParticlePerfStats_RT::GetPerInstanceMaxCycles

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 86 · function

```
uint64 FAccumulatedParticlePerfStats_RT::GetPerInstanceMaxCycles(int32 Index=0) const
```

Возвращает результат индексирования MaxPerInstanceCycles значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MaxPerInstanceCycles.

AST · строки 86–86

```
86 Возвращает MaxPerInstanceCycles[Index]
```

<a id="sym-1307026"></a>

## FAccumulatedParticlePerfStats_RT::GetPerInstanceAvg

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 89 · function

```
float FAccumulatedParticlePerfStats_RT::GetPerInstanceAvg() const
```

AST · строки 89–89

```
89 Возвращает float(FPlatformTime::ToMilliseconds64(GetPerInstanceAvgCycles()) * 1000.0)
```

<a id="sym-1307027"></a>

## FAccumulatedParticlePerfStats_RT::GetPerInstanceMax

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 91 · function

```
float FAccumulatedParticlePerfStats_RT::GetPerInstanceMax(int32 Index=0) const
```

AST · строки 91–91

```
91 Возвращает float(FPlatformTime::ToMilliseconds64(GetPerInstanceMaxCycles(Index)) * 1000.0)
```

<a id="sym-1307028"></a>

## FAccumulatedParticlePerfStats_GPU::FAccumulatedParticlePerfStats_GPU

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 102 · prototype

```
FAccumulatedParticlePerfStats_GPU::FAccumulatedParticlePerfStats_GPU()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342938)

<a id="sym-1307029"></a>

## FAccumulatedParticlePerfStats_GPU::Reset

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 103 · prototype

```
void FAccumulatedParticlePerfStats_GPU::Reset()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342939)

<a id="sym-1307030"></a>

## FAccumulatedParticlePerfStats_GPU::Tick

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 104 · prototype

```
void FAccumulatedParticlePerfStats_GPU::Tick(FParticlePerfStats & Stats)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342940)

<a id="sym-1307031"></a>

## FAccumulatedParticlePerfStats_GPU::GetTotalMicroseconds

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 107 · function

```
uint64 FAccumulatedParticlePerfStats_GPU::GetTotalMicroseconds() const
```

Возвращает результат AccumulatedStats.GetTotalMicroseconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает AccumulatedStats.GetTotalMicroseconds()
```

<a id="sym-1307032"></a>

## FAccumulatedParticlePerfStats_GPU::GetPerFrameAvgMicroseconds

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 109 · function

```
uint64 FAccumulatedParticlePerfStats_GPU::GetPerFrameAvgMicroseconds() const
```

AST · строки 109–109

```
109 Возвращает NumFrames > 0 ? AccumulatedStats.GetTotalMicroseconds() / NumFrames : 0
```

<a id="sym-1307033"></a>

## FAccumulatedParticlePerfStats_GPU::GetPerFrameMaxMicroseconds

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 110 · function

```
uint64 FAccumulatedParticlePerfStats_GPU::GetPerFrameMaxMicroseconds(int32 Index=0) const
```

Возвращает результат индексирования MaxPerFrameTotalMicroseconds значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MaxPerFrameTotalMicroseconds.

AST · строки 110–110

```
110 Возвращает MaxPerFrameTotalMicroseconds[Index]
```

<a id="sym-1307034"></a>

## FAccumulatedParticlePerfStats_GPU::GetPerInstanceAvgMicroseconds

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 112 · function

```
uint64 FAccumulatedParticlePerfStats_GPU::GetPerInstanceAvgMicroseconds() const
```

Возвращает результат AccumulatedStats.GetPerInstanceAvgMicroseconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает AccumulatedStats.GetPerInstanceAvgMicroseconds()
```

<a id="sym-1307035"></a>

## FAccumulatedParticlePerfStats_GPU::GetPerInstanceMaxMicroseconds

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 113 · function

```
uint64 FAccumulatedParticlePerfStats_GPU::GetPerInstanceMaxMicroseconds(int32 Index=0) const
```

Возвращает результат индексирования MaxPerInstanceMicroseconds значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MaxPerInstanceMicroseconds.

AST · строки 113–113

```
113 Возвращает MaxPerInstanceMicroseconds[Index]
```

<a id="sym-1307036"></a>

## FAccumulatedParticlePerfStats::FAccumulatedParticlePerfStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 119 · prototype

```
FAccumulatedParticlePerfStats::FAccumulatedParticlePerfStats()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342941)

<a id="sym-1307037"></a>

## FAccumulatedParticlePerfStats::Reset

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 121 · prototype

```
void FAccumulatedParticlePerfStats::Reset(bool bSyncWithRT)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342944)

<a id="sym-1307038"></a>

## FAccumulatedParticlePerfStats::ResetGT

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 122 · prototype

```
void FAccumulatedParticlePerfStats::ResetGT()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342942)

<a id="sym-1307039"></a>

## FAccumulatedParticlePerfStats::ResetRT

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 123 · prototype

```
void FAccumulatedParticlePerfStats::ResetRT()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342943)

<a id="sym-1307040"></a>

## FAccumulatedParticlePerfStats::Tick

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 124 · prototype

```
void FAccumulatedParticlePerfStats::Tick(FParticlePerfStats & Stats)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342946)

<a id="sym-1307041"></a>

## FAccumulatedParticlePerfStats::TickRT

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 125 · prototype

```
void FAccumulatedParticlePerfStats::TickRT(FParticlePerfStats & Stats)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342947)

<a id="sym-1307042"></a>

## FAccumulatedParticlePerfStats::AddMax

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 131 · prototype

```
void FAccumulatedParticlePerfStats::AddMax(TArray<uint64,TInlineAllocator<ACCUMULATED_PARTICLE_PERF_STAT_MAX_SAMPLES>> & MaxArray,int64 NewValue)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342948)

<a id="sym-1307043"></a>

## FAccumulatedParticlePerfStats::ResetMaxArray

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 132 · prototype

```
void FAccumulatedParticlePerfStats::ResetMaxArray(TArray<uint64,TInlineAllocator<ACCUMULATED_PARTICLE_PERF_STAT_MAX_SAMPLES>> & MaxArray)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342950)

<a id="sym-1307044"></a>

## FAccumulatedParticlePerfStats::GetGameThreadStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 135 · function

```
FAccumulatedParticlePerfStats_GT & FAccumulatedParticlePerfStats::GetGameThreadStats()
```

Границы Ctags · строки 135–138

```
137 Возвращает GameThreadStats
```

<a id="sym-1307045"></a>

## FAccumulatedParticlePerfStats::GetRenderThreadStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 141 · function

```
FAccumulatedParticlePerfStats_RT & FAccumulatedParticlePerfStats::GetRenderThreadStats(bool bFlushForGameThread=false)
```

Границы Ctags · строки 141–155

```
143 Если ( IsInGameThread() )
145   Если ( bFlushForGameThread )
147     Вызывает FlushRenderingCommands()
150 Иначе
152   Вызывает ensure(IsInRenderingThread())
154 Возвращает RenderThreadStats
```

<a id="sym-1307046"></a>

## FAccumulatedParticlePerfStats::GetGPUStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 158 · function

```
FAccumulatedParticlePerfStats_GPU & FAccumulatedParticlePerfStats::GetGPUStats(bool bFlushForGameThread=false)
```

Границы Ctags · строки 158–172

```
160 Если (IsInGameThread())
162   Если (bFlushForGameThread)
164     Вызывает FlushRenderingCommands()
167 Иначе
169   Вызывает ensure(IsInRenderingThread())
171 Возвращает GPUStats
```

<a id="sym-1307047"></a>

## FParticlePerfStatsListener::~FParticlePerfStatsListener

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 178 · prototype

```
FParticlePerfStatsListener::~FParticlePerfStatsListener()
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1307048"></a>

## FParticlePerfStatsListener::Begin

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 181 · function

```
void FParticlePerfStatsListener::Begin()
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-1307049"></a>

## FParticlePerfStatsListener::End

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 183 · function

```
void FParticlePerfStatsListener::End()
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-1307050"></a>

## FParticlePerfStatsListener::Tick

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 185 · function

```
bool FParticlePerfStatsListener::Tick()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 185–185

```
185 Возвращает true
```

<a id="sym-1307051"></a>

## FParticlePerfStatsListener::TickRT

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 187 · function

```
void FParticlePerfStatsListener::TickRT()
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-1307052"></a>

## FParticlePerfStatsListener::OnAddWorld

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 190 · function

```
void FParticlePerfStatsListener::OnAddWorld(const TWeakObjectPtr<const UWorld> & NewWorld)
```

AST · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-1307053"></a>

## FParticlePerfStatsListener::OnRemoveWorld

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 192 · function

```
void FParticlePerfStatsListener::OnRemoveWorld(const TWeakObjectPtr<const UWorld> & World)
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-1307054"></a>

## FParticlePerfStatsListener::OnAddSystem

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 194 · function

```
void FParticlePerfStatsListener::OnAddSystem(const TWeakObjectPtr<const UFXSystemAsset> & NewSystem)
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-1307055"></a>

## FParticlePerfStatsListener::OnRemoveSystem

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 196 · function

```
void FParticlePerfStatsListener::OnRemoveSystem(const TWeakObjectPtr<const UFXSystemAsset> & System)
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1307056"></a>

## FParticlePerfStatsListener::OnAddComponent

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 198 · function

```
void FParticlePerfStatsListener::OnAddComponent(const TWeakObjectPtr<const UFXSystemComponent> & NewComponent)
```

AST · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-1307057"></a>

## FParticlePerfStatsListener::OnRemoveComponent

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 200 · function

```
void FParticlePerfStatsListener::OnRemoveComponent(const TWeakObjectPtr<const UFXSystemComponent> & Component)
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1307058"></a>

## FParticlePerfStatsListener::NeedsMemoryStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 202 · function

```
bool FParticlePerfStatsListener::NeedsMemoryStats() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–202

```
202 Возвращает false
```

<a id="sym-1307059"></a>

## FParticlePerfStatsListener::NeedsWorldStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 203 · prototype

```
bool FParticlePerfStatsListener::NeedsWorldStats() const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1307060"></a>

## FParticlePerfStatsListener::NeedsSystemStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 204 · prototype

```
bool FParticlePerfStatsListener::NeedsSystemStats() const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1307061"></a>

## FParticlePerfStatsListener::NeedsComponentStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 205 · prototype

```
bool FParticlePerfStatsListener::NeedsComponentStats() const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1307062"></a>

## FParticlePerfStatsListener::AllowOrphaned

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 212 · function

```
bool FParticlePerfStatsListener::AllowOrphaned() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 212–212

```
212 Возвращает false
```

<a id="sym-1307063"></a>

## FParticlePerfStatsManager::GetCurrentWorldStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 229 · function

```
const TMap<TWeakObjectPtr<const UWorld>,TUniquePtr<FParticlePerfStats>> & FParticlePerfStatsManager::GetCurrentWorldStats()
```

Границы Ctags · строки 229–229

```
229 Возвращает WorldToPerfStats
```

<a id="sym-1307064"></a>

## FParticlePerfStatsManager::GetCurrentSystemStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 235 · function

```
const TMap<TWeakObjectPtr<const UFXSystemAsset>,TUniquePtr<FParticlePerfStats>> & FParticlePerfStatsManager::GetCurrentSystemStats()
```

Границы Ctags · строки 235–235

```
235 Возвращает SystemToPerfStats
```

<a id="sym-1307065"></a>

## FParticlePerfStatsManager::GetCurrentComponentStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 242 · function

```
const TMap<TWeakObjectPtr<const UFXSystemComponent>,TUniquePtr<FParticlePerfStats>> & FParticlePerfStatsManager::GetCurrentComponentStats()
```

Границы Ctags · строки 242–242

```
242 Возвращает ComponentToPerfStats
```

<a id="sym-1307066"></a>

## FParticlePerfStatsManager::GetWorldPerfStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 246 · prototype

```
FParticlePerfStats * FParticlePerfStatsManager::GetWorldPerfStats(const UWorld * World)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342915)

<a id="sym-1307067"></a>

## FParticlePerfStatsManager::GetSystemPerfStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 247 · prototype

```
FParticlePerfStats * FParticlePerfStatsManager::GetSystemPerfStats(const UFXSystemAsset * FXAsset)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342916)

<a id="sym-1307068"></a>

## FParticlePerfStatsManager::GetComponentPerfStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 248 · prototype

```
FParticlePerfStats * FParticlePerfStatsManager::GetComponentPerfStats(const UFXSystemComponent * FXComponent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342917)

<a id="sym-1307069"></a>

## FParticlePerfStatsManager::OnStartup

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 250 · prototype

```
void FParticlePerfStatsManager::OnStartup()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342920)

<a id="sym-1307070"></a>

## FParticlePerfStatsManager::OnShutdown

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 251 · prototype

```
void FParticlePerfStatsManager::OnShutdown()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342921)

<a id="sym-1307071"></a>

## FParticlePerfStatsManager::TogglePerfStatsRender

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 253 · prototype

```
void FParticlePerfStatsManager::TogglePerfStatsRender(UWorld * World)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342918)

<a id="sym-1307072"></a>

## FParticlePerfStatsManager::RenderStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 254 · prototype

```
int32 FParticlePerfStatsManager::RenderStats(UWorld * World,class FViewport * Viewport,class FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342919)

<a id="sym-1307073"></a>

## FParticlePerfStatsManager::Reset

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 256 · prototype

```
void FParticlePerfStatsManager::Reset()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342909)

<a id="sym-1307074"></a>

## FParticlePerfStatsManager::Tick

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 257 · prototype

```
void FParticlePerfStatsManager::Tick()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342910)

<a id="sym-1307075"></a>

## FParticlePerfStatsManager::AddListener

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 259 · prototype

```
void FParticlePerfStatsManager::AddListener(FParticlePerfStatsListenerPtr Listener,bool bReset=true)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342905)

<a id="sym-1307076"></a>

## FParticlePerfStatsManager::RemoveListener

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 260 · prototype

```
void FParticlePerfStatsManager::RemoveListener(FParticlePerfStatsListener * Listener)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342906)

<a id="sym-1307077"></a>

## FParticlePerfStatsManager::RemoveListener

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 261 · prototype

```
void FParticlePerfStatsManager::RemoveListener(FParticlePerfStatsListenerPtr Listener)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342907)

<a id="sym-1307078"></a>

## FParticlePerfStatsManager::ForAllWorldStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 270 · function

```
void FParticlePerfStatsManager::ForAllWorldStats(TAction Func)
```

AST · строки 270–277

```
272 Объявляет — FScopeLock Lock(&WorldToPerfStatsGuard);
273 Перебор — for (TPair<TWeakObjectPtr<const UWorld>, TUniquePtr<FParticlePerfStats>>& Pair : WorldToPerfStats)
275   Вызывает Func(Pair.Key, Pair.Value)
```

<a id="sym-1307079"></a>

## FParticlePerfStatsManager::ForAllSystemStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 281 · function

```
void FParticlePerfStatsManager::ForAllSystemStats(TAction Func)
```

AST · строки 281–290

```
283 Ветка препроцессора — #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS
284   Объявляет — FScopeLock Lock(&SystemToPerfStatsGuard);
285   Перебор — for (TPair<TWeakObjectPtr<const UFXSystemAsset>, TUniquePtr<FParticlePerfStats>>& Pair : SystemToPerfStats)
287     Вызывает Func(Pair.Key, Pair.Value)
```

<a id="sym-1307080"></a>

## FParticlePerfStatsManager::ForAllComponentStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 294 · function

```
void FParticlePerfStatsManager::ForAllComponentStats(TAction Func)
```

AST · строки 294–303

```
296 Ветка препроцессора — #if WITH_PER_SYSTEM_PARTICLE_PERF_STATS
297   Объявляет — FScopeLock Lock(&ComponentToPerfStatsGuard);
298   Перебор — for (TPair<TWeakObjectPtr<const UFXSystemComponent>, TUniquePtr<FParticlePerfStats>>& Pair : ComponentToPerfStats)
300     Вызывает Func(Pair.Key, Pair.Value)
```

<a id="sym-1307081"></a>

## FParticlePerfStatsListener_GatherAll::FParticlePerfStatsListener_GatherAll

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 310 · function

```
FParticlePerfStatsListener_GatherAll::FParticlePerfStatsListener_GatherAll(bool bNeedsWorldStats,bool bNeedsSystemStats,bool bNeedsComponentStats)
```

AST · строки 310–314

```
311 Инициализирует — : bGatherWorldStats(bNeedsWorldStats) , bGatherSystemStats(bNeedsSystemStats) , bGatherComponentStats(bNeedsComponentStats)
314 Пустое тело функции.
```

<a id="sym-1307082"></a>

## FParticlePerfStatsListener_GatherAll::~FParticlePerfStatsListener_GatherAll

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 316 · prototype

```
FParticlePerfStatsListener_GatherAll::~FParticlePerfStatsListener_GatherAll()
```

Явное объявление · строки 316–316

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1307083"></a>

## FParticlePerfStatsListener_GatherAll::Begin

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 318 · prototype

```
void FParticlePerfStatsListener_GatherAll::Begin()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342951)

<a id="sym-1307084"></a>

## FParticlePerfStatsListener_GatherAll::End

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 319 · prototype

```
void FParticlePerfStatsListener_GatherAll::End()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342955)

<a id="sym-1307085"></a>

## FParticlePerfStatsListener_GatherAll::Tick

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 320 · prototype

```
bool FParticlePerfStatsListener_GatherAll::Tick()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342957)

<a id="sym-1307086"></a>

## FParticlePerfStatsListener_GatherAll::TickRT

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 321 · prototype

```
void FParticlePerfStatsListener_GatherAll::TickRT()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342959)

<a id="sym-1307087"></a>

## FParticlePerfStatsListener_GatherAll::OnAddWorld

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 323 · prototype

```
void FParticlePerfStatsListener_GatherAll::OnAddWorld(const TWeakObjectPtr<const UWorld> & NewWorld)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342961)

<a id="sym-1307088"></a>

## FParticlePerfStatsListener_GatherAll::OnRemoveWorld

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 324 · prototype

```
void FParticlePerfStatsListener_GatherAll::OnRemoveWorld(const TWeakObjectPtr<const UWorld> & World)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342962)

<a id="sym-1307089"></a>

## FParticlePerfStatsListener_GatherAll::OnAddSystem

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 327 · prototype

```
void FParticlePerfStatsListener_GatherAll::OnAddSystem(const TWeakObjectPtr<const UFXSystemAsset> & NewSystem)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342963)

<a id="sym-1307090"></a>

## FParticlePerfStatsListener_GatherAll::OnRemoveSystem

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 328 · prototype

```
void FParticlePerfStatsListener_GatherAll::OnRemoveSystem(const TWeakObjectPtr<const UFXSystemAsset> & System)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342964)

<a id="sym-1307091"></a>

## FParticlePerfStatsListener_GatherAll::OnAddComponent

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 332 · prototype

```
void FParticlePerfStatsListener_GatherAll::OnAddComponent(const TWeakObjectPtr<const UFXSystemComponent> & NewComponent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342965)

<a id="sym-1307092"></a>

## FParticlePerfStatsListener_GatherAll::OnRemoveComponent

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 333 · prototype

```
void FParticlePerfStatsListener_GatherAll::OnRemoveComponent(const TWeakObjectPtr<const UFXSystemComponent> & Component)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342966)

<a id="sym-1307093"></a>

## FParticlePerfStatsListener_GatherAll::NeedsMemoryStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 336 · function

```
bool FParticlePerfStatsListener_GatherAll::NeedsMemoryStats() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 336–336

```
336 Возвращает true
```

<a id="sym-1307094"></a>

## FParticlePerfStatsListener_GatherAll::NeedsWorldStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 337 · function

```
bool FParticlePerfStatsListener_GatherAll::NeedsWorldStats() const
```

AST · строки 337–337

```
337 Возвращает bGatherWorldStats
```

<a id="sym-1307095"></a>

## FParticlePerfStatsListener_GatherAll::NeedsSystemStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 338 · function

```
bool FParticlePerfStatsListener_GatherAll::NeedsSystemStats() const
```

AST · строки 338–338

```
338 Возвращает bGatherSystemStats
```

<a id="sym-1307096"></a>

## FParticlePerfStatsListener_GatherAll::NeedsComponentStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 339 · function

```
bool FParticlePerfStatsListener_GatherAll::NeedsComponentStats() const
```

AST · строки 339–339

```
339 Возвращает bGatherComponentStats
```

<a id="sym-1307097"></a>

## FParticlePerfStatsListener_GatherAll::DumpStatsToDevice

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 341 · prototype

```
void FParticlePerfStatsListener_GatherAll::DumpStatsToDevice(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342967)

<a id="sym-1307098"></a>

## FParticlePerfStatsListener_GatherAll::DumpStatsToFile

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 342 · prototype

```
void FParticlePerfStatsListener_GatherAll::DumpStatsToFile()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342969)

<a id="sym-1307099"></a>

## FParticlePerfStatsListener_GatherAll::GetStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 345 · prototype

```
FAccumulatedParticlePerfStats * FParticlePerfStatsListener_GatherAll::GetStats(const UWorld * World)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342970)

<a id="sym-1307100"></a>

## FParticlePerfStatsListener_GatherAll::GetStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 347 · function

```
FAccumulatedParticlePerfStats * FParticlePerfStatsListener_GatherAll::GetStats(const UWorld * World)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 347–347

```
347 Возвращает nullptr
```

<a id="sym-1307101"></a>

## FParticlePerfStatsListener_GatherAll::GetStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 350 · prototype

```
FAccumulatedParticlePerfStats * FParticlePerfStatsListener_GatherAll::GetStats(const UFXSystemAsset * System)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342971)

<a id="sym-1307102"></a>

## FParticlePerfStatsListener_GatherAll::GetStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 352 · function

```
FAccumulatedParticlePerfStats * FParticlePerfStatsListener_GatherAll::GetStats(const UFXSystemAsset * System)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 352–352

```
352 Возвращает nullptr
```

<a id="sym-1307103"></a>

## FParticlePerfStatsListener_GatherAll::GetStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 355 · prototype

```
FAccumulatedParticlePerfStats * FParticlePerfStatsListener_GatherAll::GetStats(const UFXSystemComponent * Component)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342972)

<a id="sym-1307104"></a>

## FParticlePerfStatsListener_GatherAll::GetStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 357 · function

```
FAccumulatedParticlePerfStats * FParticlePerfStatsListener_GatherAll::GetStats(const UFXSystemComponent * Component)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 357–357

```
357 Возвращает nullptr
```

<a id="sym-1307105"></a>

## FParticlePerfStatsListener_GatherAll::TickStats_Internal

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 378 · prototype

```
void FParticlePerfStatsListener_GatherAll::TickStats_Internal(TMap<TWeakObjectPtr<T>,TUniquePtr<FAccumulatedParticlePerfStats>> & StatsMap,TFunc Func)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342956)

<a id="sym-1307106"></a>

## FParticlePerfStatsListener_TimedTest::FParticlePerfStatsListener_TimedTest

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 385 · prototype

```
FParticlePerfStatsListener_TimedTest::FParticlePerfStatsListener_TimedTest(int32 NumFrames,bool bInGatherWorldStats,bool bInGatherSystemStats,bool bInGatherComponentStats)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342973)

<a id="sym-1307107"></a>

## FParticlePerfStatsListener_TimedTest::End

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 387 · prototype

```
void FParticlePerfStatsListener_TimedTest::End()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342974)

<a id="sym-1307108"></a>

## FParticlePerfStatsListener_TimedTest::Tick

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 388 · prototype

```
bool FParticlePerfStatsListener_TimedTest::Tick()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342975)

<a id="sym-1307109"></a>

## FParticlePerfStatsListener_TimedTest::AllowOrphaned

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 390 · function

```
bool FParticlePerfStatsListener_TimedTest::AllowOrphaned() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 390–390

```
390 Возвращает true
```

<a id="sym-1307110"></a>

## FParticlePerfStatsListener_CSVProfiler::FParticlePerfStatsListener_CSVProfiler

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 400 · function

```
FParticlePerfStatsListener_CSVProfiler::FParticlePerfStatsListener_CSVProfiler()
```

AST · строки 400–400

```
400 Инициализирует — : FParticlePerfStatsListener_GatherAll(false, true, false)
400 Пустое тело функции.
```

<a id="sym-1307111"></a>

## FParticlePerfStatsListener_CSVProfiler::Tick

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 403 · prototype

```
bool FParticlePerfStatsListener_CSVProfiler::Tick()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342980)

<a id="sym-1307112"></a>

## FParticlePerfStatsListener_CSVProfiler::TickRT

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 404 · prototype

```
void FParticlePerfStatsListener_CSVProfiler::TickRT()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342982)

<a id="sym-1307113"></a>

## FParticlePerfStatsListener_CSVProfiler::End

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 405 · prototype

```
void FParticlePerfStatsListener_CSVProfiler::End()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342984)

<a id="sym-1307114"></a>

## FParticlePerfStatsListener_CSVProfiler::OnCSVStart

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 407 · prototype

```
void FParticlePerfStatsListener_CSVProfiler::OnCSVStart()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342978)

<a id="sym-1307115"></a>

## FParticlePerfStatsListener_CSVProfiler::OnCSVEnd

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 408 · prototype

```
void FParticlePerfStatsListener_CSVProfiler::OnCSVEnd()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342979)

<a id="sym-1307116"></a>

## FParticlePerfStatsListener_DebugRender::FParticlePerfStatsListener_DebugRender

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 422 · function

```
FParticlePerfStatsListener_DebugRender::FParticlePerfStatsListener_DebugRender()
```

AST · строки 422–422

```
422 Инициализирует — : FParticlePerfStatsListener_GatherAll(false, true, false)
422 Пустое тело функции.
```

<a id="sym-1307117"></a>

## FParticlePerfStatsListener_DebugRender::RenderStats

Source/Runtime/Engine/Classes/Particles/ParticlePerfStatsManager.h, строка 423 · prototype

```
int32 FParticlePerfStatsListener_DebugRender::RenderStats(UWorld * World,class FViewport * Viewport,class FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342985)

<a id="sym-1307118"></a>

## UParticleSpriteEmitter::PostLoad

Source/Runtime/Engine/Classes/Particles/ParticleSpriteEmitter.h, строка 33 · prototype

```
void UParticleSpriteEmitter::PostLoad()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341811)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1307119"></a>

## UParticleSpriteEmitter::CreateInstance

Source/Runtime/Engine/Classes/Particles/ParticleSpriteEmitter.h, строка 37 · prototype

```
FParticleEmitterInstance * UParticleSpriteEmitter::CreateInstance(IParticleEmitterInstanceOwner & InComponent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341812)

Комментарий исходника

```
~ Begin UParticleEmitter Interface
```

<a id="sym-1307120"></a>

## UParticleSpriteEmitter::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/ParticleSpriteEmitter.h, строка 38 · prototype

```
void UParticleSpriteEmitter::SetToSensibleDefaults()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341813)

<a id="sym-1307121"></a>

## FParticleSystemLOD::FParticleSystemLOD

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 72 · function

```
GENERATED_USTRUCT_BODY () FParticleSystemLOD::FParticleSystemLOD()
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-1307122"></a>

## FParticleSystemLOD::CreateParticleSystemLOD

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 76 · function

```
FParticleSystemLOD FParticleSystemLOD::CreateParticleSystemLOD()
```

AST · строки 76–80

```
78 Объявляет — FParticleSystemLOD NewLOD;
79 Возвращает NewLOD
```

<a id="sym-1307123"></a>

## FLODSoloTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 90 · prototype

```
FLODSoloTrack::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1307124"></a>

## FNamedEmitterMaterial::FNamedEmitterMaterial

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 102 · function

```
GENERATED_USTRUCT_BODY () FNamedEmitterMaterial::FNamedEmitterMaterial()
```

AST · строки 102–106

```
103 Инициализирует — : Name(NAME_None) , Material(nullptr)
105 Пустое тело функции.
```

<a id="sym-1307125"></a>

## UFXSystemAsset::UFXSystemAsset

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 122 · function

```
UFXSystemAsset::UFXSystemAsset()
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1307126"></a>

## UFXSystemAsset::PrecacheAssetPSOs

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 141 · function

```
void UFXSystemAsset::PrecacheAssetPSOs()
```

Границы Ctags · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-1307127"></a>

## UFXSystemAsset::HasLaunchedPSOPrecaching

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 142 · function

```
const bool UFXSystemAsset::HasLaunchedPSOPrecaching() const
```

AST · строки 142–142

```
142 Возвращает PSOPrecachingLaunched
```

<a id="sym-1307128"></a>

## UFXSystemAsset::GetPrecachePSOsEvent

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 143 · function

```
const FGraphEventRef & UFXSystemAsset::GetPrecachePSOsEvent() const
```

Границы Ctags · строки 143–143

```
143 Возвращает PrecachePSOsEvent
```

<a id="sym-1307129"></a>

## UFXSystemAsset::GetMaterialPSOPrecacheRequestIDs

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 144 · function

```
const TArray<FMaterialPSOPrecacheRequestID> & UFXSystemAsset::GetMaterialPSOPrecacheRequestIDs() const
```

Границы Ctags · строки 144–144

```
144 Возвращает MaterialPSOPrecacheRequestIDs
```

<a id="sym-1307130"></a>

## UFXSystemAsset::IsLoadingPSOCache

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 145 · prototype

```
bool UFXSystemAsset::IsLoadingPSOCache(UMaterialInterface * Material) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343020)

<a id="sym-1307131"></a>

## UFXSystemAsset::LaunchPSOPrecachingInternal

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 149 · prototype

```
void UFXSystemAsset::LaunchPSOPrecachingInternal(const FMaterialInterfacePSOPrecacheParamsList & PSOPrecacheParamsList)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343014)

<a id="sym-1307132"></a>

## UParticleSystem::UParticleSystem

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 167 · function

```
UParticleSystem::UParticleSystem()
```

AST · строки 167–171

```
168 Инициализирует — :OcclusionBoundsMethod(EPSOBM_ParticleBounds)
169 Пустое тело функции.
```

<a id="sym-1307133"></a>

## UParticleSystem::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 426 · prototype

```
void UParticleSystem::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343028)

<a id="sym-1307134"></a>

## UParticleSystem::PreSave

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 428 · prototype

```
void UParticleSystem::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343029)

<a id="sym-1307135"></a>

## UParticleSystem::PostLoad

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 429 · prototype

```
void UParticleSystem::PostLoad()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343031)

<a id="sym-1307136"></a>

## UParticleSystem::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 430 · prototype

```
bool UParticleSystem::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343030)

<a id="sym-1307137"></a>

## UParticleSystem::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 431 · prototype

```
void UParticleSystem::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343036)

<a id="sym-1307138"></a>

## UParticleSystem::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 433 · prototype

```
void UParticleSystem::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343035)

<a id="sym-1307139"></a>

## UParticleSystem::UsesCPUCollision

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 434 · prototype

```
bool UParticleSystem::UsesCPUCollision() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343037)

<a id="sym-1307140"></a>

## UParticleSystem::CanBeClusterRoot

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 435 · prototype

```
bool UParticleSystem::CanBeClusterRoot() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343038)

<a id="sym-1307141"></a>

## UParticleSystem::Serialize

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 436 · prototype

```
void UParticleSystem::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343033)

<a id="sym-1307142"></a>

## UParticleSystem::PrecacheAssetPSOs

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 440 · prototype

```
void UParticleSystem::PrecacheAssetPSOs()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343032)

<a id="sym-1307143"></a>

## UParticleSystem::CanBePooled

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 442 · prototype

```
bool UParticleSystem::CanBePooled() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343039)

<a id="sym-1307144"></a>

## UParticleSystem::UpdateColorModuleClampAlpha

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 445 · prototype

```
void UParticleSystem::UpdateColorModuleClampAlpha(class UParticleModuleColorBase * ColorModule)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343034)

Комментарий исходника

```
@todo document
```

<a id="sym-1307145"></a>

## UParticleSystem::CalculateMaxActiveParticleCounts

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 455 · prototype

```
bool UParticleSystem::CalculateMaxActiveParticleCounts()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343040)

Комментарий исходника

```
CalculateMaxActiveParticleCounts
Determine the maximum active particles that could occur with each emitter.
This is to avoid reallocation during the life of the emitter.

@return	true	if the numbers were determined for each emitter
		false	if not be determined
```

<a id="sym-1307146"></a>

## UParticleSystem::GetParametersUtilized

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 463 · prototype

```
void UParticleSystem::GetParametersUtilized(TArray<TArray<FString>> & ParticleSysParamList,TArray<TArray<FString>> & ParticleParameterList)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343041)

Комментарий исходника

```
Retrieve the parameters associated with this particle system.

@param	ParticleSysParamList	The list of FParticleSysParams used in the system
@param	ParticleParameterList	The list of ParticleParameter distributions used in the system
```

<a id="sym-1307147"></a>

## UParticleSystem::SetupSoloing

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 469 · prototype

```
void UParticleSystem::SetupSoloing()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343042)

Комментарий исходника

```
Setup the soloing information... Obliterates all current soloing.
```

<a id="sym-1307148"></a>

## UParticleSystem::ToggleSoloing

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 478 · prototype

```
bool UParticleSystem::ToggleSoloing(class UParticleEmitter * InEmitter)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343043)

Комментарий исходника

```
Toggle the bIsSoloing flag on the given emitter.

@param	InEmitter		The emitter to toggle.

@return	bool			true if ANY emitters are set to soloing, false if none are.
```

<a id="sym-1307149"></a>

## UParticleSystem::TurnOffSoloing

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 485 · prototype

```
bool UParticleSystem::TurnOffSoloing()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343044)

Комментарий исходника

```
Turn soloing off completely - on every emitter

@return	bool			true if successful, false if not.
```

<a id="sym-1307150"></a>

## UParticleSystem::SetupLODValidity

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 490 · prototype

```
void UParticleSystem::SetupLODValidity()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343045)

Комментарий исходника

```
Editor helper function for setting the LOD validity flags used in Cascade.
```

<a id="sym-1307151"></a>

## UParticleSystem::SetDelay

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 495 · prototype

```
void UParticleSystem::SetDelay(float InDelay)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343046)

Комментарий исходника

```
Set the time to delay spawning the particle system
```

<a id="sym-1307152"></a>

## UParticleSystem::RemoveAllDuplicateModules

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 506 · prototype

```
bool UParticleSystem::RemoveAllDuplicateModules(bool bInMarkForCooker,TMap<UObject *,bool> * OutRemovedModules)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343047)

Комментарий исходника

```
Remove all duplicate modules.

@param	bInMarkForCooker	If true, mark removed objects to not cook out.
@param	OutRemovedModules	Optional map to fill in w/ removed modules...

@return	bool				true if successful, false if not
```

<a id="sym-1307153"></a>

## UParticleSystem::UpdateAllModuleLists

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 511 · prototype

```
void UParticleSystem::UpdateAllModuleLists()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343048)

Комментарий исходника

```
Update all emitter module lists
```

<a id="sym-1307154"></a>

## UParticleSystem::GetCurrentLODMethod

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 514 · prototype

```
enum:ParticleSystemLODMethod UParticleSystem::GetCurrentLODMethod()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343022)

Комментарий исходника

```
Return the currently set LOD method
```

<a id="sym-1307155"></a>

## UParticleSystem::GetLODLevelCount

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 521 · prototype

```
int32 UParticleSystem::GetLODLevelCount()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343023)

Комментарий исходника

```
Return the number of LOD levels for this particle system

@return	The number of LOD levels in the particle system
```

<a id="sym-1307156"></a>

## UParticleSystem::GetLODDistance

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 531 · prototype

```
float UParticleSystem::GetLODDistance(int32 LODLevelIndex)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343024)

Комментарий исходника

```
Return the distance for the given LOD level

@param	LODLevelIndex	The LOD level that the distance is being retrieved for

@return	-1.0f			If the index is invalid
		Distance		The distance set for the LOD level
```

<a id="sym-1307157"></a>

## UParticleSystem::SetCurrentLODMethod

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 538 · prototype

```
void UParticleSystem::SetCurrentLODMethod(ParticleSystemLODMethod InMethod)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343025)

Комментарий исходника

```
Set the LOD method

@param	InMethod		The desired method
```

<a id="sym-1307158"></a>

## UParticleSystem::SetLODDistance

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 549 · prototype

```
bool UParticleSystem::SetLODDistance(int32 LODLevelIndex,float InDistance)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343026)

Комментарий исходника

```
Set the distance for the given LOD index

@param	LODLevelIndex	The LOD level to set the distance of
@param	InDistance		The distance to set

@return	true			If successful
		false			Invalid LODLevelIndex
```

<a id="sym-1307159"></a>

## UParticleSystem::DoesAnyEmitterHaveMotionBlur

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 559 · prototype

```
bool UParticleSystem::DoesAnyEmitterHaveMotionBlur(int32 LODLevelIndex) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343027)

Комментарий исходника

```
Checks if any of the emitters have motion blur at a specific lod level.

@param	LODLevelIndex	The LOD level to check motion blur availability

@return	true			If any emitter has motion blur
		false			None of the emitters have motion blur
```

<a id="sym-1307160"></a>

## UParticleSystem::BuildEmitters

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 564 · prototype

```
void UParticleSystem::BuildEmitters()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343049)

Комментарий исходника

```
Builds all emitters in the particle system.
```

<a id="sym-1307161"></a>

## UParticleSystem::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 567 · function

```
bool UParticleSystem::CanTickInAnyThread()
```

AST · строки 567–574

```
569 Если (!bIsElligibleForAsyncTickComputed)
571   Вызывает ComputeCanTickInAnyThread()
573 Возвращает bIsElligibleForAsyncTick
```

<a id="sym-1307162"></a>

## UParticleSystem::ComputeCanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 576 · prototype

```
void UParticleSystem::ComputeCanTickInAnyThread()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343051)

Комментарий исходника

```
Decide if this psys can tick in any thread, and set bIsElligibleForAsyncTick
```

<a id="sym-1307163"></a>

## UParticleSystem::HasGPUEmitter

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 579 · prototype

```
bool UParticleSystem::HasGPUEmitter() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343053)

Комментарий исходника

```
Returns true if this system contains any GPU emitters.
```

<a id="sym-1307164"></a>

## UParticleSystem::ContainsEmitterType

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 586 · prototype

```
bool UParticleSystem::ContainsEmitterType(UClass * TypeData)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343052)

Комментарий исходника

```
Returns true if this system contains an emitter of the pasesd type. 
@ param TypeData - The emitter type to check for. Must be a child class of UParticleModuleTypeDataBase
```

<a id="sym-1307165"></a>

## UParticleSystem::IsLooping

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 589 · function

```
bool UParticleSystem::IsLooping() const
```

AST · строки 589–589

```
589 Возвращает bAnyEmitterLoopsForever
```

<a id="sym-1307166"></a>

## UParticleSystem::IsImmortal

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 590 · function

```
bool UParticleSystem::IsImmortal() const
```

AST · строки 590–590

```
590 Возвращает bIsImmortal
```

<a id="sym-1307167"></a>

## UParticleSystem::WillBecomeZombie

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 591 · function

```
bool UParticleSystem::WillBecomeZombie() const
```

AST · строки 591–591

```
591 Возвращает bWillBecomeZombie
```

<a id="sym-1307168"></a>

## UParticleSystem::GetHighestSignificance

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 593 · function

```
EParticleSignificanceLevel UParticleSystem::GetHighestSignificance() const
```

AST · строки 593–593

```
593 Возвращает HighestSignificance
```

<a id="sym-1307169"></a>

## UParticleSystem::GetLowestSignificance

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 594 · function

```
EParticleSignificanceLevel UParticleSystem::GetLowestSignificance() const
```

AST · строки 594–594

```
594 Возвращает LowestSignificance
```

<a id="sym-1307170"></a>

## UParticleSystem::ShouldManageSignificance

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 595 · function

```
bool UParticleSystem::ShouldManageSignificance() const
```

AST · строки 595–595

```
595 Возвращает bShouldManageSignificance
```

<a id="sym-1307171"></a>

## UParticleSystem::AllowManagedTicking

Source/Runtime/Engine/Classes/Particles/ParticleSystem.h, строка 597 · function

```
bool UParticleSystem::AllowManagedTicking() const
```

AST · строки 597–597

```
597 Возвращает bAllowManagedTicking
```

<a id="sym-1307172"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 97 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnSystemFinished,class UParticleSystemComponent *,PSystem)
```

Явное объявление · строки 97–97

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSystemFinished,class UParticleSystemComponent *,PSystem). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1307173"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 100 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSystemPreActivationChange,class UParticleSystemComponent *,bool)
```

Явное объявление · строки 100–100

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSystemPreActivationChange,class UParticleSystemComponent *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1307174"></a>

## FParticleSysParam::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 106 · prototype

```
FParticleSysParam::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1307175"></a>

## FParticleSysParam::FParticleSysParam

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 148 · function

```
FParticleSysParam::FParticleSysParam()
```

AST · строки 148–161

```
149 Инициализирует — : ParamType(0) , Scalar(0) , Scalar_Low(0) , Vector(ForceInit) , Vector_Low(ForceInit) , Color(ForceInit) , Actor(NULL) , Material(NULL) , AsyncActorToWorld(FTransform::Identity) , AsyncActorVelocity(FVector::ZeroVector) , bAsyncDataCopyIsValid(false)
160 Пустое тело функции.
```

<a id="sym-1307176"></a>

## FParticleSysParam::UpdateAsyncActorCache

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 163 · function

```
void FParticleSysParam::UpdateAsyncActorCache()
```

AST · строки 163–173

```
165 Вызывает check(IsInGameThread())
166 Если (Actor)
168   Записывает в AsyncActorToWorld значение Actor->ActorToWorld()
169   Записывает в AsyncActorVelocity значение Actor->GetVelocity()
172 Записывает в bAsyncDataCopyIsValid значение true
```

<a id="sym-1307177"></a>

## FParticleSysParam::ResetAsyncActorCache

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 175 · function

```
void FParticleSysParam::ResetAsyncActorCache()
```

AST · строки 175–179

```
177 Вызывает check(IsInGameThread())
178 Записывает в bAsyncDataCopyIsValid значение false
```

<a id="sym-1307178"></a>

## FParticleSysParam::GetAsyncActorToWorld

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 181 · function

```
FTransform FParticleSysParam::GetAsyncActorToWorld() const
```

AST · строки 181–194

```
183 Если (bAsyncDataCopyIsValid)
185   Возвращает AsyncActorToWorld
187 Иначе
187   Если (Actor)
189     Вызывает check(IsInGameThread())
190     Возвращает Actor->ActorToWorld()
193 Возвращает FTransform::Identity
```

<a id="sym-1307179"></a>

## FParticleSysParam::GetAsyncActorVelocity

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 196 · function

```
FVector FParticleSysParam::GetAsyncActorVelocity() const
```

AST · строки 196–209

```
198 Если (bAsyncDataCopyIsValid)
200   Возвращает AsyncActorVelocity
202 Иначе
202   Если (Actor)
204     Вызывает check(IsInGameThread())
205     Возвращает Actor->GetVelocity()
208 Возвращает FVector::ZeroVector
```

<a id="sym-1307180"></a>

## FParticleEventData::FParticleEventData

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 243 · function

```
FParticleEventData::FParticleEventData()
```

AST · строки 243–247

```
244 Инициализирует — : Type(0) , EmitterTime(0)
246 Пустое тело функции.
```

<a id="sym-1307181"></a>

## FParticleExistingData::FParticleExistingData

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 261 · function

```
FParticleExistingData::FParticleExistingData()
```

AST · строки 261–265

```
262 Инициализирует — : ParticleTime(0) , Direction(ForceInit)
264 Пустое тело функции.
```

<a id="sym-1307182"></a>

## FParticleEventCollideData::FParticleEventCollideData

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 303 · function

```
FParticleEventCollideData::FParticleEventCollideData()
```

AST · строки 303–308

```
304 Инициализирует — : Normal(ForceInit) , Time(0) , Item(0)
307 Пустое тело функции.
```

<a id="sym-1307183"></a>

## FParticleEventBurstData::FParticleEventBurstData

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 319 · function

```
FParticleEventBurstData::FParticleEventBurstData()
```

AST · строки 319–322

```
320 Инициализирует — : ParticleCount(0)
321 Пустое тело функции.
```

<a id="sym-1307184"></a>

## UFXSystemComponent::SetBoolParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 386 · function

```
void UFXSystemComponent::SetBoolParameter(FName ParameterName,bool Param)
```

AST · строки 386–386

```
386 Пустое тело функции.
```

<a id="sym-1307185"></a>

## UFXSystemComponent::SetIntParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 390 · function

```
void UFXSystemComponent::SetIntParameter(FName ParameterName,int Param)
```

AST · строки 390–390

```
390 Пустое тело функции.
```

<a id="sym-1307186"></a>

## UFXSystemComponent::SetFloatParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 394 · function

```
void UFXSystemComponent::SetFloatParameter(FName ParameterName,float Param)
```

AST · строки 394–394

```
394 Пустое тело функции.
```

<a id="sym-1307187"></a>

## UFXSystemComponent::SetVectorParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 401 · function

```
void UFXSystemComponent::SetVectorParameter(FName ParameterName,FVector Param)
```

AST · строки 401–401

```
401 Пустое тело функции.
```

<a id="sym-1307188"></a>

## UFXSystemComponent::SetColorParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 408 · function

```
void UFXSystemComponent::SetColorParameter(FName ParameterName,FLinearColor Param)
```

AST · строки 408–408

```
408 Пустое тело функции.
```

<a id="sym-1307189"></a>

## UFXSystemComponent::SetActorParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 415 · function

```
void UFXSystemComponent::SetActorParameter(FName ParameterName,class AActor * Param)
```

AST · строки 415–415

```
415 Пустое тело функции.
```

<a id="sym-1307190"></a>

## UFXSystemComponent::GetFXSystemAsset

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 421 · function

```
UFXSystemAsset * UFXSystemComponent::GetFXSystemAsset() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 421–421

```
421 Возвращает nullptr
```

<a id="sym-1307191"></a>

## UFXSystemComponent::SetEmitterEnable

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 431 · function

```
void UFXSystemComponent::SetEmitterEnable(FName EmitterName,bool bNewEnableState)
```

Границы Ctags · строки 431–431

```
431 Пустое тело функции.
```

<a id="sym-1307192"></a>

## UFXSystemComponent::SetAutoAttachmentParameters

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 443 · function

```
void UFXSystemComponent::SetAutoAttachmentParameters(USceneComponent * Parent,FName SocketName,EAttachmentRule LocationRule,EAttachmentRule RotationRule,EAttachmentRule ScaleRule)
```

AST · строки 443–443

```
443 Пустое тело функции.
```

<a id="sym-1307193"></a>

## UFXSystemComponent::SetUseAutoManageAttachment

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 453 · function

```
void UFXSystemComponent::SetUseAutoManageAttachment(bool bAutoManage)
```

AST · строки 453–453

```
453 Пустое тело функции.
```

<a id="sym-1307194"></a>

## UFXSystemComponent::ReleaseToPool

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 461 · function

```
void UFXSystemComponent::ReleaseToPool()
```

AST · строки 461–461

```
461 Пустое тело функции.
```

<a id="sym-1307195"></a>

## UFXSystemComponent::GetApproxMemoryUsage

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 464 · function

```
uint32 UFXSystemComponent::GetApproxMemoryUsage() const
```

AST · строки 464–464

```
464 Возвращает 0
```

<a id="sym-1307196"></a>

## UFXSystemComponent::ActivateSystem

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 466 · function

```
void UFXSystemComponent::ActivateSystem(bool bFlagAsJustAttached=false)
```

Границы Ctags · строки 466–466

```
466 Пустое тело функции.
```

<a id="sym-1307197"></a>

## UFXSystemComponent::DeactivateImmediate

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 469 · function

```
void UFXSystemComponent::DeactivateImmediate()
```

AST · строки 469–469

```
469 Пустое тело функции.
```

<a id="sym-1307198"></a>

## UFXSystemComponent::RequiresLWCTileRecache

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 472 · prototype

```
bool UFXSystemComponent::RequiresLWCTileRecache(const FVector3f CurrentTile,const FVector CurrentLocation)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343065)

Комментарий исходника

```
Returns true if we have crossed LWC tiles to the point that we may introduce artifacts.
```

<a id="sym-1307199"></a>

## UFXSystemComponent::PrecacheAssetPSOs

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 479 · prototype

```
void UFXSystemComponent::PrecacheAssetPSOs(UFXSystemAsset * FXSystemAsset)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343066)

<a id="sym-1307200"></a>

## UParticleSystemComponent::CancelAutoAttachment

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 621 · prototype

```
void UParticleSystemComponent::CancelAutoAttachment(bool bDetachFromParent,const UWorld * MyWorld)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343198)

Комментарий исходника

```
Restore relative transform from auto attachment and optionally detach from parent (regardless of whether it was an auto attachment).
```

<a id="sym-1307201"></a>

## UParticleSystemComponent::Editor_CanBeTickManaged

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 633 · function

```
bool UParticleSystemComponent::Editor_CanBeTickManaged() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 633–633

```
633 Возвращает true
```

<a id="sym-1307202"></a>

## UParticleSystemComponent::ShouldBeTickManaged

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 635 · prototype

```
bool UParticleSystemComponent::ShouldBeTickManaged() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343199)

<a id="sym-1307203"></a>

## UParticleSystemComponent::IsTickManaged

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 637 · function

```
bool UParticleSystemComponent::IsTickManaged() const
```

AST · строки 637–637

```
637 Возвращает ManagerHandle != INDEX_NONE && !IsPendingManagerRemove()
```

<a id="sym-1307204"></a>

## UParticleSystemComponent::GetManagerHandle

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 638 · function

```
int32 UParticleSystemComponent::GetManagerHandle() const
```

AST · строки 638–638

```
638 Возвращает ManagerHandle
```

<a id="sym-1307205"></a>

## UParticleSystemComponent::SetManagerHandle

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 639 · function

```
void UParticleSystemComponent::SetManagerHandle(int32 InHandle)
```

Выполняет присваивание ManagerHandle из InHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 639–639

```
639 Записывает в ManagerHandle значение InHandle
```

<a id="sym-1307206"></a>

## UParticleSystemComponent::IsPendingManagerAdd

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 641 · function

```
int32 UParticleSystemComponent::IsPendingManagerAdd() const
```

AST · строки 641–641

```
641 Возвращает bPendingManagerAdd
```

<a id="sym-1307207"></a>

## UParticleSystemComponent::SetPendingManagerAdd

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 642 · function

```
void UParticleSystemComponent::SetPendingManagerAdd(bool bValue)
```

Выполняет присваивание bPendingManagerAdd из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 642–642

```
642 Записывает в bPendingManagerAdd значение bValue
```

<a id="sym-1307208"></a>

## UParticleSystemComponent::IsPendingManagerRemove

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 643 · function

```
int32 UParticleSystemComponent::IsPendingManagerRemove() const
```

AST · строки 643–643

```
643 Возвращает bPendingManagerRemove
```

<a id="sym-1307209"></a>

## UParticleSystemComponent::SetPendingManagerRemove

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 644 · function

```
void UParticleSystemComponent::SetPendingManagerRemove(bool bValue)
```

Выполняет присваивание bPendingManagerRemove из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 644–644

```
644 Записывает в bPendingManagerRemove значение bValue
```

<a id="sym-1307210"></a>

## UParticleSystemComponent::GetManagerTickData

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 646 · prototype

```
FPSCTickData & UParticleSystemComponent::GetManagerTickData()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343312)

<a id="sym-1307211"></a>

## UParticleSystemComponent::GetWorldManager

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 647 · prototype

```
FParticleSystemWorldManager * UParticleSystemComponent::GetWorldManager() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343313)

<a id="sym-1307212"></a>

## UParticleSystemComponent::ResetNextTick

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 664 · function

```
void UParticleSystemComponent::ResetNextTick()
```

Выполняет присваивание bResetTriggered из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 664–667

```
666 Записывает в bResetTriggered значение true
```

<a id="sym-1307213"></a>

## UParticleSystemComponent::DeactivaateNextTick

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 669 · function

```
void UParticleSystemComponent::DeactivaateNextTick()
```

Выполняет присваивание bDeactivateTriggered из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 669–672

```
671 Записывает в bDeactivateTriggered значение true
```

<a id="sym-1307214"></a>

## UParticleSystemComponent::SetAutoAttachParams

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 846 · prototype

```
void UParticleSystemComponent::SetAutoAttachParams(USceneComponent * Parent,FName SocketName=NAME_None,EAttachLocation::Type LocationType=EAttachLocation::KeepRelativeOffset)
```

[Разбор связанной реализации](symbols-1308.md#sym-1307365)

Комментарий исходника

```
DEPRECATED: Set AutoAttachParent, AutoAttachSocketName, AutoAttachLocationType to the specified parameters. Does not change bAutoManageAttachment; that must be set separately.
@param  Parent			Component to attach to. 
@param  SocketName		Socket on Parent to attach to.
@param  LocationType		Option for how we handle our location when we attach to Parent.
@see bAutoManageAttachment, AutoAttachParent, AutoAttachSocketName, AutoAttachLocationType
```

<a id="sym-1307215"></a>

## UParticleSystemComponent::SetAutoAttachmentParameters

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 857 · prototype

```
void UParticleSystemComponent::SetAutoAttachmentParameters(USceneComponent * Parent,FName SocketName,EAttachmentRule LocationRule,EAttachmentRule RotationRule,EAttachmentRule ScaleRule)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343314)

Комментарий исходника

```
Set AutoAttachParent, AutoAttachSocketName, AutoAttachLocationRule, AutoAttachRotationRule, AutoAttachScaleRule to the specified parameters. Does not change bAutoManageAttachment; that must be set separately.
@param  Parent			Component to attach to. 
@param  SocketName		Socket on Parent to attach to.
@param  LocationRule		Option for how we handle our location when we attach to Parent.
@param  RotationRule		Option for how we handle our rotation when we attach to Parent.
@param  ScaleRule		Option for how we handle our scale when we attach to Parent.
@see bAutoManageAttachment, AutoAttachParent, AutoAttachSocketName, AutoAttachLocationRule, AutoAttachRotationRule, AutoAttachScaleRule
```

<a id="sym-1307216"></a>

## UParticleSystemComponent::SetUseAutoManageAttachment

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 859 · function

```
void UParticleSystemComponent::SetUseAutoManageAttachment(bool bAutoManage)
```

Выполняет присваивание bAutoManageAttachment из bAutoManage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 859–859

```
859 Записывает в bAutoManageAttachment значение bAutoManage
```

<a id="sym-1307217"></a>

## UParticleSystemComponent::SetRequiredSignificance

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 891 · prototype

```
void UParticleSystemComponent::SetRequiredSignificance(EParticleSignificanceLevel NewRequiredSignificance)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343118)

Комментарий исходника

```
Called from game code when the significance required for a component changes.
```

<a id="sym-1307218"></a>

## UParticleSystemComponent::ShouldManageSignificance

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 893 · prototype

```
bool UParticleSystemComponent::ShouldManageSignificance() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343120)

Комментарий исходника

```
Whether this component should have it's significance managed by game code.
```

<a id="sym-1307219"></a>

## UParticleSystemComponent::OnSignificanceChanged

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 895 · prototype

```
void UParticleSystemComponent::OnSignificanceChanged(bool bSignificant,bool bApplyToEmitters,bool bAsync=false)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343119)

Комментарий исходника

```
When the overall significance for the component is changed.
```

<a id="sym-1307220"></a>

## UParticleSystemComponent::SetManagingSignificance

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 898 · function

```
void UParticleSystemComponent::SetManagingSignificance(bool bManageSignificance)
```

AST · строки 898–902

```
900 Записывает в bWasManagingSignificance значение bIsManagingSignificance
901 Записывает в bIsManagingSignificance значение bManageSignificance
```

<a id="sym-1307221"></a>

## UParticleSystemComponent::GetLWCTile

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 904 · function

```
const FVector3f & UParticleSystemComponent::GetLWCTile() const
```

Границы Ctags · строки 904–904

```
904 Возвращает LWCTile
```

<a id="sym-1307222"></a>

## UParticleSystemComponent::GetApproxDistanceSquared

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 907 · prototype

```
float UParticleSystemComponent::GetApproxDistanceSquared(FVector Point) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343121)

Комментарий исходника

```
Returns the approximate distance squared from this component to the passed location.
```

<a id="sym-1307223"></a>

## UParticleSystemComponent::CanConsiderInvisible

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 910 · prototype

```
bool UParticleSystemComponent::CanConsiderInvisible() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343124)

Комментарий исходника

```
True if this component can be considered invisible and potentially culled.
```

<a id="sym-1307224"></a>

## UParticleSystemComponent::CanSkipTickDueToVisibility

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 912 · prototype

```
bool UParticleSystemComponent::CanSkipTickDueToVisibility()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343123)

<a id="sym-1307225"></a>

## UParticleSystemComponent::CanBeOccluded

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 915 · prototype

```
bool UParticleSystemComponent::CanBeOccluded() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343122)

Комментарий исходника

```
true if this component can be occluded.
```

<a id="sym-1307226"></a>

## UParticleSystemComponent::Complete

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 917 · prototype

```
void UParticleSystemComponent::Complete()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343196)

<a id="sym-1307227"></a>

## UParticleSystemComponent::GetAsyncComponentToWorld

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 919 · function

```
const FTransform & UParticleSystemComponent::GetAsyncComponentToWorld()
```

Границы Ctags · строки 919–927

```
921 Если (!bParallelRenderThreadUpdate && !IsInGameThread())
923   Вызывает check(bAsyncDataCopyIsValid)
924   Возвращает AsyncComponentToWorld
926 Возвращает GetComponentTransform()
```

<a id="sym-1307228"></a>

## UParticleSystemComponent::GetAsyncInstanceParameters

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 929 · function

```
const TArray<struct FParticleSysParam> & UParticleSystemComponent::GetAsyncInstanceParameters()
```

Границы Ctags · строки 929–937

```
931 Если (!bParallelRenderThreadUpdate && !IsInGameThread())
933   Вызывает check(bAsyncDataCopyIsValid)
934   Возвращает AsyncInstanceParameters
936 Возвращает InstanceParameters
```

<a id="sym-1307229"></a>

## UParticleSystemComponent::GetAsyncBounds

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 939 · function

```
const FBoxSphereBounds & UParticleSystemComponent::GetAsyncBounds()
```

Границы Ctags · строки 939–947

```
941 Если (!bParallelRenderThreadUpdate && !IsInGameThread())
943   Вызывает check(bAsyncDataCopyIsValid)
944   Возвращает AsyncBounds
946 Возвращает Bounds
```

<a id="sym-1307230"></a>

## UParticleSystemComponent::GetAsyncPartSysVelocity

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 949 · function

```
const FVector & UParticleSystemComponent::GetAsyncPartSysVelocity()
```

Границы Ctags · строки 949–957

```
951 Если (!bParallelRenderThreadUpdate && !IsInGameThread())
953   Вызывает check(bAsyncDataCopyIsValid)
954   Возвращает AsyncPartSysVelocity
956 Возвращает PartSysVelocity
```

<a id="sym-1307231"></a>

## UParticleSystemComponent::GetPlayerLocations

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 959 · function

```
const TArray<FVector> & UParticleSystemComponent::GetPlayerLocations()
```

Границы Ctags · строки 959–962

```
961 Возвращает PlayerLocations
```

<a id="sym-1307232"></a>

## UParticleSystemComponent::GetPlayerLODDistanceFactor

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 964 · function

```
const TArray<float> & UParticleSystemComponent::GetPlayerLODDistanceFactor()
```

Границы Ctags · строки 964–967

```
966 Возвращает PlayerLODDistanceFactor
```

<a id="sym-1307233"></a>

## UParticleSystemComponent::SetBeamEndPoint

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 980 · prototype

```
void UParticleSystemComponent::SetBeamEndPoint(int32 EmitterIndex,FVector NewEndPoint)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343220)

Комментарий исходника

```
Set the beam end point

@param	EmitterIndex		The index of the emitter to set it on
@param	NewEndPoint			The value to set it to
```

<a id="sym-1307234"></a>

## UParticleSystemComponent::SetBeamSourcePoint

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 990 · prototype

```
void UParticleSystemComponent::SetBeamSourcePoint(int32 EmitterIndex,FVector NewSourcePoint,int32 SourceIndex)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343221)

Комментарий исходника

```
Set the beam source point

@param	EmitterIndex		The index of the emitter to set it on
@param	NewSourcePoint		The value to set it to
@param	SourceIndex			Which beam within the emitter to set it on
```

<a id="sym-1307235"></a>

## UParticleSystemComponent::SetBeamSourceTangent

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1000 · prototype

```
void UParticleSystemComponent::SetBeamSourceTangent(int32 EmitterIndex,FVector NewTangentPoint,int32 SourceIndex)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343222)

Комментарий исходника

```
Set the beam source tangent

@param	EmitterIndex		The index of the emitter to set it on
@param	NewTangentPoint		The value to set it to
@param	SourceIndex			Which beam within the emitter to set it on
```

<a id="sym-1307236"></a>

## UParticleSystemComponent::SetBeamSourceStrength

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1010 · prototype

```
void UParticleSystemComponent::SetBeamSourceStrength(int32 EmitterIndex,float NewSourceStrength,int32 SourceIndex)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343223)

Комментарий исходника

```
Set the beam source strength

@param	EmitterIndex		The index of the emitter to set it on
@param	NewSourceStrength	The value to set it to
@param	SourceIndex			Which beam within the emitter to set it on
```

<a id="sym-1307237"></a>

## UParticleSystemComponent::SetBeamTargetPoint

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1020 · prototype

```
void UParticleSystemComponent::SetBeamTargetPoint(int32 EmitterIndex,FVector NewTargetPoint,int32 TargetIndex)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343224)

Комментарий исходника

```
Set the beam target point

@param	EmitterIndex		The index of the emitter to set it on
@param	NewTargetPoint		The value to set it to
@param	TargetIndex			Which beam within the emitter to set it on
```

<a id="sym-1307238"></a>

## UParticleSystemComponent::SetBeamTargetTangent

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1030 · prototype

```
void UParticleSystemComponent::SetBeamTargetTangent(int32 EmitterIndex,FVector NewTangentPoint,int32 TargetIndex)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343225)

Комментарий исходника

```
Set the beam target tangent

@param	EmitterIndex		The index of the emitter to set it on
@param	NewTangentPoint		The value to set it to
@param	TargetIndex			Which beam within the emitter to set it on
```

<a id="sym-1307239"></a>

## UParticleSystemComponent::SetBeamTargetStrength

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1040 · prototype

```
void UParticleSystemComponent::SetBeamTargetStrength(int32 EmitterIndex,float NewTargetStrength,int32 TargetIndex)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343226)

Комментарий исходника

```
Set the beam target strength

@param	EmitterIndex		The index of the emitter to set it on
@param	NewTargetStrength	The value to set it to
@param	TargetIndex			Which beam within the emitter to set it on
```

<a id="sym-1307240"></a>

## UParticleSystemComponent::GetBeamEndPoint

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1051 · prototype

```
bool UParticleSystemComponent::GetBeamEndPoint(int32 EmitterIndex,FVector & OutEndPoint) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343227)

Комментарий исходника

```
Get the beam end point

@param	EmitterIndex		The index of the emitter to get the value of

@return	true		EmitterIndex is valid and End point is set - OutEndPoint is valid
		false		EmitterIndex invalid or End point is not set - OutEndPoint is invalid
```

<a id="sym-1307241"></a>

## UParticleSystemComponent::GetBeamSourcePoint

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1064 · prototype

```
bool UParticleSystemComponent::GetBeamSourcePoint(int32 EmitterIndex,int32 SourceIndex,FVector & OutSourcePoint) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343228)

Комментарий исходника

```
Get the beam source point

@param	EmitterIndex		The index of the emitter to get
@param	SourceIndex			Which beam within the emitter to get
@param	OutSourcePoint		Value of source point

@return	true		EmitterIndex and SourceIndex are valid - OutSourcePoint is valid
		false		EmitterIndex or SourceIndex is invalid - OutSourcePoint is invalid
```

<a id="sym-1307242"></a>

## UParticleSystemComponent::GetBeamSourceTangent

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1077 · prototype

```
bool UParticleSystemComponent::GetBeamSourceTangent(int32 EmitterIndex,int32 SourceIndex,FVector & OutTangentPoint) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343229)

Комментарий исходника

```
Get the beam source tangent

@param	EmitterIndex		The index of the emitter to get
@param	SourceIndex			Which beam within the emitter to get
@param	OutTangentPoint		Value of source tangent

@return	true		EmitterIndex and SourceIndex are valid - OutTangentPoint is valid
		false		EmitterIndex or SourceIndex is invalid - OutTangentPoint is invalid
```

<a id="sym-1307243"></a>

## UParticleSystemComponent::GetBeamSourceStrength

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1090 · prototype

```
bool UParticleSystemComponent::GetBeamSourceStrength(int32 EmitterIndex,int32 SourceIndex,float & OutSourceStrength) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343230)

Комментарий исходника

```
Get the beam source strength

@param	EmitterIndex		The index of the emitter to get
@param	SourceIndex			Which beam within the emitter to get
@param	OutSourceStrength		Value of source tangent

@return	true		EmitterIndex and SourceIndex are valid - OutSourceStrength is valid
		false		EmitterIndex or SourceIndex is invalid - OutSourceStrength is invalid
```

<a id="sym-1307244"></a>

## UParticleSystemComponent::GetBeamTargetPoint

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1103 · prototype

```
bool UParticleSystemComponent::GetBeamTargetPoint(int32 EmitterIndex,int32 TargetIndex,FVector & OutTargetPoint) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343231)

Комментарий исходника

```
Get the beam target point

@param	EmitterIndex		The index of the emitter to get
@param	TargetIndex			Which beam within the emitter to get
@param	OutTargetPoint		Value of target point

@return	true		EmitterIndex and TargetIndex are valid - OutTargetPoint is valid
		false		EmitterIndex or TargetIndex is invalid - OutTargetPoint is invalid
```

<a id="sym-1307245"></a>

## UParticleSystemComponent::GetBeamTargetTangent

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1116 · prototype

```
bool UParticleSystemComponent::GetBeamTargetTangent(int32 EmitterIndex,int32 TargetIndex,FVector & OutTangentPoint) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343232)

Комментарий исходника

```
Get the beam target tangent

@param	EmitterIndex		The index of the emitter to get
@param	TargetIndex			Which beam within the emitter to get
@param	OutTangentPoint		Value of target tangent

@return	true		EmitterIndex and TargetIndex are valid - OutTangentPoint is valid
		false		EmitterIndex or TargetIndex is invalid - OutTangentPoint is invalid
```

<a id="sym-1307246"></a>

## UParticleSystemComponent::GetBeamTargetStrength

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1129 · prototype

```
bool UParticleSystemComponent::GetBeamTargetStrength(int32 EmitterIndex,int32 TargetIndex,float & OutTargetStrength) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343233)

Комментарий исходника

```
Get the beam target strength

@param	EmitterIndex		The index of the emitter to get
@param	TargetIndex			Which beam within the emitter to get
@param	OutTargetStrength	Value of target tangent

@return	true		EmitterIndex and TargetIndex are valid - OutTargetStrength is valid
		false		EmitterIndex or TargetIndex is invalid - OutTargetStrength is invalid
```

<a id="sym-1307247"></a>

## UParticleSystemComponent::SetEmitterEnable

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1137 · prototype

```
void UParticleSystemComponent::SetEmitterEnable(FName EmitterName,bool bNewEnableState)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343234)

Комментарий исходника

```
Enables/Disables a sub-emitter

@param	EmitterName			The name of the sub-emitter to set it on
@param	bNewEnableState		The value to set it to
```

<a id="sym-1307248"></a>

## UParticleSystemComponent::SetBoolParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1145 · prototype

```
void UParticleSystemComponent::SetBoolParameter(FName ParameterName,bool Param)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343238)

Комментарий исходника

```
Set a named float instance parameter on this ParticleSystemComponent.
This is for function parity with the VFX Marshaller. The bool is converted
 and then set to a float.
```

<a id="sym-1307249"></a>

## UParticleSystemComponent::SetIntParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1152 · prototype

```
void UParticleSystemComponent::SetIntParameter(FName ParameterName,int Param)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343239)

Комментарий исходника

```
Set a named float instance parameter on this ParticleSystemComponent.
This is for function parity with the VFX Marshaller. The int is converted
 and then set to a float.
```

<a id="sym-1307250"></a>

## UParticleSystemComponent::SetFloatParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1155 · prototype

```
void UParticleSystemComponent::SetFloatParameter(FName ParameterName,float Param)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343240)

Комментарий исходника

```
Change a named float parameter
```

<a id="sym-1307251"></a>

## UParticleSystemComponent::SetVectorParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1161 · prototype

```
void UParticleSystemComponent::SetVectorParameter(FName ParameterName,FVector Param)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343242)

Комментарий исходника

```
Set a named vector instance parameter on this ParticleSystemComponent. 
Updates the parameter if it already exists, or creates a new entry if not.
```

<a id="sym-1307252"></a>

## UParticleSystemComponent::SetColorParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1167 · prototype

```
void UParticleSystemComponent::SetColorParameter(FName ParameterName,FLinearColor Param)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343245)

Комментарий исходника

```
Set a named color instance parameter on this ParticleSystemComponent. 
Updates the parameter if it already exists, or creates a new entry if not.
```

<a id="sym-1307253"></a>

## UParticleSystemComponent::SetActorParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1173 · prototype

```
void UParticleSystemComponent::SetActorParameter(FName ParameterName,class AActor * Param)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343246)

Комментарий исходника

```
Set a named actor instance parameter on this ParticleSystemComponent. 
Updates the parameter if it already exists, or creates a new entry if not.
```

<a id="sym-1307254"></a>

## UParticleSystemComponent::GetFXSystemAsset

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1178 · function

```
UFXSystemAsset * UParticleSystemComponent::GetFXSystemAsset() const
```

AST · строки 1178–1178

```
1178 Возвращает Template
```

<a id="sym-1307255"></a>

## UParticleSystemComponent::SetMaterialParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1185 · prototype

```
void UParticleSystemComponent::SetMaterialParameter(FName ParameterName,class UMaterialInterface * Param)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343247)

Комментарий исходника

```
Set a named material instance parameter on this ParticleSystemComponent. 
Updates the parameter if it already exists, or creates a new entry if not.
```

<a id="sym-1307256"></a>

## UParticleSystemComponent::GetFloatParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1196 · prototype

```
bool UParticleSystemComponent::GetFloatParameter(const FName InName,float & OutFloat)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343248)

Комментарий исходника

```
Retrieve the Float parameter value for the given name.

@param	InName		Name of the parameter
@param	OutFloat	The value of the parameter found

@return	true		Parameter was found - OutFloat is valid
		false		Parameter was not found - OutFloat is invalid
```

<a id="sym-1307257"></a>

## UParticleSystemComponent::GetVectorParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1207 · prototype

```
bool UParticleSystemComponent::GetVectorParameter(const FName InName,FVector & OutVector)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343249)

Комментарий исходника

```
Retrieve the Vector parameter value for the given name.

@param	InName		Name of the parameter
@param	OutVector	The value of the parameter found

@return	true		Parameter was found - OutVector is valid
		false		Parameter was not found - OutVector is invalid
```

<a id="sym-1307258"></a>

## UParticleSystemComponent::GetAnyVectorParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1218 · prototype

```
bool UParticleSystemComponent::GetAnyVectorParameter(const FName InName,FVector & OutVector)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343250)

Комментарий исходника

```
Retrieve the Vector parameter value for the given name...also looks for colors and floats and returns those

@param	InName		Name of the parameter
@param	OutVector	The value of the parameter found

@return	true		Parameter was found - OutVector is valid
		false		Parameter was not found - OutVector is invalid
```

<a id="sym-1307259"></a>

## UParticleSystemComponent::GetColorParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1229 · prototype

```
bool UParticleSystemComponent::GetColorParameter(const FName InName,FLinearColor & OutColor)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343251)

Комментарий исходника

```
Retrieve the Color parameter value for the given name.

@param	InName		Name of the parameter
@param	OutColor	The value of the parameter found

@return	true		Parameter was found - OutColor is valid
		false		Parameter was not found - OutColor is invalid
```

<a id="sym-1307260"></a>

## UParticleSystemComponent::GetActorParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1240 · prototype

```
bool UParticleSystemComponent::GetActorParameter(const FName InName,class AActor * & OutActor)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343252)

Комментарий исходника

```
Retrieve the Actor parameter value for the given name.

@param	InName		Name of the parameter
@param	OutActor	The value of the parameter found

@return	true		Parameter was found - OutActor is valid
		false		Parameter was not found - OutActor is invalid
```

<a id="sym-1307261"></a>

## UParticleSystemComponent::GetMaterialParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1251 · prototype

```
bool UParticleSystemComponent::GetMaterialParameter(const FName InName,class UMaterialInterface * & OutMaterial)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343253)

Комментарий исходника

```
Retrieve the Material parameter value for the given name.

@param	InName		Name of the parameter
@param	OutMaterial	The value of the parameter found

@return	true		Parameter was found - OutMaterial is valid
		false		Parameter was not found - OutMaterial is invalid
```

<a id="sym-1307262"></a>

## UParticleSystemComponent::ClearParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1257 · prototype

```
void UParticleSystemComponent::ClearParameter(FName ParameterName,enum EParticleSysParamType ParameterType=EParticleSysParamType (0))
```

[Разбор связанной реализации](symbols-1344.md#sym-1343254)

Комментарий исходника

```
clears the specified parameter, returning it to the default value set in the template
@param ParameterName name of parameter to remove
@param ParameterType type of parameter to remove; if omitted or PSPT_None is specified, all parameters with the given name are removed
```

<a id="sym-1307263"></a>

## UParticleSystemComponent::SetTemplate

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1261 · prototype

```
void UParticleSystemComponent::SetTemplate(class UParticleSystem * NewTemplate)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343194)

Комментарий исходника

```
Change the ParticleSystem used by this ParticleSystemComponent
```

<a id="sym-1307264"></a>

## UParticleSystemComponent::GetNumActiveParticles

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1265 · prototype

```
int32 UParticleSystemComponent::GetNumActiveParticles() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343208)

Комментарий исходника

```
Get the current number of active particles in this system
```

<a id="sym-1307265"></a>

## UParticleSystemComponent::GetOwnedTrailEmitters

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1277 · prototype

```
void UParticleSystemComponent::GetOwnedTrailEmitters(TrailEmitterArray & OutTrailEmitters,const void * InOwner,bool bSetOwner=false)
```

Комментарий исходника

```
Fills the passed array with all trail emitters associated with a particular object.
@param OutTrailEmitters	The array to fill with pointers to the trail emitters.
@param InOwner			The object that triggered this trail. Can be NULL if no assosiation was set by the owner. Not to be confused with the result of GetOwner().
@param bSetOwner			If true, all trail emitters will be set as owned by InOwner.
```

<a id="sym-1307266"></a>

## UParticleSystemComponent::BeginTrails

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1288 · prototype

```
void UParticleSystemComponent::BeginTrails(FName InFirstSocketName,FName InSecondSocketName,ETrailWidthMode InWidthMode,float InWidth)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343210)

Комментарий исходника

```
Begins all trail emitters in this component.

@param	InFirstSocketName	The name of the first socket for the trail.
@param	InSecondSocketName	The name of the second socket for the trail.
@param	InWidthMode			How the width value is applied to the trail.
@param	InWidth				The width of the trail.
```

<a id="sym-1307267"></a>

## UParticleSystemComponent::EndTrails

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1294 · prototype

```
void UParticleSystemComponent::EndTrails()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343211)

Комментарий исходника

```
Ends all trail emitters in this component.
```

<a id="sym-1307268"></a>

## UParticleSystemComponent::ReleaseToPool

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1296 · prototype

```
void UParticleSystemComponent::ReleaseToPool()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343213)

<a id="sym-1307269"></a>

## UParticleSystemComponent::SetTrailSourceData

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1307 · prototype

```
void UParticleSystemComponent::SetTrailSourceData(FName InFirstSocketName,FName InSecondSocketName,ETrailWidthMode InWidthMode,float InWidth)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343212)

Комментарий исходника

```
Sets the defining data for all trails in this component.

@param	InFirstSocketName	The name of the first socket for the trail.
@param	InSecondSocketName	The name of the second socket for the trail.
@param	InWidthMode			How the width value is applied to the trail.
@param	InWidth				The width of the trail.
```

<a id="sym-1307270"></a>

## UParticleSystemComponent::SetAsyncWork

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1327 · function

```
void UParticleSystemComponent::SetAsyncWork(FGraphEventRef & InAsyncWork)
```

Выполняет присваивание AsyncWork из InAsyncWork. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1327–1327

```
1327 Записывает в AsyncWork значение InAsyncWork
```

<a id="sym-1307271"></a>

## UParticleSystemComponent::CheckForErrors

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1352 · prototype

```
void UParticleSystemComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343129)

<a id="sym-1307272"></a>

## UParticleSystemComponent::IsReadyForOwnerToAutoDestroy

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1354 · prototype

```
bool UParticleSystemComponent::IsReadyForOwnerToAutoDestroy() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343180)

<a id="sym-1307273"></a>

## UParticleSystemComponent::TickComponent

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1355 · prototype

```
void UParticleSystemComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343186)

<a id="sym-1307274"></a>

## UParticleSystemComponent::AdditionalStatObject

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1356 · function

```
UObject const * UParticleSystemComponent::AdditionalStatObject() const
```

AST · строки 1356–1359

```
1358 Возвращает Template
```

<a id="sym-1307275"></a>

## UParticleSystemComponent::SetComponentTickEnabled

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1360 · prototype

```
void UParticleSystemComponent::SetComponentTickEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343181)

<a id="sym-1307276"></a>

## UParticleSystemComponent::IsComponentTickEnabled

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1361 · prototype

```
bool UParticleSystemComponent::IsComponentTickEnabled() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343182)

<a id="sym-1307277"></a>

## UParticleSystemComponent::OnAttachmentChanged

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1363 · prototype

```
void UParticleSystemComponent::OnAttachmentChanged()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343183)

<a id="sym-1307278"></a>

## UParticleSystemComponent::OnChildAttached

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1364 · prototype

```
void UParticleSystemComponent::OnChildAttached(USceneComponent * ChildComponent)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343184)

<a id="sym-1307279"></a>

## UParticleSystemComponent::OnChildDetached

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1365 · prototype

```
void UParticleSystemComponent::OnChildDetached(USceneComponent * ChildComponent)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343185)

<a id="sym-1307280"></a>

## UParticleSystemComponent::OnEndOfFrameUpdateDuringTick

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1367 · prototype

```
void UParticleSystemComponent::OnEndOfFrameUpdateDuringTick()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343138)

<a id="sym-1307281"></a>

## UParticleSystemComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1369 · prototype

```
void UParticleSystemComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343139)

<a id="sym-1307282"></a>

## UParticleSystemComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1370 · prototype

```
void UParticleSystemComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343140)

<a id="sym-1307283"></a>

## UParticleSystemComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1371 · prototype

```
void UParticleSystemComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343142)

<a id="sym-1307284"></a>

## UParticleSystemComponent::OnRegister

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1372 · prototype

```
void UParticleSystemComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343136)

<a id="sym-1307285"></a>

## UParticleSystemComponent::OnUnregister

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1373 · prototype

```
void UParticleSystemComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343137)

<a id="sym-1307286"></a>

## UParticleSystemComponent::SendRenderDynamicData_Concurrent

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1374 · prototype

```
void UParticleSystemComponent::SendRenderDynamicData_Concurrent()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343141)

<a id="sym-1307287"></a>

## UParticleSystemComponent::RequiresGameThreadEndOfFrameUpdates

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1377 · function

```
bool UParticleSystemComponent::RequiresGameThreadEndOfFrameUpdates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1377–1377

```
1377 Возвращает true
```

<a id="sym-1307288"></a>

## UParticleSystemComponent::RequiresGameThreadEndOfFrameRecreate

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1378 · function

```
bool UParticleSystemComponent::RequiresGameThreadEndOfFrameRecreate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1378–1378

```
1378 Возвращает true
```

<a id="sym-1307289"></a>

## UParticleSystemComponent::ForceAsyncWorkCompletion

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1389 · function

```
void UParticleSystemComponent::ForceAsyncWorkCompletion(EForceAsyncWorkCompletion Behavior,bool bDefinitelyGameThread,bool InSkipUpdateDynamicDataDuringTick)
```

AST · строки 1389–1398

```
1391 Если (AsyncWork.GetReference())
1393   Объявляет — const bool bSavedSkipUpdate = bSkipUpdateDynamicDataDuringTick;
1394   Обновляет bSkipUpdateDynamicDataDuringTick операцией |= с InSkipUpdateDynamicDataDuringTick
1395   Вызывает WaitForAsyncAndFinalize(Behavior, bDefinitelyGameThread)
1396   Записывает в bSkipUpdateDynamicDataDuringTick значение bSavedSkipUpdate
```

<a id="sym-1307290"></a>

## UParticleSystemComponent::ForceAsyncWorkCompletion

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1401 · function

```
void UParticleSystemComponent::ForceAsyncWorkCompletion(EForceAsyncWorkCompletion Behavior,bool bDefinitelyGameThread=true) const
```

AST · строки 1401–1407

```
1403 Если (AsyncWork.GetReference())
1405   Вызывает WaitForAsyncAndFinalize(Behavior, bDefinitelyGameThread)
```

<a id="sym-1307291"></a>

## UParticleSystemComponent::GetCurrentDetailMode

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1413 · prototype

```
int32 UParticleSystemComponent::GetCurrentDetailMode() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343187)

Комментарий исходника

```
Decide which detail mode should be applied to this particle system. If we have an editor
override specified, use that. Otherwise use the global cached value
```

<a id="sym-1307292"></a>

## UParticleSystemComponent::ComputeTickComponent_Concurrent

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1416 · prototype

```
void UParticleSystemComponent::ComputeTickComponent_Concurrent()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343188)

Комментарий исходника

```
Possibly parallel phase of TickComponent *
```

<a id="sym-1307293"></a>

## UParticleSystemComponent::FinalizeTickComponent

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1419 · prototype

```
void UParticleSystemComponent::FinalizeTickComponent()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343189)

Комментарий исходника

```
After the possibly parallel phase of TickComponent, we fire events, etc *
```

<a id="sym-1307294"></a>

## UParticleSystemComponent::ForceReset

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1421 · prototype

```
void UParticleSystemComponent::ForceReset()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343127)

<a id="sym-1307295"></a>

## UParticleSystemComponent::MarshalParamsForAsyncTick

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1423 · prototype

```
void UParticleSystemComponent::MarshalParamsForAsyncTick()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343128)

<a id="sym-1307296"></a>

## UParticleSystemComponent::WaitForAsyncAndFinalize

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1426 · prototype

```
void UParticleSystemComponent::WaitForAsyncAndFinalize(EForceAsyncWorkCompletion Behavior,bool bDefinitelyGameThread=true) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343190)

Комментарий исходника

```
Wait on the async task and call finalize on the tick *
```

<a id="sym-1307297"></a>

## UParticleSystemComponent::CacheViewRelevanceFlags

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1429 · prototype

```
void UParticleSystemComponent::CacheViewRelevanceFlags(class UParticleSystem * TemplateToCache)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343218)

Комментарий исходника

```
Cache view relevance flags.
```

<a id="sym-1307298"></a>

## UParticleSystemComponent::PostLoad

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1434 · prototype

```
void UParticleSystemComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343130)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1307299"></a>

## UParticleSystemComponent::BeginDestroy

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1435 · prototype

```
void UParticleSystemComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343132)

<a id="sym-1307300"></a>

## UParticleSystemComponent::FinishDestroy

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1436 · prototype

```
void UParticleSystemComponent::FinishDestroy()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343133)

<a id="sym-1307301"></a>

## UParticleSystemComponent::PreEditChange

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1438 · prototype

```
void UParticleSystemComponent::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343154)

<a id="sym-1307302"></a>

## UParticleSystemComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1439 · prototype

```
void UParticleSystemComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343155)

<a id="sym-1307303"></a>

## UParticleSystemComponent::Serialize

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1441 · prototype

```
void UParticleSystemComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343131)

<a id="sym-1307304"></a>

## UParticleSystemComponent::GetResourceSizeEx

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1442 · prototype

```
void UParticleSystemComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343134)

<a id="sym-1307305"></a>

## UParticleSystemComponent::GetDetailedInfoInternal

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1443 · prototype

```
FString UParticleSystemComponent::GetDetailedInfoInternal() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343216)

<a id="sym-1307306"></a>

## UParticleSystemComponent::GetNumMaterials

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1447 · prototype

```
int32 UParticleSystemComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343146)

Комментарий исходника

```
Begin UPrimitiveComponent Interface
```

<a id="sym-1307307"></a>

## UParticleSystemComponent::GetMaterial

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1448 · prototype

```
UMaterialInterface * UParticleSystemComponent::GetMaterial(int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343148)

<a id="sym-1307308"></a>

## UParticleSystemComponent::SetMaterial

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1449 · prototype

```
void UParticleSystemComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343149)

<a id="sym-1307309"></a>

## UParticleSystemComponent::CalcBounds

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1450 · prototype

```
FBoxSphereBounds UParticleSystemComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343156)

<a id="sym-1307310"></a>

## UParticleSystemComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1451 · prototype

```
FPrimitiveSceneProxy * UParticleSystemComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341415)

<a id="sym-1307311"></a>

## UParticleSystemComponent::GetUsedMaterials

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1452 · prototype

```
void UParticleSystemComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343256)

<a id="sym-1307312"></a>

## UParticleSystemComponent::GetStreamingRenderAssetInfo

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1453 · prototype

```
void UParticleSystemComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343259)

<a id="sym-1307313"></a>

## UParticleSystemComponent::GetBodyInstance

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1454 · prototype

```
FBodyInstance * UParticleSystemComponent::GetBodyInstance(FName BoneName=NAME_None,bool bGetWelded=true,int32 Index=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343260)

<a id="sym-1307314"></a>

## UParticleSystemComponent::ShouldActivate

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1459 · prototype

```
bool UParticleSystemComponent::ShouldActivate() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343201)

<a id="sym-1307315"></a>

## UParticleSystemComponent::GetMaterialPropertyPath

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1463 · prototype

```
bool UParticleSystemComponent::GetMaterialPropertyPath(int32 ElementIndex,UObject * & OutOwner,FString & OutPropertyPath,FProperty * & OutProperty)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343147)

<a id="sym-1307316"></a>

## UParticleSystemComponent::Activate

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1465 · prototype

```
void UParticleSystemComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343202)

<a id="sym-1307317"></a>

## UParticleSystemComponent::Deactivate

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1466 · prototype

```
void UParticleSystemComponent::Deactivate()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343203)

<a id="sym-1307318"></a>

## UParticleSystemComponent::DeactivateImmediate

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1467 · prototype

```
void UParticleSystemComponent::DeactivateImmediate()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343204)

<a id="sym-1307319"></a>

## UParticleSystemComponent::ApplyWorldOffset

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1468 · prototype

```
void UParticleSystemComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343205)

<a id="sym-1307320"></a>

## UParticleSystemComponent::ActivateSystem

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1472 · prototype

```
void UParticleSystemComponent::ActivateSystem(bool bFlagAsJustAttached=false)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343195)

Комментарий исходника

```
Activate the system
```

<a id="sym-1307321"></a>

## UParticleSystemComponent::DeactivateSystem

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1474 · prototype

```
void UParticleSystemComponent::DeactivateSystem()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343197)

Комментарий исходника

```
Deactivate the system
```

<a id="sym-1307322"></a>

## UParticleSystemComponent::ParticleLineCheck

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1476 · prototype

```
bool UParticleSystemComponent::ParticleLineCheck(FHitResult & Hit,AActor * SourceActor,const FVector & End,const FVector & Start,const FVector & HalfExtent,const FCollisionObjectQueryParams & ObjectParams)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343135)

Комментарий исходника

```
Collision Handling...
```

<a id="sym-1307323"></a>

## UParticleSystemComponent::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1479 · function

```
bool UParticleSystemComponent::CanTickInAnyThread()
```

AST · строки 1479–1486

```
1481 Если (!bIsElligibleForAsyncTickComputed)
1483   Вызывает ComputeCanTickInAnyThread()
1485 Возвращает bIsElligibleForAsyncTick
```

<a id="sym-1307324"></a>

## UParticleSystemComponent::ComputeCanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1488 · prototype

```
void UParticleSystemComponent::ComputeCanTickInAnyThread()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343200)

Комментарий исходника

```
Decide if this psys can tick in any thread, and set bIsElligibleForAsyncTick
```

<a id="sym-1307325"></a>

## UParticleSystemComponent::CreateNamedDynamicMaterialInstance

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1495 · prototype

```
class:UMaterialInstanceDynamic * UParticleSystemComponent::CreateNamedDynamicMaterialInstance(FName InName,class UMaterialInterface * SourceMaterial=NULL)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343270)

Комментарий исходника

```
Creates a Dynamic Material Instance for the specified named material override, optionally from the supplied material.
@param Name - The slot name of the material to replace.  If invalid, the material is unchanged and NULL is returned.
```

<a id="sym-1307326"></a>

## UParticleSystemComponent::GetMaterialByName

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1497 · prototype

```
UMaterialInterface * UParticleSystemComponent::GetMaterialByName(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343271)

<a id="sym-1307327"></a>

## UParticleSystemComponent::SetMaterialByName

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1498 · prototype

```
void UParticleSystemComponent::SetMaterialByName(FName MaterialSlotName,class UMaterialInterface * SourceMaterial)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343272)

<a id="sym-1307328"></a>

## UParticleSystemComponent::GetNamedMaterial

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1502 · prototype

```
class:UMaterialInterface * UParticleSystemComponent::GetNamedMaterial(FName InName) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343273)

Комментарий исходника

```
Returns a named material. If this named material is not found, returns NULL.
```

<a id="sym-1307329"></a>

## UParticleSystemComponent::GetNamedMaterialIndex

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1505 · prototype

```
int32 UParticleSystemComponent::GetNamedMaterialIndex(FName InName) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343274)

Комментарий исходника

```
Returns the index into the EmitterMaterials array for this named. If there are no named material slots or this material is not found, INDEX_NONE is returned.
```

<a id="sym-1307330"></a>

## UParticleSystemComponent::GetNameForMaterial

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1508 · prototype

```
FName UParticleSystemComponent::GetNameForMaterial(UMaterialInterface * InMaterial) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343275)

Комментарий исходника

```
returns the name associated with the passed in material, returns NAME_None if it is not found
```

<a id="sym-1307331"></a>

## UParticleSystemComponent::GetApproxMemoryUsage

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1511 · prototype

```
uint32 UParticleSystemComponent::GetApproxMemoryUsage() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343278)

Комментарий исходника

```
Returns an approximate memory usage value for this component.
```

<a id="sym-1307332"></a>

## UParticleSystemComponent::UpdateLODInformation

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1516 · prototype

```
void UParticleSystemComponent::UpdateLODInformation()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343152)

Комментарий исходника

```
@todo document
```

<a id="sym-1307333"></a>

## UParticleSystemComponent::CreateDynamicDataFromReplay

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1529 · prototype

```
FDynamicEmitterDataBase * UParticleSystemComponent::CreateDynamicDataFromReplay(FParticleEmitterInstance * EmitterInstance,const FDynamicEmitterReplayDataBase * EmitterReplayData,bool bSelected,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343143)

Комментарий исходника

```
Static: Supplied with a chunk of replay data, this method will create dynamic emitter data that can
be used to render the particle system

@param	EmitterInstance		Emitter instance this replay is playing on
@param	EmitterReplayData	Incoming replay data of any time, cannot be NULL
@param	bSelected			true if the particle system is currently selected
@param	InFeatureLevel		The relevant shader feature level

@return	The newly created dynamic data, or NULL on failure
```

<a id="sym-1307334"></a>

## UParticleSystemComponent::CreateDynamicData

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1538 · prototype

```
FParticleDynamicData * UParticleSystemComponent::CreateDynamicData(ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343144)

Комментарий исходника

```
Creates dynamic particle data for rendering the particle system this frame.  This function
handle creation of dynamic data for regularly simulated particles, but also handles capture
and playback of particle replay data.
@param InFeatureLevel - The relevant shader feature level.
@return	Returns the dynamic data to render this frame
```

<a id="sym-1307335"></a>

## UParticleSystemComponent::OrientZAxisTowardCamera

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1541 · prototype

```
void UParticleSystemComponent::OrientZAxisTowardCamera()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343153)

Комментарий исходника

```
Orients the Z axis of the ParticleSystemComponent toward the camera while preserving the X axis direction
```

<a id="sym-1307336"></a>

## UParticleSystemComponent::ClearDynamicData

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1544 · prototype

```
void UParticleSystemComponent::ClearDynamicData()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343150)

Комментарий исходника

```
Clears dynamic data on the rendering thread.
```

<a id="sym-1307337"></a>

## UParticleSystemComponent::UpdateDynamicData

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1547 · prototype

```
void UParticleSystemComponent::UpdateDynamicData()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343151)

Комментарий исходника

```
@todo document
```

<a id="sym-1307338"></a>

## UParticleSystemComponent::GetCurrentLODIndex

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1550 · function

```
int32 UParticleSystemComponent::GetCurrentLODIndex() const
```

AST · строки 1550–1553

```
1552 Возвращает LODLevel
```

<a id="sym-1307339"></a>

## UParticleSystemComponent::InitParticles

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1556 · prototype

```
void UParticleSystemComponent::InitParticles()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343191)

Комментарий исходника

```
If particles have not already been initialised (ie. EmitterInstances created) do it now.
```

<a id="sym-1307340"></a>

## UParticleSystemComponent::ResetParticles

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1560 · prototype

```
void UParticleSystemComponent::ResetParticles(bool bEmptyInstances=false)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343192)

Комментарий исходника

```
@todo document
```

<a id="sym-1307341"></a>

## UParticleSystemComponent::ResetBurstLists

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1564 · prototype

```
void UParticleSystemComponent::ResetBurstLists()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343193)

Комментарий исходника

```
@todo document
```

<a id="sym-1307342"></a>

## UParticleSystemComponent::UpdateInstances

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1568 · prototype

```
void UParticleSystemComponent::UpdateInstances(bool bEmptyInstances=false)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343207)

Комментарий исходника

```
@todo document
```

<a id="sym-1307343"></a>

## UParticleSystemComponent::HasCompleted

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1572 · prototype

```
bool UParticleSystemComponent::HasCompleted()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343214)

Комментарий исходника

```
@todo document
```

<a id="sym-1307344"></a>

## UParticleSystemComponent::InitializeSystem

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1576 · prototype

```
void UParticleSystemComponent::InitializeSystem()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343215)

Комментарий исходника

```
@todo document
```

<a id="sym-1307345"></a>

## UParticleSystemComponent::ConditionalCacheViewRelevanceFlags

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1584 · prototype

```
void UParticleSystemComponent::ConditionalCacheViewRelevanceFlags(class UParticleSystem * NewTemplate=NULL)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343217)

Комментарий исходника

```
Cache the view-relevance for each emitter at each LOD level if needed.

@param	NewTemplate		The UParticleSystem* to use as the template.
						If NULL, use the currently set template.
```

<a id="sym-1307346"></a>

## UParticleSystemComponent::AutoPopulateInstanceProperties

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1587 · prototype

```
void UParticleSystemComponent::AutoPopulateInstanceProperties()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343255)

Комментарий исходника

```
Auto-populate the instance parameters based on contained modules.
```

<a id="sym-1307347"></a>

## UParticleSystemComponent::ReportEventSpawn

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1599 · prototype

```
void UParticleSystemComponent::ReportEventSpawn(const FName InEventName,const float InEmitterTime,const FVector InLocation,const FVector InVelocity,const TArray<class UParticleModuleEventSendToGame * > & InEventData)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343261)

Комментарий исходника

```
Record a spawning event.

@param	InEventName			The name of the event that fired.
@param	InEmitterTime		The emitter time when the event fired.
@param	InLocation			The location of the particle when the event fired.
@param	InVelocity			The velocity of the particle when the event fired.
 @param  InEventData         Gamespecific event data payload
```

<a id="sym-1307348"></a>

## UParticleSystemComponent::ReportEventDeath

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1612 · prototype

```
void UParticleSystemComponent::ReportEventDeath(const FName InEventName,const float InEmitterTime,const FVector InLocation,const FVector InVelocity,const TArray<class UParticleModuleEventSendToGame * > & InEventData,const float InParticleTime)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343262)

Комментарий исходника

```
Record a death event.

@param	InEventName			The name of the event that fired.
@param	InEmitterTime		The emitter time when the event fired.
@param	InLocation			The location of the particle when the event fired.
@param	InVelocity			The velocity of the particle when the event fired.
 @param  InEventData         Gamespecific event data payload
@param	InParticleTime		The relative life of the particle when the event fired.
```

<a id="sym-1307349"></a>

## UParticleSystemComponent::ReportEventCollision

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1630 · prototype

```
void UParticleSystemComponent::ReportEventCollision(const FName InEventName,const float InEmitterTime,const FVector InLocation,const FVector InDirection,const FVector InVelocity,const TArray<class UParticleModuleEventSendToGame * > & InEventData,const float InParticleTime,const FVector InNormal,const float InTime,const int32 InItem,const FName InBoneName,UPhysicalMaterial * PhysMat)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343263)

Комментарий исходника

```
Record a collision event.

@param	InEventName		The name of the event that fired.
@param	InEmitterTime	The emitter time when the event fired.
@param	InLocation		The location of the particle when the event fired.
@param	InDirection		The direction of the particle when the event fired.
@param	InVelocity		The velocity of the particle when the event fired.
 @param  InEventData         Gamespecific event data payload
@param	InParticleTime	The relative life of the particle when the event fired.
@param	InNormal		Normal vector of the collision in coordinate system of the returner. Zero=none.
@param	InTime			Time until hit, if line check.
@param	InItem			Primitive data item which was hit, INDEX_NONE=none.
@param	InBoneName		Name of bone we hit (for skeletal meshes).
```

<a id="sym-1307350"></a>

## UParticleSystemComponent::ReportEventBurst

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1642 · prototype

```
void UParticleSystemComponent::ReportEventBurst(const FName InEventName,const float InEmitterTime,const int32 ParticleCount,const FVector InLocation,const TArray<class UParticleModuleEventSendToGame * > & InEventData)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343264)

Комментарий исходника

```
Record a bursting event.

@param	InEventName			The name of the event that fired.
@param	InEmitterTime		The emitter time when the event fired.
 @param  InParticleCount     The number of particles spawned in the burst
@param	InLocation			The location of the particle emitter when the event fired.
```

<a id="sym-1307351"></a>

## UParticleSystemComponent::GenerateParticleEvent

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1655 · prototype

```
void UParticleSystemComponent::GenerateParticleEvent(const FName InEventName,const float InEmitterTime,const FVector InLocation,const FVector InDirection,const FVector InVelocity)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343265)

Комментарий исходника

```
Record a kismet event.

@param	InEventName				The name of the event that fired.
@param	InEmitterTime			The emitter time when the event fired.
@param	InLocation				The location of the particle when the event fired.
@param	InVelocity				The velocity of the particle when the event fired.
@param	InNormal				Normal vector of the collision in coordinate system of the returner. Zero=none.
```

<a id="sym-1307352"></a>

## UParticleSystemComponent::FindReplayClipForIDNumber

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1664 · prototype

```
UParticleSystemReplay * UParticleSystemComponent::FindReplayClipForIDNumber(const int32 InClipIDNumber)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343269)

Комментарий исходника

```
Finds the replay clip of the specified ID number

@return Returns the replay clip or NULL if none
```

<a id="sym-1307353"></a>

## UParticleSystemComponent::KillParticlesForced

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1667 · prototype

```
void UParticleSystemComponent::KillParticlesForced()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343266)

Комментарий исходника

```
@todo document
```

<a id="sym-1307354"></a>

## UParticleSystemComponent::SetVectorRandParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1673 · prototype

```
void UParticleSystemComponent::SetVectorRandParameter(FName ParameterName,const FVector & Param,const FVector & ParamLow)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343243)

Комментарий исходника

```
Set a named random vector instance parameter on this ParticleSystemComponent. 
Updates the parameter if it already exists, or creates a new entry if not.
```

<a id="sym-1307355"></a>

## UParticleSystemComponent::SetVectorUnitRandParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1681 · prototype

```
void UParticleSystemComponent::SetVectorUnitRandParameter(FName ParameterName,const FVector & Param,const FVector & ParamLow)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343244)

Комментарий исходника

```
Set a named random unit vector instance parameter on this ParticleSystemComponent.
Updates the parameter if it already exists, or creates a new entry if not.
```

<a id="sym-1307356"></a>

## UParticleSystemComponent::SetFloatRandParameter

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1687 · prototype

```
void UParticleSystemComponent::SetFloatRandParameter(FName ParameterName,float Param,float ParamLow)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343241)

Комментарий исходника

```
Set a named random float instance parameter on this ParticleSystemComponent. 
Updates the parameter if it already exists, or creates a new entry if not.
```

<a id="sym-1307357"></a>

## UParticleSystemComponent::ForceUpdateBounds

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1692 · prototype

```
void UParticleSystemComponent::ForceUpdateBounds()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343267)

Комментарий исходника

```
Force the component to update its bounding box.
```

<a id="sym-1307358"></a>

## UParticleSystemComponent::RewindEmitterInstances

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1696 · prototype

```
void UParticleSystemComponent::RewindEmitterInstances()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343219)

Комментарий исходника

```
@todo document
```

<a id="sym-1307359"></a>

## UParticleSystemComponent::DetermineLODLevelForLocation

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1704 · prototype

```
int32 UParticleSystemComponent::DetermineLODLevelForLocation(const FVector & EffectLocation)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343235)

Комментарий исходника

```
This will determine which LOD to use based off the specific ParticleSystem passed in
and the distance to where that PS is being displayed.

@note:  This is distance based LOD not perf based.  Perf and distance are orthogonal concepts.
```

<a id="sym-1307360"></a>

## UParticleSystemComponent::SetLODLevel

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1707 · prototype

```
void UParticleSystemComponent::SetLODLevel(int32 InLODLevel)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343236)

Комментарий исходника

```
Set the LOD level of the particle system
```

<a id="sym-1307361"></a>

## UParticleSystemComponent::GetLODLevel

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1710 · prototype

```
int32 UParticleSystemComponent::GetLODLevel()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343237)

Комментарий исходника

```
Get the LOD level of the particle system
```

<a id="sym-1307362"></a>

## UParticleSystemComponent::ResetToDefaults

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1713 · prototype

```
void UParticleSystemComponent::ResetToDefaults()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343206)

Комментарий исходника

```
stops the emitter, unregisters the component, and resets the component's properties to the values of its template
```

<a id="sym-1307363"></a>

## UParticleSystemComponent::ShouldComputeLODFromGameThread

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1720 · prototype

```
bool UParticleSystemComponent::ShouldComputeLODFromGameThread()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343268)

Комментарий исходника

```
Returns true if this component can and should compute it's LOD without
visibility information from the renderer.
```

<a id="sym-1307364"></a>

## UParticleSystemComponent::GetPerfStatsContext

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1723 · function

```
FParticlePerfStatsContext UParticleSystemComponent::GetPerfStatsContext()
```

AST · строки 1723–1723

```
1723 Возвращает FParticlePerfStatsContext(GetWorld(), Template, this)
```

<a id="sym-1307365"></a>

## UParticleSystemComponent::SetAutoAttachParams

Source/Runtime/Engine/Classes/Particles/ParticleSystemComponent.h, строка 1730 · function

```
void UParticleSystemComponent::SetAutoAttachParams(USceneComponent * Parent,FName SocketName,EAttachLocation::Type LocationType)
```

AST · строки 1730–1736

```
1732 Записывает в AutoAttachParent значение Parent
1733 Записывает в AutoAttachSocketName значение SocketName
1735 Вызывает USceneComponent::ConvertAttachLocation(LocationType, AutoAttachLocationRule, AutoAttachRotationRule, AutoAttachScaleRule)
```

<a id="sym-1307366"></a>

## FPSCTickData::FPSCTickData

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 30 · prototype

```
FPSCTickData::FPSCTickData()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343357)

<a id="sym-1307367"></a>

## FParticleSystemWorldManagerTickFunction::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 54 · prototype

```
FParticleSystemWorldManagerTickFunction::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1307368"></a>

## FParticleSystemWorldManagerTickFunction::DiagnosticMessage

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 58 · prototype

```
FString FParticleSystemWorldManagerTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343355)

<a id="sym-1307369"></a>

## FParticleSystemWorldManagerTickFunction::DiagnosticContext

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 59 · prototype

```
FName FParticleSystemWorldManagerTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343356)

<a id="sym-1307370"></a>

## FParticleSystemWorldManager::OnWorldInit

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 87 · prototype

```
void FParticleSystemWorldManager::OnWorldInit(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343329)

<a id="sym-1307371"></a>

## FParticleSystemWorldManager::OnWorldCleanup

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 88 · prototype

```
void FParticleSystemWorldManager::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343330)

<a id="sym-1307372"></a>

## FParticleSystemWorldManager::OnPreWorldFinishDestroy

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 89 · prototype

```
void FParticleSystemWorldManager::OnPreWorldFinishDestroy(UWorld * World)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343331)

<a id="sym-1307373"></a>

## FParticleSystemWorldManager::OnWorldBeginTearDown

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 90 · prototype

```
void FParticleSystemWorldManager::OnWorldBeginTearDown(UWorld * World)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343332)

<a id="sym-1307374"></a>

## FParticleSystemWorldManager::FTickList::FTickList

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 96 · function

```
FParticleSystemWorldManager::FTickList::FTickList(FParticleSystemWorldManager * InOwner)
```

AST · строки 96–99

```
97 Инициализирует — :Owner(InOwner)
98 Пустое тело функции.
```

<a id="sym-1307375"></a>

## FParticleSystemWorldManager::FTickList::Add

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 106 · prototype

```
void FParticleSystemWorldManager::FTickList::Add(int32 Handle)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343358)

<a id="sym-1307376"></a>

## FParticleSystemWorldManager::FTickList::Remove

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 107 · prototype

```
void FParticleSystemWorldManager::FTickList::Remove(int32 Handle)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343359)

<a id="sym-1307377"></a>

## FParticleSystemWorldManager::FTickList::Reset

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 108 · prototype

```
void FParticleSystemWorldManager::FTickList::Reset()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343360)

<a id="sym-1307378"></a>

## FParticleSystemWorldManager::FTickList::Num

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 109 · function

```
int32 FParticleSystemWorldManager::FTickList::Num() const
```

Возвращает результат TickList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает TickList.Num()
```

<a id="sym-1307379"></a>

## FParticleSystemWorldManager::FTickList::operator []

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 110 · function

```
int32 & FParticleSystemWorldManager::FTickList::operator [](const int32 Index)
```

Возвращает результат индексирования TickList значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа TickList.

Границы Ctags · строки 110–110

```
110 Возвращает TickList[Index]
```

<a id="sym-1307380"></a>

## FParticleSystemWorldManager::FTickList::Get

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 111 · function

```
TArray<int32> & FParticleSystemWorldManager::FTickList::Get()
```

Границы Ctags · строки 111–111

```
111 Возвращает TickList
```

<a id="sym-1307381"></a>

## FParticleSystemWorldManager::OnStartup

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 115 · prototype

```
void FParticleSystemWorldManager::OnStartup()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343327)

<a id="sym-1307382"></a>

## FParticleSystemWorldManager::OnShutdown

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 116 · prototype

```
void FParticleSystemWorldManager::OnShutdown()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343328)

<a id="sym-1307383"></a>

## FParticleSystemWorldManager::Get

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 118 · function

```
FParticleSystemWorldManager * FParticleSystemWorldManager::Get(UWorld * World)
```

AST · строки 118–127

```
120 Объявляет — FParticleSystemWorldManager** Ret = WorldManagers.Find(World);
121 Если (Ret)
123   Вызывает checkSlow(*Ret)
124   Возвращает *Ret
126 Возвращает nullptr
```

<a id="sym-1307384"></a>

## FParticleSystemWorldManager::FParticleSystemWorldManager

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 129 · prototype

```
FParticleSystemWorldManager::FParticleSystemWorldManager(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343333)

<a id="sym-1307385"></a>

## FParticleSystemWorldManager::~FParticleSystemWorldManager

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 130 · prototype

```
FParticleSystemWorldManager::~FParticleSystemWorldManager()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343334)

<a id="sym-1307386"></a>

## FParticleSystemWorldManager::Cleanup

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 131 · prototype

```
void FParticleSystemWorldManager::Cleanup()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343338)

<a id="sym-1307387"></a>

## FParticleSystemWorldManager::RegisterComponent

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 133 · prototype

```
bool FParticleSystemWorldManager::RegisterComponent(UParticleSystemComponent * PSC)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343339)

<a id="sym-1307388"></a>

## FParticleSystemWorldManager::UnregisterComponent

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 134 · prototype

```
void FParticleSystemWorldManager::UnregisterComponent(UParticleSystemComponent * PSC)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343340)

<a id="sym-1307389"></a>

## FParticleSystemWorldManager::GetTickData

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 136 · function

```
FPSCTickData & FParticleSystemWorldManager::GetTickData(int32 Handle)
```

Возвращает результат индексирования PSCTickData значением Handle. Проверка допустимости индекса внутри оператора [] зависит от типа PSCTickData.

Границы Ctags · строки 136–136

```
136 Возвращает PSCTickData[Handle]
```

<a id="sym-1307390"></a>

## FParticleSystemWorldManager::GetManagedComponent

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 137 · function

```
UParticleSystemComponent * FParticleSystemWorldManager::GetManagedComponent(int32 Handle)
```

Возвращает результат индексирования ManagedPSCs значением Handle. Проверка допустимости индекса внутри оператора [] зависит от типа ManagedPSCs.

AST · строки 137–137

```
137 Возвращает ManagedPSCs[Handle]
```

<a id="sym-1307391"></a>

## FParticleSystemWorldManager::Tick

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 139 · prototype

```
void FParticleSystemWorldManager::Tick(ETickingGroup TickGroup,float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343348)

<a id="sym-1307392"></a>

## FParticleSystemWorldManager::AddReferencedObjects

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 142 · prototype

```
void FParticleSystemWorldManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343335)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1307393"></a>

## FParticleSystemWorldManager::GetReferencerName

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 143 · prototype

```
FString FParticleSystemWorldManager::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343336)

<a id="sym-1307394"></a>

## FParticleSystemWorldManager::Dump

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 145 · prototype

```
void FParticleSystemWorldManager::Dump()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343351)

<a id="sym-1307395"></a>

## FParticleSystemWorldManager::SetTickGroupPriority

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 147 · prototype

```
void FParticleSystemWorldManager::SetTickGroupPriority(const int32 ParticleSystemTickGroupIndex,const bool bHighPriority)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343352)

<a id="sym-1307396"></a>

## FParticleSystemWorldManager::SetFirstHighPriTickGroup

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 148 · prototype

```
void FParticleSystemWorldManager::SetFirstHighPriTickGroup(int FirstHighPriTickGroupIndex)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 55](symbols-1344.md#sym-1343315)

<a id="sym-1307397"></a>

## FParticleSystemWorldManager::HandlePostGarbageCollect

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 152 · prototype

```
void FParticleSystemWorldManager::HandlePostGarbageCollect()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343337)

Комментарий исходника

```
Clean up dead components post GC
```

<a id="sym-1307398"></a>

## FParticleSystemWorldManager::BuildTickLists

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 157 · prototype

```
void FParticleSystemWorldManager::BuildTickLists(int32 StartIndex,ETickingGroup CurrTickGroup)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343345)

<a id="sym-1307399"></a>

## FParticleSystemWorldManager::ProcessTickList

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 160 · prototype

```
void FParticleSystemWorldManager::ProcessTickList(float DeltaTime,ELevelTick TickType,ETickingGroup TickGroup,TArray<FTickList> & TickLists,const FGraphEventRef & TickGroupCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343346)

<a id="sym-1307400"></a>

## FParticleSystemWorldManager::FlushAsyncTicks

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 161 · prototype

```
void FParticleSystemWorldManager::FlushAsyncTicks(const FGraphEventRef & TickGroupCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343343)

<a id="sym-1307401"></a>

## FParticleSystemWorldManager::QueueAsyncTick

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 162 · prototype

```
void FParticleSystemWorldManager::QueueAsyncTick(int32 Handle,const FGraphEventRef & TickGroupCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343344)

<a id="sym-1307402"></a>

## FParticleSystemWorldManager::AddPSC

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 164 · prototype

```
void FParticleSystemWorldManager::AddPSC(UParticleSystemComponent * PSC)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343341)

<a id="sym-1307403"></a>

## FParticleSystemWorldManager::RemovePSC

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 165 · prototype

```
void FParticleSystemWorldManager::RemovePSC(int32 PSCIndex)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343342)

<a id="sym-1307404"></a>

## FParticleSystemWorldManager::HandleManagerEnabled

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 167 · prototype

```
void FParticleSystemWorldManager::HandleManagerEnabled()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343349)

<a id="sym-1307405"></a>

## FParticleSystemWorldManager::ClearPendingUnregister

Source/Runtime/Engine/Classes/Particles/ParticleSystemManager.h, строка 169 · prototype

```
void FParticleSystemWorldManager::ClearPendingUnregister()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343347)

<a id="sym-1307406"></a>

## FParticleEmitterReplayFrame::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/ParticleSystemReplay.h, строка 15 · prototype

```
FParticleEmitterReplayFrame::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1307407"></a>

## FParticleEmitterReplayFrame::FParticleEmitterReplayFrame

Source/Runtime/Engine/Classes/Particles/ParticleSystemReplay.h, строка 29 · function

```
FParticleEmitterReplayFrame::FParticleEmitterReplayFrame()
```

AST · строки 29–34

```
30 Инициализирует — : EmitterType( DET_Unknown ) , OriginalEmitterIndex( 0 ) , FrameState( NULL )
33 Пустое тело функции.
```

<a id="sym-1307408"></a>

## FParticleEmitterReplayFrame::~FParticleEmitterReplayFrame

Source/Runtime/Engine/Classes/Particles/ParticleSystemReplay.h, строка 35 · function

```
FParticleEmitterReplayFrame::~FParticleEmitterReplayFrame()
```

AST · строки 35–43

```
38 Если ( FrameState != NULL )
40   Операция — delete FrameState
41   Записывает в FrameState значение NULL
```

<a id="sym-1307409"></a>

## FParticleSystemReplayFrame::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/ParticleSystemReplay.h, строка 54 · prototype

```
FParticleSystemReplayFrame::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1307410"></a>

## UParticleSystemReplay::Serialize

Source/Runtime/Engine/Classes/Particles/ParticleSystemReplay.h, строка 80 · prototype

```
void UParticleSystemReplay::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343280)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1307411"></a>

## UParticleModuleMeshRotation::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleMeshRotation.h, строка 32 · prototype

```
void UParticleModuleMeshRotation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342349)

<a id="sym-1307412"></a>

## UParticleModuleMeshRotation::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleMeshRotation.h, строка 34 · prototype

```
void UParticleModuleMeshRotation::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342348)

<a id="sym-1307413"></a>

## UParticleModuleMeshRotation::Spawn

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleMeshRotation.h, строка 38 · prototype

```
void UParticleModuleMeshRotation::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342350)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1307414"></a>

## UParticleModuleMeshRotation::TouchesMeshRotation

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleMeshRotation.h, строка 39 · function

```
bool UParticleModuleMeshRotation::TouchesMeshRotation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-1307415"></a>

## UParticleModuleMeshRotation::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleMeshRotation.h, строка 43 · prototype

```
void UParticleModuleMeshRotation::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342347)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307416"></a>

## UParticleModuleMeshRotation::SpawnEx

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleMeshRotation.h, строка 53 · prototype

```
void UParticleModuleMeshRotation::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342351)

Комментарий исходника

```
Extended version of spawn, allows for using a random stream for distribution value retrieval

@param	Owner				The particle emitter instance that is spawning
@param	Offset				The offset to the modules payload data
@param	SpawnTime			The time of the spawn
@param	InRandomStream		The random stream to use for retrieving random values
```

<a id="sym-1307417"></a>

## UParticleModuleMeshRotation_Seeded::GetRandomSeedInfo

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleMeshRotation_Seeded.h, строка 24 · function

```
FParticleRandomSeedInfo * UParticleModuleMeshRotation_Seeded::GetRandomSeedInfo()
```

Применяет унарный оператор & к RandomSeedInfo и возвращает результат.

AST · строки 24–27

```
26 Возвращает &RandomSeedInfo
```

<a id="sym-1307418"></a>

## UParticleModuleMeshRotation_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleMeshRotation_Seeded.h, строка 28 · prototype

```
void UParticleModuleMeshRotation_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342353)

<a id="sym-1307419"></a>

## UParticleModuleRotation::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleRotation.h, строка 27 · prototype

```
void UParticleModuleRotation::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342379)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307420"></a>

## UParticleModuleRotation::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleRotation.h, строка 31 · prototype

```
void UParticleModuleRotation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342381)

<a id="sym-1307421"></a>

## UParticleModuleRotation::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleRotation.h, строка 33 · prototype

```
void UParticleModuleRotation::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342380)

<a id="sym-1307422"></a>

## UParticleModuleRotation::Spawn

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleRotation.h, строка 37 · prototype

```
void UParticleModuleRotation::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342382)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1307423"></a>

## UParticleModuleRotation::SpawnEx

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleRotation.h, строка 48 · prototype

```
void UParticleModuleRotation::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342383)

Комментарий исходника

```
Extended version of spawn, allows for using a random stream for distribution value retrieval

@param	Owner				The particle emitter instance that is spawning
@param	Offset				The offset to the modules payload data
@param	SpawnTime			The time of the spawn
@param	InRandomStream		The random stream to use for retrieving random values
```

<a id="sym-1307424"></a>

## UParticleModuleRotationOverLifetime::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleRotationOverLifetime.h, строка 34 · prototype

```
void UParticleModuleRotationOverLifetime::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342397)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307425"></a>

## UParticleModuleRotationOverLifetime::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleRotationOverLifetime.h, строка 38 · prototype

```
void UParticleModuleRotationOverLifetime::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342399)

<a id="sym-1307426"></a>

## UParticleModuleRotationOverLifetime::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleRotationOverLifetime.h, строка 40 · prototype

```
void UParticleModuleRotationOverLifetime::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342398)

<a id="sym-1307427"></a>

## UParticleModuleRotationOverLifetime::Update

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleRotationOverLifetime.h, строка 44 · prototype

```
void UParticleModuleRotationOverLifetime::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342400)

Комментарий исходника

```
Begin UParticleModule Interface
```

<a id="sym-1307428"></a>

## UParticleModuleRotation_Seeded::GetRandomSeedInfo

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleRotation_Seeded.h, строка 24 · function

```
FParticleRandomSeedInfo * UParticleModuleRotation_Seeded::GetRandomSeedInfo()
```

Применяет унарный оператор & к RandomSeedInfo и возвращает результат.

AST · строки 24–27

```
26 Возвращает &RandomSeedInfo
```

<a id="sym-1307429"></a>

## UParticleModuleRotation_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Classes/Particles/Rotation/ParticleModuleRotation_Seeded.h, строка 28 · prototype

```
void UParticleModuleRotation_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342385)

<a id="sym-1307430"></a>

## UParticleModuleMeshRotationRate::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRate.h, строка 29 · prototype

```
void UParticleModuleMeshRotationRate::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342358)

<a id="sym-1307431"></a>

## UParticleModuleMeshRotationRate::PostInitProperties

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRate.h, строка 31 · prototype

```
void UParticleModuleMeshRotationRate::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342357)

<a id="sym-1307432"></a>

## UParticleModuleMeshRotationRate::Spawn

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRate.h, строка 35 · prototype

```
void UParticleModuleMeshRotationRate::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342359)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307433"></a>

## UParticleModuleMeshRotationRate::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRate.h, строка 36 · prototype

```
void UParticleModuleMeshRotationRate::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342361)

<a id="sym-1307434"></a>

## UParticleModuleMeshRotationRate::TouchesMeshRotation

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRate.h, строка 37 · function

```
bool UParticleModuleMeshRotationRate::TouchesMeshRotation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-1307435"></a>

## UParticleModuleMeshRotationRate::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRate.h, строка 41 · prototype

```
void UParticleModuleMeshRotationRate::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342356)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307436"></a>

## UParticleModuleMeshRotationRate::SpawnEx

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRate.h, строка 51 · prototype

```
void UParticleModuleMeshRotationRate::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342360)

Комментарий исходника

```
Extended version of spawn, allows for using a random stream for distribution value retrieval

@param	Owner				The particle emitter instance that is spawning
@param	Offset				The offset to the modules payload data
@param	SpawnTime			The time of the spawn
@param	InRandomStream		The random stream to use for retrieving random values
```

<a id="sym-1307437"></a>

## UParticleModuleMeshRotationRateMultiplyLife::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRateMultiplyLife.h, строка 30 · prototype

```
void UParticleModuleMeshRotationRateMultiplyLife::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342367)

<a id="sym-1307438"></a>

## UParticleModuleMeshRotationRateMultiplyLife::PostInitProperties

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRateMultiplyLife.h, строка 32 · prototype

```
void UParticleModuleMeshRotationRateMultiplyLife::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342366)

<a id="sym-1307439"></a>

## UParticleModuleMeshRotationRateMultiplyLife::Spawn

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRateMultiplyLife.h, строка 36 · prototype

```
void UParticleModuleMeshRotationRateMultiplyLife::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342368)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307440"></a>

## UParticleModuleMeshRotationRateMultiplyLife::Update

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRateMultiplyLife.h, строка 37 · prototype

```
void UParticleModuleMeshRotationRateMultiplyLife::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342369)

<a id="sym-1307441"></a>

## UParticleModuleMeshRotationRateMultiplyLife::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRateMultiplyLife.h, строка 38 · prototype

```
void UParticleModuleMeshRotationRateMultiplyLife::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342370)

<a id="sym-1307442"></a>

## UParticleModuleMeshRotationRateMultiplyLife::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRateMultiplyLife.h, строка 42 · prototype

```
void UParticleModuleMeshRotationRateMultiplyLife::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342365)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307443"></a>

## UParticleModuleMeshRotationRateOverLife::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRateOverLife.h, строка 36 · prototype

```
void UParticleModuleMeshRotationRateOverLife::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342374)

<a id="sym-1307444"></a>

## UParticleModuleMeshRotationRateOverLife::PostInitProperties

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRateOverLife.h, строка 38 · prototype

```
void UParticleModuleMeshRotationRateOverLife::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342373)

<a id="sym-1307445"></a>

## UParticleModuleMeshRotationRateOverLife::Spawn

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRateOverLife.h, строка 42 · prototype

```
void UParticleModuleMeshRotationRateOverLife::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342375)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307446"></a>

## UParticleModuleMeshRotationRateOverLife::Update

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRateOverLife.h, строка 43 · prototype

```
void UParticleModuleMeshRotationRateOverLife::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342376)

<a id="sym-1307447"></a>

## UParticleModuleMeshRotationRateOverLife::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRateOverLife.h, строка 44 · prototype

```
void UParticleModuleMeshRotationRateOverLife::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342377)

<a id="sym-1307448"></a>

## UParticleModuleMeshRotationRateOverLife::TouchesMeshRotation

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRateOverLife.h, строка 45 · function

```
bool UParticleModuleMeshRotationRateOverLife::TouchesMeshRotation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1307449"></a>

## UParticleModuleMeshRotationRateOverLife::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRateOverLife.h, строка 49 · prototype

```
void UParticleModuleMeshRotationRateOverLife::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342372)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307450"></a>

## UParticleModuleMeshRotationRate_Seeded::GetRandomSeedInfo

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRate_Seeded.h, строка 24 · function

```
FParticleRandomSeedInfo * UParticleModuleMeshRotationRate_Seeded::GetRandomSeedInfo()
```

Применяет унарный оператор & к RandomSeedInfo и возвращает результат.

AST · строки 24–27

```
26 Возвращает &RandomSeedInfo
```

<a id="sym-1307451"></a>

## UParticleModuleMeshRotationRate_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleMeshRotationRate_Seeded.h, строка 28 · prototype

```
void UParticleModuleMeshRotationRate_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342363)

<a id="sym-1307452"></a>

## UParticleModuleRotationRate::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleRotationRate.h, строка 28 · prototype

```
void UParticleModuleRotationRate::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342387)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307453"></a>

## UParticleModuleRotationRate::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleRotationRate.h, строка 32 · prototype

```
void UParticleModuleRotationRate::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342390)

<a id="sym-1307454"></a>

## UParticleModuleRotationRate::PostInitProperties

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleRotationRate.h, строка 34 · prototype

```
void UParticleModuleRotationRate::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342388)

<a id="sym-1307455"></a>

## UParticleModuleRotationRate::CompileModule

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleRotationRate.h, строка 38 · prototype

```
void UParticleModuleRotationRate::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342389)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307456"></a>

## UParticleModuleRotationRate::Spawn

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleRotationRate.h, строка 39 · prototype

```
void UParticleModuleRotationRate::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342391)

<a id="sym-1307457"></a>

## UParticleModuleRotationRate::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleRotationRate.h, строка 40 · prototype

```
void UParticleModuleRotationRate::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342393)

<a id="sym-1307458"></a>

## UParticleModuleRotationRate::SpawnEx

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleRotationRate.h, строка 51 · prototype

```
void UParticleModuleRotationRate::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342392)

Комментарий исходника

```
Extended version of spawn, allows for using a random stream for distribution value retrieval

@param	Owner				The particle emitter instance that is spawning
@param	Offset				The offset to the modules payload data
@param	SpawnTime			The time of the spawn
@param	InRandomStream		The random stream to use for retrieving random values
```

<a id="sym-1307459"></a>

## UParticleModuleRotationRateMultiplyLife::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleRotationRateMultiplyLife.h, строка 28 · prototype

```
void UParticleModuleRotationRateMultiplyLife::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342424)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307460"></a>

## UParticleModuleRotationRateMultiplyLife::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleRotationRateMultiplyLife.h, строка 32 · prototype

```
void UParticleModuleRotationRateMultiplyLife::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342426)

<a id="sym-1307461"></a>

## UParticleModuleRotationRateMultiplyLife::PostInitProperties

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleRotationRateMultiplyLife.h, строка 34 · prototype

```
void UParticleModuleRotationRateMultiplyLife::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342425)

<a id="sym-1307462"></a>

## UParticleModuleRotationRateMultiplyLife::Spawn

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleRotationRateMultiplyLife.h, строка 38 · prototype

```
void UParticleModuleRotationRateMultiplyLife::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342427)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307463"></a>

## UParticleModuleRotationRateMultiplyLife::Update

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleRotationRateMultiplyLife.h, строка 39 · prototype

```
void UParticleModuleRotationRateMultiplyLife::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342428)

<a id="sym-1307464"></a>

## UParticleModuleRotationRateMultiplyLife::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleRotationRateMultiplyLife.h, строка 40 · prototype

```
void UParticleModuleRotationRateMultiplyLife::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342429)

<a id="sym-1307465"></a>

## UParticleModuleRotationRate_Seeded::GetRandomSeedInfo

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleRotationRate_Seeded.h, строка 24 · function

```
FParticleRandomSeedInfo * UParticleModuleRotationRate_Seeded::GetRandomSeedInfo()
```

Применяет унарный оператор & к RandomSeedInfo и возвращает результат.

AST · строки 24–27

```
26 Возвращает &RandomSeedInfo
```

<a id="sym-1307466"></a>

## UParticleModuleRotationRate_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Classes/Particles/RotationRate/ParticleModuleRotationRate_Seeded.h, строка 28 · prototype

```
void UParticleModuleRotationRate_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342395)

<a id="sym-1307467"></a>

## UParticleModuleSize::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSize.h, строка 28 · prototype

```
void UParticleModuleSize::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342803)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307468"></a>

## UParticleModuleSize::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSize.h, строка 32 · prototype

```
void UParticleModuleSize::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342806)

<a id="sym-1307469"></a>

## UParticleModuleSize::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSize.h, строка 34 · prototype

```
void UParticleModuleSize::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342804)

<a id="sym-1307470"></a>

## UParticleModuleSize::CompileModule

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSize.h, строка 38 · prototype

```
void UParticleModuleSize::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342805)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307471"></a>

## UParticleModuleSize::Spawn

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSize.h, строка 39 · prototype

```
void UParticleModuleSize::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342807)

<a id="sym-1307472"></a>

## UParticleModuleSize::SpawnEx

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSize.h, строка 50 · prototype

```
void UParticleModuleSize::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342808)

Комментарий исходника

```
Extended version of spawn, allows for using a random stream for distribution value retrieval

@param	Owner				The particle emitter instance that is spawning
@param	Offset				The offset to the modules payload data
@param	SpawnTime			The time of the spawn
@param	InRandomStream		The random stream to use for retrieving random values
```

<a id="sym-1307473"></a>

## UParticleModuleSizeMultiplyLife::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeMultiplyLife.h, строка 50 · prototype

```
void UParticleModuleSizeMultiplyLife::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342812)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307474"></a>

## UParticleModuleSizeMultiplyLife::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeMultiplyLife.h, строка 54 · prototype

```
void UParticleModuleSizeMultiplyLife::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342815)

<a id="sym-1307475"></a>

## UParticleModuleSizeMultiplyLife::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeMultiplyLife.h, строка 56 · prototype

```
void UParticleModuleSizeMultiplyLife::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342813)

<a id="sym-1307476"></a>

## UParticleModuleSizeMultiplyLife::CompileModule

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeMultiplyLife.h, строка 60 · prototype

```
void UParticleModuleSizeMultiplyLife::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342814)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307477"></a>

## UParticleModuleSizeMultiplyLife::Spawn

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeMultiplyLife.h, строка 61 · prototype

```
void UParticleModuleSizeMultiplyLife::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342817)

<a id="sym-1307478"></a>

## UParticleModuleSizeMultiplyLife::Update

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeMultiplyLife.h, строка 62 · prototype

```
void UParticleModuleSizeMultiplyLife::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342818)

<a id="sym-1307479"></a>

## UParticleModuleSizeMultiplyLife::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeMultiplyLife.h, строка 63 · prototype

```
void UParticleModuleSizeMultiplyLife::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342819)

<a id="sym-1307480"></a>

## UParticleModuleSizeMultiplyLife::IsSizeMultiplyLife

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeMultiplyLife.h, строка 64 · function

```
bool UParticleModuleSizeMultiplyLife::IsSizeMultiplyLife()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-1307481"></a>

## UParticleModuleSizeMultiplyLife::IsValidForLODLevel

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeMultiplyLife.h, строка 67 · prototype

```
bool UParticleModuleSizeMultiplyLife::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342816)

<a id="sym-1307482"></a>

## UParticleModuleSizeScale::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeScale.h, строка 42 · prototype

```
void UParticleModuleSizeScale::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342821)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307483"></a>

## UParticleModuleSizeScale::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeScale.h, строка 46 · prototype

```
void UParticleModuleSizeScale::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342824)

<a id="sym-1307484"></a>

## UParticleModuleSizeScale::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeScale.h, строка 48 · prototype

```
void UParticleModuleSizeScale::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342822)

<a id="sym-1307485"></a>

## UParticleModuleSizeScale::CompileModule

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeScale.h, строка 52 · prototype

```
void UParticleModuleSizeScale::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342823)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307486"></a>

## UParticleModuleSizeScale::Spawn

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeScale.h, строка 53 · prototype

```
void UParticleModuleSizeScale::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342826)

<a id="sym-1307487"></a>

## UParticleModuleSizeScale::Update

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeScale.h, строка 54 · prototype

```
void UParticleModuleSizeScale::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342827)

<a id="sym-1307488"></a>

## UParticleModuleSizeScale::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeScale.h, строка 55 · prototype

```
void UParticleModuleSizeScale::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342828)

<a id="sym-1307489"></a>

## UParticleModuleSizeScale::IsValidForLODLevel

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeScale.h, строка 58 · prototype

```
bool UParticleModuleSizeScale::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342825)

<a id="sym-1307490"></a>

## UParticleModuleSizeScaleBySpeed::Update

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeScaleBySpeed.h, строка 31 · prototype

```
void UParticleModuleSizeScaleBySpeed::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342830)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307491"></a>

## UParticleModuleSizeScaleBySpeed::CompileModule

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSizeScaleBySpeed.h, строка 32 · prototype

```
void UParticleModuleSizeScaleBySpeed::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342831)

<a id="sym-1307492"></a>

## UParticleModuleSize_Seeded::GetRandomSeedInfo

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSize_Seeded.h, строка 24 · function

```
FParticleRandomSeedInfo * UParticleModuleSize_Seeded::GetRandomSeedInfo()
```

Применяет унарный оператор & к RandomSeedInfo и возвращает результат.

AST · строки 24–27

```
26 Возвращает &RandomSeedInfo
```

<a id="sym-1307493"></a>

## UParticleModuleSize_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Classes/Particles/Size/ParticleModuleSize_Seeded.h, строка 28 · prototype

```
void UParticleModuleSize_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342810)

<a id="sym-1307494"></a>

## UParticleModuleSpawn::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawn.h, строка 44 · prototype

```
void UParticleModuleSpawn::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342834)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307495"></a>

## UParticleModuleSpawn::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawn.h, строка 48 · prototype

```
void UParticleModuleSpawn::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342837)

<a id="sym-1307496"></a>

## UParticleModuleSpawn::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawn.h, строка 50 · prototype

```
void UParticleModuleSpawn::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342835)

<a id="sym-1307497"></a>

## UParticleModuleSpawn::PostLoad

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawn.h, строка 51 · prototype

```
void UParticleModuleSpawn::PostLoad()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342836)

<a id="sym-1307498"></a>

## UParticleModuleSpawn::GenerateLODModuleValues

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawn.h, строка 55 · prototype

```
bool UParticleModuleSpawn::GenerateLODModuleValues(UParticleModule * SourceModule,float Percentage,UParticleLODLevel * LODLevel)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342839)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307499"></a>

## UParticleModuleSpawn::GetSpawnAmount

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawn.h, строка 59 · prototype

```
bool UParticleModuleSpawn::GetSpawnAmount(const FContext & Context,int32 Offset,float OldLeftover,float DeltaTime,int32 & Number,float & Rate)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342838)

Комментарий исходника

```
~ Begin UParticleModuleSpawnBase Interface
```

<a id="sym-1307500"></a>

## UParticleModuleSpawn::GetMaximumSpawnRate

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawn.h, строка 61 · prototype

```
float UParticleModuleSpawn::GetMaximumSpawnRate()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342840)

<a id="sym-1307501"></a>

## UParticleModuleSpawn::GetEstimatedSpawnRate

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawn.h, строка 62 · prototype

```
float UParticleModuleSpawn::GetEstimatedSpawnRate()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342841)

<a id="sym-1307502"></a>

## UParticleModuleSpawn::GetMaximumBurstCount

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawn.h, строка 63 · prototype

```
int32 UParticleModuleSpawn::GetMaximumBurstCount()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342842)

<a id="sym-1307503"></a>

## UParticleModuleSpawn::GetGlobalRateScale

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawn.h, строка 66 · prototype

```
float UParticleModuleSpawn::GetGlobalRateScale() const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342843)

<a id="sym-1307504"></a>

## UParticleModuleSpawnBase::GetModuleType

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawnBase.h, строка 36 · function

```
EModuleType UParticleModuleSpawnBase::GetModuleType() const
```

AST · строки 36–36

```
36 Возвращает EPMT_Spawn
```

<a id="sym-1307505"></a>

## UParticleModuleSpawnBase::GetSpawnAmount

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawnBase.h, строка 54 · function

```
bool UParticleModuleSpawnBase::GetSpawnAmount(const FContext & Context,int32 Offset,float OldLeftover,float DeltaTime,int32 & Number,float & Rate)
```

AST · строки 54–58

```
57 Возвращает bProcessSpawnRate
```

<a id="sym-1307506"></a>

## UParticleModuleSpawnBase::GetBurstCount

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawnBase.h, строка 74 · function

```
bool UParticleModuleSpawnBase::GetBurstCount(FParticleEmitterInstance * Owner,int32 Offset,float OldLeftover,float DeltaTime,int32 & Number)
```

AST · строки 74–79

```
77 Записывает в Number значение 0
78 Возвращает bProcessBurstList
```

<a id="sym-1307507"></a>

## UParticleModuleSpawnBase::GetMaximumSpawnRate

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawnBase.h, строка 87 · function

```
float UParticleModuleSpawnBase::GetMaximumSpawnRate()
```

AST · строки 87–87

```
87 Возвращает 0.0f
```

<a id="sym-1307508"></a>

## UParticleModuleSpawnBase::GetEstimatedSpawnRate

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawnBase.h, строка 95 · function

```
float UParticleModuleSpawnBase::GetEstimatedSpawnRate()
```

AST · строки 95–95

```
95 Возвращает 0.0f
```

<a id="sym-1307509"></a>

## UParticleModuleSpawnBase::GetMaximumBurstCount

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawnBase.h, строка 103 · function

```
int32 UParticleModuleSpawnBase::GetMaximumBurstCount()
```

AST · строки 103–103

```
103 Возвращает 0
```

<a id="sym-1307510"></a>

## UParticleModuleSpawnPerUnit::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawnPerUnit.h, строка 74 · prototype

```
void UParticleModuleSpawnPerUnit::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342845)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307511"></a>

## UParticleModuleSpawnPerUnit::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawnPerUnit.h, строка 78 · prototype

```
void UParticleModuleSpawnPerUnit::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342848)

<a id="sym-1307512"></a>

## UParticleModuleSpawnPerUnit::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawnPerUnit.h, строка 80 · prototype

```
void UParticleModuleSpawnPerUnit::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342846)

<a id="sym-1307513"></a>

## UParticleModuleSpawnPerUnit::CompileModule

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawnPerUnit.h, строка 84 · prototype

```
void UParticleModuleSpawnPerUnit::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342847)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307514"></a>

## UParticleModuleSpawnPerUnit::RequiredBytesPerInstance

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawnPerUnit.h, строка 85 · prototype

```
uint32 UParticleModuleSpawnPerUnit::RequiredBytesPerInstance()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342849)

<a id="sym-1307515"></a>

## UParticleModuleSpawnPerUnit::GetSpawnAmount

Source/Runtime/Engine/Classes/Particles/Spawn/ParticleModuleSpawnPerUnit.h, строка 89 · prototype

```
bool UParticleModuleSpawnPerUnit::GetSpawnAmount(const FContext & Context,int32 Offset,float OldLeftover,float DeltaTime,int32 & Number,float & Rate)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342850)

Комментарий исходника

```
~ Begin UParticleModuleSpawnBase Interface
```

<a id="sym-1307516"></a>

## UParticleModuleSubUV::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUV.h, строка 45 · prototype

```
void UParticleModuleSubUV::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342403)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307517"></a>

## UParticleModuleSubUV::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUV.h, строка 49 · prototype

```
void UParticleModuleSubUV::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342408)

<a id="sym-1307518"></a>

## UParticleModuleSubUV::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUV.h, строка 51 · prototype

```
bool UParticleModuleSubUV::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342405)

<a id="sym-1307519"></a>

## UParticleModuleSubUV::PostLoad

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUV.h, строка 52 · prototype

```
void UParticleModuleSubUV::PostLoad()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342404)

<a id="sym-1307520"></a>

## UParticleModuleSubUV::PostInitProperties

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUV.h, строка 53 · prototype

```
void UParticleModuleSubUV::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342406)

<a id="sym-1307521"></a>

## UParticleModuleSubUV::CompileModule

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUV.h, строка 57 · prototype

```
void UParticleModuleSubUV::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342407)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307522"></a>

## UParticleModuleSubUV::Spawn

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUV.h, строка 58 · prototype

```
void UParticleModuleSubUV::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342410)

<a id="sym-1307523"></a>

## UParticleModuleSubUV::Update

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUV.h, строка 59 · prototype

```
void UParticleModuleSubUV::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342411)

<a id="sym-1307524"></a>

## UParticleModuleSubUV::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUV.h, строка 60 · prototype

```
void UParticleModuleSubUV::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342413)

<a id="sym-1307525"></a>

## UParticleModuleSubUV::DetermineImageIndex

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUV.h, строка 74 · prototype

```
float UParticleModuleSubUV::DetermineImageIndex(const FContext & Context,int32 Offset,FBaseParticle * Particle,EParticleSubUVInterpMethod InterpMethod,FFullSubUVPayload & SubUVPayload,float DeltaTime)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342412)

Комментарий исходника

```
Determine the current image index to use...

@param	Owner					The emitter instance being updated.
@param	Offset					The offset to the particle payload for this module.
@param	Particle				The particle that the image index is being determined for.
@param	InterpMethod			The EParticleSubUVInterpMethod method used to update the subUV.
@param	SubUVPayload			The FFullSubUVPayload for this particle.

@return	float					The image index with interpolation amount as the fractional portion.
```

<a id="sym-1307526"></a>

## UParticleModuleSubUV::IsValidForLODLevel

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUV.h, строка 78 · prototype

```
bool UParticleModuleSubUV::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342409)

<a id="sym-1307527"></a>

## UParticleModuleSubUVBase::GetModuleType

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUVBase.h, строка 17 · function

```
EModuleType UParticleModuleSubUVBase::GetModuleType() const
```

AST · строки 17–17

```
17 Возвращает EPMT_SubUV
```

<a id="sym-1307528"></a>

## UParticleModuleSubUVMovie::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUVMovie.h, строка 43 · prototype

```
void UParticleModuleSubUVMovie::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342415)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307529"></a>

## UParticleModuleSubUVMovie::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUVMovie.h, строка 47 · prototype

```
void UParticleModuleSubUVMovie::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342417)

<a id="sym-1307530"></a>

## UParticleModuleSubUVMovie::PostInitProperties

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUVMovie.h, строка 49 · prototype

```
void UParticleModuleSubUVMovie::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342416)

<a id="sym-1307531"></a>

## UParticleModuleSubUVMovie::Spawn

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUVMovie.h, строка 53 · prototype

```
void UParticleModuleSubUVMovie::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342418)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307532"></a>

## UParticleModuleSubUVMovie::RequiredBytes

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUVMovie.h, строка 54 · prototype

```
uint32 UParticleModuleSubUVMovie::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342419)

<a id="sym-1307533"></a>

## UParticleModuleSubUVMovie::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUVMovie.h, строка 55 · prototype

```
void UParticleModuleSubUVMovie::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342421)

<a id="sym-1307534"></a>

## UParticleModuleSubUVMovie::GetCurveObjects

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUVMovie.h, строка 56 · prototype

```
void UParticleModuleSubUVMovie::GetCurveObjects(TArray<FParticleCurvePair> & OutCurves)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342422)

<a id="sym-1307535"></a>

## UParticleModuleSubUVMovie::DetermineImageIndex

Source/Runtime/Engine/Classes/Particles/SubUV/ParticleModuleSubUVMovie.h, строка 60 · prototype

```
float UParticleModuleSubUVMovie::DetermineImageIndex(const FContext & Context,int32 Offset,FBaseParticle * Particle,EParticleSubUVInterpMethod InterpMethod,FFullSubUVPayload & SubUVPayload,float DeltaTime)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342420)

Комментарий исходника

```
~ Begin UParticleModuleSubUV Interface
```

<a id="sym-1307536"></a>

## FSubUVDerivedData::GetDDCKeyString

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 60 · prototype

```
FString FSubUVDerivedData::GetDDCKeyString(const FGuid & StateId,int32 SizeX,int32 SizeY,int32 Mode,float AlphaThreshold,int32 OpacitySourceMode)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343557)

<a id="sym-1307537"></a>

## FSubUVDerivedData::GetFeedback

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 61 · prototype

```
void FSubUVDerivedData::GetFeedback(UTexture2D * SubUVTexture,int32 SubImages_Horizontal,int32 SubImages_Vertical,ESubUVBoundingVertexCount BoundingMode,float AlphaThreshold,EOpacitySourceMode OpacitySourceMode,TArray<FText> & OutErrors,TArray<FText> & OutWarnings,TArray<FText> & OutInfo)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343582)

<a id="sym-1307538"></a>

## FSubUVDerivedData::Serialize

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 63 · prototype

```
void FSubUVDerivedData::Serialize(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343558)

<a id="sym-1307539"></a>

## FSubUVDerivedData::Build

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 64 · prototype

```
void FSubUVDerivedData::Build(UTexture2D * SubUVTexture,int32 SubImages_Horizontal,int32 SubImages_Vertical,ESubUVBoundingVertexCount BoundingMode,float AlphaThreshold,EOpacitySourceMode OpacitySourceMode)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343584)

<a id="sym-1307540"></a>

## FSubUVBoundingGeometryBuffer::FSubUVBoundingGeometryBuffer

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 73 · prototype

```
FSubUVBoundingGeometryBuffer::FSubUVBoundingGeometryBuffer()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343559)

<a id="sym-1307541"></a>

## FSubUVBoundingGeometryBuffer::FSubUVBoundingGeometryBuffer

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 74 · prototype

```
FSubUVBoundingGeometryBuffer::FSubUVBoundingGeometryBuffer(TArray<FVector2f> * InVertices)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343560)

<a id="sym-1307542"></a>

## FSubUVBoundingGeometryBuffer::~FSubUVBoundingGeometryBuffer

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 75 · prototype

```
FSubUVBoundingGeometryBuffer::~FSubUVBoundingGeometryBuffer()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343561)

<a id="sym-1307543"></a>

## FSubUVBoundingGeometryBuffer::InitRHI

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 77 · prototype

```
void FSubUVBoundingGeometryBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343562)

<a id="sym-1307544"></a>

## FSubUVBoundingGeometryBuffer::ReleaseRHI

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 78 · prototype

```
void FSubUVBoundingGeometryBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343563)

<a id="sym-1307545"></a>

## USubUVAnimation::GetNumBoundingVertices

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 137 · function

```
int32 USubUVAnimation::GetNumBoundingVertices() const
```

AST · строки 137–145

```
139 Если (BoundingMode == BVC_FourVertices)
141   Возвращает 4
144 Возвращает 8
```

<a id="sym-1307546"></a>

## USubUVAnimation::GetNumBoundingTriangles

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 147 · function

```
int32 USubUVAnimation::GetNumBoundingTriangles() const
```

AST · строки 147–155

```
149 Если (BoundingMode == BVC_FourVertices)
151   Возвращает 2
154 Возвращает 6
```

<a id="sym-1307547"></a>

## USubUVAnimation::GetNumFrames

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 157 · function

```
int32 USubUVAnimation::GetNumFrames() const
```

AST · строки 157–160

```
159 Возвращает SubImages_Vertical * SubImages_Horizontal
```

<a id="sym-1307548"></a>

## USubUVAnimation::IsBoundingGeometryValid

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 162 · function

```
bool USubUVAnimation::IsBoundingGeometryValid() const
```

AST · строки 162–165

```
164 Возвращает DerivedData.BoundingGeometry.Num() != 0
```

<a id="sym-1307549"></a>

## USubUVAnimation::GetFrameData

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 167 · function

```
const FVector2f * USubUVAnimation::GetFrameData(int32 FrameIndex) const
```

AST · строки 167–170

```
169 Возвращает &DerivedData.BoundingGeometry[FrameIndex * GetNumBoundingVertices()]
```

<a id="sym-1307550"></a>

## USubUVAnimation::GetBoundingGeometrySRV

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 172 · function

```
FRHIShaderResourceView * USubUVAnimation::GetBoundingGeometrySRV() const
```

AST · строки 172–175

```
174 Возвращает BoundingGeometryBuffer->ShaderResourceView
```

<a id="sym-1307551"></a>

## USubUVAnimation::PostInitProperties

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 178 · prototype

```
void USubUVAnimation::PostInitProperties()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343565)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1307552"></a>

## USubUVAnimation::Serialize

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 179 · prototype

```
void USubUVAnimation::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343566)

<a id="sym-1307553"></a>

## USubUVAnimation::PostLoad

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 180 · prototype

```
void USubUVAnimation::PostLoad()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343568)

<a id="sym-1307554"></a>

## USubUVAnimation::PreEditChange

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 182 · prototype

```
void USubUVAnimation::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343569)

<a id="sym-1307555"></a>

## USubUVAnimation::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 183 · prototype

```
void USubUVAnimation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343570)

<a id="sym-1307556"></a>

## USubUVAnimation::BeginDestroy

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 185 · prototype

```
void USubUVAnimation::BeginDestroy()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343571)

<a id="sym-1307557"></a>

## USubUVAnimation::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 186 · prototype

```
bool USubUVAnimation::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343572)

<a id="sym-1307558"></a>

## USubUVAnimation::FinishDestroy

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 187 · prototype

```
void USubUVAnimation::FinishDestroy()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343573)

<a id="sym-1307559"></a>

## USubUVAnimation::CacheDerivedData

Source/Runtime/Engine/Classes/Particles/SubUVAnimation.h, строка 191 · prototype

```
void USubUVAnimation::CacheDerivedData()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343567)

<a id="sym-1307560"></a>

## UParticleModuleTrailBase::GetModuleType

Source/Runtime/Engine/Classes/Particles/Trail/ParticleModuleTrailBase.h, строка 23 · function

```
EModuleType UParticleModuleTrailBase::GetModuleType() const
```

AST · строки 23–23

```
23 Возвращает EPMT_Trail
```

<a id="sym-1307561"></a>

## UParticleModuleTrailBase::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/Trail/ParticleModuleTrailBase.h, строка 24 · function

```
bool UParticleModuleTrailBase::CanTickInAnyThread()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-1307562"></a>

## UParticleModuleTrailSource::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Trail/ParticleModuleTrailSource.h, строка 85 · prototype

```
void UParticleModuleTrailSource::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343507)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307563"></a>

## UParticleModuleTrailSource::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Trail/ParticleModuleTrailSource.h, строка 89 · prototype

```
void UParticleModuleTrailSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343509)

<a id="sym-1307564"></a>

## UParticleModuleTrailSource::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Trail/ParticleModuleTrailSource.h, строка 91 · prototype

```
void UParticleModuleTrailSource::PostInitProperties()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343508)

<a id="sym-1307565"></a>

## UParticleModuleTrailSource::AutoPopulateInstanceProperties

Source/Runtime/Engine/Classes/Particles/Trail/ParticleModuleTrailSource.h, строка 95 · prototype

```
void UParticleModuleTrailSource::AutoPopulateInstanceProperties(UParticleSystemComponent * PSysComp)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343510)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307566"></a>

## UParticleModuleTrailSource::GetParticleSysParamsUtilized

Source/Runtime/Engine/Classes/Particles/Trail/ParticleModuleTrailSource.h, строка 96 · prototype

```
void UParticleModuleTrailSource::GetParticleSysParamsUtilized(TArray<FString> & ParticleSysParamList)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343511)

<a id="sym-1307567"></a>

## UParticleModuleTrailSource::ResolveSourceOffset

Source/Runtime/Engine/Classes/Particles/Trail/ParticleModuleTrailSource.h, строка 109 · prototype

```
bool UParticleModuleTrailSource::ResolveSourceOffset(int32 InTrailIdx,FParticleEmitterInstance * InEmitterInst,FVector & OutSourceOffset)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343512)

Комментарий исходника

```
Retrieve the SourceOffset for the given trail index.
Currently, this is only intended for use by Ribbon emitters

@param	InTrailIdx			The index of the trail whose offset is being retrieved
@param	InEmitterInst		The EmitterInstance requesting the SourceOffset
@param	OutSourceOffset		The source offset for the trail of interest

@return	bool				true if successful, false if not (including no offset)
```

<a id="sym-1307568"></a>

## UParticleModuleTypeDataAnimTrail::RequiredBytes

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataAnimTrail.h, строка 75 · prototype

```
uint32 UParticleModuleTypeDataAnimTrail::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343520)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307569"></a>

## UParticleModuleTypeDataAnimTrail::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataAnimTrail.h, строка 76 · function

```
bool UParticleModuleTypeDataAnimTrail::CanTickInAnyThread()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–79

```
78 Возвращает true
```

<a id="sym-1307570"></a>

## UParticleModuleTypeDataAnimTrail::CreateInstance

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataAnimTrail.h, строка 83 · prototype

```
FParticleEmitterInstance * UParticleModuleTypeDataAnimTrail::CreateInstance(UParticleEmitter * InEmitterParent,IParticleEmitterInstanceOwner & InComponent)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343521)

Комментарий исходника

```
~ Begin UParticleModuleTypeDataBase Interface
```

<a id="sym-1307571"></a>

## UParticleModuleTypeDataAnimTrail::GetVertexFactoryType

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataAnimTrail.h, строка 84 · prototype

```
const FVertexFactoryType * UParticleModuleTypeDataAnimTrail::GetVertexFactoryType() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343522)

<a id="sym-1307572"></a>

## UParticleModuleTypeDataAnimTrail::GetPrimitiveType

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataAnimTrail.h, строка 85 · function

```
EPrimitiveType UParticleModuleTypeDataAnimTrail::GetPrimitiveType() const
```

AST · строки 85–85

```
85 Возвращает PT_TriangleStrip
```

<a id="sym-1307573"></a>

## UParticleModuleTypeDataAnimTrail::CollectPSOPrecacheData

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataAnimTrail.h, строка 86 · prototype

```
void UParticleModuleTypeDataAnimTrail::CollectPSOPrecacheData(const UParticleEmitter * Emitter,FPSOPrecacheParams & OutParams)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343523)

<a id="sym-1307574"></a>

## UParticleModuleTypeDataBase::GetModuleType

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBase.h, строка 23 · function

```
EModuleType UParticleModuleTypeDataBase::GetModuleType() const
```

AST · строки 23–23

```
23 Возвращает EPMT_TypeData
```

<a id="sym-1307575"></a>

## UParticleModuleTypeDataBase::Build

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBase.h, строка 30 · function

```
void UParticleModuleTypeDataBase::Build(struct FParticleEmitterBuildInfo & EmitterBuildInfo)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1307576"></a>

## UParticleModuleTypeDataBase::RequiresBuild

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBase.h, строка 35 · function

```
bool UParticleModuleTypeDataBase::RequiresBuild() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-1307577"></a>

## UParticleModuleTypeDataBase::CreateInstance

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBase.h, строка 38 · prototype

```
FParticleEmitterInstance * UParticleModuleTypeDataBase::CreateInstance(UParticleEmitter * InEmitterParent,IParticleEmitterInstanceOwner & InComponent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342493)

Комментарий исходника

```
@todo document
```

<a id="sym-1307578"></a>

## UParticleModuleTypeDataBase::GetVertexFactoryType

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBase.h, строка 40 · function

```
const FVertexFactoryType * UParticleModuleTypeDataBase::GetVertexFactoryType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 40–40

```
40 Возвращает nullptr
```

<a id="sym-1307579"></a>

## UParticleModuleTypeDataBase::GetPrimitiveType

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBase.h, строка 41 · function

```
EPrimitiveType UParticleModuleTypeDataBase::GetPrimitiveType() const
```

AST · строки 41–41

```
41 Возвращает PT_TriangleList
```

<a id="sym-1307580"></a>

## UParticleModuleTypeDataBase::CacheModuleInfo

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBase.h, строка 44 · function

```
void UParticleModuleTypeDataBase::CacheModuleInfo(UParticleEmitter * Emitter)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1307581"></a>

## UParticleModuleTypeDataBase::SupportsSpecificScreenAlignmentFlags

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBase.h, строка 47 · function

```
bool UParticleModuleTypeDataBase::SupportsSpecificScreenAlignmentFlags() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-1307582"></a>

## UParticleModuleTypeDataBase::SupportsSubUV

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBase.h, строка 49 · function

```
bool UParticleModuleTypeDataBase::SupportsSubUV() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-1307583"></a>

## UParticleModuleTypeDataBase::IsAMeshEmitter

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBase.h, строка 51 · function

```
bool UParticleModuleTypeDataBase::IsAMeshEmitter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1307584"></a>

## UParticleModuleTypeDataBase::IsMotionBlurEnabled

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBase.h, строка 54 · function

```
bool UParticleModuleTypeDataBase::IsMotionBlurEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-1307585"></a>

## UParticleModuleTypeDataBase::CollectPSOPrecacheData

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBase.h, строка 65 · function

```
void UParticleModuleTypeDataBase::CollectPSOPrecacheData(const UParticleEmitter * Emitter,FPSOPrecacheParams & OutParams)
```

Границы Ctags · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1307586"></a>

## FBeamTargetData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 49 · prototype

```
FBeamTargetData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1307587"></a>

## FBeamTargetData::FBeamTargetData

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 60 · function

```
FBeamTargetData::FBeamTargetData()
```

AST · строки 60–63

```
61 Инициализирует — : TargetPercentage(0)
62 Пустое тело функции.
```

<a id="sym-1307588"></a>

## UParticleModuleTypeDataBeam2::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 202 · prototype

```
void UParticleModuleTypeDataBeam2::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341659)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307589"></a>

## UParticleModuleTypeDataBeam2::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 206 · prototype

```
void UParticleModuleTypeDataBeam2::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341664)

<a id="sym-1307590"></a>

## UParticleModuleTypeDataBeam2::PostInitProperties

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 208 · prototype

```
void UParticleModuleTypeDataBeam2::PostInitProperties()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341660)

<a id="sym-1307591"></a>

## UParticleModuleTypeDataBeam2::Spawn

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 213 · prototype

```
void UParticleModuleTypeDataBeam2::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341661)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307592"></a>

## UParticleModuleTypeDataBeam2::Update

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 214 · prototype

```
void UParticleModuleTypeDataBeam2::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341662)

<a id="sym-1307593"></a>

## UParticleModuleTypeDataBeam2::RequiredBytes

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 215 · prototype

```
uint32 UParticleModuleTypeDataBeam2::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341663)

<a id="sym-1307594"></a>

## UParticleModuleTypeDataBeam2::AddModuleCurvesToEditor

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 216 · prototype

```
bool UParticleModuleTypeDataBeam2::AddModuleCurvesToEditor(UInterpCurveEdSetup * EdSetup,TArray<const FCurveEdEntry * > & OutCurveEntries)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341669)

<a id="sym-1307595"></a>

## UParticleModuleTypeDataBeam2::CanTickInAnyThread

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 217 · function

```
bool UParticleModuleTypeDataBeam2::CanTickInAnyThread()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 217–220

```
219 Возвращает true
```

<a id="sym-1307596"></a>

## UParticleModuleTypeDataBeam2::CreateInstance

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 225 · prototype

```
FParticleEmitterInstance * UParticleModuleTypeDataBeam2::CreateInstance(UParticleEmitter * InEmitterParent,IParticleEmitterInstanceOwner & InComponent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341665)

Комментарий исходника

```
~ Begin UParticleModuleTypeDataBase Interface
```

<a id="sym-1307597"></a>

## UParticleModuleTypeDataBeam2::CacheModuleInfo

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 226 · prototype

```
void UParticleModuleTypeDataBeam2::CacheModuleInfo(UParticleEmitter * Emitter)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341668)

<a id="sym-1307598"></a>

## UParticleModuleTypeDataBeam2::GetVertexFactoryType

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 227 · prototype

```
const FVertexFactoryType * UParticleModuleTypeDataBeam2::GetVertexFactoryType() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341666)

<a id="sym-1307599"></a>

## UParticleModuleTypeDataBeam2::GetPrimitiveType

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 228 · function

```
EPrimitiveType UParticleModuleTypeDataBeam2::GetPrimitiveType() const
```

AST · строки 228–228

```
228 Возвращает PT_TriangleStrip
```

<a id="sym-1307600"></a>

## UParticleModuleTypeDataBeam2::CollectPSOPrecacheData

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 229 · prototype

```
void UParticleModuleTypeDataBeam2::CollectPSOPrecacheData(const UParticleEmitter * Emitter,FPSOPrecacheParams & OutParams)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341667)

<a id="sym-1307601"></a>

## UParticleModuleTypeDataBeam2::GetDataPointers

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 251 · prototype

```
void UParticleModuleTypeDataBeam2::GetDataPointers(FParticleEmitterInstance * Owner,const uint8 * ParticleBase,int32 & CurrentOffset,FBeam2TypeDataPayload * & BeamData,FVector * & InterpolatedPoints,float * & NoiseRate,float * & NoiseDeltaTime,FVector * & TargetNoisePoints,FVector * & NextNoisePoints,float * & TaperValues,float * & NoiseDistanceScale,FBeamParticleModifierPayloadData * & SourceModifier,FBeamParticleModifierPayloadData * & TargetModifier)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341670)

Комментарий исходника

```
GetDataPointers
Retrieves the data pointers stored in the particle payload.

@param	Owner				The owning emitter instance of the particle.
@param	ParticleBase		Pointer to the particle of interest
@param	CurrentOffset		The offset to the particle payload
@param	BeamData			The FBeam2TypeDataPayload pointer - output
@param	InterpolatedPoints	The FVector interpolated points pointer - output
@param	NoiseRate			The float NoiseRate pointer - output
@param	NoiseDeltaTime		The float NoiseDeltaTime pointer - output
@param	TargetNoisePoints	The FVector TargetNoisePoints pointer - output
@param	NextNoisePoints		The FVector NextNoisePoints pointer - output
@param	TaperValues			The float TaperValues pointer - output
@param	NoiseDistanceScale	The float NoiseDistanceScale pointer - output
@param	SourceModifier		The FBeamParticleModifierPayloadData for the source - output
@param	TargetModifier		The FBeamParticleModifierPayloadData for the target - output
```

<a id="sym-1307602"></a>

## UParticleModuleTypeDataBeam2::GetDataPointerOffsets

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 275 · prototype

```
void UParticleModuleTypeDataBeam2::GetDataPointerOffsets(FParticleEmitterInstance * Owner,const uint8 * ParticleBase,int32 & CurrentOffset,int32 & BeamDataOffset,int32 & InterpolatedPointsOffset,int32 & NoiseRateOffset,int32 & NoiseDeltaTimeOffset,int32 & TargetNoisePointsOffset,int32 & NextNoisePointsOffset,int32 & TaperCount,int32 & TaperValuesOffset,int32 & NoiseDistanceScaleOffset)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341671)

Комментарий исходника

```
GetDataPointerOffsets
Retrieves the offsets to the data stored in the particle payload.

@param	Owner						The owning emitter instance of the particle.
@param	ParticleBase				Pointer to the particle of interest
@param	CurrentOffset				The offset to the particle payload
@param	BeamDataOffset				The FBeam2TypeDataPayload pointer - output
@param	InterpolatedPointsOffset	The FVector interpolated points pointer - output
@param	NoiseRateOffset				The float NoiseRate pointer - output
@param	NoiseDeltaTimeOffset		The float NoiseDeltaTime pointer - output
@param	TargetNoisePointsOffset		The FVector TargetNoisePoints pointer - output
@param	NextNoisePointsOffset		The FVector NextNoisePoints pointer - output
@param	TaperCount					The int32 TaperCount - output
@param	TaperValuesOffset			The float TaperValues pointer - output
@param	NoiseDistanceScaleOffset	The float NoiseDistanceScale pointer - output
```

<a id="sym-1307603"></a>

## UParticleModuleTypeDataBeam2::GetNoiseRange

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataBeam2.h, строка 287 · prototype

```
void UParticleModuleTypeDataBeam2::GetNoiseRange(FVector & NoiseMin,FVector & NoiseMax)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341672)

Комментарий исходника

```
GetNoiseRange
Retrieves the range of noise

@param	NoiseMin		The minimum noise - output
@param	NoiseMax		The maximum noise - output
```

<a id="sym-1307604"></a>

## FGPUSpriteLocalVectorFieldInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataGpu.h, строка 26 · prototype

```
FGPUSpriteLocalVectorFieldInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1307605"></a>

## FGPUSpriteLocalVectorFieldInfo::FGPUSpriteLocalVectorFieldInfo

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataGpu.h, строка 73 · function

```
FGPUSpriteLocalVectorFieldInfo::FGPUSpriteLocalVectorFieldInfo()
```

AST · строки 73–86

```
74 Инициализирует — : Field(NULL) , MinInitialRotation(ForceInit) , MaxInitialRotation(ForceInit) , RotationRate(ForceInit) , Intensity(0) , Tightness(0) , bIgnoreComponentTransform(false) , bTileX(false) , bTileY(false) , bTileZ(false) , bUseFixDT(false)
85 Пустое тело функции.
```

<a id="sym-1307606"></a>

## FGPUSpriteEmitterInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataGpu.h, строка 96 · prototype

```
FGPUSpriteEmitterInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1307607"></a>

## FGPUSpriteEmitterInfo::FGPUSpriteEmitterInfo

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataGpu.h, строка 216 · function

```
FGPUSpriteEmitterInfo::FGPUSpriteEmitterInfo()
```

AST · строки 216–239

```
217 Инициализирует — : RequiredModule(NULL) , SpawnModule(NULL) , SpawnPerUnitModule(NULL) , ConstantAcceleration(ForceInit) , PointAttractorPosition(ForceInit) , PointAttractorRadiusSq(0) , OrbitOffsetBase(ForceInit) , OrbitOffsetRange(ForceInit) , InvMaxSize(ForceInit) , InvRotationRateScale(0) , MaxLifetime(0) , MaxParticleCount(0) , ScreenAlignment(0) , LockAxisFlag(0) , bEnableCollision(false) , CollisionMode(EParticleCollisionMode::SceneDepth) , bUseVelocityForMotionBlur(0) , bRemoveHMDRoll(0) , MinFacingCameraBlendDistance(0.f) , MaxFacingCameraBlendDistance(0.f) , Resources(nullptr)
238 Пустое тело функции.
```

<a id="sym-1307608"></a>

## FGPUSpriteResourceData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataGpu.h, строка 252 · prototype

```
FGPUSpriteResourceData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1307609"></a>

## FGPUSpriteResourceData::FGPUSpriteResourceData

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataGpu.h, строка 412 · function

```
FGPUSpriteResourceData::FGPUSpriteResourceData()
```

AST · строки 412–452

```
413 Инициализирует — : ColorScale(ForceInit) , ColorBias(ForceInit) , MiscScale(ForceInit) , MiscBias(ForceInit) , SimulationAttrCurveScale(ForceInit) , SimulationAttrCurveBias(ForceInit) , SubImageSize(ForceInit) , SizeBySpeed(ForceInit) , ConstantAcceleration(ForceInit) , OrbitOffsetBase(ForceInit) , OrbitOffsetRange(ForceInit) , OrbitFrequencyBase(ForceInit) , OrbitFrequencyRange(ForceInit) , OrbitPhaseBase(ForceInit) , OrbitPhaseRange(ForceInit) , GlobalVectorFieldScale(0) , GlobalVectorFieldTightness(-1) , PerParticleVectorFieldScale(0) , PerParticleVectorFieldBias(0) , DragCoefficientScale(0) , DragCoefficientBias(0) , ResilienceScale(0) , ResilienceBias(0) , CollisionRadiusScale(0) , CollisionRadiusBias(0) , CollisionTimeBias(0) , CollisionRandomSpread(0) , CollisionRandomDistribution(2) , OneMinusFriction(0) , RotationRateScale(0) , CameraMotionBlurAmount(0) , ScreenAlignment(0) , LockAxisFlag(0) , PivotOffset(-0.5f,-0.5f) , bUseVelocityForMotionBlur(0) , bRemoveHMDRoll(0) , MinFacingCameraBlendDistance(0.f) , MaxFacingCameraBlendDistance(0.f)
451 Пустое тело функции.
```

<a id="sym-1307610"></a>

## UParticleModuleTypeDataGpu::PostLoad

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataGpu.h, строка 478 · prototype

```
void UParticleModuleTypeDataGpu::PostLoad()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342563)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1307611"></a>

## UParticleModuleTypeDataGpu::BeginDestroy

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataGpu.h, строка 479 · prototype

```
void UParticleModuleTypeDataGpu::BeginDestroy()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342564)

<a id="sym-1307612"></a>

## UParticleModuleTypeDataGpu::Build

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataGpu.h, строка 483 · prototype

```
void UParticleModuleTypeDataGpu::Build(struct FParticleEmitterBuildInfo & EmitterBuildInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342565)

Комментарий исходника

```
~ Begin UParticleModuleTypeDataBase Interface
```

<a id="sym-1307613"></a>

## UParticleModuleTypeDataGpu::RequiresBuild

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataGpu.h, строка 484 · function

```
bool UParticleModuleTypeDataGpu::RequiresBuild() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 484–484

```
484 Возвращает true
```

<a id="sym-1307614"></a>

## UParticleModuleTypeDataGpu::CreateInstance

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataGpu.h, строка 485 · prototype

```
FParticleEmitterInstance * UParticleModuleTypeDataGpu::CreateInstance(UParticleEmitter * InEmitterParent,IParticleEmitterInstanceOwner & InComponent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342566)

<a id="sym-1307615"></a>

## UParticleModuleTypeDataGpu::GetVertexFactoryType

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataGpu.h, строка 486 · prototype

```
const FVertexFactoryType * UParticleModuleTypeDataGpu::GetVertexFactoryType() const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342567)

<a id="sym-1307616"></a>

## UParticleModuleTypeDataGpu::CollectPSOPrecacheData

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataGpu.h, строка 487 · prototype

```
void UParticleModuleTypeDataGpu::CollectPSOPrecacheData(const UParticleEmitter * Emitter,FPSOPrecacheParams & OutParams)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342568)

<a id="sym-1307617"></a>

## UParticleModuleTypeDataMesh::GetCurrentDetailMode

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 199 · prototype

```
int32 UParticleModuleTypeDataMesh::GetCurrentDetailMode()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342494)

<a id="sym-1307618"></a>

## UParticleModuleTypeDataMesh::GetMeshParticleMotionBlurMinDetailMode

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 200 · prototype

```
int32 UParticleModuleTypeDataMesh::GetMeshParticleMotionBlurMinDetailMode()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342495)

<a id="sym-1307619"></a>

## UParticleModuleTypeDataMesh::OnMeshChanged

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 203 · prototype

```
void UParticleModuleTypeDataMesh::OnMeshChanged()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342506)

<a id="sym-1307620"></a>

## UParticleModuleTypeDataMesh::PostLoad

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 206 · prototype

```
void UParticleModuleTypeDataMesh::PostLoad()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342504)

<a id="sym-1307621"></a>

## UParticleModuleTypeDataMesh::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 209 · prototype

```
bool UParticleModuleTypeDataMesh::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342505)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1307622"></a>

## UParticleModuleTypeDataMesh::BeginDestroy

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 211 · prototype

```
void UParticleModuleTypeDataMesh::BeginDestroy()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342508)

<a id="sym-1307623"></a>

## UParticleModuleTypeDataMesh::PreEditChange

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 212 · prototype

```
void UParticleModuleTypeDataMesh::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342507)

<a id="sym-1307624"></a>

## UParticleModuleTypeDataMesh::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 213 · prototype

```
void UParticleModuleTypeDataMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342509)

<a id="sym-1307625"></a>

## UParticleModuleTypeDataMesh::Serialize

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 216 · prototype

```
void UParticleModuleTypeDataMesh::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342502)

<a id="sym-1307626"></a>

## UParticleModuleTypeDataMesh::CreateDistribution

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 220 · prototype

```
void UParticleModuleTypeDataMesh::CreateDistribution()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342503)

<a id="sym-1307627"></a>

## UParticleModuleTypeDataMesh::SetToSensibleDefaults

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 223 · prototype

```
void UParticleModuleTypeDataMesh::SetToSensibleDefaults(UParticleEmitter * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342501)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307628"></a>

## UParticleModuleTypeDataMesh::CreateInstance

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 227 · prototype

```
FParticleEmitterInstance * UParticleModuleTypeDataMesh::CreateInstance(UParticleEmitter * InEmitterParent,IParticleEmitterInstanceOwner & InComponent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342497)

Комментарий исходника

```
~ Begin UParticleModuleTypeDataBase Interface
```

<a id="sym-1307629"></a>

## UParticleModuleTypeDataMesh::GetVertexFactoryType

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 228 · prototype

```
const FVertexFactoryType * UParticleModuleTypeDataMesh::GetVertexFactoryType() const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342498)

<a id="sym-1307630"></a>

## UParticleModuleTypeDataMesh::CollectPSOPrecacheData

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 229 · prototype

```
void UParticleModuleTypeDataMesh::CollectPSOPrecacheData(const UParticleEmitter * Emitter,FPSOPrecacheParams & OutParams)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342500)

<a id="sym-1307631"></a>

## UParticleModuleTypeDataMesh::SupportsSpecificScreenAlignmentFlags

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 230 · function

```
bool UParticleModuleTypeDataMesh::SupportsSpecificScreenAlignmentFlags() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 230–230

```
230 Возвращает true
```

<a id="sym-1307632"></a>

## UParticleModuleTypeDataMesh::SupportsSubUV

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 231 · function

```
bool UParticleModuleTypeDataMesh::SupportsSubUV() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 231–231

```
231 Возвращает true
```

<a id="sym-1307633"></a>

## UParticleModuleTypeDataMesh::IsAMeshEmitter

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 232 · function

```
bool UParticleModuleTypeDataMesh::IsAMeshEmitter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 232–232

```
232 Возвращает true
```

<a id="sym-1307634"></a>

## UParticleModuleTypeDataMesh::IsMotionBlurEnabled

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataMesh.h, строка 233 · function

```
bool UParticleModuleTypeDataMesh::IsMotionBlurEnabled() const
```

AST · строки 233–243

```
235 Если (bOverrideDefaultMotionBlurSettings)
237   Возвращает bEnableMotionBlur
239 Иначе
241   Возвращает GetMeshParticleMotionBlurMinDetailMode() >= 0 && GetCurrentDetailMode() >= GetMeshParticleMotionBlurMinDetailMode()
```

<a id="sym-1307635"></a>

## UParticleModuleTypeDataRibbon::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataRibbon.h, строка 167 · prototype

```
void UParticleModuleTypeDataRibbon::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343515)

<a id="sym-1307636"></a>

## UParticleModuleTypeDataRibbon::RequiredBytes

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataRibbon.h, строка 172 · prototype

```
uint32 UParticleModuleTypeDataRibbon::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343514)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307637"></a>

## UParticleModuleTypeDataRibbon::CreateInstance

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataRibbon.h, строка 176 · prototype

```
FParticleEmitterInstance * UParticleModuleTypeDataRibbon::CreateInstance(UParticleEmitter * InEmitterParent,IParticleEmitterInstanceOwner & InComponent)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343516)

Комментарий исходника

```
~ Begin UParticleModuleTypeDataBase Interface
```

<a id="sym-1307638"></a>

## UParticleModuleTypeDataRibbon::GetVertexFactoryType

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataRibbon.h, строка 177 · prototype

```
const FVertexFactoryType * UParticleModuleTypeDataRibbon::GetVertexFactoryType() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343517)

<a id="sym-1307639"></a>

## UParticleModuleTypeDataRibbon::GetPrimitiveType

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataRibbon.h, строка 178 · function

```
EPrimitiveType UParticleModuleTypeDataRibbon::GetPrimitiveType() const
```

AST · строки 178–178

```
178 Возвращает PT_TriangleStrip
```

<a id="sym-1307640"></a>

## UParticleModuleTypeDataRibbon::CollectPSOPrecacheData

Source/Runtime/Engine/Classes/Particles/TypeData/ParticleModuleTypeDataRibbon.h, строка 179 · prototype

```
void UParticleModuleTypeDataRibbon::CollectPSOPrecacheData(const UParticleEmitter * Emitter,FPSOPrecacheParams & OutParams)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343518)

<a id="sym-1307641"></a>

## UParticleModuleVectorFieldGlobal::CompileModule

Source/Runtime/Engine/Classes/Particles/VectorField/ParticleModuleVectorFieldGlobal.h, строка 32 · prototype

```
void UParticleModuleVectorFieldGlobal::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342853)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307642"></a>

## UParticleModuleVectorFieldLocal::CompileModule

Source/Runtime/Engine/Classes/Particles/VectorField/ParticleModuleVectorFieldLocal.h, строка 60 · prototype

```
void UParticleModuleVectorFieldLocal::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342869)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307643"></a>

## UParticleModuleVectorFieldRotation::CompileModule

Source/Runtime/Engine/Classes/Particles/VectorField/ParticleModuleVectorFieldRotation.h, строка 30 · prototype

```
void UParticleModuleVectorFieldRotation::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342871)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307644"></a>

## UParticleModuleVectorFieldRotationRate::CompileModule

Source/Runtime/Engine/Classes/Particles/VectorField/ParticleModuleVectorFieldRotationRate.h, строка 25 · prototype

```
void UParticleModuleVectorFieldRotationRate::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342873)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307645"></a>

## UParticleModuleVectorFieldScale::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/VectorField/ParticleModuleVectorFieldScale.h, строка 31 · prototype

```
void UParticleModuleVectorFieldScale::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342855)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307646"></a>

## UParticleModuleVectorFieldScale::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/VectorField/ParticleModuleVectorFieldScale.h, строка 35 · prototype

```
void UParticleModuleVectorFieldScale::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342858)

<a id="sym-1307647"></a>

## UParticleModuleVectorFieldScale::PostInitProperties

Source/Runtime/Engine/Classes/Particles/VectorField/ParticleModuleVectorFieldScale.h, строка 37 · prototype

```
void UParticleModuleVectorFieldScale::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342856)

<a id="sym-1307648"></a>

## UParticleModuleVectorFieldScale::PostLoad

Source/Runtime/Engine/Classes/Particles/VectorField/ParticleModuleVectorFieldScale.h, строка 38 · prototype

```
void UParticleModuleVectorFieldScale::PostLoad()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342857)

<a id="sym-1307649"></a>

## UParticleModuleVectorFieldScale::CompileModule

Source/Runtime/Engine/Classes/Particles/VectorField/ParticleModuleVectorFieldScale.h, строка 42 · prototype

```
void UParticleModuleVectorFieldScale::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342859)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307650"></a>

## UParticleModuleVectorFieldScale::IsValidForLODLevel

Source/Runtime/Engine/Classes/Particles/VectorField/ParticleModuleVectorFieldScale.h, строка 45 · prototype

```
bool UParticleModuleVectorFieldScale::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342860)

<a id="sym-1307651"></a>

## UParticleModuleVectorFieldScaleOverLife::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/VectorField/ParticleModuleVectorFieldScaleOverLife.h, строка 31 · prototype

```
void UParticleModuleVectorFieldScaleOverLife::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342862)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307652"></a>

## UParticleModuleVectorFieldScaleOverLife::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/VectorField/ParticleModuleVectorFieldScaleOverLife.h, строка 35 · prototype

```
void UParticleModuleVectorFieldScaleOverLife::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342865)

<a id="sym-1307653"></a>

## UParticleModuleVectorFieldScaleOverLife::PostInitProperties

Source/Runtime/Engine/Classes/Particles/VectorField/ParticleModuleVectorFieldScaleOverLife.h, строка 37 · prototype

```
void UParticleModuleVectorFieldScaleOverLife::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342863)

<a id="sym-1307654"></a>

## UParticleModuleVectorFieldScaleOverLife::PostLoad

Source/Runtime/Engine/Classes/Particles/VectorField/ParticleModuleVectorFieldScaleOverLife.h, строка 38 · prototype

```
void UParticleModuleVectorFieldScaleOverLife::PostLoad()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342864)

<a id="sym-1307655"></a>

## UParticleModuleVectorFieldScaleOverLife::CompileModule

Source/Runtime/Engine/Classes/Particles/VectorField/ParticleModuleVectorFieldScaleOverLife.h, строка 42 · prototype

```
void UParticleModuleVectorFieldScaleOverLife::CompileModule(struct FParticleEmitterBuildInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342866)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307656"></a>

## UParticleModuleVectorFieldScaleOverLife::IsValidForLODLevel

Source/Runtime/Engine/Classes/Particles/VectorField/ParticleModuleVectorFieldScaleOverLife.h, строка 45 · prototype

```
bool UParticleModuleVectorFieldScaleOverLife::IsValidForLODLevel(UParticleLODLevel * LODLevel,FString & OutErrorString)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342867)

<a id="sym-1307657"></a>

## UParticleModuleVelocity::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocity.h, строка 36 · prototype

```
void UParticleModuleVelocity::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342876)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307658"></a>

## UParticleModuleVelocity::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocity.h, строка 40 · prototype

```
void UParticleModuleVelocity::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342878)

<a id="sym-1307659"></a>

## UParticleModuleVelocity::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocity.h, строка 42 · prototype

```
void UParticleModuleVelocity::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342877)

<a id="sym-1307660"></a>

## UParticleModuleVelocity::Spawn

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocity.h, строка 46 · prototype

```
void UParticleModuleVelocity::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342879)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307661"></a>

## UParticleModuleVelocity::SpawnEx

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocity.h, строка 57 · prototype

```
void UParticleModuleVelocity::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342880)

Комментарий исходника

```
Extended version of spawn, allows for using a random stream for distribution value retrieval

@param	Owner				The particle emitter instance that is spawning
@param	Offset				The offset to the modules payload data
@param	SpawnTime			The time of the spawn
@param	InRandomStream		The random stream to use for retrieving random values
```

<a id="sym-1307662"></a>

## UParticleModuleVelocityCone::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocityCone.h, строка 32 · prototype

```
void UParticleModuleVelocityCone::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342895)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307663"></a>

## UParticleModuleVelocityCone::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocityCone.h, строка 36 · prototype

```
void UParticleModuleVelocityCone::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342897)

<a id="sym-1307664"></a>

## UParticleModuleVelocityCone::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocityCone.h, строка 38 · prototype

```
void UParticleModuleVelocityCone::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342896)

<a id="sym-1307665"></a>

## UParticleModuleVelocityCone::Spawn

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocityCone.h, строка 42 · prototype

```
void UParticleModuleVelocityCone::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342898)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307666"></a>

## UParticleModuleVelocityCone::Render3DPreview

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocityCone.h, строка 43 · prototype

```
void UParticleModuleVelocityCone::Render3DPreview(const FPreviewContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342900)

<a id="sym-1307667"></a>

## UParticleModuleVelocityCone::SpawnEx

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocityCone.h, строка 54 · prototype

```
void UParticleModuleVelocityCone::SpawnEx(const FSpawnContext & Context,struct FRandomStream * InRandomStream)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342899)

Комментарий исходника

```
Extended version of spawn, allows for using a random stream for distribution value retrieval

@param	Owner				The particle emitter instance that is spawning
@param	Offset				The offset to the modules payload data
@param	SpawnTime			The time of the spawn
@param	InRandomStream		The random stream to use for retrieving random values
```

<a id="sym-1307668"></a>

## UParticleModuleVelocityInheritParent::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocityInheritParent.h, строка 27 · prototype

```
void UParticleModuleVelocityInheritParent::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342884)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307669"></a>

## UParticleModuleVelocityInheritParent::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocityInheritParent.h, строка 31 · prototype

```
void UParticleModuleVelocityInheritParent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342886)

<a id="sym-1307670"></a>

## UParticleModuleVelocityInheritParent::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocityInheritParent.h, строка 33 · prototype

```
void UParticleModuleVelocityInheritParent::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342885)

<a id="sym-1307671"></a>

## UParticleModuleVelocityInheritParent::Spawn

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocityInheritParent.h, строка 37 · prototype

```
void UParticleModuleVelocityInheritParent::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342887)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307672"></a>

## UParticleModuleVelocityOverLifetime::InitializeDefaults

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocityOverLifetime.h, строка 34 · prototype

```
void UParticleModuleVelocityOverLifetime::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342889)

Комментарий исходника

```
Initializes the default values for this property
```

<a id="sym-1307673"></a>

## UParticleModuleVelocityOverLifetime::PostEditChangeProperty

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocityOverLifetime.h, строка 38 · prototype

```
void UParticleModuleVelocityOverLifetime::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342891)

<a id="sym-1307674"></a>

## UParticleModuleVelocityOverLifetime::PostInitProperties

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocityOverLifetime.h, строка 40 · prototype

```
void UParticleModuleVelocityOverLifetime::PostInitProperties()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342890)

<a id="sym-1307675"></a>

## UParticleModuleVelocityOverLifetime::Spawn

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocityOverLifetime.h, строка 44 · prototype

```
void UParticleModuleVelocityOverLifetime::Spawn(const FSpawnContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342892)

Комментарий исходника

```
~ Begin UParticleModule Interface
```

<a id="sym-1307676"></a>

## UParticleModuleVelocityOverLifetime::Update

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocityOverLifetime.h, строка 45 · prototype

```
void UParticleModuleVelocityOverLifetime::Update(const FUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342893)

<a id="sym-1307677"></a>

## UParticleModuleVelocity_Seeded::GetRandomSeedInfo

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocity_Seeded.h, строка 24 · function

```
FParticleRandomSeedInfo * UParticleModuleVelocity_Seeded::GetRandomSeedInfo()
```

Применяет унарный оператор & к RandomSeedInfo и возвращает результат.

AST · строки 24–27

```
26 Возвращает &RandomSeedInfo
```

<a id="sym-1307678"></a>

## UParticleModuleVelocity_Seeded::EmitterLoopingNotify

Source/Runtime/Engine/Classes/Particles/Velocity/ParticleModuleVelocity_Seeded.h, строка 28 · prototype

```
void UParticleModuleVelocity_Seeded::EmitterLoopingNotify(FParticleEmitterInstance * Owner)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342882)

<a id="sym-1307679"></a>

## FPSCPoolElem::FPSCPoolElem

Source/Runtime/Engine/Classes/Particles/WorldPSCPool.h, строка 58 · function

```
FPSCPoolElem::FPSCPoolElem()
```

AST · строки 58–62

```
59 Инициализирует — : PSC(nullptr), LastUsedTime(0.0f)
60 Пустое тело функции.
```

<a id="sym-1307680"></a>

## FPSCPoolElem::FPSCPoolElem

Source/Runtime/Engine/Classes/Particles/WorldPSCPool.h, строка 63 · function

```
FPSCPoolElem::FPSCPoolElem(UParticleSystemComponent * InPSC,float InLastUsedTime)
```

AST · строки 63–67

```
64 Инициализирует — : PSC(InPSC), LastUsedTime(InLastUsedTime)
65 Пустое тело функции.
```

<a id="sym-1307681"></a>

## FPSCPool::Cleanup

Source/Runtime/Engine/Classes/Particles/WorldPSCPool.h, строка 94 · prototype

```
void FPSCPool::Cleanup()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343585)

<a id="sym-1307682"></a>

## FPSCPool::Acquire

Source/Runtime/Engine/Classes/Particles/WorldPSCPool.h, строка 97 · prototype

```
UParticleSystemComponent * FPSCPool::Acquire(UWorld * World,UParticleSystem * Template,EPSCPoolMethod PoolingMethod)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343586)

Комментарий исходника

```
Gets a PSC from the pool ready for use.
```

<a id="sym-1307683"></a>

## FPSCPool::Reclaim

Source/Runtime/Engine/Classes/Particles/WorldPSCPool.h, строка 99 · prototype

```
void FPSCPool::Reclaim(UParticleSystemComponent * PSC,const float CurrentTimeSeconds)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343587)

Комментарий исходника

```
Returns a PSC to the pool.
```

<a id="sym-1307684"></a>

## FPSCPool::KillUnusedComponents

Source/Runtime/Engine/Classes/Particles/WorldPSCPool.h, строка 102 · prototype

```
void FPSCPool::KillUnusedComponents(float KillTime,UParticleSystem * Template)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343588)

Комментарий исходника

```
Kills any components that have not been used since the passed KillTime.
```

<a id="sym-1307685"></a>

## FPSCPool::NumComponents

Source/Runtime/Engine/Classes/Particles/WorldPSCPool.h, строка 104 · function

```
int32 FPSCPool::NumComponents()
```

Возвращает результат FreeElements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает FreeElements.Num()
```

<a id="sym-1307686"></a>

## FWorldPSCPool::FWorldPSCPool

Source/Runtime/Engine/Classes/Particles/WorldPSCPool.h, строка 122 · prototype

```
FWorldPSCPool::FWorldPSCPool()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343591)

<a id="sym-1307687"></a>

## FWorldPSCPool::~FWorldPSCPool

Source/Runtime/Engine/Classes/Particles/WorldPSCPool.h, строка 123 · prototype

```
FWorldPSCPool::~FWorldPSCPool()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343592)

<a id="sym-1307688"></a>

## FWorldPSCPool::Cleanup

Source/Runtime/Engine/Classes/Particles/WorldPSCPool.h, строка 125 · prototype

```
void FWorldPSCPool::Cleanup(UWorld * World)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343593)

<a id="sym-1307689"></a>

## FWorldPSCPool::CreateWorldParticleSystem

Source/Runtime/Engine/Classes/Particles/WorldPSCPool.h, строка 127 · prototype

```
UParticleSystemComponent * FWorldPSCPool::CreateWorldParticleSystem(UParticleSystem * Template,UWorld * World,EPSCPoolMethod PoolingMethod)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343594)

<a id="sym-1307690"></a>

## FWorldPSCPool::ReclaimWorldParticleSystem

Source/Runtime/Engine/Classes/Particles/WorldPSCPool.h, строка 130 · prototype

```
void FWorldPSCPool::ReclaimWorldParticleSystem(UParticleSystemComponent * PSC)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343595)

Комментарий исходника

```
Called when an in-use particle component is finished and wishes to be returned to the pool.
```

<a id="sym-1307691"></a>

## FWorldPSCPool::Dump

Source/Runtime/Engine/Classes/Particles/WorldPSCPool.h, строка 133 · prototype

```
void FWorldPSCPool::Dump()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343596)

Комментарий исходника

```
Dumps the current state of the pool to the log.
```

<a id="sym-1307692"></a>

## UPhysicalMaterialMask::PostEditChangeProperty

Source/Runtime/Engine/Classes/PhysicalMaterials/PhysicalMaterialMask.h, строка 57 · prototype

```
void UPhysicalMaterialMask::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345664)

<a id="sym-1307693"></a>

## UPhysicalMaterialMask::PostInitProperties

Source/Runtime/Engine/Classes/PhysicalMaterials/PhysicalMaterialMask.h, строка 59 · prototype

```
void UPhysicalMaterialMask::PostInitProperties()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345665)

<a id="sym-1307694"></a>

## UPhysicalMaterialMask::PostLoad

Source/Runtime/Engine/Classes/PhysicalMaterials/PhysicalMaterialMask.h, строка 60 · prototype

```
void UPhysicalMaterialMask::PostLoad()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345666)

<a id="sym-1307695"></a>

## UPhysicalMaterialMask::FinishDestroy

Source/Runtime/Engine/Classes/PhysicalMaterials/PhysicalMaterialMask.h, строка 61 · prototype

```
void UPhysicalMaterialMask::FinishDestroy()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345667)

<a id="sym-1307696"></a>

## UPhysicalMaterialMask::~UPhysicalMaterialMask

Source/Runtime/Engine/Classes/PhysicalMaterials/PhysicalMaterialMask.h, строка 64 · prototype

```
UPhysicalMaterialMask::~UPhysicalMaterialMask()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345663)

<a id="sym-1307697"></a>

## UPhysicalMaterialMask::UPhysicalMaterialMask

Source/Runtime/Engine/Classes/PhysicalMaterials/PhysicalMaterialMask.h, строка 65 · prototype

```
UPhysicalMaterialMask::UPhysicalMaterialMask(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345662)

<a id="sym-1307698"></a>

## UPhysicalMaterialMask::SetMaskTexture

Source/Runtime/Engine/Classes/PhysicalMaterials/PhysicalMaterialMask.h, строка 69 · prototype

```
void UPhysicalMaterialMask::SetMaskTexture(UTexture * InMaskTexture,const FString & InTextureFilename)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345668)

Комментарий исходника

```
Helper method to set mask texture
```

<a id="sym-1307699"></a>

## UPhysicalMaterialMask::DumpMaskData

Source/Runtime/Engine/Classes/PhysicalMaterials/PhysicalMaterialMask.h, строка 72 · prototype

```
void UPhysicalMaterialMask::DumpMaskData()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345669)

Комментарий исходника

```
Dump mask data to log display.
```

<a id="sym-1307700"></a>

## UPhysicalMaterialMask::GetPhysicsMaterialMask

Source/Runtime/Engine/Classes/PhysicalMaterials/PhysicalMaterialMask.h, строка 78 · prototype

```
FPhysicsMaterialMaskHandle & UPhysicalMaterialMask::GetPhysicsMaterialMask()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345671)

Комментарий исходника

```
Get the physics-interface derived version of this material
```

<a id="sym-1307701"></a>

## UPhysicalMaterialMask::GenerateMaskData

Source/Runtime/Engine/Classes/PhysicalMaterials/PhysicalMaterialMask.h, строка 81 · prototype

```
void UPhysicalMaterialMask::GenerateMaskData(TArray<uint32> & OutMaskData,int32 & OutSizeX,int32 & OutSizeY) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345676)

Комментарий исходника

```
Helper method to generate mask data used at runtime based on mask texture
```

<a id="sym-1307702"></a>

## UPhysicalMaterialMask::GetPhysMatIndex

Source/Runtime/Engine/Classes/PhysicalMaterials/PhysicalMaterialMask.h, строка 84 · prototype

```
uint32 UPhysicalMaterialMask::GetPhysMatIndex(const TArray<uint32> & MaskData,int32 SizeX,int32 SizeY,int32 AddressX,int32 AddressY,float U,float V)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345677)

Комментарий исходника

```
Helper method to query phys mat index at a given UV position in mask data
```

<a id="sym-1307703"></a>

## FKAggregateGeom::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 25 · prototype

```
FKAggregateGeom::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1307704"></a>

## FKAggregateGeom::FKAggregateGeom

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 54 · function

```
FKAggregateGeom::FKAggregateGeom()
```

AST · строки 54–57

```
55 Инициализирует — : RenderInfoPtr(nullptr)
56 Пустое тело функции.
```

<a id="sym-1307705"></a>

## FKAggregateGeom::FKAggregateGeom

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 59 · function

```
FKAggregateGeom::FKAggregateGeom(const FKAggregateGeom & Other)
```

AST · строки 59–63

```
60 Инициализирует — : RenderInfoPtr(nullptr)
62 Вызывает CloneAgg(Other)
```

<a id="sym-1307706"></a>

## FKAggregateGeom::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 65 · function

```
const FKAggregateGeom & FKAggregateGeom::operator =(const FKAggregateGeom & Other)
```

Границы Ctags · строки 65–70

```
67 Вызывает FreeRenderInfo()
68 Вызывает CloneAgg(Other)
69 Возвращает *this
```

<a id="sym-1307707"></a>

## FKAggregateGeom::GetElementCount

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 72 · function

```
int32 FKAggregateGeom::GetElementCount() const
```

AST · строки 72–75

```
74 Возвращает SphereElems.Num() + SphylElems.Num() + BoxElems.Num() + ConvexElems.Num() + TaperedCapsuleElems.Num() + LevelSetElems.Num() + SkinnedLevelSetElems.Num() + MLLevelSetElems.Num() + SkinnedTriangleMeshElems.Num()
```

<a id="sym-1307708"></a>

## FKAggregateGeom::GetElementCount

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 77 · prototype

```
int32 FKAggregateGeom::GetElementCount(EAggCollisionShape::Type Type) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344147)

<a id="sym-1307709"></a>

## FKAggregateGeom::GetAllocatedSize

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 79 · function

```
SIZE_T FKAggregateGeom::GetAllocatedSize() const
```

AST · строки 79–79

```
79 Возвращает SphereElems.GetAllocatedSize() + SphylElems.GetAllocatedSize() + BoxElems.GetAllocatedSize() + ConvexElems.GetAllocatedSize() + TaperedCapsuleElems.GetAllocatedSize() + LevelSetElems.GetAllocatedSize() + SkinnedLevelSetElems.GetAllocatedSize() + MLLevelSetElems.GetAllocatedSize() + SkinnedTriangleMeshElems.GetAllocatedSize()
```

<a id="sym-1307710"></a>

## FKAggregateGeom::VisitShapeAndContainer

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 82 · function

```
auto FKAggregateGeom::VisitShapeAndContainer(FKShapeElem & InElement,Callable && InCallable)
```

AST · строки 82–113

```
84 Выбор ветви — switch(InElement.GetShapeType())
86   Ветка EAggCollisionShape::Sphere
87     Возвращает InCallable(static_cast<FKSphereElem&>(InElement), SphereElems)
88   Ветка EAggCollisionShape::Box
89     Возвращает InCallable(static_cast<FKBoxElem&>(InElement), BoxElems)
90   Ветка EAggCollisionShape::Sphyl
91     Возвращает InCallable(static_cast<FKSphylElem&>(InElement), SphylElems)
92   Ветка EAggCollisionShape::Convex
93     Возвращает InCallable(static_cast<FKConvexElem&>(InElement), ConvexElems)
94   Ветка EAggCollisionShape::TaperedCapsule
95     Возвращает InCallable(static_cast<FKTaperedCapsuleElem&>(InElement), TaperedCapsuleElems)
96   Ветка EAggCollisionShape::LevelSet
97     Возвращает InCallable(static_cast<FKLevelSetElem&>(InElement), LevelSetElems)
98   Ветка EAggCollisionShape::SkinnedLevelSet
99     Возвращает InCallable(static_cast<FKSkinnedLevelSetElem&>(InElement), SkinnedLevelSetElems)
100   Ветка EAggCollisionShape::MLLevelSet
101     Возвращает InCallable(static_cast<FKMLLevelSetElem&>(InElement), MLLevelSetElems)
102   Ветка EAggCollisionShape::SkinnedTriangleMesh
103     Возвращает InCallable(static_cast<FKSkinnedTriangleMeshElem&>(InElement), SkinnedTriangleMeshElems)
104   Ветка default
105     Вызывает check(false)
108 Операция — using RetType = TInvokeResult_T<Callable, FKSphereElem&, TArray<FKSphereElem>&>;
109 Если (!std::is_same_v<RetType, void>)
111   Возвращает RetType{}
```

<a id="sym-1307711"></a>

## FKAggregateGeom::VisitShapeAndContainer

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 116 · function

```
auto FKAggregateGeom::VisitShapeAndContainer(const FKShapeElem & InElement,Callable && InCallable)
```

AST · строки 116–147

```
118 Выбор ветви — switch(InElement.GetShapeType())
120   Ветка EAggCollisionShape::Sphere
121     Возвращает InCallable(static_cast<const FKSphereElem&>(InElement), SphereElems)
122   Ветка EAggCollisionShape::Box
123     Возвращает InCallable(static_cast<const FKBoxElem&>(InElement), BoxElems)
124   Ветка EAggCollisionShape::Sphyl
125     Возвращает InCallable(static_cast<const FKSphylElem&>(InElement), SphylElems)
126   Ветка EAggCollisionShape::Convex
127     Возвращает InCallable(static_cast<const FKConvexElem&>(InElement), ConvexElems)
128   Ветка EAggCollisionShape::TaperedCapsule
129     Возвращает InCallable(static_cast<const FKTaperedCapsuleElem&>(InElement), TaperedCapsuleElems)
130   Ветка EAggCollisionShape::LevelSet
131     Возвращает InCallable(static_cast<const FKLevelSetElem&>(InElement), LevelSetElems)
132   Ветка EAggCollisionShape::SkinnedLevelSet
133     Возвращает InCallable(static_cast<const FKSkinnedLevelSetElem&>(InElement), SkinnedLevelSetElems)
134   Ветка EAggCollisionShape::MLLevelSet
135     Возвращает InCallable(static_cast<const FKMLLevelSetElem&>(InElement), MLLevelSetElems)
136   Ветка EAggCollisionShape::SkinnedTriangleMesh
137     Возвращает InCallable(static_cast<const FKSkinnedTriangleMeshElem&>(InElement), SkinnedTriangleMeshElems)
138   Ветка default
139     Вызывает check(false)
142 Операция — using RetType = TInvokeResult_T<Callable, const FKSphereElem&, TArray<FKSphereElem>&>;
143 Если (!std::is_same_v<RetType, void>)
145   Возвращает RetType{}
```

<a id="sym-1307712"></a>

## FKAggregateGeom::AddElement

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 151 · function

```
void FKAggregateGeom::AddElement(const T & Elem)
```

AST · строки 151–157

```
153 Вызывает VisitShapeAndContainer(Elem, [] <typename ElemType> (const ElemType& TypedElem, TArray<ElemType>& Container) { Container.Add(TypedElem); })
```

<a id="sym-1307713"></a>

## FKAggregateGeom::VisitSimElements

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 160 · function

```
void FKAggregateGeom::VisitSimElements(CallableType && InCallable) const
```

AST · строки 160–181

```
162 Перебор — for(const FKSphereElem& Elem : SphereElems)
164   Вызывает InCallable(Elem)
167 Перебор — for(const FKBoxElem& Elem : BoxElems)
169   Вызывает InCallable(Elem)
172 Перебор — for(const FKSphylElem& Elem : SphylElems)
174   Вызывает InCallable(Elem)
177 Перебор — for(const FKConvexElem& Elem : ConvexElems)
179   Вызывает InCallable(Elem)
```

<a id="sym-1307714"></a>

## FKAggregateGeom::GetElement

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 183 · function

```
FKShapeElem * FKAggregateGeom::GetElement(const EAggCollisionShape::Type Type,const int32 Index)
```

AST · строки 183–246

```
185 Выбор ветви — switch (Type)
187   Ветка EAggCollisionShape::Sphere
188     Если (SphereElems.IsValidIndex(Index))
190       Возвращает &SphereElems[Index]
192     Выходит из ближайшего цикла или switch — break;
193   Ветка EAggCollisionShape::Box
194     Если (BoxElems.IsValidIndex(Index))
196       Возвращает &BoxElems[Index]
198     Выходит из ближайшего цикла или switch — break;
199   Ветка EAggCollisionShape::Sphyl
200     Если (SphylElems.IsValidIndex(Index))
202       Возвращает &SphylElems[Index]
204     Выходит из ближайшего цикла или switch — break;
205   Ветка EAggCollisionShape::Convex
206     Если (ConvexElems.IsValidIndex(Index))
208       Возвращает &ConvexElems[Index]
210     Выходит из ближайшего цикла или switch — break;
211   Ветка EAggCollisionShape::TaperedCapsule
212     Если (TaperedCapsuleElems.IsValidIndex(Index))
214       Возвращает &TaperedCapsuleElems[Index]
216     Выходит из ближайшего цикла или switch — break;
217   Ветка EAggCollisionShape::LevelSet
218     Если (LevelSetElems.IsValidIndex(Index))
220       Возвращает &LevelSetElems[Index]
222     Выходит из ближайшего цикла или switch — break;
223   Ветка EAggCollisionShape::SkinnedLevelSet
224     Если (SkinnedLevelSetElems.IsValidIndex(Index))
226       Возвращает &SkinnedLevelSetElems[Index]
228     Выходит из ближайшего цикла или switch — break;
229   Ветка EAggCollisionShape::MLLevelSet
230     Если (MLLevelSetElems.IsValidIndex(Index))
232       Возвращает &MLLevelSetElems[Index]
234     Выходит из ближайшего цикла или switch — break;
235   Ветка EAggCollisionShape::SkinnedTriangleMesh
236     Если (SkinnedTriangleMeshElems.IsValidIndex(Index))
238       Возвращает &SkinnedTriangleMeshElems[Index]
240     Выходит из ближайшего цикла или switch — break;
241   Ветка default
243     Выходит из ближайшего цикла или switch — break;
245 Возвращает nullptr
```

<a id="sym-1307715"></a>

## FKAggregateGeom::GetElement

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 248 · function

```
const FKShapeElem * FKAggregateGeom::GetElement(const EAggCollisionShape::Type Type,const int32 Index) const
```

AST · строки 248–311

```
250 Выбор ветви — switch (Type)
252   Ветка EAggCollisionShape::Sphere
253     Если (SphereElems.IsValidIndex(Index))
255       Возвращает &SphereElems[Index]
257     Выходит из ближайшего цикла или switch — break;
258   Ветка EAggCollisionShape::Box
259     Если (BoxElems.IsValidIndex(Index))
261       Возвращает &BoxElems[Index]
263     Выходит из ближайшего цикла или switch — break;
264   Ветка EAggCollisionShape::Sphyl
265     Если (SphylElems.IsValidIndex(Index))
267       Возвращает &SphylElems[Index]
269     Выходит из ближайшего цикла или switch — break;
270   Ветка EAggCollisionShape::Convex
271     Если (ConvexElems.IsValidIndex(Index))
273       Возвращает &ConvexElems[Index]
275     Выходит из ближайшего цикла или switch — break;
276   Ветка EAggCollisionShape::TaperedCapsule
277     Если (TaperedCapsuleElems.IsValidIndex(Index))
279       Возвращает &TaperedCapsuleElems[Index]
281     Выходит из ближайшего цикла или switch — break;
282   Ветка EAggCollisionShape::LevelSet
283     Если (LevelSetElems.IsValidIndex(Index))
285       Возвращает &LevelSetElems[Index]
287     Выходит из ближайшего цикла или switch — break;
288   Ветка EAggCollisionShape::SkinnedLevelSet
289     Если (SkinnedLevelSetElems.IsValidIndex(Index))
291       Возвращает &SkinnedLevelSetElems[Index]
293     Выходит из ближайшего цикла или switch — break;
294   Ветка EAggCollisionShape::MLLevelSet
295     Если (MLLevelSetElems.IsValidIndex(Index))
297       Возвращает &MLLevelSetElems[Index]
299     Выходит из ближайшего цикла или switch — break;
300   Ветка EAggCollisionShape::SkinnedTriangleMesh
301     Если (SkinnedTriangleMeshElems.IsValidIndex(Index))
303       Возвращает &SkinnedTriangleMeshElems[Index]
305     Выходит из ближайшего цикла или switch — break;
306   Ветка default
308     Выходит из ближайшего цикла или switch — break;
310 Возвращает nullptr
```

<a id="sym-1307716"></a>

## FKAggregateGeom::GetElement

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 313 · function

```
FKShapeElem * FKAggregateGeom::GetElement(const int32 InIndex)
```

AST · строки 313–362

```
315 Объявляет — int Index = InIndex;
316 Если (SphereElems.IsValidIndex(Index))
318   Возвращает &SphereElems[Index]
320 Обновляет Index операцией -= с SphereElems.Num()
321 Если (BoxElems.IsValidIndex(Index))
323   Возвращает &BoxElems[Index]
325 Обновляет Index операцией -= с BoxElems.Num()
326 Если (SphylElems.IsValidIndex(Index))
328   Возвращает &SphylElems[Index]
330 Обновляет Index операцией -= с SphylElems.Num()
331 Если (ConvexElems.IsValidIndex(Index))
333   Возвращает &ConvexElems[Index]
335 Обновляет Index операцией -= с ConvexElems.Num()
336 Если (TaperedCapsuleElems.IsValidIndex(Index))
338   Возвращает &TaperedCapsuleElems[Index]
340 Обновляет Index операцией -= с TaperedCapsuleElems.Num()
341 Если (LevelSetElems.IsValidIndex(Index))
343   Возвращает &LevelSetElems[Index]
345 Обновляет Index операцией -= с LevelSetElems.Num()
346 Если (SkinnedLevelSetElems.IsValidIndex(Index))
348   Возвращает &SkinnedLevelSetElems[Index]
350 Обновляет Index операцией -= с SkinnedLevelSetElems.Num()
351 Если (MLLevelSetElems.IsValidIndex(Index))
353   Возвращает &MLLevelSetElems[Index]
355 Обновляет Index операцией -= с MLLevelSetElems.Num()
356 Если (SkinnedTriangleMeshElems.IsValidIndex(Index))
358   Возвращает &SkinnedTriangleMeshElems[Index]
360 Вызывает ensure(false)
361 Возвращает nullptr
```

<a id="sym-1307717"></a>

## FKAggregateGeom::GetElement

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 364 · function

```
const FKShapeElem * FKAggregateGeom::GetElement(const int32 InIndex) const
```

AST · строки 364–413

```
366 Объявляет — int Index = InIndex;
367 Если (SphereElems.IsValidIndex(Index))
369   Возвращает &SphereElems[Index]
371 Обновляет Index операцией -= с SphereElems.Num()
372 Если (BoxElems.IsValidIndex(Index))
374   Возвращает &BoxElems[Index]
376 Обновляет Index операцией -= с BoxElems.Num()
377 Если (SphylElems.IsValidIndex(Index))
379   Возвращает &SphylElems[Index]
381 Обновляет Index операцией -= с SphylElems.Num()
382 Если (ConvexElems.IsValidIndex(Index))
384   Возвращает &ConvexElems[Index]
386 Обновляет Index операцией -= с ConvexElems.Num()
387 Если (TaperedCapsuleElems.IsValidIndex(Index))
389   Возвращает &TaperedCapsuleElems[Index]
391 Обновляет Index операцией -= с TaperedCapsuleElems.Num()
392 Если (LevelSetElems.IsValidIndex(Index))
394   Возвращает &LevelSetElems[Index]
396 Обновляет Index операцией -= с LevelSetElems.Num()
397 Если (SkinnedLevelSetElems.IsValidIndex(Index))
399   Возвращает &SkinnedLevelSetElems[Index]
401 Обновляет Index операцией -= с SkinnedLevelSetElems.Num()
402 Если (MLLevelSetElems.IsValidIndex(Index))
404   Возвращает &MLLevelSetElems[Index]
406 Обновляет Index операцией -= с MLLevelSetElems.Num()
407 Если (SkinnedTriangleMeshElems.IsValidIndex(Index))
409   Возвращает &SkinnedTriangleMeshElems[Index]
411 Вызывает ensure(false)
412 Возвращает nullptr
```

<a id="sym-1307718"></a>

## FKAggregateGeom::GetElementByName

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 415 · function

```
const FKShapeElem * FKAggregateGeom::GetElementByName(const FName InName) const
```

AST · строки 415–455

```
417 Если (const FKShapeElem* FoundSphereElem = GetElementByName<FKSphereElem>(MakeArrayView(SphereElems), InName))
419   Возвращает FoundSphereElem
421 Иначе
421   Если (const FKShapeElem* FoundBoxElem = GetElementByName<FKBoxElem>(MakeArrayView(BoxElems), InName))
423     Возвращает FoundBoxElem
425   Иначе
425     Если (const FKShapeElem* FoundSphylElem = GetElementByName<FKSphylElem>(MakeArrayView(SphylElems), InName))
427       Возвращает FoundSphylElem
429     Иначе
429       Если (const FKShapeElem* FoundConvexElem = GetElementByName<FKConvexElem>(MakeArrayView(ConvexElems), InName))
431         Возвращает FoundConvexElem
433       Иначе
433         Если (const FKShapeElem* FoundTaperedCapsuleElem = GetElementByName<FKTaperedCapsuleElem>(MakeArrayView(TaperedCapsuleElems), InName))
435           Возвращает FoundTaperedCapsuleElem
437         Иначе
437           Если (const FKShapeElem* FoundLevelSetElem = GetElementByName<FKLevelSetElem>(MakeArrayView(LevelSetElems), InName))
439             Возвращает FoundLevelSetElem
441           Иначе
441             Если (const FKShapeElem* FoundSkinnedLevelSetElem = GetElementByName<FKSkinnedLevelSetElem>(MakeArrayView(SkinnedLevelSetElems), InName))
443               Возвращает FoundSkinnedLevelSetElem
445             Иначе
445               Если (const FKShapeElem* FoundMLLevelSetElem = GetElementByName<FKMLLevelSetElem>(MakeArrayView(MLLevelSetElems), InName))
447                 Возвращает FoundMLLevelSetElem
449               Иначе
449                 Если (const FKShapeElem* FoundSkinnedTriangleMeshElem = GetElementByName<FKSkinnedTriangleMeshElem>(MakeArrayView(SkinnedTriangleMeshElems), InName))
451                   Возвращает FoundSkinnedLevelSetElem
454 Возвращает nullptr
```

<a id="sym-1307719"></a>

## FKAggregateGeom::GetElementIndexByName

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 457 · function

```
int32 FKAggregateGeom::GetElementIndexByName(const FName InName) const
```

AST · строки 457–521

```
459 Объявляет — int32 FoundIndex = GetElementIndexByName<FKSphereElem>(MakeArrayView(SphereElems), InName);
460 Объявляет — int32 StartIndex = 0;
461 Если (FoundIndex != INDEX_NONE)
463   Возвращает FoundIndex + StartIndex
465 Обновляет StartIndex операцией += с SphereElems.Num()
467 Записывает в FoundIndex значение GetElementIndexByName<FKBoxElem>(MakeArrayView(BoxElems), InName)
468 Если (FoundIndex != INDEX_NONE)
470   Возвращает FoundIndex + StartIndex
472 Обновляет StartIndex операцией += с BoxElems.Num()
474 Записывает в FoundIndex значение GetElementIndexByName<FKSphylElem>(MakeArrayView(SphylElems), InName)
475 Если (FoundIndex != INDEX_NONE)
477   Возвращает FoundIndex + StartIndex
479 Обновляет StartIndex операцией += с SphylElems.Num()
481 Записывает в FoundIndex значение GetElementIndexByName<FKConvexElem>(MakeArrayView(ConvexElems), InName)
482 Если (FoundIndex != INDEX_NONE)
484   Возвращает FoundIndex + StartIndex
486 Обновляет StartIndex операцией += с ConvexElems.Num()
488 Записывает в FoundIndex значение GetElementIndexByName<FKTaperedCapsuleElem>(MakeArrayView(TaperedCapsuleElems), InName)
489 Если (FoundIndex != INDEX_NONE)
491   Возвращает FoundIndex + StartIndex
493 Обновляет StartIndex операцией += с TaperedCapsuleElems.Num()
495 Записывает в FoundIndex значение GetElementIndexByName<FKLevelSetElem>(MakeArrayView(LevelSetElems), InName)
496 Если (FoundIndex != INDEX_NONE)
498   Возвращает FoundIndex + StartIndex
500 Обновляет StartIndex операцией += с LevelSetElems.Num()
502 Записывает в FoundIndex значение GetElementIndexByName<FKSkinnedLevelSetElem>(MakeArrayView(SkinnedLevelSetElems), InName)
503 Если (FoundIndex != INDEX_NONE)
505   Возвращает FoundIndex + StartIndex
508 Записывает в FoundIndex значение GetElementIndexByName<FKMLLevelSetElem>(MakeArrayView(MLLevelSetElems), InName)
509 Если (FoundIndex != INDEX_NONE)
511   Возвращает FoundIndex + StartIndex
514 Записывает в FoundIndex значение GetElementIndexByName<FKSkinnedTriangleMeshElem>(MakeArrayView(SkinnedTriangleMeshElems), InName)
515 Если (FoundIndex != INDEX_NONE)
517   Возвращает FoundIndex + StartIndex
520 Возвращает INDEX_NONE
```

<a id="sym-1307720"></a>

## FKAggregateGeom::EmptyImportedElements

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 524 · function

```
void FKAggregateGeom::EmptyImportedElements()
```

AST · строки 524–544

```
526 Объявляет — auto CleanUp = [](auto& Elems) { Elems.RemoveAllSwap([](const FKShapeElem& Elem) { return Elem.bIsGenerated == false; }); };
533 Вызывает CleanUp(BoxElems)
534 Вызывает CleanUp(ConvexElems)
535 Вызывает CleanUp(SphylElems)
536 Вызывает CleanUp(SphereElems)
537 Вызывает CleanUp(TaperedCapsuleElems)
538 Вызывает CleanUp(LevelSetElems)
539 Вызывает CleanUp(SkinnedLevelSetElems)
540 Вызывает CleanUp(MLLevelSetElems)
541 Вызывает CleanUp(SkinnedTriangleMeshElems)
543 Вызывает FreeRenderInfo()
```

<a id="sym-1307721"></a>

## FKAggregateGeom::EmptyImportedElements::__anondaaf57470102

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 527 · function

```
FKAggregateGeom::EmptyImportedElements::__anondaaf57470102(auto& Elems)
```

Лямбда AST · строки 527–532

```
526 Захват лямбды — []
528 Вызывает Elems.RemoveAllSwap([](const FKShapeElem& Elem) { return Elem.bIsGenerated == false; })
```

<a id="sym-1307722"></a>

## FKAggregateGeom::EmptyImportedElements::__anondaaf57470102::__anondaaf57470202

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 529 · function

```
FKAggregateGeom::EmptyImportedElements::__anondaaf57470102::__anondaaf57470202(const FKShapeElem& Elem)
```

Лямбда AST · строки 529–531

```
528 Захват лямбды — []
530 Возвращает Elem.bIsGenerated == false
```

<a id="sym-1307723"></a>

## FKAggregateGeom::EmptyElements

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 547 · function

```
void FKAggregateGeom::EmptyElements()
```

AST · строки 547–559

```
549 Вызывает BoxElems.Empty()
550 Вызывает ConvexElems.Empty()
551 Вызывает SphylElems.Empty()
552 Вызывает SphereElems.Empty()
553 Вызывает TaperedCapsuleElems.Empty()
554 Вызывает LevelSetElems.Empty()
555 Вызывает SkinnedLevelSetElems.Empty()
556 Вызывает MLLevelSetElems.Empty()
557 Вызывает SkinnedTriangleMeshElems.Empty()
558 Вызывает FreeRenderInfo()
```

<a id="sym-1307724"></a>

## FKAggregateGeom::FixupDeprecated

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 562 · prototype

```
void FKAggregateGeom::FixupDeprecated(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344142)

<a id="sym-1307725"></a>

## FKAggregateGeom::GetAggGeom

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 565 · prototype

```
void FKAggregateGeom::GetAggGeom(const FTransform & Transform,const FColor Color,const FMaterialRenderProxy * MatInst,bool bPerHullColor,bool bDrawSolid,bool bOutputVelocity,int32 ViewIndex,class FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345494)

<a id="sym-1307726"></a>

## FKAggregateGeom::FreeRenderInfo

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 568 · prototype

```
void FKAggregateGeom::FreeRenderInfo()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345495)

Комментарий исходника

```
Release the RenderInfo (if its there) and safely clean up any resources. Call on the game thread.
```

<a id="sym-1307727"></a>

## FKAggregateGeom::CalcAABB

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 570 · prototype

```
FBox FKAggregateGeom::CalcAABB(const FTransform & Transform) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319392)

<a id="sym-1307728"></a>

## FKAggregateGeom::CalcBoxSphereBounds

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 579 · prototype

```
void FKAggregateGeom::CalcBoxSphereBounds(FBoxSphereBounds & Output,const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319393)

Комментарий исходника

```
Calculates a tight box-sphere bounds for the aggregate geometry; this is more expensive than CalcAABB
(tight meaning the sphere may be smaller than would be required to encompass the AABB, but all individual components lie within both the box and the sphere)

@param Output The output box-sphere bounds calculated for this set of aggregate geometry
@param LocalToWorld Transform
```

<a id="sym-1307729"></a>

## FKAggregateGeom::GetVolume

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 583 · prototype

```
FVector::FReal FKAggregateGeom::GetVolume(const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344143)

Комментарий исходника

```
Returns the volume of this element
```

<a id="sym-1307730"></a>

## FKAggregateGeom::GetScaledVolume

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 586 · prototype

```
FVector::FReal FKAggregateGeom::GetScaledVolume(const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344144)

Комментарий исходника

```
Returns the volume of this element
```

<a id="sym-1307731"></a>

## FKAggregateGeom::GetScaledVolumeForMassContribution

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 587 · prototype

```
FVector::FReal FKAggregateGeom::GetScaledVolumeForMassContribution(const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344145)

<a id="sym-1307732"></a>

## FKAggregateGeom::MakeDDCKey

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 589 · prototype

```
FGuid FKAggregateGeom::MakeDDCKey() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344146)

<a id="sym-1307733"></a>

## FKAggregateGeom::CloneAgg

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 594 · function

```
void FKAggregateGeom::CloneAgg(const FKAggregateGeom & Other)
```

AST · строки 594–605

```
596 Записывает в SphereElems значение Other.SphereElems
597 Записывает в BoxElems значение Other.BoxElems
598 Записывает в SphylElems значение Other.SphylElems
599 Записывает в ConvexElems значение Other.ConvexElems
600 Записывает в TaperedCapsuleElems значение Other.TaperedCapsuleElems
601 Записывает в LevelSetElems значение Other.LevelSetElems
602 Записывает в SkinnedLevelSetElems значение Other.SkinnedLevelSetElems
603 Записывает в MLLevelSetElems значение Other.MLLevelSetElems
604 Записывает в SkinnedTriangleMeshElems значение Other.SkinnedTriangleMeshElems
```

<a id="sym-1307734"></a>

## FKAggregateGeom::GetElementByName

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 608 · function

```
const FKShapeElem * FKAggregateGeom::GetElementByName(TArrayView<const T> Elements,const FName InName) const
```

AST · строки 608–616

```
610 Объявляет — const FKShapeElem* FoundElem = Elements.FindByPredicate( [InName](const T& Elem) { return InName == Elem.GetName(); });
615 Возвращает FoundElem
```

<a id="sym-1307735"></a>

## FKAggregateGeom::GetElementByName::__anondaaf57470302

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 612 · function

```
FKAggregateGeom::GetElementByName::__anondaaf57470302(const T& Elem)
```

Лямбда AST · строки 612–614

```
611 Захват лямбды — [InName]
613 Возвращает InName == Elem.GetName()
```

<a id="sym-1307736"></a>

## FKAggregateGeom::GetElementIndexByName

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 619 · function

```
int32 FKAggregateGeom::GetElementIndexByName(TArrayView<const T> Elements,const FName InName) const
```

AST · строки 619–627

```
621 Объявляет — int32 FoundIndex = Elements.IndexOfByPredicate( [InName](const T& Elem) { return InName == Elem.GetName(); });
626 Возвращает FoundIndex
```

<a id="sym-1307737"></a>

## FKAggregateGeom::GetElementIndexByName::__anondaaf57470402

Source/Runtime/Engine/Classes/PhysicsEngine/AggregateGeom.h, строка 623 · function

```
FKAggregateGeom::GetElementIndexByName::__anondaaf57470402(const T& Elem)
```

Лямбда AST · строки 623–625

```
622 Захват лямбды — [InName]
624 Возвращает InName == Elem.GetName()
```

<a id="sym-1307738"></a>

## operator <<

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 35 · prototype

```
FArchive & operator <<(FArchive & Ar,FBodyInstance & BodyInst)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343807)

<a id="sym-1307739"></a>

## FillInlineShapeArray_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 36 · prototype

```
int32 FillInlineShapeArray_AssumesLocked(PhysicsInterfaceTypes::FInlineShapeArray & Array,const FPhysicsActorHandle & Actor)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343791)

<a id="sym-1307740"></a>

## FBodyInstancePhysicsCreationInputs::GetReferencedObjects

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 68 · prototype

```
void FBodyInstancePhysicsCreationInputs::GetReferencedObjects(TSet<UObject * > & OutReferencedObjects)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344082)

<a id="sym-1307741"></a>

## FInitBodySpawnParams::FInitBodySpawnParams

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 101 · prototype

```
FInitBodySpawnParams::FInitBodySpawnParams(const UPrimitiveComponent * PrimComp)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343867)

<a id="sym-1307742"></a>

## FInitBodySpawnParams::FInitBodySpawnParams

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 102 · prototype

```
FInitBodySpawnParams::FInitBodySpawnParams(bool bInStaticPhysics,bool bInPhysicsTypeDeterminesSimulation)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343868)

<a id="sym-1307743"></a>

## Chaos::Private::FInitBodiesHelperBaseInternal::SetBodyInstanceExternalCollisionProfileBodySetup

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 125 · prototype

```
void Chaos::Private::FInitBodiesHelperBaseInternal::SetBodyInstanceExternalCollisionProfileBodySetup(FBodyInstance * BodyInstance,UBodySetup * ExternalCollisionProfileBodySetup)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343851)

<a id="sym-1307744"></a>

## Chaos::Private::FInitBodiesHelperBaseInternal::UpdateBodyInstanceSolverAsyncDeltaTime

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 126 · prototype

```
void Chaos::Private::FInitBodiesHelperBaseInternal::UpdateBodyInstanceSolverAsyncDeltaTime(FBodyInstance * BodyInstance)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343852)

<a id="sym-1307745"></a>

## TInitBodiesHelperBase::TInitBodiesHelperBase

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 134 · prototype

```
TInitBodiesHelperBase::TInitBodiesHelperBase(TArray<FBodyInstance *,InAllocatorType> & InBodies,TArray<FTransform,InAllocatorType> & InTransforms,class UBodySetup * InBodySetup,class UPrimitiveComponent * InPrimitiveComp,FPhysScene * InRBScene,const FInitBodySpawnParams & InSpawnParams,FPhysicsAggregateHandle InAggregate,IPhysicsBodyInstanceOwner * InBodyInstanceOwner=nullptr)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343855)

<a id="sym-1307746"></a>

## TInitBodiesHelperBase::TInitBodiesHelperBase

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 138 · prototype

```
TInitBodiesHelperBase::TInitBodiesHelperBase(TArray<FBodyInstance *,InAllocatorType> & InBodies,TArray<FTransform,InAllocatorType> & InTransforms,class UBodySetup * InBodySetup,class UPrimitiveComponent * InComponent,UObject * InSourceObject,FPhysScene * InRBScene,const FInitBodySpawnParams & InSpawnParams,FPhysicsAggregateHandle InAggregate,IPhysicsBodyInstanceOwner * InBodyInstanceOwner=nullptr)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343854)

<a id="sym-1307747"></a>

## TInitBodiesHelperBase::TInitBodiesHelperBase

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 142 · prototype

```
TInitBodiesHelperBase::TInitBodiesHelperBase(const TInitBodiesHelperBase & InHelper)
```

Явное объявление · строки 142–142

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1307748"></a>

## TInitBodiesHelperBase::TInitBodiesHelperBase

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 143 · prototype

```
TInitBodiesHelperBase::TInitBodiesHelperBase(TInitBodiesHelperBase && InHelper)
```

Явное объявление · строки 143–143

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1307749"></a>

## TInitBodiesHelperBase::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 144 · prototype

```
TInitBodiesHelperBase & TInitBodiesHelperBase::operator =(const TInitBodiesHelperBase & InHelper)
```

Явное объявление · строки 144–144

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1307750"></a>

## TInitBodiesHelperBase::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 145 · prototype

```
TInitBodiesHelperBase & TInitBodiesHelperBase::operator =(TInitBodiesHelperBase && InHelper)
```

Явное объявление · строки 145–145

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1307751"></a>

## TInitBodiesHelperBase::IsStatic

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 147 · function

```
bool TInitBodiesHelperBase::IsStatic() const
```

AST · строки 147–147

```
147 Возвращает bStatic
```

<a id="sym-1307752"></a>

## TInitBodiesHelperBase::CreateActor_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 177 · prototype

```
void TInitBodiesHelperBase::CreateActor_AssumesLocked(FBodyInstance * Instance,const FTransform & Transform) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343857)

Комментарий исходника

```
Return to actor ref
```

<a id="sym-1307753"></a>

## TInitBodiesHelperBase::CreateShapes_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 178 · prototype

```
bool TInitBodiesHelperBase::CreateShapes_AssumesLocked(FBodyInstance * Instance) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343858)

<a id="sym-1307754"></a>

## TInitBodiesHelperBase::CreateShapesAndActors

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 182 · prototype

```
bool TInitBodiesHelperBase::CreateShapesAndActors()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343864)

Комментарий исходника

```
Takes actor ref arrays.
#PHYS2 this used to return arrays of low-level physics bodies, which would be added to scene in InitBodies. Should it still do that, rather then later iterate over BodyInstances to get phys actor refs?
```

<a id="sym-1307755"></a>

## TInitBodiesHelperBase::InitBodies

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 183 · prototype

```
UE_API void TInitBodiesHelperBase::InitBodies()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343865)

<a id="sym-1307756"></a>

## TInitBodiesHelperBase::UpdateSimulatingAndBlendWeight

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 186 · prototype

```
void TInitBodiesHelperBase::UpdateSimulatingAndBlendWeight()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343856)

<a id="sym-1307757"></a>

## FInitBodiesHelper::FInitBodiesHelper

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 195 · prototype

```
UE_API FInitBodiesHelper::FInitBodiesHelper(TArray<FBodyInstance *,InAllocatorType> & InBodies,TArray<FTransform,InAllocatorType> & InTransforms,class UBodySetup * InBodySetup,class UPrimitiveComponent * InPrimitiveComp,FPhysScene * InRBScene,const FInitBodySpawnParams & InSpawnParams,FPhysicsAggregateHandle InAggregate,IPhysicsBodyInstanceOwner * InBodyInstanceOwner=nullptr)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343853)

<a id="sym-1307758"></a>

## FInitBodiesHelper::FInitBodiesHelper

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 199 · function

```
FInitBodiesHelper::FInitBodiesHelper(TArray<FBodyInstance *,InAllocatorType> & InBodies,TArray<FTransform,InAllocatorType> & InTransforms,class UBodySetup * InBodySetup,class UPrimitiveComponent * InComponent,class UObject * InSourceObject,FPhysScene * InRBScene,const FInitBodySpawnParams & InSpawnParams,FPhysicsAggregateHandle InAggregate,IPhysicsBodyInstanceOwner * InBodyInstanceOwner=nullptr)
```

AST · строки 199–211

```
202 Инициализирует — : TInitBodiesHelperBase<InAllocatorType>(InBodies, InTransforms, InBodySetup, InComponent, InSourceObject, InRBScene, InSpawnParams, InAggregate, InBodyInstanceOwner)
205 Записывает в this->bStatic значение bCompileStatic || this->SpawnParams.bStaticPhysics
206 Записывает в this->SkelMeshComp значение bCompileStatic ? nullptr : Cast<USkeletalMeshComponent>(this->PrimitiveComp)
207 Если (this->SpawnParams.bPhysicsTypeDeterminesSimulation)
209   Вызывает this->UpdateSimulatingAndBlendWeight()
```

<a id="sym-1307759"></a>

## FInitBodiesHelperWithData::FInitBodiesHelperWithData

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 217 · function

```
FInitBodiesHelperWithData::FInitBodiesHelperWithData()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 217–217

```
217 Вызывает check(false)
```

<a id="sym-1307760"></a>

## FInitBodiesHelperWithData::FInitBodiesHelperWithData

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 218 · function

```
FInitBodiesHelperWithData::FInitBodiesHelperWithData(TArray<FBodyInstance * > && InBodies,TArray<FTransform> && InTransforms,class UBodySetup * InBodySetup,class UPrimitiveComponent * InPrimitiveComp,FPhysScene * InRBScene,const FInitBodySpawnParams & InSpawnParams,FPhysicsAggregateHandle InAggregate,IPhysicsBodyInstanceOwner * InBodyInstanceOwner=nullptr)
```

AST · строки 218–228

```
219 Инициализирует — : FInitBodiesHelperBase(OwnedBodies, OwnedTransforms, InBodySetup, InPrimitiveComp, InRBScene, InSpawnParams, InAggregate, InBodyInstanceOwner), OwnedBodies(MoveTemp(InBodies)), OwnedTransforms(MoveTemp(InTransforms))
222 Записывает в bStatic значение bCompileStatic || SpawnParams.bStaticPhysics
223 Записывает в SkelMeshComp значение bCompileStatic ? nullptr : Cast<USkeletalMeshComponent>(PrimitiveComp)
224 Если (SpawnParams.bPhysicsTypeDeterminesSimulation)
226   Вызывает this->UpdateSimulatingAndBlendWeight()
```

<a id="sym-1307761"></a>

## FInitBodiesHelperWithData::FInitBodiesHelperWithData

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 230 · function

```
FInitBodiesHelperWithData::FInitBodiesHelperWithData(const FInitBodiesHelperWithData & InHelper)
```

AST · строки 230–234

```
231 Инициализирует — : FInitBodiesHelperBase(OwnedBodies, OwnedTransforms, InHelper.BodySetup, InHelper.PrimitiveComp, InHelper.PhysScene, InHelper.SpawnParams, InHelper.Aggregate), OwnedBodies(InHelper.OwnedBodies), OwnedTransforms(InHelper.OwnedTransforms, InHelper.BodyInstanceOwner)
233 Вызывает ensure(false)
```

<a id="sym-1307762"></a>

## FInitBodiesHelperWithData::FInitBodiesHelperWithData

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 236 · function

```
FInitBodiesHelperWithData::FInitBodiesHelperWithData(FInitBodiesHelperWithData && InHelper)
```

AST · строки 236–246

```
237 Инициализирует — : FInitBodiesHelperBase(OwnedBodies, OwnedTransforms, InHelper.BodySetup, InHelper.PrimitiveComp, InHelper.PhysScene, InHelper.SpawnParams, InHelper.Aggregate), OwnedBodies(MoveTemp(InHelper.OwnedBodies)), OwnedTransforms(MoveTemp(InHelper.OwnedTransforms))
240 Записывает в bStatic значение bCompileStatic || SpawnParams.bStaticPhysics
241 Записывает в SkelMeshComp значение bCompileStatic ? nullptr : Cast<USkeletalMeshComponent>(PrimitiveComp)
242 Если (SpawnParams.bPhysicsTypeDeterminesSimulation)
244   Вызывает this->UpdateSimulatingAndBlendWeight()
```

<a id="sym-1307763"></a>

## FInitBodiesHelperWithData::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 248 · prototype

```
FInitBodiesHelperWithData & FInitBodiesHelperWithData::operator =(const FInitBodiesHelperWithData & InHelper)
```

Явное объявление · строки 248–248

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1307764"></a>

## FInitBodiesHelperWithData::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 249 · prototype

```
FInitBodiesHelperWithData & FInitBodiesHelperWithData::operator =(FInitBodiesHelperWithData && InHelper)
```

Явное объявление · строки 249–249

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1307765"></a>

## FCollisionResponse::FCollisionResponse

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 260 · prototype

```
GENERATED_USTRUCT_BODY () FCollisionResponse::FCollisionResponse()
```

Реализация для этой записи пока не установлена.

<a id="sym-1307766"></a>

## FCollisionResponse::FCollisionResponse

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 261 · prototype

```
FCollisionResponse::FCollisionResponse(ECollisionResponse DefaultResponse)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343793)

<a id="sym-1307767"></a>

## FCollisionResponse::SetResponse

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 264 · prototype

```
bool FCollisionResponse::SetResponse(ECollisionChannel Channel,ECollisionResponse NewResponse)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343794)

Комментарий исходника

```
Set the response of a particular channel in the structure.
```

<a id="sym-1307768"></a>

## FCollisionResponse::SetAllChannels

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 267 · prototype

```
bool FCollisionResponse::SetAllChannels(ECollisionResponse NewResponse)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343795)

Комментарий исходника

```
Set all channels to the specified response
```

<a id="sym-1307769"></a>

## FCollisionResponse::ReplaceChannels

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 270 · prototype

```
bool FCollisionResponse::ReplaceChannels(ECollisionResponse OldResponse,ECollisionResponse NewResponse)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343796)

Комментарий исходника

```
Replace the channels matching the old response with the new response
```

<a id="sym-1307770"></a>

## FCollisionResponse::GetResponse

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 273 · function

```
ECollisionResponse FCollisionResponse::GetResponse(ECollisionChannel Channel) const
```

Возвращает результат ResponseToChannels.GetResponse с аргументами Channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–273

```
273 Возвращает ResponseToChannels.GetResponse(Channel)
```

<a id="sym-1307771"></a>

## FCollisionResponse::GetResponseContainer

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 274 · function

```
const FCollisionResponseContainer & FCollisionResponse::GetResponseContainer() const
```

Границы Ctags · строки 274–274

```
274 Возвращает ResponseToChannels
```

<a id="sym-1307772"></a>

## FCollisionResponse::SetCollisionResponseContainer

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 277 · prototype

```
bool FCollisionResponse::SetCollisionResponseContainer(const FCollisionResponseContainer & InResponseToChannels)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343797)

Комментарий исходника

```
Set all channels from ChannelResponse Array *
```

<a id="sym-1307773"></a>

## FCollisionResponse::SetResponsesArray

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 278 · prototype

```
void FCollisionResponse::SetResponsesArray(const TArray<FResponseChannel> & InChannelResponses)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343798)

<a id="sym-1307774"></a>

## FCollisionResponse::UpdateResponseContainerFromArray

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 279 · prototype

```
void FCollisionResponse::UpdateResponseContainerFromArray()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343802)

<a id="sym-1307775"></a>

## FCollisionResponse::operator ==

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 281 · prototype

```
bool FCollisionResponse::operator ==(const FCollisionResponse & Other) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343803)

<a id="sym-1307776"></a>

## FCollisionResponse::operator !=

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 282 · function

```
bool FCollisionResponse::operator !=(const FCollisionResponse & Other) const
```

AST · строки 282–285

```
284 Возвращает !(*this == Other)
```

<a id="sym-1307777"></a>

## FCollisionResponse::RemoveReponseFromArray

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 295 · prototype

```
bool FCollisionResponse::RemoveReponseFromArray(ECollisionChannel Channel)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343799)

Комментарий исходника

```
Anything that updates array does not have to be done outside of editor
because we won't save outside of editor
During runtime, important data is ResponseToChannel
That is the data we care during runtime. But that data won't be saved.
```

<a id="sym-1307778"></a>

## FCollisionResponse::AddReponseToArray

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 296 · prototype

```
bool FCollisionResponse::AddReponseToArray(ECollisionChannel Channel,ECollisionResponse Response)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343800)

<a id="sym-1307779"></a>

## FCollisionResponse::UpdateArrayFromResponseContainer

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 297 · prototype

```
void FCollisionResponse::UpdateArrayFromResponseContainer()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343801)

<a id="sym-1307780"></a>

## FBodyInstanceAsyncPhysicsTickHandle::operator ->

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 341 · prototype

```
Chaos::FRigidBodyHandle_Internal * FBodyInstanceAsyncPhysicsTickHandle::operator ->()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344084)

<a id="sym-1307781"></a>

## FBodyInstanceAsyncPhysicsTickHandle::IsValid

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 343 · prototype

```
bool FBodyInstanceAsyncPhysicsTickHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344083)

<a id="sym-1307782"></a>

## FBodyInstanceAsyncPhysicsTickHandle::operator bool

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 344 · function

```
FBodyInstanceAsyncPhysicsTickHandle::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 344–344

```
344 Возвращает IsValid()
```

<a id="sym-1307783"></a>

## FBodyInstance::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 351 · prototype

```
FBodyInstance::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1307784"></a>

## FBodyInstance::GetSolverAsyncDeltaTime

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 558 · function

```
float FBodyInstance::GetSolverAsyncDeltaTime() const
```

AST · строки 558–558

```
558 Возвращает SolverAsyncDeltaTime
```

<a id="sym-1307785"></a>

## FBodyInstance::IsSolverAsyncDeltaTimeSet

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 559 · function

```
bool FBodyInstance::IsSolverAsyncDeltaTimeSet() const
```

AST · строки 559–559

```
559 Возвращает bOverrideSolverAsyncDeltaTime && SolverAsyncDeltaTime > 0.0
```

<a id="sym-1307786"></a>

## FBodyInstance::SetSolverAsyncDeltaTime

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 561 · prototype

```
void FBodyInstance::SetSolverAsyncDeltaTime(const float NewSolverAsyncDeltaTime)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344074)

<a id="sym-1307787"></a>

## FBodyInstance::UpdateSolverAsyncDeltaTime

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 564 · prototype

```
void FBodyInstance::UpdateSolverAsyncDeltaTime()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344075)

<a id="sym-1307788"></a>

## FBodyInstance::UpdateInterpolateWhenSubStepping

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 608 · prototype

```
void FBodyInstance::UpdateInterpolateWhenSubStepping()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344076)

Комментарий исходника

```
Update the substepping interpolation flag
```

<a id="sym-1307789"></a>

## FBodyInstance::ShouldInterpolateWhenSubStepping

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 613 · function

```
bool FBodyInstance::ShouldInterpolateWhenSubStepping() const
```

AST · строки 613–613

```
613 Возвращает bInterpolateWhenSubStepping
```

<a id="sym-1307790"></a>

## FBodyInstance::GetMassOverride

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 616 · function

```
float FBodyInstance::GetMassOverride() const
```

AST · строки 616–616

```
616 Возвращает MassInKgOverride
```

<a id="sym-1307791"></a>

## FBodyInstance::IsUsingMACD

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 618 · function

```
bool FBodyInstance::IsUsingMACD() const
```

AST · строки 618–618

```
618 Возвращает bUseMACD
```

<a id="sym-1307792"></a>

## FBodyInstance::IsPartialIslandSleepAllowed

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 620 · function

```
bool FBodyInstance::IsPartialIslandSleepAllowed() const
```

AST · строки 620–620

```
620 Возвращает bAllowPartialIslandSleep
```

<a id="sym-1307793"></a>

## FBodyInstance::SetMassOverride

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 623 · prototype

```
void FBodyInstance::SetMassOverride(float MassInKG,bool bNewOverrideMass=true)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343885)

Комментарий исходника

```
Sets the mass override
```

<a id="sym-1307794"></a>

## FBodyInstance::GetRigidBodyState

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 625 · prototype

```
bool FBodyInstance::GetRigidBodyState(FRigidBodyState & OutState)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343886)

<a id="sym-1307795"></a>

## FBodyInstance::UseExternalCollisionProfile

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 657 · prototype

```
void FBodyInstance::UseExternalCollisionProfile(UBodySetup * InExternalCollisionProfileBodySetup)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343835)

Комментарий исходника

```
Use the collision profile found in the given BodySetup's default BodyInstance
```

<a id="sym-1307796"></a>

## FBodyInstance::ClearExternalCollisionProfile

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 659 · prototype

```
void FBodyInstance::ClearExternalCollisionProfile()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343836)

<a id="sym-1307797"></a>

## FBodyInstance::SetDOFLock

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 662 · prototype

```
void FBodyInstance::SetDOFLock(EDOFMode::Type NewDOFMode)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343837)

Комментарий исходника

```
Locks physical movement along axis.
```

<a id="sym-1307798"></a>

## FBodyInstance::GetLockedAxis

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 664 · prototype

```
FVector FBodyInstance::GetLockedAxis() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343834)

<a id="sym-1307799"></a>

## FBodyInstance::CreateDOFLock

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 665 · prototype

```
void FBodyInstance::CreateDOFLock()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343838)

<a id="sym-1307800"></a>

## FBodyInstance::ResolveDOFMode

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 667 · prototype

```
EDOFMode::Type FBodyInstance::ResolveDOFMode(EDOFMode::Type DOFMode)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343833)

<a id="sym-1307801"></a>

## FBodyInstance::GetBodySetup

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 709 · prototype

```
UBodySetup * FBodyInstance::GetBodySetup() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343859)

<a id="sym-1307802"></a>

## FBodyInstance::GetPhysicsActor

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 711 · prototype

```
FPhysicsActorHandle FBodyInstance::GetPhysicsActor() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343941)

<a id="sym-1307803"></a>

## FBodyInstance::GetPhysicsActorWeldRoot

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 712 · prototype

```
FPhysicsActorHandle FBodyInstance::GetPhysicsActorWeldRoot() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343942)

<a id="sym-1307804"></a>

## FBodyInstance::SetPhysicsActor

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 713 · prototype

```
void FBodyInstance::SetPhysicsActor(FPhysicsActorHandle InHandle)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343943)

<a id="sym-1307805"></a>

## FBodyInstance::ReleasePhysicsActor

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 714 · prototype

```
void FBodyInstance::ReleasePhysicsActor()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343944)

<a id="sym-1307806"></a>

## FBodyInstance::GetPhysicsActorHandle

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 717 · prototype

```
FPhysicsActorHandle & FBodyInstance::GetPhysicsActorHandle()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343938)

Комментарий исходника

```
TODO_CHAOSAPI: Deprecate ActorHandle Ref API
```

<a id="sym-1307807"></a>

## FBodyInstance::GetPhysicsActorHandle

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 718 · prototype

```
const FPhysicsActorHandle & FBodyInstance::GetPhysicsActorHandle() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343939)

<a id="sym-1307808"></a>

## FBodyInstance::GetActorReferenceWithWelding

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 719 · prototype

```
const FPhysicsActorHandle & FBodyInstance::GetActorReferenceWithWelding() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343940)

<a id="sym-1307809"></a>

## FBodyInstance::SetPhysicsActorHandle

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 720 · function

```
void FBodyInstance::SetPhysicsActorHandle(FPhysicsActorHandle InHandle)
```

Передаёт управление SetPhysicsActor с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 720–720

```
720 Вызывает SetPhysicsActor(InHandle)
```

<a id="sym-1307810"></a>

## FBodyInstance::GetBodyInstanceAsyncPhysicsTickHandle

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 727 · function

```
FBodyInstanceAsyncPhysicsTickHandle FBodyInstance::GetBodyInstanceAsyncPhysicsTickHandle() const
```

AST · строки 727–727

```
727 Возвращает FBodyInstanceAsyncPhysicsTickHandle{ ActorHandle }
```

<a id="sym-1307811"></a>

## FBodyInstance::GetWorld

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 739 · prototype

```
UWorld * FBodyInstance::GetWorld() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343847)

<a id="sym-1307812"></a>

## FBodyInstance::FBodyInstance

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 745 · prototype

```
FBodyInstance::FBodyInstance()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343805)

Комментарий исходника

```
Constructor *
```

<a id="sym-1307813"></a>

## FBodyInstance::~FBodyInstance

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 746 · prototype

```
FBodyInstance::~FBodyInstance()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343806)

<a id="sym-1307814"></a>

## FBodyInstance::LoadProfileData

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 755 · prototype

```
void FBodyInstance::LoadProfileData(bool bVerifyProfile)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344061)

Комментарий исходника

```
Update profile data if required

@param : bVerifyProfile - if true, it makes sure it has correct set up with current profile, if false, it overwrites from profile data
							(for backward compatibility)
```

<a id="sym-1307815"></a>

## FBodyInstance::InitBody

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 757 · function

```
void FBodyInstance::InitBody(UBodySetup * Setup,const FTransform & Transform,UPrimitiveComponent * PrimComp,FPhysScene * InRBScene)
```

AST · строки 757–760

```
759 Вызывает InitBody(Setup, Transform, PrimComp, InRBScene, FInitBodySpawnParams(PrimComp))
```

<a id="sym-1307816"></a>

## FBodyInstance::InitBody

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 771 · prototype

```
void FBodyInstance::InitBody(UBodySetup * Setup,const FTransform & Transform,UPrimitiveComponent * PrimComp,FPhysScene * InRBScene,const FInitBodySpawnParams & SpawnParams,IPhysicsBodyInstanceOwner * BodyInstanceOwner=nullptr)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343869)

Комментарий исходника

```
Initialise a single rigid body (this FBodyInstance) for the given body setup
@param Setup The setup to use to create the body
@param Transform Transform of the body
@param PrimComp The owning component
@param InRBScene The physics scene to place the body into
@param SpawnParams The parameters for determining certain spawn behavior
@param BodyInstanceOwner The owning object of the body instance (optional and only used if PrimComp is not set)
```

<a id="sym-1307817"></a>

## FBodyInstance::InitBody

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 784 · prototype

```
void FBodyInstance::InitBody(UBodySetup * Setup,const FTransform & Transform,UPrimitiveComponent * PrimComp,UObject * SourceObject,FPhysScene * InRBScene,const FInitBodySpawnParams & SpawnParams,IPhysicsBodyInstanceOwner * BodyInstanceOwner=nullptr)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343870)

Комментарий исходника

```
Initialise a single rigid body (this FBodyInstance) for the given body setup
 @param Setup The setup to use to create the body
 @param Transform Transform of the body
 @param PrimComp The owning component
 @param SourceObject The source object. If null and PrimComp is not null, it will be set
  to the owning actor.
 @param InRBScene The physics scene to place the body into
 @param SpawnParams The parameters for determining certain spawn behavior
@param BodyInstanceOwner The owning object of the body instance (optional and only used if PrimComp is not set)
```

<a id="sym-1307818"></a>

## FBodyInstance::ValidateTransform

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 794 · prototype

```
bool FBodyInstance::ValidateTransform(const FTransform & Transform,const FString & DebugName,const UBodySetup * Setup)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344067)

Комментарий исходника

```
Validate a body transform, outputting debug info
@param Transform Transform to debug
@param DebugName Name of the instance for logging
@param Setup Body setup for this instance
```

<a id="sym-1307819"></a>

## FBodyInstance::InitStaticBodies

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 803 · prototype

```
void FBodyInstance::InitStaticBodies(const TArray<FBodyInstance * > & Bodies,const TArray<FTransform> & Transforms,UBodySetup * BodySetup,class UPrimitiveComponent * PrimitiveComp,FPhysScene * InRBScene)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344071)

Комментарий исходника

```
Standalone path to batch initialize large amounts of static bodies, which will be deferred till the next scene update for fast scene addition.
@param Bodies
@param Transforms
@param BodySetup
@param PrimitiveComp
@param InRBScene
```

<a id="sym-1307820"></a>

## FBodyInstance::InitStaticBodies

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 815 · prototype

```
void FBodyInstance::InitStaticBodies(TArray<FBodyInstance * > && Bodies,TArray<FTransform> && Transforms,UBodySetup * BodySetup,class UPrimitiveComponent * PrimitiveComp,FPhysScene * InRBScene,IPhysicsBodyInstanceOwner * BodyInstanceOwner=nullptr)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344072)

Комментарий исходника

```
Standalone path to batch initialize large amounts of static bodies.
Note that this function will steal Bodies and Transforms arrays.
@param Bodies The list of BodyInstances to initialize.
@param Transforms The list of BodyInstance transform
@param BodySetup The BodySetup to use
@param PrimitiveComp The associated primitive component
@param InRBScene The associated physics scene
@param BodyInstanceOwner The associated owning object of the body instance (optional and only used if PrimitiveComp is not set)
```

<a id="sym-1307821"></a>

## FBodyInstance::GetPhysicsScene

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 818 · prototype

```
FPhysScene * FBodyInstance::GetPhysicsScene()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343937)

Комментарий исходника

```
Get the scene that owns this body.
```

<a id="sym-1307822"></a>

## FBodyInstance::GetPhysicsScene

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 819 · prototype

```
const FPhysScene * FBodyInstance::GetPhysicsScene() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343936)

<a id="sym-1307823"></a>

## FBodyInstance::InitDynamicProperties_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 824 · prototype

```
void FBodyInstance::InitDynamicProperties_AssumesLocked()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344068)

Комментарий исходника

```
Initialise dynamic properties for this instance when using physics - this must be done after scene addition.
 Note: This function is not thread safe. Make sure to obtain the appropriate physics scene locks before calling this function
```

<a id="sym-1307824"></a>

## FBodyInstance::BuildBodyFilterData

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 827 · prototype

```
void FBodyInstance::BuildBodyFilterData(FBodyCollisionFilterData & OutFilterData,const int32 ShapeIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344069)

Комментарий исходника

```
Build the sim and query filter data (for simple and complex shapes) based on the settings of this BodyInstance (and its associated BodySetup)
```

<a id="sym-1307825"></a>

## FBodyInstance::BuildBodyCollisionFlags

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 830 · prototype

```
void FBodyInstance::BuildBodyCollisionFlags(FBodyCollisionFlags & OutFlags,ECollisionEnabled::Type UseCollisionEnabled,bool bUseComplexAsSimple)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344073)

Комментарий исходника

```
Build the flags to control which types of collision (sim and query) shapes owned by this BodyInstance should have.
```

<a id="sym-1307826"></a>

## FBodyInstance::GetAllShapes_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 836 · prototype

```
int32 FBodyInstance::GetAllShapes_AssumesLocked(TArray<FPhysicsShapeHandle> & OutShapes) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343811)

Комментарий исходника

```
Utility to get all the shapes from a FBodyInstance 
NOTE: This function is not thread safe. You must hold the physics scene lock while calling it and reading/writing from the shapes
```

<a id="sym-1307827"></a>

## FBodyInstance::TermBody

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 845 · prototype

```
void FBodyInstance::TermBody(bool bNeverDeferRelease=false)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343876)

Комментарий исходника

```
Terminates the body, releasing resources.
Can be called from a worker thread IF:
- UnRegisterForCollisionEvents was already called on the game thread (or bNotifyRigidBodyCollision is false)
- The caller has exclusive ownership of this FBodyInstance (e.g., ISM bodies moved to async payload)
@param bNeverDeferRelease In some cases orphaned actors can have their internal release deferred. If this isn't desired this flag will override that behavior
```

<a id="sym-1307828"></a>

## FBodyInstance::FAsyncTermBodyPayload::FAsyncTermBodyPayload

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 850 · prototype

```
UE_API FBodyInstance::FAsyncTermBodyPayload::FAsyncTermBodyPayload()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343804)

<a id="sym-1307829"></a>

## FBodyInstance::FAsyncTermBodyPayload::GetPhysicsActor

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 851 · function

```
FPhysicsActorHandle FBodyInstance::FAsyncTermBodyPayload::GetPhysicsActor() const
```

AST · строки 851–851

```
851 Возвращает ActorHandle
```

<a id="sym-1307830"></a>

## FBodyInstance::StartAsyncTermBody_GameThread

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 863 · prototype

```
FAsyncTermBodyPayload FBodyInstance::StartAsyncTermBody_GameThread()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343874)

Комментарий исходника

```
Prepares the body to release its resources outside of the game thread. 
@return the payload used by AsyncTermBody to release the resources.
```

<a id="sym-1307831"></a>

## FBodyInstance::AsyncTermBody

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 868 · prototype

```
void FBodyInstance::AsyncTermBody(FAsyncTermBodyPayload & Payload)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343875)

Комментарий исходника

```
Releases body resources provided by Payload which was returned by StartAsyncTermBody_GameThread (can be called outside of game thread).
@param Payload body resources to release.
```

<a id="sym-1307832"></a>

## FBodyInstance::Weld

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 873 · prototype

```
bool FBodyInstance::Weld(FBodyInstance * Body,const FTransform & RelativeTM)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343877)

Комментарий исходника

```
Takes two body instances and welds them together to create a single simulated rigid body. Returns true if success.
```

<a id="sym-1307833"></a>

## FBodyInstance::UnWeld

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 877 · prototype

```
void FBodyInstance::UnWeld(FBodyInstance * Body)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343879)

Комментарий исходника

```
Takes a welded body and unwelds it. This function does not create the new body, it only removes the old one
```

<a id="sym-1307834"></a>

## FBodyInstance::ApplyWeldOnChildren

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 880 · prototype

```
void FBodyInstance::ApplyWeldOnChildren()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343894)

Комментарий исходника

```
Finds all children that are technically welded to us (for example kinematics are welded but not as far as physx is concerned) and apply the actual physics engine weld on them
```

<a id="sym-1307835"></a>

## FBodyInstance::PostShapeChange

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 884 · prototype

```
void FBodyInstance::PostShapeChange()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343881)

Комментарий исходника

```
After adding/removing shapes call this function to update mass distribution etc...
```

<a id="sym-1307836"></a>

## FBodyInstance::UpdateBodyScale

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 892 · prototype

```
bool FBodyInstance::UpdateBodyScale(const FVector & InScale3D,bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343887)

Комментарий исходника

```
Update Body Scale
@param	InScale3D		New Scale3D. If that's different from previous Scale3D, it will update Body scale.
@param	bForceUpdate	Will refresh shape dimensions from BodySetup, even if scale has not changed.
@return true if succeed
```

<a id="sym-1307837"></a>

## FBodyInstance::UpdateTriMeshVertices

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 895 · prototype

```
void FBodyInstance::UpdateTriMeshVertices(const TArray<FVector> & NewPositions)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343812)

Комментарий исходника

```
Dynamically update the vertices of per-poly collision for this body.
```

<a id="sym-1307838"></a>

## FBodyInstance::GetCOMPosition

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 898 · function

```
FVector FBodyInstance::GetCOMPosition() const
```

AST · строки 898–901

```
900 Возвращает GetMassSpaceToWorldSpace().GetLocation()
```

<a id="sym-1307839"></a>

## FBodyInstance::GetMassSpaceToWorldSpace

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 904 · prototype

```
FTransform FBodyInstance::GetMassSpaceToWorldSpace() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343917)

Комментарий исходника

```
Returns the mass coordinate system to world space transform (position is world center of mass, rotation is world inertia orientation)
```

<a id="sym-1307840"></a>

## FBodyInstance::GetMassSpaceLocal

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 907 · prototype

```
FTransform FBodyInstance::GetMassSpaceLocal() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343919)

Комментарий исходника

```
Returns the mass coordinate system to local space transform (position is local center of mass, rotation should be identity)
```

<a id="sym-1307841"></a>

## FBodyInstance::SetMassSpaceLocal

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 910 · prototype

```
void FBodyInstance::SetMassSpaceLocal(const FTransform & NewMassSpaceLocalTM)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343921)

Комментарий исходника

```
TODO: this only works at runtime when the physics state has been created. Any changes that result in recomputing mass properties will not properly remember this
```

<a id="sym-1307842"></a>

## FBodyInstance::DrawCOMPosition

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 913 · prototype

```
void FBodyInstance::DrawCOMPosition(class FPrimitiveDrawInterface * PDI,float COMRenderSize,const FColor & COMRenderColor)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343933)

Комментарий исходника

```
Draws the center of mass as a wire star
```

<a id="sym-1307843"></a>

## FBodyInstance::CopyBodyInstancePropertiesFrom

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 916 · prototype

```
void FBodyInstance::CopyBodyInstancePropertiesFrom(const FBodyInstance * FromInst)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343934)

Комментарий исходника

```
Utility for copying properties from one BodyInstance to another.
```

<a id="sym-1307844"></a>

## FBodyInstance::CopyRuntimeBodyInstancePropertiesFrom

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 919 · prototype

```
void FBodyInstance::CopyRuntimeBodyInstancePropertiesFrom(const FBodyInstance * FromInst)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343935)

Комментарий исходника

```
Utility for copying only the runtime instanced properties from one BodyInstance to another.
```

<a id="sym-1307845"></a>

## FBodyInstance::GetSimplePhysicalMaterial

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 922 · prototype

```
UPhysicalMaterial * FBodyInstance::GetSimplePhysicalMaterial() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343949)

Комментарий исходника

```
Find the correct PhysicalMaterial for simple geometry on this body
```

<a id="sym-1307846"></a>

## FBodyInstance::GetSimplePhysicalMaterial

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 925 · prototype

```
UPhysicalMaterial * FBodyInstance::GetSimplePhysicalMaterial(const FBodyInstance * BodyInstance,TWeakObjectPtr<UPrimitiveComponent> Owner,TWeakObjectPtr<UBodySetup> BodySetupPtr,IPhysicsBodyInstanceOwner * BodyInstanceOwner=nullptr)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343951)

Комментарий исходника

```
Find the correct PhysicalMaterial for simple geometry on a given body and owner. This is really for internal use during serialization
```

<a id="sym-1307847"></a>

## FBodyInstance::GetComplexPhysicalMaterials

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 928 · prototype

```
TArray<UPhysicalMaterial * > FBodyInstance::GetComplexPhysicalMaterials() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343952)

Комментарий исходника

```
Get the complex PhysicalMaterials array for this body
```

<a id="sym-1307848"></a>

## FBodyInstance::GetComplexPhysicalMaterials

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 931 · prototype

```
TArray<UPhysicalMaterial * > FBodyInstance::GetComplexPhysicalMaterials(TArray<FPhysicalMaterialMaskParams> & OutPhysMaterialMasks) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343953)

Комментарий исходника

```
Get the complex PhysicalMaterials and PhysicalMaterialMasks array for this body
```

<a id="sym-1307849"></a>

## FBodyInstance::GetComplexPhysicalMaterials

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 934 · prototype

```
void FBodyInstance::GetComplexPhysicalMaterials(TArray<UPhysicalMaterial * > & OutPhysMaterials) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343954)

Комментарий исходника

```
Get the complex PhysicalMaterials for this body
```

<a id="sym-1307850"></a>

## FBodyInstance::GetComplexPhysicalMaterials

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 937 · prototype

```
void FBodyInstance::GetComplexPhysicalMaterials(TArray<UPhysicalMaterial * > & OutPhysMaterials,TArray<FPhysicalMaterialMaskParams> & OutPhysMaterialMasks) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343955)

Комментарий исходника

```
Get the complex PhysicalMaterials and PhysicalMaterialMasks for this body
```

<a id="sym-1307851"></a>

## FBodyInstance::GetComplexPhysicalMaterials

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 940 · prototype

```
void FBodyInstance::GetComplexPhysicalMaterials(const FBodyInstance * BodyInstance,TWeakObjectPtr<UPrimitiveComponent> Owner,TArray<UPhysicalMaterial * > & OutPhysMaterials,TArray<FPhysicalMaterialMaskParams> * OutPhysMaterialMasks=nullptr,IPhysicsBodyInstanceOwner * InBodyInstanceOwner=nullptr)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343956)

Комментарий исходника

```
Find the correct PhysicalMaterial and PhysicalMaterialMasks for complex geometry on a given body and owner. This is really for internal use during serialization
```

<a id="sym-1307852"></a>

## FBodyInstance::GetWalkableSlopeOverride

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 943 · prototype

```
const struct FWalkableSlopeOverride & FBodyInstance::GetWalkableSlopeOverride() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343945)

Комментарий исходника

```
Returns the slope override struct for this instance. If we don't have our own custom setting, it will return the setting from the body setup.
```

<a id="sym-1307853"></a>

## FBodyInstance::SetWalkableSlopeOverride

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 946 · prototype

```
void FBodyInstance::SetWalkableSlopeOverride(const FWalkableSlopeOverride & NewOverride,bool bNewOverideSetting=true)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343946)

Комментарий исходника

```
Sets a custom slope override struct for this instance. Implicitly sets bOverrideWalkableSlopeOnInstance to true.
```

<a id="sym-1307854"></a>

## FBodyInstance::GetOverrideWalkableSlopeOnInstance

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 949 · prototype

```
bool FBodyInstance::GetOverrideWalkableSlopeOnInstance() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343947)

Комментарий исходника

```
Gets bOverrideWalkableSlopeOnInstance
```

<a id="sym-1307855"></a>

## FBodyInstance::IsDynamic

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 952 · prototype

```
bool FBodyInstance::IsDynamic() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343893)

Комментарий исходника

```
Returns true if the body is not static
```

<a id="sym-1307856"></a>

## FBodyInstance::IsNonKinematic

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 955 · prototype

```
bool FBodyInstance::IsNonKinematic() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343892)

Комментарий исходника

```
Returns true if the body is non kinematic
```

<a id="sym-1307857"></a>

## FBodyInstance::GetBodyMass

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 958 · prototype

```
float FBodyInstance::GetBodyMass() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343923)

Комментарий исходника

```
Returns the body's mass
```

<a id="sym-1307858"></a>

## FBodyInstance::GetBodyBounds

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 960 · prototype

```
FBox FBodyInstance::GetBodyBounds() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343929)

Комментарий исходника

```
Return bounds of physics representation in world space
```

<a id="sym-1307859"></a>

## FBodyInstance::GetBodyBoundsLocal

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 962 · prototype

```
FBox FBodyInstance::GetBodyBoundsLocal() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343931)

Комментарий исходника

```
Return bounds of physics representation in world space
```

<a id="sym-1307860"></a>

## FBodyInstance::GetBodyInertiaTensor

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 964 · prototype

```
FVector FBodyInstance::GetBodyInertiaTensor() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343925)

Комментарий исходника

```
Return the body's inertia tensor. This is returned in local mass space
```

<a id="sym-1307861"></a>

## FBodyInstance::IsInertiaConditioningEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 967 · function

```
bool FBodyInstance::IsInertiaConditioningEnabled() const
```

AST · строки 967–967

```
967 Возвращает bInertiaConditioning
```

<a id="sym-1307862"></a>

## FBodyInstance::SetInertiaConditioningEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 970 · prototype

```
void FBodyInstance::SetInertiaConditioningEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343927)

Комментарий исходника

```
Enable or disable inertia conditionin.  @see bInertiaConditioning
```

<a id="sym-1307863"></a>

## FBodyInstance::ApplyAsyncPhysicsCommand

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 973 · prototype

```
void FBodyInstance::ApplyAsyncPhysicsCommand(FAsyncPhysicsTimestamp TimeStamp,const bool bIsInternal,APlayerController * PlayerController,const TFunction<void ()> & Command)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343988)

Комментарий исходника

```
Apply async physics command onto the body instance
```

<a id="sym-1307864"></a>

## FBodyInstance::SetInstanceSimulatePhysics

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 985 · prototype

```
void FBodyInstance::SetInstanceSimulatePhysics(bool bSimulate,bool bMaintainPhysicsBlending=false,bool bPreserveExistingAttachment=false)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343895)

Комментарий исходника

```
Set this body to either simulate or to be fixed/kinematic. 

@param bMaintainPhysicsBlending If true then the physics blend weight will not be adjusted. If false then 
       it will get set to 0 or 1 depending on bSimulate.
@param bPreserveExistingAttachments If true then any existing attachment between the owning component and 
       its parent will be preserved, even when switching to simulate (most likely useful for skeletal meshes
       that are parented to a moveable component). If false then the owning component will be detached 
       from its parent if this is the root body and it is being set to simulate.
```

<a id="sym-1307865"></a>

## FBodyInstance::UpdateInstanceSimulatePhysics

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 987 · prototype

```
void FBodyInstance::UpdateInstanceSimulatePhysics()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343890)

Комментарий исходника

```
Makes sure the current kinematic state matches the simulate flag
```

<a id="sym-1307866"></a>

## FBodyInstance::IsInstanceSimulatingPhysics

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 989 · prototype

```
bool FBodyInstance::IsInstanceSimulatingPhysics() const
```

[Разбор связанной реализации](symbols-1309.md#sym-1308003)

Комментарий исходника

```
Returns true if this body is simulating, false if it is fixed (kinematic)
```

<a id="sym-1307867"></a>

## FBodyInstance::IsInstanceAwake

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 991 · prototype

```
bool FBodyInstance::IsInstanceAwake() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343968)

Комментарий исходника

```
Returns whether this body is awake
```

<a id="sym-1307868"></a>

## FBodyInstance::WakeInstance

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 993 · prototype

```
void FBodyInstance::WakeInstance()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343970)

Комментарий исходника

```
Wake this body
```

<a id="sym-1307869"></a>

## FBodyInstance::PutInstanceToSleep

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 995 · prototype

```
void FBodyInstance::PutInstanceToSleep()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343972)

Комментарий исходника

```
Force this body to sleep
```

<a id="sym-1307870"></a>

## FBodyInstance::GetSleepThresholdMultiplier

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 997 · prototype

```
float FBodyInstance::GetSleepThresholdMultiplier() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343974)

Комментарий исходника

```
Gets the multiplier to the threshold where the body will go to sleep automatically.
```

<a id="sym-1307871"></a>

## FBodyInstance::AddCustomPhysics

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 999 · prototype

```
void FBodyInstance::AddCustomPhysics(FCalculateCustomPhysics & CalculateCustomPhysics)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343986)

Комментарий исходника

```
Add custom forces and torques on the body. The callback will be called more than once, if substepping enabled, for every substep.
```

<a id="sym-1307872"></a>

## FBodyInstance::AddForce

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1001 · prototype

```
void FBodyInstance::AddForce(const FVector & Force,bool bAllowSubstepping=true,bool bAccelChange=false,const FAsyncPhysicsTimestamp TimeStamp=FAsyncPhysicsTimestamp (),APlayerController * PlayerController=nullptr)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343991)

Комментарий исходника

```
Add a force to this body
```

<a id="sym-1307873"></a>

## FBodyInstance::AddForceAtPosition

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1003 · prototype

```
void FBodyInstance::AddForceAtPosition(const FVector & Force,const FVector & Position,bool bAllowSubstepping=true,bool bIsLocalForce=false,const FAsyncPhysicsTimestamp TimeStamp=FAsyncPhysicsTimestamp (),APlayerController * PlayerController=nullptr)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343993)

Комментарий исходника

```
Add a force at a particular position (world space when bIsLocalForce = false, body space otherwise)
```

<a id="sym-1307874"></a>

## FBodyInstance::ClearForces

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1005 · prototype

```
void FBodyInstance::ClearForces(bool bAllowSubstepping=true)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343995)

Комментарий исходника

```
Clear accumulated forces on this body
```

<a id="sym-1307875"></a>

## FBodyInstance::SetOneWayInteraction

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1008 · prototype

```
void FBodyInstance::SetOneWayInteraction(bool InOneWayInteraction=true)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343997)

Комментарий исходника

```
If set to true, this body will treat bodies that do not have the flag set as having infinite mass
```

<a id="sym-1307876"></a>

## FBodyInstance::AddTorqueInRadians

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1011 · prototype

```
void FBodyInstance::AddTorqueInRadians(const FVector & Torque,bool bAllowSubstepping=true,bool bAccelChange=false,const FAsyncPhysicsTimestamp TimeStamp=FAsyncPhysicsTimestamp (),APlayerController * PlayerController=nullptr)
```

[Разбор связанной реализации](symbols-1344.md#sym-1344000)

Комментарий исходника

```
Add a torque to this body
```

<a id="sym-1307877"></a>

## FBodyInstance::ClearTorques

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1013 · prototype

```
void FBodyInstance::ClearTorques(bool bAllowSubstepping=true)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344002)

Комментарий исходника

```
Clear accumulated torques on this body
```

<a id="sym-1307878"></a>

## FBodyInstance::AddAngularImpulseInRadians

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1016 · prototype

```
void FBodyInstance::AddAngularImpulseInRadians(const FVector & Impulse,bool bVelChange,const FAsyncPhysicsTimestamp TimeStamp=FAsyncPhysicsTimestamp (),APlayerController * PlayerController=nullptr)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344004)

Комментарий исходника

```
Add a rotational impulse to this body
```

<a id="sym-1307879"></a>

## FBodyInstance::AddImpulse

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1019 · prototype

```
void FBodyInstance::AddImpulse(const FVector & Impulse,bool bVelChange,const FAsyncPhysicsTimestamp TimeStamp=FAsyncPhysicsTimestamp (),APlayerController * PlayerController=nullptr)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344006)

Комментарий исходника

```
Add an impulse to this body
```

<a id="sym-1307880"></a>

## FBodyInstance::AddImpulseAtPosition

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1022 · prototype

```
void FBodyInstance::AddImpulseAtPosition(const FVector & Impulse,const FVector & Position,const FAsyncPhysicsTimestamp TimeStamp=FAsyncPhysicsTimestamp (),APlayerController * PlayerController=nullptr)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344008)

Комментарий исходника

```
Add an impulse to this body and a particular world position
```

<a id="sym-1307881"></a>

## FBodyInstance::AddVelocityChangeImpulseAtLocation

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1025 · prototype

```
void FBodyInstance::AddVelocityChangeImpulseAtLocation(const FVector & Impulse,const FVector & Position,const FAsyncPhysicsTimestamp TimeStamp=FAsyncPhysicsTimestamp (),APlayerController * PlayerController=nullptr)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344010)

Комментарий исходника

```
Add a velocity change impulse to this body and a particular world position
```

<a id="sym-1307882"></a>

## FBodyInstance::SetLinearVelocity

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1028 · prototype

```
void FBodyInstance::SetLinearVelocity(const FVector & NewVel,bool bAddToCurrent,bool bAutoWake=true)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343975)

Комментарий исходника

```
Set the linear velocity of this body
```

<a id="sym-1307883"></a>

## FBodyInstance::SetAngularVelocityInRadians

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1031 · prototype

```
void FBodyInstance::SetAngularVelocityInRadians(const FVector & NewAngVel,bool bAddToCurrent,bool bAutoWake=true)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343977)

Комментарий исходника

```
Set the angular velocity of this body
```

<a id="sym-1307884"></a>

## FBodyInstance::SetMaxAngularVelocityInRadians

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1034 · prototype

```
void FBodyInstance::SetMaxAngularVelocityInRadians(float NewMaxAngVel,bool bAddToCurrent,bool bUpdateOverrideMaxAngularVelocity=true)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343980)

Комментарий исходника

```
Set the maximum angular velocity of this body
```

<a id="sym-1307885"></a>

## FBodyInstance::GetMaxAngularVelocityInRadians

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1037 · prototype

```
float FBodyInstance::GetMaxAngularVelocityInRadians() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343979)

Комментарий исходника

```
Get the maximum angular velocity of this body
```

<a id="sym-1307886"></a>

## FBodyInstance::GetOverrideMaxDepenetrationVelocity

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1040 · function

```
bool FBodyInstance::GetOverrideMaxDepenetrationVelocity() const
```

AST · строки 1040–1040

```
1040 Возвращает bOverrideMaxDepenetrationVelocity
```

<a id="sym-1307887"></a>

## FBodyInstance::SetOverrideMaxDepenetrationVelocity

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1043 · prototype

```
void FBodyInstance::SetOverrideMaxDepenetrationVelocity(bool bInEnabled)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343982)

Комментарий исходника

```
Enable/Disable override of MaxDepenetrationVelocity
```

<a id="sym-1307888"></a>

## FBodyInstance::SetMaxDepenetrationVelocity

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1051 · prototype

```
void FBodyInstance::SetMaxDepenetrationVelocity(float MaxVelocity)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343983)

Комментарий исходника

```
Set the maximum velocity used to depenetrate this object from others when spawned with initial overlaps or teleports (does not affect overlaps as a result of normal movement).
A value of zero will allow objects that are spawned overlapping to go to sleep as they are rather than pop out of each other.
Note: implicitly calls SetOverrideMaxDepenetrationVelocity(true)
Note: MaxDepenetration overrides the CollisionInitialOverlapDepenetrationVelocity project setting (and not the MaxDepenetrationVelocity solver setting that will be deprecated)
```

<a id="sym-1307889"></a>

## FBodyInstance::GetMaxDepenetrationVelocity

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1054 · function

```
float FBodyInstance::GetMaxDepenetrationVelocity() const
```

AST · строки 1054–1054

```
1054 Возвращает MaxDepenetrationVelocity
```

<a id="sym-1307890"></a>

## FBodyInstance::SetInstanceNotifyRBCollision

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1057 · prototype

```
void FBodyInstance::SetInstanceNotifyRBCollision(bool bNewNotifyCollision)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344012)

Комментарий исходника

```
Set whether we should get a notification about physics collisions
```

<a id="sym-1307891"></a>

## FBodyInstance::SetEnableGravity

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1059 · prototype

```
void FBodyInstance::SetEnableGravity(bool bGravityEnabled)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344013)

Комментарий исходника

```
Enables/disables whether this body is affected by gravity.
```

<a id="sym-1307892"></a>

## FBodyInstance::SetGravityGroupIndex

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1061 · prototype

```
void FBodyInstance::SetGravityGroupIndex(int32 NewGravityGroupIndex)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344015)

Комментарий исходника

```
Sets the gravity group index, which determines acceleration when gravity is enabled.
```

<a id="sym-1307893"></a>

## FBodyInstance::SetUpdateKinematicFromSimulation

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1063 · prototype

```
void FBodyInstance::SetUpdateKinematicFromSimulation(bool bUpdateKinematicFromSimulation)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344017)

Комментарий исходника

```
Enables/disables whether this body, when kinematic, is updated from the simulation rather than when setting the kinematic target.
```

<a id="sym-1307894"></a>

## FBodyInstance::SetGyroscopicTorqueEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1065 · prototype

```
void FBodyInstance::SetGyroscopicTorqueEnabled(bool bInGyroscopicTorqueEnabled)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344019)

Комментарий исходника

```
Enabled/disables whether this body is affected by gyroscopic torque, mainly useful for long/thin objects that spin
```

<a id="sym-1307895"></a>

## FBodyInstance::SetContactModification

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1067 · prototype

```
void FBodyInstance::SetContactModification(bool bNewContactModification)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344021)

Комментарий исходника

```
Enables/disables contact modification
```

<a id="sym-1307896"></a>

## FBodyInstance::SetSmoothEdgeCollisionsEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1069 · prototype

```
void FBodyInstance::SetSmoothEdgeCollisionsEnabled(bool bNewSmoothEdgeCollisions)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344022)

Комментарий исходника

```
Enables/disabled smoothed edge collisions
```

<a id="sym-1307897"></a>

## FBodyInstance::SetUseCCD

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1072 · prototype

```
void FBodyInstance::SetUseCCD(bool bInUseCCD)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344024)

Комментарий исходника

```
Enable/disable Continuous Collision Detection feature
```

<a id="sym-1307898"></a>

## FBodyInstance::SetUseMACD

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1079 · prototype

```
void FBodyInstance::SetUseMACD(bool bInUseMACD)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344026)

Комментарий исходника

```
[EXPERIMENTAL] Enable/disable Motion-Aware Collision Detection feature. MACD attempts to take the movement of the
body into account during collisions detection to reduce the chance of objects passing through each other at moderate
speeds without the need for CCD. CCD is still required reliable collision between high-speed objects.
```

<a id="sym-1307899"></a>

## FBodyInstance::SetAllowPartialIslandSleep

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1087 · prototype

```
void FBodyInstance::SetAllowPartialIslandSleep(bool bInAllowPartialIslandSleep)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344028)

Комментарий исходника

```
[EXPERIMENTAL] Enable/disable Partial Island Sleeping for the entire island this body is in.
Partial Island Sleeping permits the solver to freeze the body's dynamics ("sleep") if it has not moved significantly
in the previous simulation frames even if connected bodies are still moving. The body will be unfrozen ("wake up")
due to several possible triggers such as the detection of new collisions, creation of new constraints, and user interactions.
```

<a id="sym-1307900"></a>

## FBodyInstance::SetPositionSolverIterationCount

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1090 · prototype

```
void FBodyInstance::SetPositionSolverIterationCount(uint8 PositionSolverIterationCountIn)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344032)

Комментарий исходника

```
Set the per-body position iterations (only used if bOverrideIterationCounts is true)
```

<a id="sym-1307901"></a>

## FBodyInstance::SetVelocitySolverIterationCount

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1093 · prototype

```
void FBodyInstance::SetVelocitySolverIterationCount(uint8 VelocitySolverIterationCountIn)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344034)

Комментарий исходника

```
Set the per-body velocity iterations (only used if bOverrideIterationCounts is true)
```

<a id="sym-1307902"></a>

## FBodyInstance::SetProjectionSolverIterationCount

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1096 · prototype

```
void FBodyInstance::SetProjectionSolverIterationCount(uint8 ProjectionSolverIterationCountIn)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344036)

Комментарий исходника

```
Set the per-body projection iterations (only used if bOverrideIterationCounts is true)
```

<a id="sym-1307903"></a>

## FBodyInstance::SetOverrideIterationCounts

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1099 · prototype

```
void FBodyInstance::SetOverrideIterationCounts(bool bOverride)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344030)

Комментарий исходника

```
Enable or disable the use of iteration count overrides
```

<a id="sym-1307904"></a>

## FBodyInstance::GetPositionSolverIterationCount

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1102 · function

```
int32 FBodyInstance::GetPositionSolverIterationCount() const
```

AST · строки 1102–1102

```
1102 Возвращает (!!bOverrideIterationCounts) ? PositionSolverIterationCount : -1
```

<a id="sym-1307905"></a>

## FBodyInstance::GetVelocitySolverIterationCount

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1105 · function

```
int32 FBodyInstance::GetVelocitySolverIterationCount() const
```

AST · строки 1105–1105

```
1105 Возвращает (!!bOverrideIterationCounts) ? VelocitySolverIterationCount : -1
```

<a id="sym-1307906"></a>

## FBodyInstance::GetProjectionSolverIterationCount

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1108 · function

```
int32 FBodyInstance::GetProjectionSolverIterationCount() const
```

AST · строки 1108–1108

```
1108 Возвращает (!!bOverrideIterationCounts) ? ProjectionSolverIterationCount : -1
```

<a id="sym-1307907"></a>

## FBodyInstance::GetUseMACD

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1111 · function

```
bool FBodyInstance::GetUseMACD() const
```

Результат определяет оператор != для левого операнда bUseMACD и правого операнда 0.

AST · строки 1111–1111

```
1111 Возвращает bUseMACD != 0
```

<a id="sym-1307908"></a>

## FBodyInstance::GetAllowPartialIslandSleep

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1114 · function

```
bool FBodyInstance::GetAllowPartialIslandSleep() const
```

Результат определяет оператор != для левого операнда bAllowPartialIslandSleep и правого операнда 0.

AST · строки 1114–1114

```
1114 Возвращает bAllowPartialIslandSleep != 0
```

<a id="sym-1307909"></a>

## FBodyInstance::SetPhysicsDisabled

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1119 · prototype

```
void FBodyInstance::SetPhysicsDisabled(bool bSetDisabled)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344038)

Комментарий исходника

```
Disable/Re-Enable this body in the solver,  when disable, the body won't be part of the simulation ( regardless if it's dynamic or kinematic ) and no collision will occur 
this can be used for performance control situation for example
```

<a id="sym-1307910"></a>

## FBodyInstance::IsPhysicsDisabled

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1121 · prototype

```
bool FBodyInstance::IsPhysicsDisabled() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344040)

<a id="sym-1307911"></a>

## FBodyInstance::GetPhysicsReplicationMode

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1124 · prototype

```
EPhysicsReplicationMode FBodyInstance::GetPhysicsReplicationMode() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344042)

Комментарий исходника

```
Get the EPhysicsReplicationMode from the owning actor. It's recommended to get the parameter directly from the Actor if possible.
```

<a id="sym-1307912"></a>

## FBodyInstance::FBodyInstanceDelegatesPtr::FBodyInstanceDelegatesPtr

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1141 · prototype

```
FBodyInstance::FBodyInstanceDelegatesPtr::FBodyInstanceDelegatesPtr()
```

Явное объявление · строки 1141–1141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1307913"></a>

## FBodyInstance::FBodyInstanceDelegatesPtr::FBodyInstanceDelegatesPtr

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1142 · function

```
FBodyInstance::FBodyInstanceDelegatesPtr::FBodyInstanceDelegatesPtr(const FBodyInstanceDelegatesPtr & Other)
```

AST · строки 1142–1149

```
1144 Если (Other.IsValid())
1146   Вызывает Reset(new FBodyInstanceDelegates)
1147   Записывает в *Get() значение *Other
```

<a id="sym-1307914"></a>

## FBodyInstance::FBodyInstanceDelegatesPtr::operator =

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1151 · function

```
FBodyInstanceDelegatesPtr & FBodyInstance::FBodyInstanceDelegatesPtr::operator =(const FBodyInstanceDelegatesPtr & Other)
```

Границы Ctags · строки 1151–1167

```
1153 Если (Other.IsValid())
1155   Если (!IsValid())
1157     Вызывает Reset(new FBodyInstanceDelegates)
1159   Записывает в *Get() значение *Other
1161 Иначе
1163   Вызывает Reset()
1166 Возвращает *this
```

<a id="sym-1307915"></a>

## FBodyInstance::ExecuteOnCalculateCustomProjection

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1175 · prototype

```
void FBodyInstance::ExecuteOnCalculateCustomProjection(FTransform & WorldTM) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344077)

Комментарий исходника

```
Executes the OnCalculateCustomProjection delegate if bound.
```

<a id="sym-1307916"></a>

## FBodyInstance::OnCalculateCustomProjection

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1178 · prototype

```
FCalculateCustomProjection & FBodyInstance::OnCalculateCustomProjection()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344078)

Комментарий исходника

```
Returns reference to the OnCalculateCustomProjection delegate. Will allocate delegate struct if not already created.
```

<a id="sym-1307917"></a>

## FBodyInstance::OnRecalculatedMassProperties

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1181 · prototype

```
FRecalculatedMassProperties & FBodyInstance::OnRecalculatedMassProperties()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344079)

Комментарий исходника

```
Returns reference to the OnRecalculatedMassProperties delegate. Will allocate delegate struct if not already created.
```

<a id="sym-1307918"></a>

## FBodyInstance::IsValidBodyInstance

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1184 · prototype

```
bool FBodyInstance::IsValidBodyInstance() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343896)

Комментарий исходника

```
See if this body is valid.
```

<a id="sym-1307919"></a>

## FBodyInstance::GetUnrealWorldTransform

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1187 · prototype

```
FTransform FBodyInstance::GetUnrealWorldTransform(bool bWithProjection=true,bool bForceGlobalPose=false) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343898)

Комментарий исходника

```
Get current transform in world space from physics body.
```

<a id="sym-1307920"></a>

## FBodyInstance::GetUnrealWorldTransform_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1190 · prototype

```
FTransform FBodyInstance::GetUnrealWorldTransform_AssumesLocked(bool bWithProjection=true,bool bForceGlobalPose=false) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343900)

Комментарий исходника

```
Get current transform in world space from physics body.
```

<a id="sym-1307921"></a>

## FBodyInstance::GetKinematicTarget

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1193 · prototype

```
FTransform FBodyInstance::GetKinematicTarget() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343908)

Комментарий исходника

```
Get the kinematic target transform in world space from physics body. Will only be relevant/useful if the body is kinematic
```

<a id="sym-1307922"></a>

## FBodyInstance::GetKinematicTarget_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1196 · prototype

```
FTransform FBodyInstance::GetKinematicTarget_AssumesLocked() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343907)

Комментарий исходника

```
Get the kinematic target transform in world space from physics body. Will only be relevant/useful if the body is kinematic
```

<a id="sym-1307923"></a>

## FBodyInstance::SetBodyTransform

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1202 · prototype

```
void FBodyInstance::SetBodyTransform(const FTransform & NewTransform,ETeleportType Teleport,bool bAutoWake=true)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343901)

Комментарий исходника

```
Move the physics body to a new pose.
@param	bTeleport	If true, no velocity is inferred on the kinematic body from this movement, but it moves right away.
```

<a id="sym-1307924"></a>

## FBodyInstance::GetUnrealWorldVelocity

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1205 · prototype

```
FVector FBodyInstance::GetUnrealWorldVelocity() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343905)

Комментарий исходника

```
Get current velocity in world space from physics body.
```

<a id="sym-1307925"></a>

## FBodyInstance::GetUnrealWorldVelocity_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1208 · prototype

```
FVector FBodyInstance::GetUnrealWorldVelocity_AssumesLocked() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343910)

Комментарий исходника

```
Get current velocity in world space from physics body.
```

<a id="sym-1307926"></a>

## FBodyInstance::GetUnrealWorldAngularVelocityInRadians

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1211 · prototype

```
FVector FBodyInstance::GetUnrealWorldAngularVelocityInRadians() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343911)

Комментарий исходника

```
Get current angular velocity in world space from physics body.
```

<a id="sym-1307927"></a>

## FBodyInstance::GetUnrealWorldAngularVelocityInRadians_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1214 · prototype

```
FVector FBodyInstance::GetUnrealWorldAngularVelocityInRadians_AssumesLocked() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343913)

Комментарий исходника

```
Get current angular velocity in world space from physics body.
```

<a id="sym-1307928"></a>

## FBodyInstance::GetUnrealWorldVelocityAtPoint

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1217 · prototype

```
FVector FBodyInstance::GetUnrealWorldVelocityAtPoint(const FVector & Point) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343914)

Комментарий исходника

```
Get current velocity of a point on this physics body, in world space. Point is specified in world space.
```

<a id="sym-1307929"></a>

## FBodyInstance::GetUnrealWorldVelocityAtPoint_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1220 · prototype

```
FVector FBodyInstance::GetUnrealWorldVelocityAtPoint_AssumesLocked(const FVector & Point) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343916)

Комментарий исходника

```
Get current velocity of a point on this physics body, in world space. Point is specified in world space.
```

<a id="sym-1307930"></a>

## FBodyInstance::GetPhysMaterialOverride

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1223 · function

```
UPhysicalMaterial * FBodyInstance::GetPhysMaterialOverride() const
```

AST · строки 1223–1223

```
1223 Возвращает PhysMaterialOverride
```

<a id="sym-1307931"></a>

## FBodyInstance::SetPhysMaterialOverride

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1226 · prototype

```
void FBodyInstance::SetPhysMaterialOverride(class UPhysicalMaterial * NewPhysMaterial)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343948)

Комментарий исходника

```
Set physical material override for this body
```

<a id="sym-1307932"></a>

## FBodyInstance::SetContactReportForceThreshold

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1229 · prototype

```
void FBodyInstance::SetContactReportForceThreshold(float Threshold)
```

Комментарий исходника

```
Set a new contact report force threhold.  Threshold < 0 disables this feature.
```

<a id="sym-1307933"></a>

## FBodyInstance::SetResponseToChannel

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1232 · prototype

```
bool FBodyInstance::SetResponseToChannel(ECollisionChannel Channel,ECollisionResponse NewResponse)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343817)

Комментарий исходника

```
Set the collision response of this body to a particular channel
```

<a id="sym-1307934"></a>

## FBodyInstance::GetResponseToChannel

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1235 · function

```
ECollisionResponse FBodyInstance::GetResponseToChannel(ECollisionChannel Channel) const
```

Возвращает результат CollisionResponses.GetResponse с аргументами Channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1235–1235

```
1235 Возвращает CollisionResponses.GetResponse(Channel)
```

<a id="sym-1307935"></a>

## FBodyInstance::SetResponseToAllChannels

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1238 · prototype

```
bool FBodyInstance::SetResponseToAllChannels(ECollisionResponse NewResponse)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343818)

Комментарий исходника

```
Set the response of this body to all channels
```

<a id="sym-1307936"></a>

## FBodyInstance::ReplaceResponseToChannels

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1241 · prototype

```
bool FBodyInstance::ReplaceResponseToChannels(ECollisionResponse OldResponse,ECollisionResponse NewResponse)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343819)

Комментарий исходника

```
Replace the channels on this body matching the old response with the new response
```

<a id="sym-1307937"></a>

## FBodyInstance::SetResponseToChannels

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1244 · prototype

```
bool FBodyInstance::SetResponseToChannels(const FCollisionResponseContainer & NewResponses)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343820)

Комментарий исходника

```
Set the response of this body to the supplied settings
```

<a id="sym-1307938"></a>

## FBodyInstance::SetShapeResponseToChannels

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1247 · prototype

```
bool FBodyInstance::SetShapeResponseToChannels(const int32 ShapeIndex,const FCollisionResponseContainer & NewResponses)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343821)

Комментарий исходника

```
Set the response of a specific shape on this body to the supplied settings
```

<a id="sym-1307939"></a>

## FBodyInstance::GetResponseToChannels

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1250 · function

```
const FCollisionResponseContainer & FBodyInstance::GetResponseToChannels() const
```

Возвращает результат CollisionResponses.GetResponseContainer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1250–1250

```
1250 Возвращает CollisionResponses.GetResponseContainer()
```

<a id="sym-1307940"></a>

## FBodyInstance::GetShapeResponseToChannels

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1253 · prototype

```
const FCollisionResponseContainer & FBodyInstance::GetShapeResponseToChannels(const int32 ShapeIndex) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343822)

Комментарий исходника

```
Get Collision ResponseToChannels container for a specific shape in this component *
```

<a id="sym-1307941"></a>

## FBodyInstance::GetShapeResponseToChannels

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1254 · prototype

```
const FCollisionResponseContainer & FBodyInstance::GetShapeResponseToChannels(const int32 ShapeIndex,const FCollisionResponseContainer & DefaultResponseContainer) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343823)

<a id="sym-1307942"></a>

## FBodyInstance::SetObjectType

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1257 · prototype

```
void FBodyInstance::SetObjectType(ECollisionChannel Channel)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343824)

Комментарий исходника

```
Set the movement channel of this body to the one supplied
```

<a id="sym-1307943"></a>

## FBodyInstance::GetObjectType

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1260 · function

```
ECollisionChannel FBodyInstance::GetObjectType() const
```

AST · строки 1260–1260

```
1260 Возвращает ObjectType
```

<a id="sym-1307944"></a>

## FBodyInstance::SetCollisionEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1263 · prototype

```
void FBodyInstance::SetCollisionEnabled(ECollisionEnabled::Type NewType,bool bUpdatePhysicsFilterData=true)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343831)

Комментарий исходника

```
Controls what kind of collision is enabled for this body and allows optional disable physics rebuild
```

<a id="sym-1307945"></a>

## FBodyInstance::SetShapeCollisionEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1266 · prototype

```
void FBodyInstance::SetShapeCollisionEnabled(const int32 ShapeIndex,ECollisionEnabled::Type NewType,bool bUpdatePhysicsFilterData=true)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343832)

Комментарий исходника

```
Controls what kind of collision is enabled for a particular shape
```

<a id="sym-1307946"></a>

## FBodyInstance::GetCollisionEnabled_CheckOwner

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1270 · prototype

```
ECollisionEnabled::Type FBodyInstance::GetCollisionEnabled_CheckOwner() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343839)

<a id="sym-1307947"></a>

## FBodyInstance::GetCollisionEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1274 · function

```
ECollisionEnabled::Type FBodyInstance::GetCollisionEnabled(bool bCheckOwner=true) const
```

AST · строки 1274–1277

```
1276 Возвращает (bCheckOwner ? GetCollisionEnabled_CheckOwner() : CollisionEnabled.GetValue())
```

<a id="sym-1307948"></a>

## FBodyInstance::GetShapeCollisionEnabled

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1280 · prototype

```
ECollisionEnabled::Type FBodyInstance::GetShapeCollisionEnabled(const int32 ShapeIndex) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343840)

Комментарий исходника

```
Get the current type of collision enabled for a particular shape
```

<a id="sym-1307949"></a>

## FBodyInstance::SetCollisionProfileNameDeferred

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1289 · prototype

```
void FBodyInstance::SetCollisionProfileNameDeferred(FName InCollisionProfileName)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343826)

Комментарий исходника

```
Set Collision Profile Name (deferred)
This function is called by constructors when they set ProfileName
This will change current CollisionProfileName, but collision data will not be set up until the physics state is created
or the collision profile is accessed.
@param InCollisionProfileName : New Profile Name
```

<a id="sym-1307950"></a>

## FBodyInstance::SetCollisionProfileName

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1298 · prototype

```
void FBodyInstance::SetCollisionProfileName(FName InCollisionProfileName)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343827)

Комментарий исходника

```
Set Collision Profile Name
This function should be called outside of constructors to set profile name.
This will change current CollisionProfileName to be this, and overwrite Collision Setting

@param InCollisionProfileName : New Profile Name
```

<a id="sym-1307951"></a>

## FBodyInstance::SetMaskFilter

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1301 · prototype

```
void FBodyInstance::SetMaskFilter(FMaskFilter InMaskFilter)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343841)

Комментарий исходника

```
Updates the mask filter.
```

<a id="sym-1307952"></a>

## FBodyInstance::GetMaskFilter

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1304 · function

```
FMaskFilter FBodyInstance::GetMaskFilter() const
```

AST · строки 1304–1304

```
1304 Возвращает MaskFilter
```

<a id="sym-1307953"></a>

## FBodyInstance::GetCollisionProfileName

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1306 · prototype

```
FName FBodyInstance::GetCollisionProfileName() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343828)

Комментарий исходника

```
Returns the collision profile name that will be used.
```

<a id="sym-1307954"></a>

## FBodyInstance::DoesUseCollisionProfile

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1309 · prototype

```
bool FBodyInstance::DoesUseCollisionProfile() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343829)

Комментарий исходника

```
return true if it uses Collision Profile System. False otherwise
```

<a id="sym-1307955"></a>

## FBodyInstance::SetMassScale

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1312 · prototype

```
void FBodyInstance::SetMassScale(float InMassScale=1.f)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343830)

Комментарий исходника

```
Modify the mass scale of this body
```

<a id="sym-1307956"></a>

## FBodyInstance::UpdateMassProperties

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1315 · prototype

```
void FBodyInstance::UpdateMassProperties()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343958)

Комментарий исходника

```
Update instance's mass properties (mass, inertia and center-of-mass offset) based on MassScale, InstanceMassScale and COMNudge.
```

<a id="sym-1307957"></a>

## FBodyInstance::UpdateDampingProperties

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1318 · prototype

```
void FBodyInstance::UpdateDampingProperties()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343966)

Комментарий исходника

```
Update instance's linear and angular damping
```

<a id="sym-1307958"></a>

## FBodyInstance::UpdatePhysicalMaterials

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1321 · prototype

```
void FBodyInstance::UpdatePhysicalMaterials()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343814)

Комментарий исходника

```
Update the instance's material properties (friction, restitution)
```

<a id="sym-1307959"></a>

## FBodyInstance::ApplyMaterialToShape_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1329 · prototype

```
void FBodyInstance::ApplyMaterialToShape_AssumesLocked(const FPhysicsShapeHandle & InShape,UPhysicalMaterial * SimplePhysMat,const TArrayView<UPhysicalMaterial * > & ComplexPhysMats,const TArrayView<FPhysicalMaterialMaskParams> * ComplexPhysMatMasks=nullptr)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344064)

Комментарий исходника

```
Apply a material directly to the passed in shape. Note this function is very advanced and requires knowledge of shape sharing as well as threading. Note: assumes the appropriate locks have been obtained
 @param  PShape					The shape we are applying the material to
 @param  SimplePhysMat			The material to use if a simple shape is provided (or complex materials are empty)
 @param  ComplexPhysMats			The array of materials to apply if a complex shape is provided
```

<a id="sym-1307960"></a>

## FBodyInstance::ApplyMaterialToInstanceShapes_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1332 · prototype

```
void FBodyInstance::ApplyMaterialToInstanceShapes_AssumesLocked(UPhysicalMaterial * SimplePhysMat,TArray<UPhysicalMaterial * > & ComplexPhysMats,const TArrayView<FPhysicalMaterialMaskParams> & ComplexPhysMatMasks)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344065)

Комментарий исходника

```
Note: This function is not thread safe. Make sure you obtain the appropriate physics scene lock before calling it
```

<a id="sym-1307961"></a>

## FBodyInstance::UpdatePhysicsFilterData

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1335 · prototype

```
void FBodyInstance::UpdatePhysicsFilterData()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343844)

Комментарий исходника

```
Update the instances collision filtering data
```

<a id="sym-1307962"></a>

## FBodyInstance::GetBodyDebugName

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1340 · prototype

```
FString FBodyInstance::GetBodyDebugName() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344047)

Комментарий исходника

```
Get the name for this body, for use in debugging
```

<a id="sym-1307963"></a>

## FBodyInstance::LineTrace

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1351 · prototype

```
bool FBodyInstance::LineTrace(struct FHitResult & OutHit,const FVector & Start,const FVector & End,bool bTraceComplex,bool bReturnPhysicalMaterial=false) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344048)

Комментарий исходника

```
Trace a ray against just this bodyinstance
 @param  OutHit					Information about hit against this component, if true is returned
 @param  Start					Start location of the ray
 @param  End						End location of the ray
@param	bTraceComplex			Should we trace against complex or simple collision of this body
 @param bReturnPhysicalMaterial	Fill in the PhysMaterial field of OutHit
 @return true if a hit is found
```

<a id="sym-1307964"></a>

## FBodyInstance::Sweep

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1363 · prototype

```
bool FBodyInstance::Sweep(struct FHitResult & OutHit,const FVector & Start,const FVector & End,const FQuat & ShapeWorldRotation,const FCollisionShape & Shape,bool bTraceComplex) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344049)

Комментарий исходника

```
Trace a shape against just this bodyinstance
 @param  OutHit          	Information about hit against this component, if true is returned
 @param  Start           	Start location of the box
 @param  End             	End location of the box
 @param  ShapeWorldRotation  The rotation applied to the collision shape in world space.
 @param  CollisionShape		Collision Shape
@param	bTraceComplex		Should we trace against complex or simple collision of this body
 @return true if a hit is found
```

<a id="sym-1307965"></a>

## FBodyInstance::OverlapTest

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1375 · prototype

```
bool FBodyInstance::OverlapTest(const FVector & Position,const FQuat & Rotation,const struct FCollisionShape & CollisionShape,FMTDResult * OutMTD=nullptr,bool bTraceComplex=false) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344054)

Комментарий исходника

```
Test if the bodyinstance overlaps with the specified shape at the specified position/rotation

 @param  Position		Position to place the shape at before testing
 @param  Rotation		Rotation to apply to the shape before testing
@param	CollisionShape	Shape to test against
 @param  OutMTD			The minimum translation direction needed to push the shape out of this BodyInstance. (Optional)
 @param  TraceComplex    Trace against complex or simple geometry (Defaults simple)
 @return true if the geometry associated with this body instance overlaps the query shape at the specified location/rotation
```

<a id="sym-1307966"></a>

## FBodyInstance::OverlapTest_AssumesLocked

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1388 · prototype

```
bool FBodyInstance::OverlapTest_AssumesLocked(const FVector & Position,const FQuat & Rotation,const struct FCollisionShape & CollisionShape,FMTDResult * OutMTD=nullptr,bool bTraceComplex=false) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344056)

Комментарий исходника

```
Test if the bodyinstance overlaps with the specified shape at the specified position/rotation
 Note: This function is not thread safe. Make sure you obtain the physics scene read lock before calling it

 @param  Position		Position to place the shape at before testing
 @param  Rotation		Rotation to apply to the shape before testing
@param	CollisionShape	Shape to test against
 @param  OutMTD			The minimum translation direction needed to push the shape out of this BodyInstance. (Optional)
	@param  TraceComplex    Trace against complex or simple geometry  (Defaults simple)
 @return true if the geometry associated with this body instance overlaps the query shape at the specified location/rotation
```

<a id="sym-1307967"></a>

## FBodyInstance::OverlapTestForBodies

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1399 · prototype

```
bool FBodyInstance::OverlapTestForBodies(const FVector & Position,const FQuat & Rotation,const TArray<FBodyInstance * > & Bodies,bool bTraceComplex=false) const
```

[Разбор связанной реализации](symbols-1309.md#sym-1308001)

Комментарий исходника

```
Test if the bodyinstance overlaps with the specified body instances

 @param  Position		Position to place our shapes at before testing (shapes of this BodyInstance)
 @param  Rotation		Rotation to apply to our shapes before testing (shapes of this BodyInstance)
 @param  Bodies			The bodies we are testing for overlap with. These bodies will be in world space already
 @param  TraceComplex    Trace against complex or simple geometry (Defaults simple)
 @return true if any of the bodies passed in overlap with this
```

<a id="sym-1307968"></a>

## FBodyInstance::OverlapTestForBody

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1400 · prototype

```
bool FBodyInstance::OverlapTestForBody(const FVector & Position,const FQuat & Rotation,FBodyInstance * Body,bool bTraceComplex=false) const
```

[Разбор связанной реализации](symbols-1309.md#sym-1308002)

<a id="sym-1307969"></a>

## FBodyInstance::OverlapMulti

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1416 · prototype

```
bool FBodyInstance::OverlapMulti(TArray<struct FOverlapResult> & InOutOverlaps,const class UWorld * World,const FTransform * pWorldToComponent,const FVector & Pos,const FQuat & Rot,ECollisionChannel TestChannel,const struct FComponentQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectQueryParams=FCollisionObjectQueryParams::DefaultObjectQueryParam) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344058)

Комментарий исходника

```
Determines the set of components that this body instance would overlap with at the supplied location/rotation
 @note The overload taking rotation as an FQuat is slightly faster than the version using FRotator (which will be converted to an FQuat)..
 @param  InOutOverlaps   Array of overlaps found between this component in specified pose and the world (new overlaps will be appended, the array is not cleared!)
 @param  World			World to use for overlap test
 @param  pWorldToComponent Used to convert the body instance world space position into local space before teleporting it to (Pos, Rot) [optional, use when the body instance isn't centered on the component instance]
 @param  Pos             Location to place the component's geometry at to test against the world
 @param  Rot             Rotation to place components' geometry at to test against the world
 @param  TestChannel		The 'channel' that this ray is in, used to determine which components to hit
 @param  Params
 @param  ResponseParams
@param	ObjectQueryParams	List of object types it's looking for. When this enters, we do object query with component shape
 @return TRUE if OutOverlaps contains any blocking results
```

<a id="sym-1307970"></a>

## FBodyInstance::OverlapMulti

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1417 · prototype

```
bool FBodyInstance::OverlapMulti(TArray<struct FOverlapResult> & InOutOverlaps,const class UWorld * World,const FTransform * pWorldToComponent,const FVector & Pos,const FRotator & Rot,ECollisionChannel TestChannel,const struct FComponentQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectQueryParams=FCollisionObjectQueryParams::DefaultObjectQueryParam) const
```

[Разбор связанной реализации](symbols-1308.md#sym-1308000)

<a id="sym-1307971"></a>

## FBodyInstance::AddRadialImpulseToBody

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1428 · prototype

```
void FBodyInstance::AddRadialImpulseToBody(const FVector & Origin,float Radius,float Strength,uint8 Falloff,bool bVelChange=false)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344043)

Комментарий исходника

```
Add an impulse to this bodyinstance, radiating out from the specified position.

@param Origin		Point of origin for the radial impulse blast, in world space
@param Radius		Size of radial impulse. Beyond this distance from Origin, there will be no affect.
@param Strength		Maximum strength of impulse applied to body.
@param Falloff		Allows you to control the strength of the impulse as a function of distance from Origin.
@param bVelChange	If true, the Strength is taken as a change in velocity instead of an impulse (ie. mass will have no effect).
```

<a id="sym-1307972"></a>

## FBodyInstance::AddRadialForceToBody

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1440 · prototype

```
void FBodyInstance::AddRadialForceToBody(const FVector & Origin,float Radius,float Strength,uint8 Falloff,bool bAccelChange=false,bool bAllowSubstepping=true)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344045)

Комментарий исходника

```
Add a force to this bodyinstance, originating from the supplied world-space location.

@param Origin		Origin of force in world space.
@param Radius		Radius within which to apply the force.
@param Strength		Strength of force to apply.
 @param Falloff		Allows you to control the strength of the force as a function of distance from Origin.
 @param bAccelChange If true, Strength is taken as a change in acceleration instead of a physical force (i.e. mass will have no effect).
 @param bAllowSubstepping Whether we should sub-step this radial force. You should only turn this off if you're calling it from a sub-step callback, otherwise there will be energy loss
```

<a id="sym-1307973"></a>

## FBodyInstance::GetSquaredDistanceToBody

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1453 · prototype

```
bool FBodyInstance::GetSquaredDistanceToBody(const FVector & Point,float & OutDistanceSquared,FVector & OutPointOnBody) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344050)

Комментарий исходника

```
Get distance to the body surface if available
It is only valid if BodyShape is convex
If point is inside distance it will be 0
Returns false if geometry is not supported

@param Point				Point in world space
@param OutDistanceSquared How far from the instance the point is. 0 if inside the shape
@param OutPointOnBody	Point on the surface of body closest to Point
@return true if a distance to the body was found and OutDistanceSquared has been populated
```

<a id="sym-1307974"></a>

## FBodyInstance::GetDistanceToBody

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1463 · prototype

```
float FBodyInstance::GetDistanceToBody(const FVector & Point,FVector & OutPointOnBody) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344051)

Комментарий исходника

```
Get the square of the distance to the body surface if available
It is only valid if BodyShape is convex
If point is inside or shape is not convex, it will return 0.f

@param Point				Point in world space
@param OutPointOnBody	Point on the surface of body closest to Point
```

<a id="sym-1307975"></a>

## FBodyInstance::GetBodyInstanceResourceSizeEx

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1468 · prototype

```
void FBodyInstance::GetBodyInstanceResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344062)

Комментарий исходника

```
Returns memory used by resources allocated for this body instance ( ex. physics resources )
```

<a id="sym-1307976"></a>

## FBodyInstance::FixupData

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1473 · prototype

```
void FBodyInstance::FixupData(class UObject * Loader)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344063)

Комментарий исходника

```
UObject notification by OwningComponent
```

<a id="sym-1307977"></a>

## FBodyInstance::GetCollisionResponse

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1475 · function

```
const FCollisionResponse & FBodyInstance::GetCollisionResponse() const
```

Границы Ctags · строки 1475–1475

```
1475 Возвращает CollisionResponses
```

<a id="sym-1307978"></a>

## FBodyInstance::ApplyDeferredCollisionProfileName

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1478 · prototype

```
void FBodyInstance::ApplyDeferredCollisionProfileName()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343825)

Комментарий исходника

```
Applies a deferred collision profile
```

<a id="sym-1307979"></a>

## FBodyInstance::GetOriginalBodyInstance

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1481 · prototype

```
const FBodyInstance * FBodyInstance::GetOriginalBodyInstance(const FPhysicsShapeHandle & InShape) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343872)

Комментарий исходника

```
Returns the original owning body instance. This is needed for welding
```

<a id="sym-1307980"></a>

## FBodyInstance::GetRelativeBodyTransform

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1484 · prototype

```
const FTransform & FBodyInstance::GetRelativeBodyTransform(const FPhysicsShapeHandle & InShape) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343873)

Комментарий исходника

```
Returns the relative transform between root body and welded instance owned by the shape.
```

<a id="sym-1307981"></a>

## FBodyInstance::IsShapeBoundToBody

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1487 · prototype

```
bool FBodyInstance::IsShapeBoundToBody(const FPhysicsShapeHandle & Shape) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343809)

Комментарий исходника

```
Check if the shape is owned by this body instance
```

<a id="sym-1307982"></a>

## FBodyInstance::FWeldInfo::FWeldInfo

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1495 · function

```
FBodyInstance::FWeldInfo::FWeldInfo(FBodyInstance * InChildBI,const FTransform & InRelativeTM)
```

AST · строки 1495–1498

```
1496 Инициализирует — : ChildBI(InChildBI) , RelativeTM(InRelativeTM)
1498 Пустое тело функции.
```

<a id="sym-1307983"></a>

## FBodyInstance::GetCurrentWeldInfo

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1504 · prototype

```
const TMap<FPhysicsShapeHandle,FWeldInfo> * FBodyInstance::GetCurrentWeldInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1307984"></a>

## FBodyInstance::UpdateOneWayInteraction

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1508 · prototype

```
void FBodyInstance::UpdateOneWayInteraction()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343998)

<a id="sym-1307985"></a>

## FBodyInstance::UpdateMaxDepenetrationVelocity

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1509 · prototype

```
void FBodyInstance::UpdateMaxDepenetrationVelocity()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343984)

<a id="sym-1307986"></a>

## FBodyInstance::InvalidateCollisionProfileName

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1516 · prototype

```
void FBodyInstance::InvalidateCollisionProfileName()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343816)

Комментарий исходника

```
Invalidate Collision Profile Name
This gets called when it invalidates the reason of Profile Name
for example, they would like to re-define CollisionEnabled or ObjectType or ResponseChannels
```

<a id="sym-1307987"></a>

## FBodyInstance::SetWeldedBodyTransform

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1519 · prototype

```
void FBodyInstance::SetWeldedBodyTransform(FBodyInstance * TheirBody,const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343904)

Комментарий исходника

```
Moves welded bodies within a rigid body (updates their shapes)
```

<a id="sym-1307988"></a>

## FBodyInstance::IsValidCollisionProfileName

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1524 · prototype

```
bool FBodyInstance::IsValidCollisionProfileName(FName InCollisionProfileName)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344060)

Комментарий исходника

```
Return true if the collision profile name is valid
```

<a id="sym-1307989"></a>

## FBodyInstance::OverlapTestForBodiesImpl

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1527 · prototype

```
bool FBodyInstance::OverlapTestForBodiesImpl(const FVector & Position,const FQuat & Rotation,const TArray<FBodyInstance *,AllocatorType> & Bodies,bool bTraceComplex=false) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344052)

<a id="sym-1307990"></a>

## FBodyInstance::SerializeState

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1542 · prototype

```
UE_INTERNAL void FBodyInstance::SerializeState(Chaos::FSerializedDataBuffer & OutSerializedState,Chaos::ESerializedDataContext DataContext)
```

Комментарий исходника

```
Serialized out the physics thread state of this body as an array of bytes
```

<a id="sym-1307991"></a>

## FBodyInstance::ApplySerializedState

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1545 · prototype

```
UE_INTERNAL void FBodyInstance::ApplySerializedState(Chaos::FSerializedDataBufferPtr && InSerializedState,Chaos::ESerializedDataContext DataContext)
```

Комментарий исходника

```
Deserializes the provided array of bytes representing a saved physics thread state and applies it to this body
```

<a id="sym-1307992"></a>

## FBodyInstance::MarkNonFrequentDirty

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1549 · prototype

```
void FBodyInstance::MarkNonFrequentDirty()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343963)

<a id="sym-1307993"></a>

## FBodyInstance::UpdateDebugRendering

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1551 · prototype

```
void FBodyInstance::UpdateDebugRendering()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343960)

<a id="sym-1307994"></a>

## FBodyInstance::CachePhysicsCreationInputs

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1559 · prototype

```
const FBodyInstancePhysicsCreationInputsPtr & FBodyInstance::CachePhysicsCreationInputs(UPrimitiveComponent * InOwnerComponent,IPhysicsBodyInstanceOwner * InBodyInstanceOwner=nullptr)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344081)

Комментарий исходника

```
Cache resolved Inputs used by physics state creation (currently only used by async mode)
```

<a id="sym-1307995"></a>

## FBodyInstance::ClearCachedPhysicsCreationInputs

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1562 · function

```
void FBodyInstance::ClearCachedPhysicsCreationInputs()
```

Передаёт управление PhysicsCreationInputs.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1562–1562

```
1562 Вызывает PhysicsCreationInputs.Reset()
```

<a id="sym-1307996"></a>

## FBodyInstance::GetAsyncPhysicsCreationInputs

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1569 · prototype

```
const FBodyInstancePhysicsCreationInputs * FBodyInstance::GetAsyncPhysicsCreationInputs() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344080)

Комментарий исходника

```
Returns the cached physics creation inputs when called from a worker thread (not game thread, not parallel game thread).
Returns nullptr on the game thread or if no cache is available.
Use this to safely branch between cached data (off-GT) and live data (on-GT).
```

<a id="sym-1307997"></a>

## FBodyInstance::BuildBodyFilterData

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1574 · prototype

```
void FBodyInstance::BuildBodyFilterData(const FBodyInstance * InInstance,UPrimitiveComponent * InOwnerComp,UObject * InSourceObj,UBodySetup * InSetup,FBodyCollisionFilterData & OutFilterData,const int32 InShapeIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344070)

Комментарий исходника

```
Static version of BuildBodyFilterData taking explicit parameters (avoids weak ptr dereference, used for pre-computation and off-GT calls)
```

<a id="sym-1307998"></a>

## FBodyInstanceEditorHelpers::EnsureConsistentMobilitySimulationSettingsOnPostEditChange

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1594 · prototype

```
void FBodyInstanceEditorHelpers::EnsureConsistentMobilitySimulationSettingsOnPostEditChange(UPrimitiveComponent * Component,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344085)

<a id="sym-1307999"></a>

## FBodyInstanceEditorHelpers::FBodyInstanceEditorHelpers

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1597 · function

```
FBodyInstanceEditorHelpers::FBodyInstanceEditorHelpers()
```

AST · строки 1597–1597

```
1597 Пустое тело функции.
```

<a id="sym-1308000"></a>

## FBodyInstance::OverlapMulti

Source/Runtime/Engine/Classes/PhysicsEngine/BodyInstance.h, строка 1606 · function

```
bool FBodyInstance::OverlapMulti(TArray<struct FOverlapResult> & InOutOverlaps,const class UWorld * World,const FTransform * pWorldToComponent,const FVector & Pos,const FRotator & Rot,ECollisionChannel TestChannel,const FComponentQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectQueryParams) const
```

AST · строки 1606–1610

```
1609 Возвращает OverlapMulti(InOutOverlaps, World, pWorldToComponent, Pos, Rot.Quaternion(), TestChannel, Params, ResponseParams, ObjectQueryParams)
```

