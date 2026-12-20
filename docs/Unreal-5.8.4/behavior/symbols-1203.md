# Записи 1202001–1203000

[По модулям](README.md) · [Предыдущий том](symbols-1202.md) · [Следующий том](symbols-1204.md)

<a id="sym-1202001"></a>

## FAQtimeExternalProfiler::FAQtimeExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/Windows/AQtimeExternalProfiler.cpp, строка 21 · function

```
FAQtimeExternalProfiler::FAQtimeExternalProfiler()
```

AST · строки 21–27

```
22 Инициализирует — : DLLHandle( NULL ) , EnableProfiling( NULL )
26 Вызывает IModularFeatures::Get().RegisterModularFeature( FExternalProfiler::GetFeatureName(), this )
```

<a id="sym-1202002"></a>

## FAQtimeExternalProfiler::~FAQtimeExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/Windows/AQtimeExternalProfiler.cpp, строка 31 · function

```
FAQtimeExternalProfiler::~FAQtimeExternalProfiler()
```

AST · строки 31–39

```
33 Если ( DLLHandle != NULL )
35   Вызывает FWindowsPlatformProcess::FreeDllHandle( DLLHandle )
36   Записывает в DLLHandle значение NULL
38 Вызывает IModularFeatures::Get().UnregisterModularFeature( FExternalProfiler::GetFeatureName(), this )
```

<a id="sym-1202003"></a>

## FAQtimeExternalProfiler::FrameSync

Source/Runtime/Core/Private/ProfilingDebugging/Windows/AQtimeExternalProfiler.cpp, строка 41 · function

```
void FAQtimeExternalProfiler::FrameSync()
```

AST · строки 41–44

```
42 Пустое тело функции.
```

<a id="sym-1202004"></a>

## FAQtimeExternalProfiler::GetProfilerName

Source/Runtime/Core/Private/ProfilingDebugging/Windows/AQtimeExternalProfiler.cpp, строка 47 · function

```
const TCHAR * FAQtimeExternalProfiler::GetProfilerName() const
```

Возвращает результат TEXT с аргументами  "AQtime" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает TEXT( "AQtime" )
```

<a id="sym-1202005"></a>

## FAQtimeExternalProfiler::ProfilerPauseFunction

Source/Runtime/Core/Private/ProfilingDebugging/Windows/AQtimeExternalProfiler.cpp, строка 54 · function

```
void FAQtimeExternalProfiler::ProfilerPauseFunction()
```

AST · строки 54–57

```
56 Вызывает EnableProfiling( (short)0 )
```

<a id="sym-1202006"></a>

## FAQtimeExternalProfiler::ProfilerResumeFunction

Source/Runtime/Core/Private/ProfilingDebugging/Windows/AQtimeExternalProfiler.cpp, строка 61 · function

```
void FAQtimeExternalProfiler::ProfilerResumeFunction()
```

AST · строки 61–64

```
63 Вызывает EnableProfiling( (short)- 1 )
```

<a id="sym-1202007"></a>

## FAQtimeExternalProfiler::Initialize

Source/Runtime/Core/Private/ProfilingDebugging/Windows/AQtimeExternalProfiler.cpp, строка 74 · function

```
bool FAQtimeExternalProfiler::Initialize()
```

AST · строки 74–95

```
76 Вызывает check( DLLHandle == NULL )
79 Записывает в DLLHandle значение FWindowsPlatformProcess::GetDllHandle( TEXT( "aqProf.dll" ) )
80 Если ( DLLHandle != NULL )
84   Записывает в EnableProfiling значение (EnableProfilingFunctionPtr)FWindowsPlatformProcess::GetDllExport( DLLHandle, TEXT( "EnableProfiling" ) )
86   Если ( EnableProfiling == NULL )
89     Вызывает FWindowsPlatformProcess::FreeDllHandle( DLLHandle )
90     Записывает в DLLHandle значение NULL
94 Возвращает DLLHandle != NULL
```

<a id="sym-1202008"></a>

## AQtimeProfiler::FAtModuleInit::FAtModuleInit

Source/Runtime/Core/Private/ProfilingDebugging/Windows/AQtimeExternalProfiler.cpp, строка 115 · function

```
AQtimeProfiler::FAtModuleInit::FAtModuleInit()
```

AST · строки 115–122

```
117 Объявляет — static TUniquePtr<FAQtimeExternalProfiler> ProfilerAQtime = MakeUnique<FAQtimeExternalProfiler>();
118 Если ( !ProfilerAQtime->Initialize() )
120   Вызывает ProfilerAQtime.Reset()
```

<a id="sym-1202009"></a>

## ConcurrencyVisualizerInitialize

Source/Runtime/Core/Private/ProfilingDebugging/Windows/ConcurrencyViewerExternalProfiler.cpp, строка 14 · prototype

```
bool ConcurrencyVisualizerInitialize(uint32_t MaxDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202010"></a>

## ConcurrencyVisualizerStartScopedEvent

Source/Runtime/Core/Private/ProfilingDebugging/Windows/ConcurrencyViewerExternalProfiler.cpp, строка 15 · prototype

```
void ConcurrencyVisualizerStartScopedEvent(const wchar_t * Text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202011"></a>

## ConcurrencyVisualizerStartScopedEventA

Source/Runtime/Core/Private/ProfilingDebugging/Windows/ConcurrencyViewerExternalProfiler.cpp, строка 16 · prototype

```
void ConcurrencyVisualizerStartScopedEventA(const char * Text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202012"></a>

## ConcurrencyVisualizerEndScopedEvent

Source/Runtime/Core/Private/ProfilingDebugging/Windows/ConcurrencyViewerExternalProfiler.cpp, строка 17 · prototype

```
void ConcurrencyVisualizerEndScopedEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1202013"></a>

## FConcurrencyViewerExternalProfiler::FConcurrencyViewerExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/Windows/ConcurrencyViewerExternalProfiler.cpp, строка 27 · function

```
FConcurrencyViewerExternalProfiler::FConcurrencyViewerExternalProfiler()
```

AST · строки 27–31

```
30 Вызывает IModularFeatures::Get().RegisterModularFeature(FExternalProfiler::GetFeatureName(), this)
```

<a id="sym-1202014"></a>

## FConcurrencyViewerExternalProfiler::~FConcurrencyViewerExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/Windows/ConcurrencyViewerExternalProfiler.cpp, строка 35 · function

```
FConcurrencyViewerExternalProfiler::~FConcurrencyViewerExternalProfiler()
```

AST · строки 35–38

```
37 Вызывает IModularFeatures::Get().UnregisterModularFeature(FExternalProfiler::GetFeatureName(), this)
```

<a id="sym-1202015"></a>

## FConcurrencyViewerExternalProfiler::FrameSync

Source/Runtime/Core/Private/ProfilingDebugging/Windows/ConcurrencyViewerExternalProfiler.cpp, строка 40 · function

```
void FConcurrencyViewerExternalProfiler::FrameSync()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1202016"></a>

## FConcurrencyViewerExternalProfiler::GetProfilerName

Source/Runtime/Core/Private/ProfilingDebugging/Windows/ConcurrencyViewerExternalProfiler.cpp, строка 45 · function

```
const TCHAR * FConcurrencyViewerExternalProfiler::GetProfilerName() const
```

Возвращает результат TEXT с аргументами "ConcurrencyViewer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает TEXT("ConcurrencyViewer")
```

<a id="sym-1202017"></a>

## FConcurrencyViewerExternalProfiler::ProfilerPauseFunction

Source/Runtime/Core/Private/ProfilingDebugging/Windows/ConcurrencyViewerExternalProfiler.cpp, строка 52 · function

```
void FConcurrencyViewerExternalProfiler::ProfilerPauseFunction()
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-1202018"></a>

## FConcurrencyViewerExternalProfiler::ProfilerResumeFunction

Source/Runtime/Core/Private/ProfilingDebugging/Windows/ConcurrencyViewerExternalProfiler.cpp, строка 57 · function

```
void FConcurrencyViewerExternalProfiler::ProfilerResumeFunction()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-1202019"></a>

## FConcurrencyViewerExternalProfiler::StartScopedEvent

Source/Runtime/Core/Private/ProfilingDebugging/Windows/ConcurrencyViewerExternalProfiler.cpp, строка 61 · function

```
void FConcurrencyViewerExternalProfiler::StartScopedEvent(const struct FColor & Color,const TCHAR * Text)
```

Передаёт управление ConcurrencyVisualizerStartScopedEvent с аргументами Text. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает ConcurrencyVisualizerStartScopedEvent(Text)
```

<a id="sym-1202020"></a>

## FConcurrencyViewerExternalProfiler::StartScopedEvent

Source/Runtime/Core/Private/ProfilingDebugging/Windows/ConcurrencyViewerExternalProfiler.cpp, строка 66 · function

```
void FConcurrencyViewerExternalProfiler::StartScopedEvent(const struct FColor & Color,const ANSICHAR * Text)
```

Передаёт управление ConcurrencyVisualizerStartScopedEventA с аргументами Text. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает ConcurrencyVisualizerStartScopedEventA(Text)
```

<a id="sym-1202021"></a>

## FConcurrencyViewerExternalProfiler::EndScopedEvent

Source/Runtime/Core/Private/ProfilingDebugging/Windows/ConcurrencyViewerExternalProfiler.cpp, строка 71 · function

```
void FConcurrencyViewerExternalProfiler::EndScopedEvent()
```

Передаёт управление ConcurrencyVisualizerEndScopedEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает ConcurrencyVisualizerEndScopedEvent()
```

<a id="sym-1202022"></a>

## FConcurrencyViewerExternalProfiler::SetThreadName

Source/Runtime/Core/Private/ProfilingDebugging/Windows/ConcurrencyViewerExternalProfiler.cpp, строка 76 · function

```
void FConcurrencyViewerExternalProfiler::SetThreadName(const TCHAR * Name)
```

AST · строки 76–79

```
77 Пустое тело функции.
```

<a id="sym-1202023"></a>

## FConcurrencyViewerExternalProfiler::Initialize

Source/Runtime/Core/Private/ProfilingDebugging/Windows/ConcurrencyViewerExternalProfiler.cpp, строка 88 · function

```
bool FConcurrencyViewerExternalProfiler::Initialize()
```

Возвращает результат ConcurrencyVisualizerInitialize с аргументами MaxDepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает ConcurrencyVisualizerInitialize(MaxDepth)
```

<a id="sym-1202024"></a>

## ConcurrencyViewerProfiler::FAtModuleInit::FAtModuleInit

Source/Runtime/Core/Private/ProfilingDebugging/Windows/ConcurrencyViewerExternalProfiler.cpp, строка 102 · function

```
ConcurrencyViewerProfiler::FAtModuleInit::FAtModuleInit()
```

AST · строки 102–109

```
104 Объявляет — static TUniquePtr<FConcurrencyViewerExternalProfiler> Profiler = MakeUnique<FConcurrencyViewerExternalProfiler>();
105 Если (!Profiler->Initialize())
107   Вызывает Profiler.Reset()
```

<a id="sym-1202025"></a>

## FPIXExternalProfiler::FPIXExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/Windows/PIXExternalProfiler.cpp, строка 33 · function

```
FPIXExternalProfiler::FPIXExternalProfiler()
```

AST · строки 33–37

```
36 Вызывает IModularFeatures::Get().RegisterModularFeature(FExternalProfiler::GetFeatureName(), this)
```

<a id="sym-1202026"></a>

## FPIXExternalProfiler::~FPIXExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/Windows/PIXExternalProfiler.cpp, строка 39 · function

```
FPIXExternalProfiler::~FPIXExternalProfiler()
```

AST · строки 39–47

```
41 Если (WinPixEventRuntimeHandle)
43   Вызывает FPlatformProcess::FreeDllHandle(WinPixEventRuntimeHandle)
44   Записывает в WinPixEventRuntimeHandle значение nullptr
46 Вызывает IModularFeatures::Get().UnregisterModularFeature(FExternalProfiler::GetFeatureName(), this)
```

<a id="sym-1202027"></a>

## FPIXExternalProfiler::IsEnabled

Source/Runtime/Core/Private/ProfilingDebugging/Windows/PIXExternalProfiler.cpp, строка 49 · function

```
bool FPIXExternalProfiler::IsEnabled() const
```

Результат определяет оператор != для левого операнда WinPixEventRuntimeHandle и правого операнда nullptr.

AST · строки 49–52

```
51 Возвращает WinPixEventRuntimeHandle != nullptr
```

<a id="sym-1202028"></a>

## FPIXExternalProfiler::FrameSync

Source/Runtime/Core/Private/ProfilingDebugging/Windows/PIXExternalProfiler.cpp, строка 55 · function

```
void FPIXExternalProfiler::FrameSync()
```

AST · строки 55–58

```
56 Пустое тело функции.
```

<a id="sym-1202029"></a>

## FPIXExternalProfiler::ProfilerPauseFunction

Source/Runtime/Core/Private/ProfilingDebugging/Windows/PIXExternalProfiler.cpp, строка 61 · function

```
void FPIXExternalProfiler::ProfilerPauseFunction()
```

AST · строки 61–64

```
62 Пустое тело функции.
```

<a id="sym-1202030"></a>

## FPIXExternalProfiler::ProfilerResumeFunction

Source/Runtime/Core/Private/ProfilingDebugging/Windows/PIXExternalProfiler.cpp, строка 67 · function

```
void FPIXExternalProfiler::ProfilerResumeFunction()
```

AST · строки 67–70

```
68 Пустое тело функции.
```

<a id="sym-1202031"></a>

## FPIXExternalProfiler::GetProfilerName

Source/Runtime/Core/Private/ProfilingDebugging/Windows/PIXExternalProfiler.cpp, строка 72 · function

```
const TCHAR * FPIXExternalProfiler::GetProfilerName() const
```

Возвращает результат TEXT с аргументами "PIX". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает TEXT("PIX")
```

<a id="sym-1202032"></a>

## FPIXExternalProfiler::StartScopedEvent

Source/Runtime/Core/Private/ProfilingDebugging/Windows/PIXExternalProfiler.cpp, строка 78 · function

```
void FPIXExternalProfiler::StartScopedEvent(const struct FColor & Color,const TCHAR * Text)
```

AST · строки 78–84

```
80 Если (IsEnabled())
82   Вызывает PIXBeginEvent(Color.DWColor(), Text)
```

<a id="sym-1202033"></a>

## FPIXExternalProfiler::StartScopedEvent

Source/Runtime/Core/Private/ProfilingDebugging/Windows/PIXExternalProfiler.cpp, строка 87 · function

```
void FPIXExternalProfiler::StartScopedEvent(const struct FColor & Color,const ANSICHAR * Text)
```

AST · строки 87–93

```
89 Если (IsEnabled())
91   Вызывает PIXBeginEvent(Color.DWColor(), Text)
```

<a id="sym-1202034"></a>

## FPIXExternalProfiler::EndScopedEvent

Source/Runtime/Core/Private/ProfilingDebugging/Windows/PIXExternalProfiler.cpp, строка 96 · function

```
void FPIXExternalProfiler::EndScopedEvent()
```

AST · строки 96–102

```
98 Если (IsEnabled())
100   Вызывает PIXEndEvent()
```

<a id="sym-1202035"></a>

## FPIXExternalProfiler::SetThreadName

Source/Runtime/Core/Private/ProfilingDebugging/Windows/PIXExternalProfiler.cpp, строка 104 · function

```
void FPIXExternalProfiler::SetThreadName(const TCHAR * Name)
```

AST · строки 104–107

```
105 Пустое тело функции.
```

<a id="sym-1202036"></a>

## FPIXExternalProfiler::Initialize

Source/Runtime/Core/Private/ProfilingDebugging/Windows/PIXExternalProfiler.cpp, строка 110 · function

```
bool FPIXExternalProfiler::Initialize()
```

AST · строки 110–133

```
112 Ветка препроцессора — #if USE_PIX
113   Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
114     Объявляет — FString WindowsPixDllRelativePath = FPaths::Combine(*FPaths::EngineDir(), TEXT("Binaries/ThirdParty/Windows/WinPixEventRuntime/arm64"));
115     Объявляет — FString WindowsPixDll("WinPixEventRuntime.dll");
116     Ветка препроцессора — #else
117       Объявляет — FString WindowsPixDllRelativePath = FPaths::Combine(*FPaths::EngineDir(), TEXT("Binaries/ThirdParty/Windows/WinPixEventRuntime/x64"));
118       Объявляет — FString WindowsPixDll("WinPixEventRuntime.dll");
120   Вызывает UE_LOGF(LogProfilingDebugging, Log, "Loading %ls for PIX profiling (from %ls).", *WindowsPixDll, *WindowsPixDllRelativePath)
122   Записывает в WinPixEventRuntimeHandle значение FPlatformProcess::GetDllHandle(*FPaths::Combine(*WindowsPixDllRelativePath, *WindowsPixDll))
123   Если (WinPixEventRuntimeHandle == nullptr)
125     Объявляет — const int32 ErrorNum = FPlatformMisc::GetLastError();
126     Объявляет — TCHAR ErrorMsg[1024];
127     Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorMsg, 1024, ErrorNum)
128     Вызывает UE_LOGF(LogProfilingDebugging, Error, "Failed to get %ls handle: %ls (%d)", *WindowsPixDll, ErrorMsg, ErrorNum)
132 Возвращает WinPixEventRuntimeHandle != nullptr
```

<a id="sym-1202037"></a>

## PIXProfiler::FAtModuleInit::FAtModuleInit

Source/Runtime/Core/Private/ProfilingDebugging/Windows/PIXExternalProfiler.cpp, строка 144 · function

```
PIXProfiler::FAtModuleInit::FAtModuleInit()
```

AST · строки 144–151

```
146 Объявляет — static TUniquePtr<FPIXExternalProfiler> ProfilerPIX = MakeUnique<FPIXExternalProfiler>();
147 Если (!ProfilerPIX->Initialize())
149   Вызывает ProfilerPIX.Reset()
```

<a id="sym-1202038"></a>

## SuperLuminalStartScopedEventWide

Source/Runtime/Core/Private/ProfilingDebugging/Windows/SuperluminalExternalProfiler.cpp, строка 14 · prototype

```
void SuperLuminalStartScopedEventWide(const wchar_t * inId,const wchar_t * inData,uint32_t inColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202039"></a>

## SuperLuminalStartScopedEvent

Source/Runtime/Core/Private/ProfilingDebugging/Windows/SuperluminalExternalProfiler.cpp, строка 15 · prototype

```
void SuperLuminalStartScopedEvent(const char * inId,const char * inData,uint32_t inColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202040"></a>

## SuperLuminalEndScopedEvent

Source/Runtime/Core/Private/ProfilingDebugging/Windows/SuperluminalExternalProfiler.cpp, строка 16 · prototype

```
void SuperLuminalEndScopedEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1202041"></a>

## UPerformanceAPI_Pack

Source/Runtime/Core/Private/ProfilingDebugging/Windows/SuperluminalExternalProfiler.cpp, строка 20 · function

```
uint32_t UPerformanceAPI_Pack(uint8_t R,uint8_t G,uint8_t B)
```

AST · строки 20–28

```
22 Объявляет — const float Desaturate = 0.33f;
23 Объявляет — float Grey = (R * 0.299f) + (G * 0.587f) + (B * 0.144f);
24 Записывает в R значение (uint8_t)(Grey * Desaturate + ((float)R) * (1.f - Desaturate))
25 Записывает в G значение (uint8_t)(Grey * Desaturate + ((float)G) * (1.f - Desaturate))
26 Записывает в B значение (uint8_t)(Grey * Desaturate + ((float)B) * (1.f - Desaturate))
27 Возвращает ((((uint32_t)(R)) << 24) | (((uint32_t)(G)) << 16) | (((uint32_t)(B)) << 8))
```

<a id="sym-1202042"></a>

## SuperluminalExternalProfiler::SuperluminalExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/Windows/SuperluminalExternalProfiler.cpp, строка 37 · function

```
SuperluminalExternalProfiler::SuperluminalExternalProfiler()
```

AST · строки 37–41

```
40 Вызывает IModularFeatures::Get().RegisterModularFeature( FExternalProfiler::GetFeatureName(), this )
```

<a id="sym-1202043"></a>

## SuperluminalExternalProfiler::~SuperluminalExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/Windows/SuperluminalExternalProfiler.cpp, строка 44 · function

```
SuperluminalExternalProfiler::~SuperluminalExternalProfiler()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1202044"></a>

## SuperluminalExternalProfiler::GetProfilerName

Source/Runtime/Core/Private/ProfilingDebugging/Windows/SuperluminalExternalProfiler.cpp, строка 47 · function

```
const TCHAR * SuperluminalExternalProfiler::GetProfilerName() const
```

Возвращает результат TEXT с аргументами  "Superluminal" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает TEXT( "Superluminal" )
```

<a id="sym-1202045"></a>

## SuperluminalExternalProfiler::FrameSync

Source/Runtime/Core/Private/ProfilingDebugging/Windows/SuperluminalExternalProfiler.cpp, строка 52 · function

```
void SuperluminalExternalProfiler::FrameSync()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1202046"></a>

## SuperluminalExternalProfiler::ProfilerPauseFunction

Source/Runtime/Core/Private/ProfilingDebugging/Windows/SuperluminalExternalProfiler.cpp, строка 53 · function

```
void SuperluminalExternalProfiler::ProfilerPauseFunction()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1202047"></a>

## SuperluminalExternalProfiler::ProfilerResumeFunction

Source/Runtime/Core/Private/ProfilingDebugging/Windows/SuperluminalExternalProfiler.cpp, строка 54 · function

```
void SuperluminalExternalProfiler::ProfilerResumeFunction()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1202048"></a>

## SuperluminalExternalProfiler::StartScopedEvent

Source/Runtime/Core/Private/ProfilingDebugging/Windows/SuperluminalExternalProfiler.cpp, строка 57 · function

```
void SuperluminalExternalProfiler::StartScopedEvent(const struct FColor & Color,const TCHAR * Text)
```

AST · строки 57–60

```
59 Вызывает SuperLuminalStartScopedEventWide(Text, nullptr, UPerformanceAPI_Pack(Color.R, Color.G, Color.B))
```

<a id="sym-1202049"></a>

## SuperluminalExternalProfiler::StartScopedEvent

Source/Runtime/Core/Private/ProfilingDebugging/Windows/SuperluminalExternalProfiler.cpp, строка 63 · function

```
void SuperluminalExternalProfiler::StartScopedEvent(const struct FColor & Color,const ANSICHAR * Text)
```

AST · строки 63–66

```
65 Вызывает SuperLuminalStartScopedEvent(Text, nullptr, UPerformanceAPI_Pack(Color.R, Color.G, Color.B))
```

<a id="sym-1202050"></a>

## SuperluminalExternalProfiler::EndScopedEvent

Source/Runtime/Core/Private/ProfilingDebugging/Windows/SuperluminalExternalProfiler.cpp, строка 69 · function

```
void SuperluminalExternalProfiler::EndScopedEvent()
```

Передаёт управление SuperLuminalEndScopedEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает SuperLuminalEndScopedEvent()
```

<a id="sym-1202051"></a>

## SuperluminalExternalProfiler::Initialize

Source/Runtime/Core/Private/ProfilingDebugging/Windows/SuperluminalExternalProfiler.cpp, строка 75 · function

```
bool SuperluminalExternalProfiler::Initialize()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–78

```
77 Возвращает true
```

<a id="sym-1202052"></a>

## SuperluminalProfiler::FAtModuleInit::FAtModuleInit

Source/Runtime/Core/Private/ProfilingDebugging/Windows/SuperluminalExternalProfiler.cpp, строка 85 · function

```
SuperluminalProfiler::FAtModuleInit::FAtModuleInit()
```

AST · строки 85–89

```
87 Объявляет — static TUniquePtr<SuperluminalExternalProfiler> ProfilerSuperluminal = MakeUnique<SuperluminalExternalProfiler>();
88 Вызывает ProfilerSuperluminal->Initialize()
```

<a id="sym-1202053"></a>

## VSPerfInitialize

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VSPerfExternalProfiler.cpp, строка 13 · prototype

```
bool VSPerfInitialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1202054"></a>

## VSPerfDeinitialize

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VSPerfExternalProfiler.cpp, строка 14 · prototype

```
void VSPerfDeinitialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1202055"></a>

## VsPerfStartProfile

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VSPerfExternalProfiler.cpp, строка 15 · prototype

```
bool VsPerfStartProfile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1202056"></a>

## VsPerfStopProfile

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VSPerfExternalProfiler.cpp, строка 16 · prototype

```
bool VsPerfStopProfile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1202057"></a>

## FVSPerfExternalProfiler::FVSPerfExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VSPerfExternalProfiler.cpp, строка 27 · function

```
FVSPerfExternalProfiler::FVSPerfExternalProfiler()
```

AST · строки 27–31

```
30 Вызывает IModularFeatures::Get().RegisterModularFeature( FExternalProfiler::GetFeatureName(), this )
```

<a id="sym-1202058"></a>

## FVSPerfExternalProfiler::~FVSPerfExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VSPerfExternalProfiler.cpp, строка 35 · function

```
FVSPerfExternalProfiler::~FVSPerfExternalProfiler()
```

AST · строки 35–39

```
37 Вызывает VSPerfDeinitialize()
38 Вызывает IModularFeatures::Get().UnregisterModularFeature( FExternalProfiler::GetFeatureName(), this )
```

<a id="sym-1202059"></a>

## FVSPerfExternalProfiler::FrameSync

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VSPerfExternalProfiler.cpp, строка 41 · function

```
void FVSPerfExternalProfiler::FrameSync()
```

AST · строки 41–44

```
42 Пустое тело функции.
```

<a id="sym-1202060"></a>

## FVSPerfExternalProfiler::GetProfilerName

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VSPerfExternalProfiler.cpp, строка 48 · function

```
const TCHAR * FVSPerfExternalProfiler::GetProfilerName() const
```

Возвращает результат TEXT с аргументами  "VSPerf" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает TEXT( "VSPerf" )
```

<a id="sym-1202061"></a>

## FVSPerfExternalProfiler::ProfilerPauseFunction

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VSPerfExternalProfiler.cpp, строка 55 · function

```
void FVSPerfExternalProfiler::ProfilerPauseFunction()
```

AST · строки 55–62

```
57 Объявляет — bool Result = VsPerfStopProfile();
58 Если (!Result)
```

<a id="sym-1202062"></a>

## FVSPerfExternalProfiler::ProfilerResumeFunction

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VSPerfExternalProfiler.cpp, строка 66 · function

```
void FVSPerfExternalProfiler::ProfilerResumeFunction()
```

AST · строки 66–73

```
68 Объявляет — bool Result = VsPerfStartProfile();
69 Если (!Result)
```

<a id="sym-1202063"></a>

## FVSPerfExternalProfiler::Initialize

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VSPerfExternalProfiler.cpp, строка 83 · function

```
bool FVSPerfExternalProfiler::Initialize()
```

Возвращает результат VSPerfInitialize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает VSPerfInitialize()
```

<a id="sym-1202064"></a>

## VSPerfProfiler::FAtModuleInit::FAtModuleInit

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VSPerfExternalProfiler.cpp, строка 95 · function

```
VSPerfProfiler::FAtModuleInit::FAtModuleInit()
```

AST · строки 95–102

```
97 Объявляет — static TUniquePtr<FVSPerfExternalProfiler> ProfilerVSPerf = MakeUnique<FVSPerfExternalProfiler>();
98 Если ( !ProfilerVSPerf->Initialize() )
100   Вызывает ProfilerVSPerf.Reset()
```

<a id="sym-1202065"></a>

## FVTuneExternalProfiler::FVTuneExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VTuneExternalProfiler.cpp, строка 32 · function

```
FVTuneExternalProfiler::FVTuneExternalProfiler()
```

AST · строки 32–39

```
33 Инициализирует — : DLLHandle( NULL ) , VTPause( NULL ) , VTResume( NULL )
38 Вызывает IModularFeatures::Get().RegisterModularFeature( FExternalProfiler::GetFeatureName(), this )
```

<a id="sym-1202066"></a>

## FVTuneExternalProfiler::~FVTuneExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VTuneExternalProfiler.cpp, строка 43 · function

```
FVTuneExternalProfiler::~FVTuneExternalProfiler()
```

AST · строки 43–51

```
45 Если ( DLLHandle != NULL )
47   Вызывает FPlatformProcess::FreeDllHandle( DLLHandle )
48   Записывает в DLLHandle значение NULL
50 Вызывает IModularFeatures::Get().UnregisterModularFeature( FExternalProfiler::GetFeatureName(), this )
```

<a id="sym-1202067"></a>

## FVTuneExternalProfiler::FrameSync

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VTuneExternalProfiler.cpp, строка 53 · function

```
void FVTuneExternalProfiler::FrameSync()
```

AST · строки 53–56

```
54 Пустое тело функции.
```

<a id="sym-1202068"></a>

## FVTuneExternalProfiler::GetProfilerName

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VTuneExternalProfiler.cpp, строка 60 · function

```
const TCHAR * FVTuneExternalProfiler::GetProfilerName() const
```

Возвращает результат TEXT с аргументами  "VTune" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает TEXT( "VTune" )
```

<a id="sym-1202069"></a>

## FVTuneExternalProfiler::ProfilerPauseFunction

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VTuneExternalProfiler.cpp, строка 67 · function

```
void FVTuneExternalProfiler::ProfilerPauseFunction()
```

Передаёт управление VTPause без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает VTPause()
```

<a id="sym-1202070"></a>

## FVTuneExternalProfiler::ProfilerResumeFunction

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VTuneExternalProfiler.cpp, строка 74 · function

```
void FVTuneExternalProfiler::ProfilerResumeFunction()
```

Передаёт управление VTResume без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает VTResume()
```

<a id="sym-1202071"></a>

## FVTuneExternalProfiler::StartScopedEvent

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VTuneExternalProfiler.cpp, строка 79 · function

```
void FVTuneExternalProfiler::StartScopedEvent(const struct FColor & Color,const TCHAR * Text)
```

AST · строки 79–93

```
81 Объявляет — uint32 Hash = FCrc::Strihash_DEPRECATED(Text);
83 Объявляет — TMap<uint32, __itt_string_handle *>& VTuneHandleMap = FVTunePerThreadHandleMap::Get().VTuneHandleMap;
85 Если (!VTuneHandleMap.Contains(Hash))
87   Вызывает VTuneHandleMap.Emplace(Hash, __itt_string_handle_createW(Text))
91 Объявляет — __itt_string_handle *Handle = VTuneHandleMap[Hash];
92 Вызывает __itt_task_begin(Domain, __itt_null, __itt_null, Handle)
```

<a id="sym-1202072"></a>

## FVTuneExternalProfiler::EndScopedEvent

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VTuneExternalProfiler.cpp, строка 95 · function

```
void FVTuneExternalProfiler::EndScopedEvent()
```

Передаёт управление __itt_task_end с аргументами Domain. Сам вызов записан как отдельная инструкция.

AST · строки 95–99

```
98 Вызывает __itt_task_end(Domain)
```

<a id="sym-1202073"></a>

## FVTuneExternalProfiler::SetThreadName

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VTuneExternalProfiler.cpp, строка 101 · function

```
void FVTuneExternalProfiler::SetThreadName(const TCHAR * Name)
```

Передаёт управление __itt_thread_set_name с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает __itt_thread_set_name(Name)
```

<a id="sym-1202074"></a>

## FVTuneExternalProfiler::Initialize

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VTuneExternalProfiler.cpp, строка 113 · function

```
bool FVTuneExternalProfiler::Initialize()
```

AST · строки 113–162

```
115 Вызывает check( DLLHandle == NULL )
118 Записывает в DLLHandle значение FPlatformProcess::GetDllHandle( TEXT( "VtuneApi.dll" ) )
119 Если ( DLLHandle == NULL )
122   Записывает в DLLHandle значение FPlatformProcess::GetDllHandle( TEXT( "VtuneApi32e.dll" ) )
124 Если ( DLLHandle != NULL )
129   Записывает в VTPause значение (VTPauseFunctionPtr)FPlatformProcess::GetDllExport( DLLHandle, TEXT( "VTPause" ) )
130   Если ( VTPause == NULL )
133     Записывает в VTPause значение (VTPauseFunctionPtr)FPlatformProcess::GetDllExport( DLLHandle, TEXT( "_VTPause@0" ) )
137   Записывает в VTResume значение (VTResumeFunctionPtr)FPlatformProcess::GetDllExport( DLLHandle, TEXT( "VTResume" ) )
138   Если ( VTResume == NULL )
141     Записывает в VTResume значение (VTResumeFunctionPtr)FPlatformProcess::GetDllExport( DLLHandle, TEXT( "_VTResume@0" ) )
145   Если ( VTPause == NULL || VTResume == NULL )
148     Вызывает FPlatformProcess::FreeDllHandle( DLLHandle )
149     Записывает в DLLHandle значение NULL
150     Записывает в VTPause значение NULL
151     Записывает в VTResume значение NULL
155   Если (DLLHandle != NULL)
157     Записывает в Domain значение __itt_domain_create(L"UE4Domain")
161 Возвращает DLLHandle != NULL
```

<a id="sym-1202075"></a>

## VTuneProfiler::FAtModuleInit::FAtModuleInit

Source/Runtime/Core/Private/ProfilingDebugging/Windows/VTuneExternalProfiler.cpp, строка 192 · function

```
VTuneProfiler::FAtModuleInit::FAtModuleInit()
```

AST · строки 192–199

```
194 Объявляет — static TUniquePtr<FVTuneExternalProfiler> ProfilerVTune = MakeUnique<FVTuneExternalProfiler>();
195 Если ( !ProfilerVTune->Initialize() )
197   Вызывает ProfilerVTune.Reset()
```

<a id="sym-1202076"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY(LogRaceDetector)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1202077"></a>

## __anon58bc3f480102

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 66 · function

```
__anon58bc3f480102(IConsoleVariable*)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — []
67 Вызывает UE::Sanitizer::RaceDetector::ToggleRaceDetectionUntil(UE::FTimeout(FTimespan::FromSeconds(GRaceDetectorActivate)))
```

<a id="sym-1202078"></a>

## __anon58bc3f480202

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 77 · function

```
__anon58bc3f480202(IConsoleVariable*)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — []
78 Вызывает UE::Sanitizer::RaceDetector::ToggleGlobalDetailedLog(GRaceDetectorGlobalDetailedLog)
```

<a id="sym-1202079"></a>

## __anon58bc3f480302

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 117 · function

```
__anon58bc3f480302(IConsoleVariable*)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — []
118 Записывает в GRaceDetectorHistoryLength значение FMath::Max(2, GRaceDetectorHistoryLength)
```

<a id="sym-1202080"></a>

## UE::Sanitizer::RaceDetector::ShouldInstrument

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 169 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::ShouldInstrument(FContext & Context)
```

AST · строки 169–172

```
171 Возвращает !!RaceDetectorActive && !Context.WinInstrumentationDepth && !Context.InstrumentationDepth && !bIsResettingShadow
```

<a id="sym-1202081"></a>

## UE::Sanitizer::RaceDetector::GetTlsValueFast

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 174 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void * UE::Sanitizer::RaceDetector::GetTlsValueFast(uint32 Value)
```

AST · строки 174–177

```
176 Возвращает (void*)__readgsqword(Value)
```

<a id="sym-1202082"></a>

## UE::Sanitizer::RaceDetector::GetThreadContext

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 179 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FContext * UE::Sanitizer::RaceDetector::GetThreadContext()
```

AST · строки 179–182

```
181 Возвращает (FContext*)GetTlsValueFast(ContextTLSValue)
```

<a id="sym-1202083"></a>

## UE::Sanitizer::RaceDetector::GetSyncObjectMemoryUsage

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 184 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint64 UE::Sanitizer::RaceDetector::GetSyncObjectMemoryUsage()
```

Возвращает результат Platform::SyncObjectAllocatorGetCommittedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает Platform::SyncObjectAllocatorGetCommittedSize()
```

<a id="sym-1202084"></a>

## UE::Sanitizer::RaceDetector::GetHistoryChunkMemoryUsage

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 189 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint64 UE::Sanitizer::RaceDetector::GetHistoryChunkMemoryUsage()
```

AST · строки 189–192

```
191 Возвращает HistoryChunkCount * sizeof(FHistoryChunk)
```

<a id="sym-1202085"></a>

## UE::Sanitizer::RaceDetector::GetCurrentCallstackLocation

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 197 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FCallstackLocation UE::Sanitizer::RaceDetector::GetCurrentCallstackLocation(FContext & Context)
```

Возвращает результат FCallstackLocation с аргументами Context.CurrentCallstack, Context.CurrentCallstackSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает FCallstackLocation(Context.CurrentCallstack, Context.CurrentCallstackSize)
```

<a id="sym-1202086"></a>

## UE::Sanitizer::RaceDetector::AddCallstackFrame

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 202 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::AddCallstackFrame(FContext & Context,void * ReturnAddress)
```

AST · строки 202–215

```
207 Если (Context.AccessHistory)
209   Вызывает Context.AccessHistory->AddFunctionEntry(ReturnAddress)
214 Записывает в Context.CurrentCallstack[Context.CurrentCallstackSize++] значение ReturnAddress
```

<a id="sym-1202087"></a>

## UE::Sanitizer::RaceDetector::RemoveCallstackFrame

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 217 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::RemoveCallstackFrame(FContext & Context)
```

AST · строки 217–227

```
221 Если (Context.AccessHistory)
223   Вызывает Context.AccessHistory->AddFunctionExit()
226 Операция — Context.CurrentCallstackSize--
```

<a id="sym-1202088"></a>

## UE::Sanitizer::RaceDetector::RegisterContext

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 229 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::RegisterContext(FContext & Context)
```

AST · строки 229–279

```
231 Вызывает check(Context.AccessHistory == nullptr)
232 Записывает в Context.AccessHistory значение new FAccessHistory()
234 Объявляет — TWriteScopeLock Scope(ContextMappingLock);
235 Записывает в Context.GlobalEpoch значение GlobalEpoch
236 Если (CurrentContextId < TNumericLimits<FContextId>::Max())
238   Записывает в Context.ContextId значение CurrentContextId++
240 Иначе
240   Если (FreeContexts.Num() > 0)
244     Записывает в Context.ContextId значение FreeContexts[0]
245     Вызывает FreeContexts.RemoveAt(0, EAllowShrinking::No)
248     Объявляет — TRefCountPtr<FContext> OldContext;
249     Вызывает ContextMapping.RemoveAndCopyValue(Context.ContextId, OldContext)
251     Если (OldContext->GlobalEpoch == Context.GlobalEpoch)
255       Вызывает Context.ClockBank.Acquire(OldContext->ClockBank, _ReturnAddress())
258     Если (Context.DetailedLogDepth || bDetailedLogGlobal)
260       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] Recycling contextid %d from old thread %d\n"), Context.ThreadId, Context.ContextId, OldContext->ThreadId)
263   Иначе
265     Вызывает UE_LOGF(LogRaceDetector, Fatal, "Too many threads active at once")
268 Если (Context.DetailedLogDepth || bDetailedLogGlobal)
270   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] Registered with contextid %d\n"), Context.ThreadId, Context.ContextId)
273 Записывает в Context.CurrentClock() значение FMath::Max(Context.StandbyClock, Context.CurrentClock())
275 Вызывает check(Context.ContextId != 0)
276 Вызывает ContextMapping.Add(Context.ContextId, &Context)
277 Вызывает Context.IncrementClock()
278 Вызывает check(Context.CurrentClock() > 0)
```

<a id="sym-1202089"></a>

## UE::Sanitizer::RaceDetector::ReleaseContext

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 281 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::ReleaseContext(FContext * Context)
```

AST · строки 281–303

```
283 Если (Context != nullptr)
285   Если (Context->InstrumentationDepth != 0)
287     Вызывает UE_LOGF(LogRaceDetector, Fatal, "Trying to release an instrumentation context still in use")
291   Если (Context->ContextId)
294     Записывает в Context->StandbyClock значение Context->CurrentClock()
298     Объявляет — TWriteScopeLock Scope(ContextMappingLock);
299     Вызывает FreeContexts.Push(Context->ContextId)
300     Записывает в Context->ContextId значение 0
```

<a id="sym-1202090"></a>

## UE::Sanitizer::RaceDetector::GetContextById

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 305 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES TRefCountPtr<FContext> UE::Sanitizer::RaceDetector::GetContextById(FContextId ContextId)
```

AST · строки 305–309

```
307 Объявляет — TWriteScopeLock Scope(ContextMappingLock);
308 Возвращает ContextMapping.FindRef(ContextId)
```

<a id="sym-1202091"></a>

## UE::Sanitizer::RaceDetector::GetContextByThreadId

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 311 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES TRefCountPtr<FContext> UE::Sanitizer::RaceDetector::GetContextByThreadId(uint32 ThreadId)
```

AST · строки 311–322

```
313 Объявляет — TWriteScopeLock Scope(ContextMappingLock);
314 Перебор — for (auto& [Key, Context] : ContextMapping)
316   Если (Context->ThreadId == ThreadId)
318     Возвращает Context
321 Возвращает nullptr
```

<a id="sym-1202092"></a>

## UE::Sanitizer::RaceDetector::GetAlignedAddress

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 324 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UPTRINT UE::Sanitizer::RaceDetector::GetAlignedAddress(UPTRINT Ptr)
```

AST · строки 324–327

```
326 Возвращает UPTRINT(Ptr) & ~UPTRINT(0b111)
```

<a id="sym-1202093"></a>

## UE::Sanitizer::RaceDetector::GetAlignedPointer

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 329 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void * UE::Sanitizer::RaceDetector::GetAlignedPointer(void * Ptr)
```

AST · строки 329–332

```
331 Возвращает (void*)GetAlignedAddress((UPTRINT)Ptr)
```

<a id="sym-1202094"></a>

## UE::Sanitizer::RaceDetector::GetShadowMemoryAddress

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 334 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UPTRINT UE::Sanitizer::RaceDetector::GetShadowMemoryAddress(UPTRINT Ptr)
```

AST · строки 334–347

```
336 Операция — static_assert(sizeof(FShadowMemory) <= sizeof(UPTRINT) * 4);
339 Если (Ptr >= ShadowMemoryEnd)
341   Обновляет Ptr операцией -= с ShadowMemorySize
344 Объявляет — UPTRINT Result = ShadowMemoryBase + (Ptr >> 3) * sizeof(FShadowMemory);
345 Вызывает RACEDETECTOR_CHECK(Result >= ShadowMemoryBase && Result < ShadowClockBase)
346 Возвращает Result
```

<a id="sym-1202095"></a>

## UE::Sanitizer::RaceDetector::GetShadowMemory

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 349 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FShadowMemory * UE::Sanitizer::RaceDetector::GetShadowMemory(UPTRINT Ptr)
```

Границы Ctags · строки 349–360

```
351 Объявляет — UPTRINT ShadowMemoryAddress = GetShadowMemoryAddress(Ptr);
355 Если (bIsDebuggerPresent)
357   Вызывает Platform::MapShadowMemory(ShadowMemoryAddress, sizeof(FShadowMemory))
359 Возвращает (FShadowMemory*)ShadowMemoryAddress
```

<a id="sym-1202096"></a>

## UE::Sanitizer::RaceDetector::GetShadowClockBankMemoryAddress

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 362 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UPTRINT UE::Sanitizer::RaceDetector::GetShadowClockBankMemoryAddress(UPTRINT Ptr)
```

AST · строки 362–375

```
364 Операция — static_assert(sizeof(FShadowClockBankSlot) <= sizeof(UPTRINT));
367 Если (Ptr >= ShadowMemoryEnd)
369   Обновляет Ptr операцией -= с ShadowMemorySize
372 Объявляет — UPTRINT Result = ShadowClockBase + (Ptr >> 3) * sizeof(FShadowClockBankSlot);
373 Вызывает RACEDETECTOR_CHECK(Result >= ShadowClockBase && Result < ShadowMemoryEnd)
374 Возвращает Result
```

<a id="sym-1202097"></a>

## UE::Sanitizer::RaceDetector::GetShadowClockBank

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 377 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FShadowClockBankSlot * UE::Sanitizer::RaceDetector::GetShadowClockBank(UPTRINT Ptr)
```

Границы Ctags · строки 377–386

```
379 Объявляет — UPTRINT ShadowMemoryAddress = GetShadowClockBankMemoryAddress(Ptr);
383 Вызывает Platform::MapShadowMemory(ShadowMemoryAddress, sizeof(FShadowClockBankSlot))
385 Возвращает (FShadowClockBankSlot*)ShadowMemoryAddress
```

<a id="sym-1202098"></a>

## UE::Sanitizer::RaceDetector::GetSyncObject

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 388 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FSyncObjectRef UE::Sanitizer::RaceDetector::GetSyncObject(FContext & Context,void * SyncAddr)
```

AST · строки 388–431

```
390 Объявляет — FShadowClockBankSlot* ClockBankSlot = GetShadowClockBank((UPTRINT)SyncAddr);
391 Объявляет — const UPTRINT Index = UPTRINT(SyncAddr) & 7;
392 Вызывает RACEDETECTOR_CHECK(Context.BankHazard == nullptr)
396 Цикл с условием — while (true)
398   Объявляет — FSyncObjectBank* LocalBank = ClockBankSlot->SyncObjectBank;
399   Если (LocalBank == nullptr)
401     Объявляет — FSyncObjectBank* NewObjectBank = new FSyncObjectBank();
403     Объявляет — FSyncObjectBank* OldObjectBank = (FSyncObjectBank*)FPlatformAtomics::InterlockedCompareExchangePointer((void**)&ClockBankSlot->SyncObjectBank, NewObjectBank, nullptr);
404     Если (OldObjectBank == nullptr)
408       Записывает в LocalBank значение NewObjectBank
409       Объявляет — FSyncObjectRef Result = FSyncObjectRef(LocalBank, LocalBank->GetSyncObject(Index));
410       Записывает в Context.BankHazard значение nullptr
411       Возвращает MoveTemp(Result)
416     Записывает в LocalBank значение OldObjectBank
419   Записывает в Context.BankHazard значение LocalBank
420   Вызывает Platform::AsymmetricThreadFenceLight()
424   Если (LocalBank == ClockBankSlot->SyncObjectBank)
426     Объявляет — FSyncObjectRef Result = FSyncObjectRef(LocalBank, LocalBank->GetSyncObject(Index));
427     Записывает в Context.BankHazard значение nullptr
428     Возвращает MoveTemp(Result)
```

<a id="sym-1202099"></a>

## UE::Sanitizer::RaceDetector::FreeMemoryRange

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 433 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FreeMemoryRange(void * Ptr,uint64 Size)
```

AST · строки 433–455

```
435 Если (!RaceDetectorActive || bIsResettingShadow)
437   Завершает вызов без значения
440 Объявляет — UPTRINT BankAddr = UPTRINT(Ptr) >> 3;
441 Объявляет — UPTRINT ShadowAddr = GetShadowMemoryAddress((UPTRINT)Ptr);
442 Цикл — for (uint64 Index = 0; Index < Size; Index += 8, ++BankAddr, ShadowAddr += sizeof(FShadowMemory))
445   Если (Platform::IsShadowMemoryMapped(ShadowAddr, sizeof(FShadowMemory)))
447     Объявляет — FShadowMemory* Shadow = (FShadowMemory*)ShadowAddr;
449     Записывает в Shadow->Accesses[0].RawValue значение 0
450     Записывает в Shadow->Accesses[1].RawValue значение 0
451     Записывает в Shadow->Accesses[2].RawValue значение 0
452     Записывает в Shadow->Accesses[3].RawValue значение 0
```

<a id="sym-1202100"></a>

## UE::Sanitizer::RaceDetector::GetOffsetInBytes

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 457 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint8 UE::Sanitizer::RaceDetector::GetOffsetInBytes(void * Ptr)
```

AST · строки 457–462

```
459 Объявляет — UPTRINT OriginalAddr = (UPTRINT)Ptr;
460 Объявляет — UPTRINT FinalAddr = OriginalAddr & ~UPTRINT(0b111);
461 Возвращает (uint8)(OriginalAddr - FinalAddr)
```

<a id="sym-1202101"></a>

## UE::Sanitizer::RaceDetector::ResetShadowMemory

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 464 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::ResetShadowMemory()
```

Передаёт управление Platform::UnmapShadowMemory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 464–467

```
466 Вызывает Platform::UnmapShadowMemory()
```

<a id="sym-1202102"></a>

## UE::Sanitizer::RaceDetector::WriteToLog

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 469 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::WriteToLog(FString && Msg)
```

AST · строки 469–473

```
471 Объявляет — TWriteScopeLock Lock(RaceReportsLock);
472 Вызывает RaceReports.Emplace(MoveTemp(Msg))
```

<a id="sym-1202103"></a>

## UE::Sanitizer::RaceDetector::FHistoryChunk::FHistoryChunk

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 475 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FHistoryChunk::FHistoryChunk()
```

Передаёт управление FPlatformAtomics::InterlockedIncrement с аргументами &HistoryChunkCount. Сам вызов записан как отдельная инструкция.

AST · строки 475–478

```
477 Вызывает FPlatformAtomics::InterlockedIncrement(&HistoryChunkCount)
```

<a id="sym-1202104"></a>

## UE::Sanitizer::RaceDetector::FHistoryChunk::InitStack

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 480 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FHistoryChunk::InitStack()
```

AST · строки 480–492

```
482 Объявляет — FContext* ContextPtr = (FContext*)GetTlsValueFast(ContextTLSValue);
483 Если (FContext::IsValid(ContextPtr))
485   Записывает в StartClock значение ContextPtr->CurrentClock()
486   Цикл — for (uint16 Index = 0; Index < ContextPtr->CurrentCallstackSize; ++Index)
488     Операция — new (Buffer + Offset) FHistoryEntryFunctionEntry(ContextPtr->CurrentCallstack[Index])
489     Обновляет Offset операцией += с sizeof(FHistoryEntryFunctionEntry)
```

<a id="sym-1202105"></a>

## UE::Sanitizer::RaceDetector::FHistoryChunk::~FHistoryChunk

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 494 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FHistoryChunk::~FHistoryChunk()
```

Передаёт управление FPlatformAtomics::InterlockedDecrement с аргументами &HistoryChunkCount. Сам вызов записан как отдельная инструкция.

AST · строки 494–497

```
496 Вызывает FPlatformAtomics::InterlockedDecrement(&HistoryChunkCount)
```

<a id="sym-1202106"></a>

## UE::Sanitizer::RaceDetector::ReportRace

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 500 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::ReportRace(FContext & Context,void * Pointer,const FMemoryAccess & CurrentAccess,const FMemoryAccess & RacingAccess)
```

AST с фрагментами · строки 500–670

```
502 Объявляет — TRefCountPtr<FContext> RacingContext = GetContextById(RacingAccess.ContextId);
504 Если (!RacingContext.IsValid())
506   Завершает вызов без значения
509 Объявляет — FCallstackLocation FirstLocation = GetCurrentCallstackLocation(Context);
511 Объявляет — const uint32 FirstThreadId = Context.ThreadId;
512 Объявляет — const uint32 SecondThreadId = RacingContext->ThreadId;
515 Объявляет — FCallstackLocation SecondLocation;
516 Объявляет — const void* AlignedPointer = GetAlignedPointer(Pointer);
517 Объявляет — FAccessHistory& SecondAccessHistory = *RacingContext->AccessHistory;
518 Объявляет — FClockRange HistoryRange;
519 Объявляет — bool bFoundLocation = SecondAccessHistory.ResolveAccess(Context, AlignedPointer, RacingAccess, SecondLocation, HistoryRange);
525 Объявляет — LowLevelTasks::Private::FOversubscriptionAllowedScope AllowOversubscription(false);
527 Если (RaceCallbackFn)
529   Объявляет — FFullLocation FirstFullLocation = FirstLocation.GetFullLocation();
530   Объявляет — FFullLocation SecondFullLocation = SecondLocation.GetFullLocation();
531   Вызывает RaceCallbackFn.GetValue()((UPTRINT)Pointer, FirstThreadId, SecondThreadId, FirstFullLocation, SecondFullLocation)
533 Иначе
535   Если (!bFoundLocation && GRaceDetectorIgnoreRaceWithoutSecondStack)
537     Завершает вызов без значения
540   Если (GRaceDetectorFilterDuplicates)
542     Объявляет — uint64 FirstLocationLastFrame = FirstLocation.GetLastFrame();
543     Объявляет — uint64 SecondLocationLastFrame = SecondLocation.GetLastFrame();
544     Объявляет — uint64 LocationHash = FirstLocationLastFrame ^ SecondLocationLastFrame;
545     Объявляет — bool bAlreadyFound = false;
547     Объявляет — TWriteScopeLock Lock(RaceHashesLock);
548     Вызывает RaceHashes.FindOrAdd(LocationHash, &bAlreadyFound)
550     Если (bAlreadyFound)
552       Завершает вызов без значения
556   Если (GRaceDetectorFilterOtherThreads && Context.bAlwaysReport != true && RacingAccess.bAlwaysReport != true)
560     Завершает вызов без значения
563   Объявляет — void* LowLimit = 0;
563   Объявляет — void *HighLimit = 0;
564   Вызывает Platform::GetCurrentThreadStackLimits(&LowLimit, &HighLimit)
565   Объявляет — bool bIsRaceOnStack = false;
566   Если (Pointer >= LowLimit && Pointer < HighLimit)
568     Записывает в bIsRaceOnStack значение true
571   Объявляет — FFullLocation FirstFullLocation = FirstLocation.GetFullLocation();
572   Объявляет — FFullLocation SecondFullLocation = SecondLocation.GetFullLocation();
574   Объявляет — FString FirstThreadName;
575   Объявляет — FString SecondThreadName;
576   Объявляет — bool bNeedResolve = true;
577   Вызывает FThreadManager::Get().ForEachThread( [&](uint32, FRunnableThread*) { // GetThreadName is not thread-safe when a thread is exiting since it just sends us a reference to the string // which can be deleted once the lock is not held. So resolve the names while inside ForEachThread // since it maintains the lock while we copy the thread names. This is just a workaround until GetThreadName // can be fixed. if (bNeedResolve) { FirstThreadName = FThreadManager::Get().GetThreadName(FirstThreadId); SecondThreadName = FThreadManager::Get().GetThreadName(SecondThreadId); bNeedResolve = false; } } )
593   Объявляет — FString NotFoundMessage;
594   Если (!bFoundLocation)
596     Записывает в NotFoundMessage значение FString::Printf( TEXT("Location not found in access history.\n") TEXT("Number of history blocks recycled: %llu\n") TEXT("History range: clock %d to %d\n") TEXT("Last recycle: %.02f seconds ago"), SecondAccessHistory.RecycleCount, HistoryRange.First, HistoryRange.Last, FPlatformTime::Seconds() - SecondAccessHistory.LastRecycle )
607   Объявляет — FClock LastSyncClock = Context.ClockBank.Get(RacingAccess.ContextId);
608   Объявляет — FFullLocation LastSyncLocation = Context.ClockBank.GetLocation(RacingAccess.ContextId).GetFullLocation();
610   Объявляет — const int32 Alignment = FMath::Max3(FirstFullLocation.GetAlignment(), LastSyncLocation.GetAlignment(), SecondFullLocation.GetAlignment());
612   Объявляет — TStringBuilder<4096> Report;
613   Вызывает Report.Appendf( TEXT("=========================================") LINE_TERMINATOR TEXT("WARNING: RaceDetector: data race detected") LINE_TERMINATOR TEXT("%s%s of size %d at %p %smade at clock %lu by thread %s (%d) which is now at clock %lu:") LINE_TERMINATOR TEXT("%s") LINE_TERMINATOR TEXT("Previous %s%s of size %d at %p at clock %lu by thread %s (%d %s) which is now at clock %lu:") LINE_TERMINATOR TEXT("%s") LINE_TERMINATOR TEXT("Last known sync clock between both threads is %lu:") LINE_TERMINATOR TEXT("%s") LINE_TERMINATOR TEXT("=========================================") LINE_TERMINATOR, AccessTypeToString(CurrentAccess.AccessType), (CurrentAccess.AccessType & EMemoryAccessType::ACCESS_TYPE_VPTR) ? TEXT(" (vptr)") : TEXT(""), CurrentAccess.GetSize(), (void*)((UPTRINT)AlignedPointer + CurrentAccess.GetOffset()), bIsRaceOnStack ? TEXT("(Stack) ") : TEXT(""), CurrentAccess.Clock, *FirstThreadName, FirstThreadId, Context.CurrentClock(), *FirstFullLocation.ToString(Alignment), AccessTypeToString(RacingAccess.AccessType), (RacingAccess.AccessType& EMemoryAccessType::ACCESS_TYPE_VPTR) ? TEXT(" (vptr)") : TEXT(""), RacingAccess.GetSize(), (void*)((UPTRINT)AlignedPointer + RacingAccess.GetOffset()), RacingAccess.Clock, *SecondThreadName, SecondThreadId, Platform::IsThreadAlive(SecondThreadId) ? TEXT("alive") : TEXT("exited"), RacingContext->CurrentClock(), bFoundLocation ? *SecondFullLocation.ToString(Alignment) : *NotFoundMessage, LastSyncClock, *LastSyncLocation.ToString(Alignment) )
647   Вызывает FPlatformMisc::LowLevelOutputDebugString(Report.ToString())
651   Вызывает WriteToLog(Report.ToString())
654 Если (GRaceDetectorBreakOnRace && FPlatformMisc::IsDebuggerPresent())
656   Если ((GRaceDetectorBreakOnRace == 3 && !Context.DetailedLogDepth) || (GRaceDetectorBreakOnRace == 4 && bFoundLocation))
659     Завершает вызов без значения
663   Если (GRaceDetectorBreakOnRace == 1)
665     Записывает в GRaceDetectorBreakOnRace значение 0
668   Вызывает PLATFORM_BREAK()
```

<a id="sym-1202107"></a>

## UE::Sanitizer::RaceDetector::ReportRace::__anon58bc3f480402

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 579 · function

```
UE::Sanitizer::RaceDetector::ReportRace::__anon58bc3f480402(uint32, FRunnableThread*)
```

Лямбда AST · строки 579–590

```
578 Захват лямбды — [&]
584 Если (bNeedResolve)
586   Записывает в FirstThreadName значение FThreadManager::Get().GetThreadName(FirstThreadId)
587   Записывает в SecondThreadName значение FThreadManager::Get().GetThreadName(SecondThreadId)
588   Записывает в bNeedResolve значение false
```

<a id="sym-1202108"></a>

## UE::Sanitizer::RaceDetector::SetRaceCallbackFn

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 672 · function

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::SetRaceCallbackFn(TRaceCallbackFn CallbackFn)
```

Выполняет присваивание RaceCallbackFn из CallbackFn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 672–675

```
674 Записывает в RaceCallbackFn значение CallbackFn
```

<a id="sym-1202109"></a>

## UE::Sanitizer::RaceDetector::ResetRaceCallbackFn

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 677 · function

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::ResetRaceCallbackFn()
```

Передаёт управление RaceCallbackFn.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 677–680

```
679 Вызывает RaceCallbackFn.Reset()
```

<a id="sym-1202110"></a>

## UE::Sanitizer::RaceDetector::InstrumentAccess

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 682 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::InstrumentAccess(FContext & Context,void * Ptr,uint8 Size,EMemoryAccessType AccessType,FAtomicMemoryOrder Order,void * ReturnAddress,const TCHAR * OpName,bool & bHasAddedStack)
```

AST с фрагментами · строки 682–854

```
685 Вызывает RACEDETECTOR_CHECK(Size <= 8 && GetShadowMemoryAddress((UPTRINT)Ptr) == GetShadowMemoryAddress((UPTRINT)Ptr + Size - 1))
691 Объявляет — FShadowMemory* Shadow = GetShadowMemory((UPTRINT)Ptr);
694 Объявляет — FMemoryAccess* S = Shadow->Accesses;
697 Вызывает FPlatformMisc::PrefetchBlock(S, sizeof(Shadow->Accesses))
701 Если (Context.ContextId == 0)
703   Вызывает RegisterContext(Context)
706 Объявляет — const uint32 Epoch = GlobalEpoch;
707 Объявляет — const uint8 Offset = GetOffsetInBytes(Ptr);
710 Объявляет — const FMemoryAccess CurrentAccess(Context.ContextId, Context.CurrentClock(), Offset, Size, AccessType, Context.bAlwaysReport);
714 Если (UNLIKELY(Context.DetailedLogDepth || bDetailedLogGlobal))
716   Если (DetailedLogAddress == nullptr || DetailedLogAddress == Ptr)
719     Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("[%d] %s / %s of size %d offset %d (%s) at %p (ctx:%d clk:%u)") TEXT(" S0 a:%d s:%d o:%d ctx:%d clk:%u") TEXT(" S1 a:%d s:%d o:%d ctx:%d clk:%u") TEXT(" S2 a:%d s:%d o:%d ctx:%d clk:%u") TEXT(" S3 a:%d s:%d o:%d ctx:%d clk:%u\n"), Context.ThreadId, OpName, AccessTypeToString(AccessType), Size, Offset, LexToString(Order), Ptr, CurrentAccess.ContextId, CurrentAccess.Clock, S[0].AccessType, S[0].GetSize(), S[0].GetOffset(), S[0].ContextId, S[0].Clock, S[1].AccessType, S[1].GetSize(), S[1].GetOffset(), S[1].ContextId, S[1].Clock, S[2].AccessType, S[2].GetSize(), S[2].GetOffset(), S[2].ContextId, S[2].Clock, S[3].AccessType, S[3].GetSize(), S[3].GetOffset(), S[3].ContextId, S[3].Clock )
744 Если (S[0].RawValue == CurrentAccess.RawValue || S[1].RawValue == CurrentAccess.RawValue || S[2].RawValue == CurrentAccess.RawValue || S[3].RawValue == CurrentAccess.RawValue)
750   Завершает вызов без значения
753 Если (!bHasAddedStack)
755   Вызывает AddCallstackFrame(Context, ReturnAddress)
756   Записывает в bHasAddedStack значение true
761 Вызывает Context.AccessHistory->AddMemoryAccess(GetAlignedPointer(Ptr), CurrentAccess)
763 Объявляет — bool bSaveNeeded = true;
764 Объявляет — FMemoryAccess PreviousAccess;
767 Цикл — for (int32 Index = 0; Index < 4; ++Index)
769   Объявляет — uint64& RawValue = Shadow->Accesses[Index].RawValue;
772   Записывает в PreviousAccess.RawValue значение RawValue
776   Если (PreviousAccess.AccessType == EMemoryAccessType::ACCESS_TYPE_INVALID)
778     Если (bSaveNeeded)
781       Записывает в RawValue значение CurrentAccess.RawValue
783     Завершает вызов без значения
787   Вызывает RACEDETECTOR_CHECK(PreviousAccess.RawValue != CurrentAccess.RawValue)
792   Если (!(CurrentAccess.Access & PreviousAccess.Access))
794     Переходит к следующей итерации — continue;
798   Если (PreviousAccess.ContextId == CurrentAccess.ContextId)
802     Если (bSaveNeeded && (CurrentAccess.Clock > PreviousAccess.Clock || PreviousAccess.bIsAtomic > CurrentAccess.bIsAtomic || CurrentAccess.bIsWrite > PreviousAccess.bIsWrite))
807       Записывает в RawValue значение CurrentAccess.RawValue
808       Записывает в bSaveNeeded значение false
810     Переходит к следующей итерации — continue;
814   Объявляет — const bool bBothRead = !(PreviousAccess.bIsWrite | CurrentAccess.bIsWrite);
815   Объявляет — const bool bBothAtomic = PreviousAccess.bIsAtomic & CurrentAccess.bIsAtomic;
816   Если (bBothRead | bBothAtomic)
818     Переходит к следующей итерации — continue;
823   Объявляет — FClock Clock = Context.ClockBank.Get(PreviousAccess.ContextId);
824   Если (Clock >= PreviousAccess.Clock)
826     Переходит к следующей итерации — continue;
831   Объявляет — bool bWonReportingRace = FPlatformAtomics::InterlockedExchange((volatile int64*)&Shadow->Accesses[0].RawValue, 0);
832   Записывает в Shadow->Accesses[1].RawValue значение 0
833   Записывает в Shadow->Accesses[2].RawValue значение 0
834   Записывает в Shadow->Accesses[3].RawValue значение 0
839   Если (bWonReportingRace && RaceDetectorActive && Epoch == GlobalEpoch && !bIsResettingShadow)
841     Вызывает ReportRace(Context, Ptr, CurrentAccess, PreviousAccess)
845   Завершает вызов без значения
848 Если (bSaveNeeded)
852   Записывает в Shadow->Accesses[Context.AccessHistory->GetOffset() & 3].RawValue значение CurrentAccess.RawValue
```

<a id="sym-1202111"></a>

## UE::Sanitizer::RaceDetector::InstrumentAccessPreamble

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 857 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::InstrumentAccessPreamble(FContext & Context,UPTRINT Ptr,uint32 Size,EMemoryAccessType AccessType,FAtomicMemoryOrder Order,void * ReturnAddress,const TCHAR * OpName,bool & bHasAddedCallstackFrame)
```

AST · строки 857–878

```
859 Объявляет — UPTRINT AdjustedSize = FMath::Min((UPTRINT)Size, GetAlignedAddress(Ptr) + 8 - Ptr);
860 Вызывает InstrumentAccess(Context, (void*)Ptr, static_cast<uint8>(AdjustedSize), AccessType, Order, ReturnAddress, OpName, bHasAddedCallstackFrame)
861 Обновляет Ptr операцией += с AdjustedSize
862 Обновляет Size операцией -= с AdjustedSize
864 Если (Size)
866   Цикл с условием — while (Size >= 8)
868     Вызывает InstrumentAccess(Context, (void*)Ptr, static_cast<uint8>(8), AccessType, Order, ReturnAddress, OpName, bHasAddedCallstackFrame)
869     Обновляет Ptr операцией += с 8
870     Обновляет Size операцией -= с 8
873   Если (Size)
875     Вызывает InstrumentAccess(Context, (void*)Ptr, static_cast<uint8>(Size), AccessType, Order, ReturnAddress, OpName, bHasAddedCallstackFrame)
```

<a id="sym-1202112"></a>

## UE::Sanitizer::RaceDetector::InstrumentAtomicAccess

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 881 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::InstrumentAtomicAccess(FContext & Context,void * AtomicAddr,uint8 Size,EMemoryAccessType AccessType,FAtomicMemoryOrder Order,AtomicOpType && AtomicOp,void * ReturnAddress,const TCHAR * OpName,bool & bHasAddedCallstackFrame)
```

AST · строки 881–912

```
883 Вызывает RACEDETECTOR_CHECK(FMath::Min((UPTRINT)Size, GetAlignedAddress((UPTRINT)AtomicAddr) + 8 - (UPTRINT)AtomicAddr) == (UPTRINT)Size)
885 Вызывает InstrumentAccess(Context, AtomicAddr, Size, AccessType, Order, ReturnAddress, OpName, bHasAddedCallstackFrame)
886 Если (IsAtomicOrderRelaxed(Order))
888   Вызывает AtomicOp()
889   Завершает вызов без значения
892 Объявляет — FSyncObjectRef Atomic = GetSyncObject(Context, AtomicAddr);
894 Если (AccessType == ACCESS_TYPE_ATOMIC_READ_WRITE && IsAtomicOrderAcquireRelease(Order))
896   Вызывает Atomic->SyncAcquireRelease(Context, AtomicOp, ReturnAddress, AtomicAddr, OpName)
898 Иначе
898   Если ((AccessType & ACCESS_TYPE_ATOMIC_READ) == ACCESS_TYPE_ATOMIC_READ && IsAtomicOrderAcquire(Order))
900     Вызывает Atomic->SyncAcquire(Context, AtomicOp, ReturnAddress, AtomicAddr, OpName)
902   Иначе
902     Если ((AccessType & ACCESS_TYPE_ATOMIC_WRITE) == ACCESS_TYPE_ATOMIC_WRITE && IsAtomicOrderRelease(Order))
904       Вызывает Atomic->SyncRelease(Context, AtomicOp, ReturnAddress, AtomicAddr, OpName)
906     Иначе
908       Вызывает checkf(false, TEXT("Unexpected memory order"))
911 Вызывает Context.IncrementClock()
```

<a id="sym-1202113"></a>

## UE::Sanitizer::RaceDetector::InstrumentAtomicAccess

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 915 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::InstrumentAtomicAccess(FContext & Context,void * AtomicAddr,uint8 Size,EMemoryAccessType AccessType,FAtomicMemoryOrder SuccessOrder,FAtomicMemoryOrder FailureOrder,AtomicOpType && AtomicOp,void * ReturnAddress,const TCHAR * OpName,bool & bHasAddedCallstackFrame)
```

AST с фрагментами · строки 915–935

```
917 Вызывает RACEDETECTOR_CHECK(FMath::Min((UPTRINT)Size, GetAlignedAddress((UPTRINT)AtomicAddr) + 8 - (UPTRINT)AtomicAddr) == (UPTRINT)Size)
919 Если (IsAtomicOrderRelaxed(SuccessOrder) && IsAtomicOrderRelaxed(FailureOrder))
922   Вызывает InstrumentAccess(Context, AtomicAddr, Size, AccessType, SuccessOrder, ReturnAddress, OpName, bHasAddedCallstackFrame)
924   Вызывает AtomicOp()
926 Иначе
928   Вызывает GetSyncObject(Context, AtomicAddr)->SyncWithFailureSupport(Context, AtomicOp, AccessType, SuccessOrder, FailureOrder, ReturnAddress, AtomicAddr, OpName, [&Context, AtomicAddr, Size, AccessType, ReturnAddress, &SuccessOrder, OpName, &bHasAddedCallstackFrame](FAtomicMemoryOrder ActualOrder) INSTRUMENTATION_FUNCTION_ATTRIBUTES { InstrumentAccess(Context, AtomicAddr, Size, AccessType, ActualOrder, ReturnAddress, OpName, bHasAddedCallstackFrame); } )
```

<a id="sym-1202114"></a>

## UE::Sanitizer::RaceDetector::InstrumentAtomicAccess::__anon58bc3f480502

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 930 · function

```
UE::Sanitizer::RaceDetector::InstrumentAtomicAccess::__anon58bc3f480502(FAtomicMemoryOrder ActualOrder)
```

Лямбда AST · строки 930–932

```
929 Захват лямбды — [&Context, AtomicAddr, Size, AccessType, ReturnAddress, &SuccessOrder, OpName, &bHasAddedCallstackFrame]
931 Вызывает InstrumentAccess(Context, AtomicAddr, Size, AccessType, ActualOrder, ReturnAddress, OpName, bHasAddedCallstackFrame)
```

<a id="sym-1202115"></a>

## UE::Sanitizer::RaceDetector::DumpContext

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 937 · function

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::DumpContext()
```

AST · строки 937–958

```
939 Объявляет — FInstrumentationScope InstrumentationScope;
940 Объявляет — FContext& Context = EnsureCurrentContext();
942 Объявляет — TStringBuilder<4096> OtherClocks;
943 Цикл — for (FContextId ContextId = 0; ContextId < 256; ++ContextId)
945   Если (Context.ClockBank.Get(ContextId) != 0)
947     Вызывает OtherClocks.Appendf(TEXT("[%d=%d]"), ContextId, Context.ClockBank.Get(ContextId))
951 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("Thread %s (%d), context %d, clock %d, other clocks %s\n"), *FThreadManager::Get().GetThreadName(Context.ThreadId), Context.ThreadId, Context.ContextId, Context.CurrentClock(), *OtherClocks.ToString())
```

<a id="sym-1202116"></a>

## UE::Sanitizer::RaceDetector::DumpContextDetailed

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 960 · function

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::DumpContextDetailed()
```

AST · строки 960–985

```
962 Объявляет — FInstrumentationScope InstrumentationScope;
963 Объявляет — FContext& Context = EnsureCurrentContext();
965 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("Thread %s (%d), context %d, clock %d\n"), *FThreadManager::Get().GetThreadName(Context.ThreadId), Context.ThreadId, Context.ContextId, Context.CurrentClock() )
973 Цикл — for (FContextId ContextId = 0; ContextId < 256; ++ContextId)
975   Если (Context.ClockBank.Get(ContextId) != 0)
977     Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("  [%d=%d]\n%s\n"), ContextId, Context.ClockBank.Get(ContextId), *Context.ClockBank.GetLocation(ContextId).GetFullLocation().ToString() )
```

<a id="sym-1202117"></a>

## UE::Sanitizer::RaceDetector::UnhookInstrumentation

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 987 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::UnhookInstrumentation()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202215)

<a id="sym-1202118"></a>

## UE::Sanitizer::RaceDetector::HookInstrumentation

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 988 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::HookInstrumentation()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202213)

<a id="sym-1202119"></a>

## UE::Sanitizer::RaceDetector::GatherBankHazards

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 990 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES TSet<FSyncObjectBank * > UE::Sanitizer::RaceDetector::GatherBankHazards()
```

AST · строки 990–1005

```
993 Вызывает Platform::AsymmetricThreadFenceHeavy()
995 Объявляет — TSet<FSyncObjectBank*> Hazards;
996 Объявляет — TReadScopeLock Scope(ContextMappingLock);
997 Перебор — for (auto& Pair : ContextMapping)
999   Если (FSyncObjectBank* BankHazard = Pair.Value->BankHazard)
1001     Вызывает Hazards.Add(BankHazard)
1004 Возвращает Hazards
```

<a id="sym-1202120"></a>

## UE::Sanitizer::RaceDetector::ResetShadow

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1008 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::ResetShadow()
```

AST с фрагментами · строки 1008–1073

```
1010 Объявляет — static UE::FMutex Lock;
1011 Если (!Lock.TryLock())
1013   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] Skip duplicate reset shadow\n"), Platform::GetCurrentThreadId())
1014   Завершает вызов без значения
1016 Операция — ON_SCOPE_EXIT { Lock.Unlock(); }
1022 Объявляет — UE::TUniqueLock ScopeLock(Mutex);
1024 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] Reset Shadow Memory Started\n"), Platform::GetCurrentThreadId())
1026 Вызывает FPlatformAtomics::InterlockedExchange((volatile int8*)&bIsResettingShadow, (int8)1)
1027 Записывает в bIsResettingShadowThread значение true
1029 Если (RaceDetectorActive)
1031   Вызывает UnhookInstrumentation()
1034 Вызывает ResetShadowMemory()
1038 Цикл с условием — while (true)
1040   Объявляет — TSet<FSyncObjectBank*> Hazards = GatherBankHazards();
1041   Если (Hazards.Num() == 0)
1043     Выходит из ближайшего цикла или switch — break;
1045   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] Waiting for %d hazard pointers to clear\n"), Platform::GetCurrentThreadId(), Hazards.Num())
1046   Вызывает FPlatformProcess::Yield()
1052 Цикл с условием — while (Platform::SyncObjectAllocatorGetRefCount() > 0)
1054   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] Waiting for %d sync object refs to drain\n"), Platform::GetCurrentThreadId(), Platform::SyncObjectAllocatorGetRefCount())
1055   Вызывает FPlatformProcess::Yield()
1059 Вызывает Platform::SyncObjectAllocatorReset()
1060 Вызывает FSyncObject::ResetObjectCount()
1061 Вызывает FSyncObjectBank::ResetObjectCount()
1063 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] Reset Shadow Memory Ended\n"), Platform::GetCurrentThreadId())
1065 Если (RaceDetectorActive)
1067   Операция — GlobalEpoch++
1069   Вызывает HookInstrumentation()
1071 Записывает в bIsResettingShadow значение false
1072 Записывает в bIsResettingShadowThread значение false
```

<a id="sym-1202121"></a>

## UE::Sanitizer::RaceDetector::HandleReports

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1077 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::HandleReports()
```

AST · строки 1077–1102

```
1079 Объявляет — TArray<FString> LocalReports;
1081 Объявляет — TWriteScopeLock Lock(RaceReportsLock);
1082 Записывает в LocalReports значение MoveTemp(RaceReports)
1085 Если (LocalReports.Num())
1087   Если (RaceDetectorLog == nullptr)
1089     Объявляет — const FString LogDir = GIsBuildMachine ? FPaths::Combine(*FPaths::EngineDir(), TEXT("Programs"), TEXT("AutomationTool"), TEXT("Saved"), TEXT("Logs")) : FPaths::ProjectLogDir();
1090     Объявляет — const FString StateLogOutputFilename = FPaths::Combine(LogDir, TEXT("Sanitizer"), FString::Printf(TEXT("RaceDetector-%08x-%s.log"), FPlatformProcess::GetCurrentProcessId(), *FDateTime::Now().ToIso8601().Replace(TEXT(":"), TEXT("."))));
1092     Записывает в RaceDetectorLog значение TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*StateLogOutputFilename, FILEWRITE_AllowRead))
1095   Перебор — for (FString& Report : LocalReports)
1097     Вызывает RaceDetectorLog->Serialize(TCHAR_TO_ANSI(*Report), Report.Len())
1100   Вызывает RaceDetectorLog->Flush()
```

<a id="sym-1202122"></a>

## UE::Sanitizer::RaceDetector::CheckGracePeriod

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1104 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::CheckGracePeriod()
```

AST · строки 1104–1110

```
1106 Если (GlobalEpoch == GracePeriodEpoch && GracePeriodTimeout.IsExpired())
1108   Вызывает ToggleRaceDetection(false)
```

<a id="sym-1202123"></a>

## UE::Sanitizer::RaceDetector::SanitizerThreadRun

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1112 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::SanitizerThreadRun(volatile bool & bContinue)
```

AST · строки 1112–1164

```
1114 Объявляет — FInstrumentationScope Scope;
1116 Объявляет — bool bWasDebuggerPresent = false;
1117 Объявляет — int32 MemoryUsageStatIterations = 0;
1118 Цикл с условием — while (bContinue)
1120   Вызывает Platform::SleepMS(1000)
1122   Записывает в bIsDebuggerPresent значение Platform::IsDebuggerPresent()
1123   Если (bIsDebuggerPresent && !bWasDebuggerPresent)
1125     Вызывает Platform::HideFirstChanceExceptionInVisualStudio()
1127   Записывает в bWasDebuggerPresent значение bIsDebuggerPresent
1129   Вызывает HandleReports()
1131   Вызывает CheckGracePeriod()
1133   Если (RaceDetectorActive)
1135     Если (RaceDetectorTimeout.IsExpired())
1137       Вызывает ToggleRaceDetection(false)
1138       Переходит к следующей итерации — continue;
1141     Объявляет — double ShadowMemoryUsage = double(Platform::GetShadowMemoryUsage()) / (1024 *1024 *1024);
1142     Объявляет — double SyncObjectMemoryUsage = double(GetSyncObjectMemoryUsage()) / (1024 * 1024 * 1024);
1143     Объявляет — double HistoryChunkMemoryUsage = double(GetHistoryChunkMemoryUsage()) / (1024 * 1024 * 1024);
1145     Если (++MemoryUsageStatIterations > 10)
1147       Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("Sanitizer Memory Usage (Shadow : %.04f GB, SyncObjects : %.04f GB, History : %.04f GB)\n"), ShadowMemoryUsage, SyncObjectMemoryUsage, HistoryChunkMemoryUsage )
1153       Записывает в MemoryUsageStatIterations значение 0
1156     Если (GRaceDetectorMaxMemoryUsage && (SyncObjectMemoryUsage + ShadowMemoryUsage) > GRaceDetectorMaxMemoryUsage)
1158       Вызывает ResetShadow()
1163 Вызывает HandleReports()
```

<a id="sym-1202124"></a>

## UE::Sanitizer::RaceDetector::Platform::ThrottleMemoryAccessesDuringShadowReset

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1166 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::ThrottleMemoryAccessesDuringShadowReset()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202308)

<a id="sym-1202125"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::SAFE_OPERATOR_NEW_DELETE

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1180 · prototype

```
UE::Sanitizer::RaceDetector::FMallocInstrumentation::SAFE_OPERATOR_NEW_DELETE()
```

[Одноимённые определения макроса](macros.md#macro-1759)

<a id="sym-1202126"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::FMallocInstrumentation

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1182 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FMallocInstrumentation::FMallocInstrumentation(FMalloc * InMalloc)
```

Границы Ctags · строки 1182–1186

```
1185 Вызывает checkf(InnerMalloc, TEXT("FMallocInstrumentation is used without a valid malloc!"))
```

<a id="sym-1202127"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::InitializeStatsMetadata

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1188 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FMallocInstrumentation::InitializeStatsMetadata()
```

AST · строки 1188–1192

```
1190 Объявляет — FInstrumentationScope Scope;
1191 Вызывает InnerMalloc->InitializeStatsMetadata()
```

<a id="sym-1202128"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::Malloc

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1194 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void * UE::Sanitizer::RaceDetector::FMallocInstrumentation::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 1194–1203

```
1196 Объявляет — FInstrumentationScope Scope;
1200 Вызывает Platform::ThrottleMemoryAccessesDuringShadowReset()
1202 Возвращает InnerMalloc->Malloc(Size, Alignment)
```

<a id="sym-1202129"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::Realloc

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1205 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void * UE::Sanitizer::RaceDetector::FMallocInstrumentation::Realloc(void * InPtr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 1205–1241

```
1207 Объявляет — FInstrumentationScope Scope;
1208 Если (!RaceDetectorActive)
1210   Возвращает InnerMalloc->Realloc(InPtr, NewSize, Alignment)
1215 Вызывает Platform::ThrottleMemoryAccessesDuringShadowReset()
1218 Объявляет — void* NewPtr = nullptr;
1219 Если (NewSize)
1221   Записывает в NewPtr значение InnerMalloc->Malloc(NewSize, Alignment)
1224 Если (InPtr)
1226   Объявляет — SIZE_T OldSize = 0;
1227   Вызывает InnerMalloc->GetAllocationSize(InPtr, OldSize)
1229   Если (OldSize)
1231     Если (NewPtr)
1233       Вызывает FMemory::Memcpy(NewPtr, InPtr, FMath::Min(OldSize, NewSize))
1235     Вызывает FreeMemoryRange(InPtr, OldSize)
1237   Вызывает InnerMalloc->Free(InPtr)
1240 Возвращает NewPtr
```

<a id="sym-1202130"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::Free

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1243 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FMallocInstrumentation::Free(void * Ptr)
```

AST · строки 1243–1258

```
1245 Объявляет — FInstrumentationScope Scope;
1249 Вызывает Platform::ThrottleMemoryAccessesDuringShadowReset()
1251 Объявляет — SIZE_T Size = 0;
1252 Вызывает InnerMalloc->GetAllocationSize(Ptr, Size)
1253 Если (Ptr && Size)
1255   Вызывает FreeMemoryRange(Ptr, Size)
1257 Возвращает InnerMalloc->Free(Ptr)
```

<a id="sym-1202131"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::QuantizeSize

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1260 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES SIZE_T UE::Sanitizer::RaceDetector::FMallocInstrumentation::QuantizeSize(SIZE_T Count,uint32 Alignment)
```

AST · строки 1260–1264

```
1262 Объявляет — FInstrumentationScope Scope;
1263 Возвращает InnerMalloc->QuantizeSize(Count, Alignment)
```

<a id="sym-1202132"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::UpdateStats

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1266 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FMallocInstrumentation::UpdateStats()
```

AST · строки 1266–1270

```
1268 Объявляет — FInstrumentationScope Scope;
1269 Вызывает InnerMalloc->UpdateStats()
```

<a id="sym-1202133"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::GetAllocatorStats

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1272 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FMallocInstrumentation::GetAllocatorStats(FGenericMemoryStats & out_Stats)
```

AST · строки 1272–1276

```
1274 Объявляет — FInstrumentationScope Scope;
1275 Вызывает InnerMalloc->GetAllocatorStats(out_Stats)
```

<a id="sym-1202134"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::DumpAllocatorStats

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1278 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FMallocInstrumentation::DumpAllocatorStats(class FOutputDevice & Ar)
```

AST · строки 1278–1282

```
1280 Объявляет — FInstrumentationScope Scope;
1281 Вызывает InnerMalloc->DumpAllocatorStats(Ar)
```

<a id="sym-1202135"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::IsInternallyThreadSafe

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1284 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::FMallocInstrumentation::IsInternallyThreadSafe() const
```

AST · строки 1284–1288

```
1286 Объявляет — FInstrumentationScope Scope;
1287 Возвращает InnerMalloc->IsInternallyThreadSafe()
```

<a id="sym-1202136"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::ValidateHeap

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1290 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::FMallocInstrumentation::ValidateHeap()
```

AST · строки 1290–1294

```
1292 Объявляет — FInstrumentationScope Scope;
1293 Возвращает InnerMalloc->ValidateHeap()
```

<a id="sym-1202137"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::Exec

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1297 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::FMallocInstrumentation::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1297–1301

```
1299 Объявляет — FInstrumentationScope Scope;
1300 Возвращает InnerMalloc->Exec(InWorld, Cmd, Ar)
```

<a id="sym-1202138"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::GetAllocationSize

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1304 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::FMallocInstrumentation::GetAllocationSize(void * Ptr,SIZE_T & SizeOut)
```

AST · строки 1304–1308

```
1306 Объявляет — FInstrumentationScope Scope;
1307 Возвращает InnerMalloc->GetAllocationSize(Ptr, SizeOut)
```

<a id="sym-1202139"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::GetDescriptiveName

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1310 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES const TCHAR * UE::Sanitizer::RaceDetector::FMallocInstrumentation::GetDescriptiveName()
```

AST · строки 1310–1314

```
1312 Объявляет — FInstrumentationScope Scope;
1313 Возвращает InnerMalloc->GetDescriptiveName()
```

<a id="sym-1202140"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::Trim

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1316 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FMallocInstrumentation::Trim(bool bTrimThreadCaches)
```

AST · строки 1316–1320

```
1318 Объявляет — FInstrumentationScope Scope;
1319 Вызывает InnerMalloc->Trim(bTrimThreadCaches)
```

<a id="sym-1202141"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::SetupTLSCachesOnCurrentThread

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1322 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FMallocInstrumentation::SetupTLSCachesOnCurrentThread()
```

AST · строки 1322–1326

```
1324 Объявляет — FInstrumentationScope Scope;
1325 Вызывает InnerMalloc->SetupTLSCachesOnCurrentThread()
```

<a id="sym-1202142"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::MarkTLSCachesAsUsedOnCurrentThread

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1328 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FMallocInstrumentation::MarkTLSCachesAsUsedOnCurrentThread()
```

AST · строки 1328–1332

```
1330 Объявляет — FInstrumentationScope Scope;
1331 Вызывает InnerMalloc->MarkTLSCachesAsUsedOnCurrentThread()
```

<a id="sym-1202143"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::MarkTLSCachesAsUnusedOnCurrentThread

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1334 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FMallocInstrumentation::MarkTLSCachesAsUnusedOnCurrentThread()
```

AST · строки 1334–1338

```
1336 Объявляет — FInstrumentationScope Scope;
1337 Вызывает InnerMalloc->MarkTLSCachesAsUnusedOnCurrentThread()
```

<a id="sym-1202144"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::ClearAndDisableTLSCachesOnCurrentThread

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1340 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FMallocInstrumentation::ClearAndDisableTLSCachesOnCurrentThread()
```

AST · строки 1340–1344

```
1342 Объявляет — FInstrumentationScope Scope;
1343 Вызывает InnerMalloc->ClearAndDisableTLSCachesOnCurrentThread()
```

<a id="sym-1202145"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::OnMallocInitialized

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1346 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FMallocInstrumentation::OnMallocInitialized()
```

AST · строки 1346–1350

```
1348 Объявляет — FInstrumentationScope Scope;
1349 Вызывает InnerMalloc->OnMallocInitialized()
```

<a id="sym-1202146"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::OnPreFork

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1352 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FMallocInstrumentation::OnPreFork()
```

AST · строки 1352–1356

```
1354 Объявляет — FInstrumentationScope Scope;
1355 Вызывает InnerMalloc->OnPreFork()
```

<a id="sym-1202147"></a>

## UE::Sanitizer::RaceDetector::FMallocInstrumentation::OnPostFork

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1358 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FMallocInstrumentation::OnPostFork()
```

AST · строки 1358–1362

```
1360 Объявляет — FInstrumentationScope Scope;
1361 Вызывает InnerMalloc->OnPostFork()
```

<a id="sym-1202148"></a>

## UE::Sanitizer::RaceDetector::FInstrumentationScope::FInstrumentationScope

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1367 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FInstrumentationScope::FInstrumentationScope()
```

AST · строки 1367–1381

```
1372 Если (bRuntimeInitialized)
1374   Объявляет — FContext* Context = GetThreadContext();
1375   Если (FContext::IsValid(Context))
1377     Операция — Context->WinInstrumentationDepth++
1378     Записывает в bNeedDecrement значение true
```

<a id="sym-1202149"></a>

## UE::Sanitizer::RaceDetector::InitMemoryAllocator

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1383 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::InitMemoryAllocator()
```

AST · строки 1383–1395

```
1385 Цикл с условием — while (true)
1387   Объявляет — FMalloc* LocalGMalloc = UE::Private::GMalloc;
1388   Объявляет — FMalloc* Proxy = new FMallocInstrumentation(LocalGMalloc);
1389   Если (FPlatformAtomics::InterlockedCompareExchangePointer((void**)&UE::Private::GMalloc, Proxy, LocalGMalloc) == LocalGMalloc)
1391     Завершает вызов без значения
1393   Операция — delete Proxy
```

<a id="sym-1202150"></a>

## UE::Sanitizer::RaceDetector::PopulateHotPatchFunctions

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1397 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::PopulateHotPatchFunctions()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202209)

<a id="sym-1202151"></a>

## UE::Sanitizer::RaceDetector::PrepareHotPatchFunctions

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1398 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::PrepareHotPatchFunctions()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202210)

<a id="sym-1202152"></a>

## UE::Sanitizer::RaceDetector::HookAlwaysOnInstrumentation

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1399 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::HookAlwaysOnInstrumentation()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202212)

<a id="sym-1202153"></a>

## UE::Sanitizer::RaceDetector::Initialize

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1400 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::Initialize()
```

AST · строки 1400–1449

```
1402 Если (bRuntimeInitialized)
1404   Возвращает true
1407 Вызывает PopulateHotPatchFunctions()
1409 Вызывает PrepareHotPatchFunctions()
1411 Если (!Platform::InitializePlatform())
1413   Возвращает false
1416 Вызывает Platform::InitShadowMemory()
1420 Вызывает Platform::InitSyncObjectAllocator(64ull * 1024 * 1024 * 1024, 2 * 1024 * 1024)
1422 Записывает в ShadowMemoryBase значение Platform::GetShadowMemoryBase()
1423 Записывает в ShadowMemorySize значение Platform::GetShadowMemorySize()
1424 Записывает в ShadowMemoryEnd значение ShadowMemoryBase + ShadowMemorySize
1425 Записывает в ShadowClockBase значение Platform::GetShadowClockBase()
1427 Вызывает InitMemoryAllocator()
1431 Записывает в bRuntimeInitialized значение true
1433 Вызывает HookAlwaysOnInstrumentation()
1435 Объявляет — const TCHAR* CommandLine = Platform::GetCommandLine();
1437 Объявляет — FString RaceDetectorLogFile;
1438 Если (FParse::Value(CommandLine, TEXT("-racedetectorlog="), RaceDetectorLogFile))
1440   Записывает в RaceDetectorLog значение TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*RaceDetectorLogFile, FILEWRITE_AllowRead))
1443 Если (FParse::Param(CommandLine, TEXT("-racedetector")))
1445   Вызывает ToggleRaceDetection(true)
1448 Возвращает true
```

<a id="sym-1202154"></a>

## UE::Sanitizer::RaceDetector::EnsureCurrentContext

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1451 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FContext & UE::Sanitizer::RaceDetector::EnsureCurrentContext()
```

Границы Ctags · строки 1451–1469

```
1453 Вызывает RACEDETECTOR_CHECK(ContextTLSValue != 0 && ContextTLSIndex != UINT32_MAX)
1454 Объявляет — FContext* Context = GetThreadContext();
1455 Если (Context == nullptr)
1457   Записывает в Context значение new FContext(Platform::GetCurrentThreadId())
1460   Вызывает Context->AddRef()
1461   Вызывает Platform::SetTlsValue(ContextTLSIndex, Context)
1462   Если (GetTlsValueFast(ContextTLSValue) != Context)
1464     Вызывает UE_LOGF(LogRaceDetector, Fatal, "GetTlsValueFast implementation is invalid")
1468 Возвращает *Context
```

<a id="sym-1202155"></a>

## UE::Sanitizer::RaceDetector::ReleaseCurrentContext

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1471 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::ReleaseCurrentContext()
```

AST · строки 1471–1487

```
1473 Если (FContext* Context = GetThreadContext(); FContext::IsValid(Context))
1476   Вызывает Platform::SetTlsValue(ContextTLSIndex, (void*)-1)
1480   Записывает в Context->InstrumentationDepth значение 0
1482   Вызывает ReleaseContext(Context)
1485   Вызывает Context->Release()
```

<a id="sym-1202156"></a>

## UE::Sanitizer::RaceDetector::CleanupHotPatchFunctions

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1489 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::CleanupHotPatchFunctions()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202211)

<a id="sym-1202157"></a>

## UE::Sanitizer::RaceDetector::ReleaseCurrentContext

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1490 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::ReleaseCurrentContext()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202155)

<a id="sym-1202158"></a>

## UE::Sanitizer::RaceDetector::UnhookAlwaysOnInstrumentation

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1491 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::UnhookAlwaysOnInstrumentation()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202214)

<a id="sym-1202159"></a>

## UE::Sanitizer::RaceDetector::Shutdown

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1492 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::Shutdown()
```

AST · строки 1492–1527

```
1494 Если (!bRuntimeInitialized)
1496   Возвращает true
1500 Объявляет — UE::TUniqueLock ScopeLock(Mutex);
1502 Вызывает UnhookInstrumentation()
1504 Вызывает ResetShadow()
1506 Вызывает Platform::ShutdownSyncObjectAllocator()
1508 Вызывает UnhookAlwaysOnInstrumentation()
1510 Вызывает CleanupHotPatchFunctions()
1512 Если (!Platform::CleanupPlatform())
1514   Возвращает false
1517 Если (ContextTLSIndex != UINT32_MAX)
1519   Вызывает ReleaseCurrentContext()
1525 Записывает в bRuntimeInitialized значение false
1526 Возвращает true
```

<a id="sym-1202160"></a>

## UE::Sanitizer::RaceDetector::ToggleFilterDuplicateRaces

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1529 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::ToggleFilterDuplicateRaces(bool bEnable)
```

Выполняет присваивание GRaceDetectorFilterDuplicates из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1529–1532

```
1531 Записывает в GRaceDetectorFilterDuplicates значение bEnable
```

<a id="sym-1202161"></a>

## UE::Sanitizer::RaceDetector::ToggleFilterOtherThreads

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1534 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::ToggleFilterOtherThreads(bool bEnable)
```

Выполняет присваивание GRaceDetectorFilterOtherThreads из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1534–1537

```
1536 Записывает в GRaceDetectorFilterOtherThreads значение bEnable
```

<a id="sym-1202162"></a>

## UE::Sanitizer::RaceDetector::IsActive

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1539 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::IsActive()
```

Результат определяет оператор != для левого операнда RaceDetectorActive и правого операнда 0.

AST · строки 1539–1542

```
1541 Возвращает RaceDetectorActive != 0
```

<a id="sym-1202163"></a>

## UE::Sanitizer::RaceDetector::ToggleRaceDetectionInternal

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1544 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::ToggleRaceDetectionInternal(bool bEnable,float GracePeriodSeconds,UE::FTimeout Timeout=UE::FTimeout::Never ())
```

AST с фрагментами · строки 1544–1615

```
1546 Объявляет — int32 Result = 0;
1551 Объявляет — UE::TUniqueLock ScopeLock(Mutex);
1553 Если (!bRuntimeInitialized)
1555   Завершает вызов без значения
1558 Объявляет — FContext& Context = EnsureCurrentContext();
1560 Объявляет — FInstrumentationScope InstrumentationScope;
1561 Если (bEnable)
1563   Записывает в Context.bAlwaysReport значение true
1565   Записывает в RaceDetectorTimeout значение Timeout
1566   Если (RaceDetectorActive++ == 0)
1568     Записывает в GracePeriodTimeout значение UE::FTimeout::Never()
1570     Операция — GlobalEpoch++
1572     Записывает в Result значение 1
1573     Вызывает HookInstrumentation()
1576 Иначе
1578   Записывает в Context.bAlwaysReport значение false
1580   Если (GracePeriodSeconds > 0.0f)
1583     Если (!GracePeriodTimeout.WillNeverExpire())
1585       Если (RaceDetectorActive > 1)
1587         Операция — --RaceDetectorActive
1590     Записывает в GracePeriodTimeout значение UE::FTimeout(GracePeriodSeconds)
1591     Записывает в GracePeriodEpoch значение GlobalEpoch
1593   Иначе
1595     Если (RaceDetectorActive > 0 && --RaceDetectorActive == 0)
1597       Записывает в RaceDetectorTimeout значение UE::FTimeout::Never()
1598       Записывает в GracePeriodTimeout значение UE::FTimeout::Never()
1600       Записывает в Result значение 2
1601       Вызывает UnhookInstrumentation()
1602       Вызывает ResetShadow()
1611 Если (Result)
1613   Вызывает UE_LOGF(LogRaceDetector, Log, "Race detector has been toggled %ls", Result == 1 ? TEXT("on") : TEXT("off"))
```

<a id="sym-1202164"></a>

## UE::Sanitizer::RaceDetector::ToggleRaceDetectionUntil

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1617 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::ToggleRaceDetectionUntil(UE::FTimeout Timeout)
```

Передаёт управление ToggleRaceDetectionInternal с аргументами true, .0f, Timeout. Сам вызов записан как отдельная инструкция.

AST · строки 1617–1620

```
1619 Вызывает ToggleRaceDetectionInternal(true, .0f, Timeout)
```

<a id="sym-1202165"></a>

## UE::Sanitizer::RaceDetector::ToggleRaceDetection

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1622 · function

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::ToggleRaceDetection(bool bEnable,float GracePeriodSeconds)
```

Передаёт управление ToggleRaceDetectionInternal с аргументами bEnable, GracePeriodSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 1622–1625

```
1624 Вызывает ToggleRaceDetectionInternal(bEnable, GracePeriodSeconds)
```

<a id="sym-1202166"></a>

## UE::Sanitizer::RaceDetector::ToggleThreadDetailedLog

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1627 · function

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::ToggleThreadDetailedLog(bool bEnabled)
```

AST · строки 1627–1638

```
1629 Объявляет — FContext& Context = EnsureCurrentContext();
1630 Если (bEnabled)
1632   Операция — Context.DetailedLogDepth++
1634 Иначе
1634   Если (Context.DetailedLogDepth > 0)
1636     Операция — Context.DetailedLogDepth--
```

<a id="sym-1202167"></a>

## UE::Sanitizer::RaceDetector::ToggleGlobalDetailedLog

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1640 · function

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::ToggleGlobalDetailedLog(bool bEnabled)
```

Выполняет присваивание bDetailedLogGlobal из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1640–1643

```
1642 Записывает в bDetailedLogGlobal значение bEnabled
```

<a id="sym-1202168"></a>

## UE::Sanitizer::RaceDetector::ToggleFilterDetailedLogOnAddress

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1645 · function

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::ToggleFilterDetailedLogOnAddress(void * Address)
```

Выполняет присваивание DetailedLogAddress из Address. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1645–1648

```
1647 Записывает в DetailedLogAddress значение Address
```

<a id="sym-1202169"></a>

## __RaceDetector__AnnotateHappensBefore

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1674 · function

```
INSTRUMENTATION_CORE_FUNCTION_PREFIX void __RaceDetector__AnnotateHappensBefore(const char * f,int l,void * addr)
```

AST · строки 1674–1685

```
1676 Вызывает BEGIN_HANDLE_INSTRUMENTATION(return)
1678 Вызывает AddCallstackFrame(Context, _ReturnAddress())
1679 Объявляет — FSyncObjectRef Atomic = GetSyncObject(Context, addr);
1680 Вызывает Atomic->SyncRelease(Context, []() {}, _ReturnAddress(), addr, TEXT("AnnotateHappensBefore"))
1681 Вызывает Context.IncrementClock()
1682 Вызывает RemoveCallstackFrame(Context)
1684 Вызывает FINISH_HANDLE_INSTRUMENTATION()
```

<a id="sym-1202170"></a>

## __RaceDetector__AnnotateHappensBefore::__anon58bc3f480602

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1680 · function

```
__RaceDetector__AnnotateHappensBefore::__anon58bc3f480602()
```

Лямбда AST · строки 1680–1680

```
1680 Захват лямбды — []
1680 Пустое тело функции.
```

<a id="sym-1202171"></a>

## __RaceDetector__AnnotateHappensAfter

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1687 · function

```
INSTRUMENTATION_CORE_FUNCTION_PREFIX void __RaceDetector__AnnotateHappensAfter(const char * f,int l,void * addr)
```

AST · строки 1687–1698

```
1689 Вызывает BEGIN_HANDLE_INSTRUMENTATION(return)
1691 Вызывает AddCallstackFrame(Context, _ReturnAddress())
1692 Объявляет — FSyncObjectRef Atomic = GetSyncObject(Context, addr);
1693 Вызывает Atomic->SyncAcquire(Context, []() {}, _ReturnAddress(), addr, TEXT("AnnotateHappensAfter"))
1694 Вызывает Context.IncrementClock()
1695 Вызывает RemoveCallstackFrame(Context)
1697 Вызывает FINISH_HANDLE_INSTRUMENTATION()
```

<a id="sym-1202172"></a>

## __RaceDetector__AnnotateHappensAfter::__anon58bc3f480702

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1693 · function

```
__RaceDetector__AnnotateHappensAfter::__anon58bc3f480702()
```

Лямбда AST · строки 1693–1693

```
1693 Захват лямбды — []
1693 Пустое тело функции.
```

<a id="sym-1202173"></a>

## __RaceDetector__Instrument_FuncEntry

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1700 · function

```
INSTRUMENTATION_CORE_FUNCTION_PREFIX void __RaceDetector__Instrument_FuncEntry(void * ReturnAddress)
```

AST · строки 1700–1707

```
1702 Вызывает BEGIN_HANDLE_INSTRUMENTATION(return)
1704 Вызывает AddCallstackFrame(Context, ReturnAddress)
1706 Вызывает FINISH_HANDLE_INSTRUMENTATION()
```

<a id="sym-1202174"></a>

## __RaceDetector__Instrument_FuncExit

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1709 · function

```
INSTRUMENTATION_CORE_FUNCTION_PREFIX void __RaceDetector__Instrument_FuncExit()
```

AST · строки 1709–1716

```
1711 Вызывает BEGIN_HANDLE_INSTRUMENTATION(return)
1713 Вызывает RemoveCallstackFrame(Context)
1715 Вызывает FINISH_HANDLE_INSTRUMENTATION()
```

<a id="sym-1202175"></a>

## __RaceDetector__Instrument_Store

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1718 · function

```
INSTRUMENTATION_CORE_FUNCTION_PREFIX void __RaceDetector__Instrument_Store(uint64 Address,uint32 Size)
```

AST · строки 1718–1730

```
1720 Вызывает BEGIN_HANDLE_INSTRUMENTATION(return)
1722 Объявляет — bool bHasAddedCallstackFrame = false;
1723 Вызывает InstrumentAccessPreamble(Context, Address, Size, EMemoryAccessType::ACCESS_TYPE_WRITE, FAtomicMemoryOrder::MEMORY_ORDER_RELAXED, _ReturnAddress(), TEXT("Store"), bHasAddedCallstackFrame)
1724 Если (bHasAddedCallstackFrame)
1726   Вызывает RemoveCallstackFrame(Context)
1729 Вызывает FINISH_HANDLE_INSTRUMENTATION()
```

<a id="sym-1202176"></a>

## __RaceDetector__Instrument_Load

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1732 · function

```
INSTRUMENTATION_CORE_FUNCTION_PREFIX void __RaceDetector__Instrument_Load(uint64 Address,uint32 Size)
```

AST · строки 1732–1744

```
1734 Вызывает BEGIN_HANDLE_INSTRUMENTATION(return)
1736 Объявляет — bool bHasAddedCallstackFrame = false;
1737 Вызывает InstrumentAccessPreamble(Context, Address, Size, EMemoryAccessType::ACCESS_TYPE_READ, FAtomicMemoryOrder::MEMORY_ORDER_RELAXED, _ReturnAddress(), TEXT("Load"), bHasAddedCallstackFrame)
1738 Если (bHasAddedCallstackFrame)
1740   Вызывает RemoveCallstackFrame(Context)
1743 Вызывает FINISH_HANDLE_INSTRUMENTATION()
```

<a id="sym-1202177"></a>

## __RaceDetector__Instrument_VPtr_Store

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1746 · function

```
INSTRUMENTATION_CORE_FUNCTION_PREFIX void __RaceDetector__Instrument_VPtr_Store(void ** Address,void * Value)
```

AST · строки 1746–1764

```
1748 Вызывает BEGIN_HANDLE_INSTRUMENTATION(return)
1753 Если (*Address != Value)
1755   Объявляет — bool bHasAddedCallstackFrame = false;
1756   Вызывает InstrumentAccessPreamble(Context, (UPTRINT)Address, sizeof(void*), EMemoryAccessType::ACCESS_TYPE_WRITE | EMemoryAccessType::ACCESS_TYPE_VPTR, FAtomicMemoryOrder::MEMORY_ORDER_RELAXED, _ReturnAddress(), TEXT("VPtr Store"), bHasAddedCallstackFrame)
1757   Если (bHasAddedCallstackFrame)
1759     Вызывает RemoveCallstackFrame(Context)
1763 Вызывает FINISH_HANDLE_INSTRUMENTATION()
```

<a id="sym-1202178"></a>

## __RaceDetector__Instrument_VPtr_Load

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1766 · function

```
INSTRUMENTATION_CORE_FUNCTION_PREFIX void __RaceDetector__Instrument_VPtr_Load(void ** Address)
```

AST · строки 1766–1778

```
1768 Вызывает BEGIN_HANDLE_INSTRUMENTATION(return)
1770 Объявляет — bool bHasAddedCallstackFrame = false;
1771 Вызывает InstrumentAccessPreamble(Context, (UPTRINT)Address, sizeof(void*), EMemoryAccessType::ACCESS_TYPE_READ | EMemoryAccessType::ACCESS_TYPE_VPTR, FAtomicMemoryOrder::MEMORY_ORDER_RELAXED, _ReturnAddress(), TEXT("VPtr Load"), bHasAddedCallstackFrame)
1772 Если (bHasAddedCallstackFrame)
1774   Вызывает RemoveCallstackFrame(Context)
1777 Вызывает FINISH_HANDLE_INSTRUMENTATION()
```

<a id="sym-1202179"></a>

## __RaceDetector__Instrument_StoreRange

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1780 · function

```
INSTRUMENTATION_CORE_FUNCTION_PREFIX void __RaceDetector__Instrument_StoreRange(uint64 Address,uint32 Size)
```

AST · строки 1780–1797

```
1782 Если (Size == 0)
1784   Завершает вызов без значения
1787 Вызывает BEGIN_HANDLE_INSTRUMENTATION(return)
1789 Объявляет — bool bHasAddedCallstackFrame = false;
1790 Вызывает InstrumentAccessPreamble(Context, Address, Size, EMemoryAccessType::ACCESS_TYPE_WRITE, FAtomicMemoryOrder::MEMORY_ORDER_RELAXED, _ReturnAddress(), TEXT("StoreRange"), bHasAddedCallstackFrame)
1791 Если (bHasAddedCallstackFrame)
1793   Вызывает RemoveCallstackFrame(Context)
1796 Вызывает FINISH_HANDLE_INSTRUMENTATION()
```

<a id="sym-1202180"></a>

## __RaceDetector__Instrument_LoadRange

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1799 · function

```
INSTRUMENTATION_CORE_FUNCTION_PREFIX void __RaceDetector__Instrument_LoadRange(uint64 Address,uint32 Size)
```

AST · строки 1799–1816

```
1801 Если (Size == 0)
1803   Завершает вызов без значения
1806 Вызывает BEGIN_HANDLE_INSTRUMENTATION(return)
1808 Объявляет — bool bHasAddedCallstackFrame = false;
1809 Вызывает InstrumentAccessPreamble(Context, Address, Size, EMemoryAccessType::ACCESS_TYPE_READ, FAtomicMemoryOrder::MEMORY_ORDER_RELAXED, _ReturnAddress(), TEXT("LoadRange"), bHasAddedCallstackFrame)
1810 Если (bHasAddedCallstackFrame)
1812   Вызывает RemoveCallstackFrame(Context)
1815 Вызывает FINISH_HANDLE_INSTRUMENTATION()
```

<a id="sym-1202181"></a>

## InstrumentAtomicLoad

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1820 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES AtomicType InstrumentAtomicLoad(AtomicType * Atomic,FAtomicMemoryOrder Order)
```

AST с фрагментами · строки 1820–1836

```
1822 Объявляет — AtomicType Ret;
1823 Объявляет — auto AtomicOp = [Atomic, &Ret]() INSTRUMENTATION_FUNCTION_ATTRIBUTES { Ret = UE::Core::Private::Atomic::Load(Atomic); };
1827 Объявляет — BEGIN_HANDLE_INSTRUMENTATION(AtomicOp();
1827 Возвращает Ret)
1828 Объявляет — bool bHasAddedCallstackFrame = false;
1829 Вызывает InstrumentAtomicAccess(Context, Atomic, sizeof(AtomicType), EMemoryAccessType::ACCESS_TYPE_ATOMIC_READ, Order, AtomicOp, _ReturnAddress(), TEXT("AtomicLoad"), bHasAddedCallstackFrame)
1830 Если (bHasAddedCallstackFrame)
1832   Вызывает RemoveCallstackFrame(Context)
1834 Вызывает FINISH_HANDLE_INSTRUMENTATION()
1835 Возвращает Ret
```

<a id="sym-1202182"></a>

## InstrumentAtomicLoad::__anon58bc3f480802

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1823 · function

```
InstrumentAtomicLoad::__anon58bc3f480802()
```

Лямбда AST · строки 1823–1825

```
1823 Захват лямбды — [Atomic, &Ret]
1824 Записывает в Ret значение UE::Core::Private::Atomic::Load(Atomic)
```

<a id="sym-1202183"></a>

## InstrumentAtomicStore

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1839 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void InstrumentAtomicStore(AtomicType * Atomic,AtomicType Val,FAtomicMemoryOrder Order)
```

AST с фрагментами · строки 1839–1853

```
1841 Объявляет — auto AtomicOp = [Atomic, Val]() INSTRUMENTATION_FUNCTION_ATTRIBUTES { UE::Core::Private::Atomic::Store(Atomic, Val); };
1845 Объявляет — BEGIN_HANDLE_INSTRUMENTATION(AtomicOp();
1845 Возвращает )
1846 Объявляет — bool bHasAddedCallstackFrame = false;
1847 Вызывает InstrumentAtomicAccess(Context, Atomic, sizeof(AtomicType), EMemoryAccessType::ACCESS_TYPE_ATOMIC_WRITE, Order, AtomicOp, _ReturnAddress(), TEXT("AtomicStore"), bHasAddedCallstackFrame)
1848 Если (bHasAddedCallstackFrame)
1850   Вызывает RemoveCallstackFrame(Context)
1852 Вызывает FINISH_HANDLE_INSTRUMENTATION()
```

<a id="sym-1202184"></a>

## InstrumentAtomicStore::__anon58bc3f480902

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1841 · function

```
InstrumentAtomicStore::__anon58bc3f480902()
```

Лямбда AST · строки 1841–1843

```
1841 Захват лямбды — [Atomic, Val]
1842 Вызывает UE::Core::Private::Atomic::Store(Atomic, Val)
```

<a id="sym-1202185"></a>

## InstrumentAtomicExchange

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1856 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES AtomicType InstrumentAtomicExchange(AtomicType * Atomic,AtomicType Val,FAtomicMemoryOrder Order)
```

AST с фрагментами · строки 1856–1872

```
1858 Объявляет — AtomicType Ret;
1859 Объявляет — auto AtomicOp = [Atomic, Val, &Ret]() INSTRUMENTATION_FUNCTION_ATTRIBUTES { Ret = UE::Core::Private::Atomic::Exchange(Atomic, Val); };
1863 Объявляет — BEGIN_HANDLE_INSTRUMENTATION(AtomicOp();
1863 Возвращает Ret)
1864 Объявляет — bool bHasAddedCallstackFrame = false;
1865 Вызывает InstrumentAtomicAccess(Context, Atomic, sizeof(AtomicType), EMemoryAccessType::ACCESS_TYPE_ATOMIC_READ_WRITE, Order, AtomicOp, _ReturnAddress(), TEXT("AtomicExchange"), bHasAddedCallstackFrame)
1866 Если (bHasAddedCallstackFrame)
1868   Вызывает RemoveCallstackFrame(Context)
1870 Вызывает FINISH_HANDLE_INSTRUMENTATION()
1871 Возвращает Ret
```

<a id="sym-1202186"></a>

## InstrumentAtomicExchange::__anon58bc3f480a02

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1859 · function

```
InstrumentAtomicExchange::__anon58bc3f480a02()
```

Лямбда AST · строки 1859–1861

```
1859 Захват лямбды — [Atomic, Val, &Ret]
1860 Записывает в Ret значение UE::Core::Private::Atomic::Exchange(Atomic, Val)
```

<a id="sym-1202187"></a>

## InstrumentAtomicCompareExchange

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1875 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES AtomicType InstrumentAtomicCompareExchange(AtomicType * Atomic,AtomicType * Expected,AtomicType Val,FAtomicMemoryOrder SuccessOrder,FAtomicMemoryOrder FailureOrder)
```

AST с фрагментами · строки 1875–1897

```
1877 Объявляет — AtomicType Ret;
1878 Объявляет — auto AtomicOp = [Atomic, Expected, Val, &Ret]() INSTRUMENTATION_FUNCTION_ATTRIBUTES -> bool { Ret = UE::Core::Private::Atomic::CompareExchange(Atomic, *Expected, Val); if (Ret != *Expected) { *Expected = Ret; return false; } return true; };
1888 Объявляет — BEGIN_HANDLE_INSTRUMENTATION(AtomicOp();
1888 Возвращает Ret)
1889 Объявляет — bool bHasAddedCallstackFrame = false;
1890 Вызывает InstrumentAtomicAccess(Context, Atomic, sizeof(AtomicType), EMemoryAccessType::ACCESS_TYPE_ATOMIC_READ_WRITE, SuccessOrder, FailureOrder, AtomicOp, _ReturnAddress(), TEXT("CompareExchange"), bHasAddedCallstackFrame)
1891 Если (bHasAddedCallstackFrame)
1893   Вызывает RemoveCallstackFrame(Context)
1895 Вызывает FINISH_HANDLE_INSTRUMENTATION()
1896 Возвращает Ret
```

<a id="sym-1202188"></a>

## InstrumentAtomicCompareExchange::__anon58bc3f480b02

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1878 · function

```
InstrumentAtomicCompareExchange::__anon58bc3f480b02()
```

Лямбда AST · строки 1878–1886

```
1878 Захват лямбды — [Atomic, Expected, Val, &Ret]
1879 Записывает в Ret значение UE::Core::Private::Atomic::CompareExchange(Atomic, *Expected, Val)
1880 Если (Ret != *Expected)
1882   Записывает в *Expected значение Ret
1883   Возвращает false
1885 Возвращает true
```

<a id="sym-1202189"></a>

## InstrumentAtomicFetchAdd

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1900 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES AtomicType InstrumentAtomicFetchAdd(AtomicType * Atomic,AtomicType Val,FAtomicMemoryOrder Order)
```

AST с фрагментами · строки 1900–1916

```
1902 Объявляет — AtomicType Ret;
1903 Объявляет — auto AtomicOp = [Atomic, Val, &Ret]() INSTRUMENTATION_FUNCTION_ATTRIBUTES { Ret = UE::Core::Private::Atomic::AddExchange(Atomic, Val); };
1907 Объявляет — BEGIN_HANDLE_INSTRUMENTATION(AtomicOp();
1907 Возвращает Ret)
1908 Объявляет — bool bHasAddedCallstackFrame = false;
1909 Вызывает InstrumentAtomicAccess(Context, Atomic, sizeof(AtomicType), EMemoryAccessType::ACCESS_TYPE_ATOMIC_READ_WRITE, Order, AtomicOp, _ReturnAddress(), TEXT("FetchAdd"), bHasAddedCallstackFrame)
1910 Если (bHasAddedCallstackFrame)
1912   Вызывает RemoveCallstackFrame(Context)
1914 Вызывает FINISH_HANDLE_INSTRUMENTATION()
1915 Возвращает Ret
```

<a id="sym-1202190"></a>

## InstrumentAtomicFetchAdd::__anon58bc3f480c02

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1903 · function

```
InstrumentAtomicFetchAdd::__anon58bc3f480c02()
```

Лямбда AST · строки 1903–1905

```
1903 Захват лямбды — [Atomic, Val, &Ret]
1904 Записывает в Ret значение UE::Core::Private::Atomic::AddExchange(Atomic, Val)
```

<a id="sym-1202191"></a>

## InstrumentAtomicFetchSub

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1919 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES AtomicType InstrumentAtomicFetchSub(AtomicType * Atomic,AtomicType Val,FAtomicMemoryOrder Order)
```

AST с фрагментами · строки 1919–1935

```
1921 Объявляет — AtomicType Ret;
1922 Объявляет — auto AtomicOp = [Atomic, Val, &Ret]() INSTRUMENTATION_FUNCTION_ATTRIBUTES { Ret = UE::Core::Private::Atomic::SubExchange(Atomic, Val); };
1926 Объявляет — BEGIN_HANDLE_INSTRUMENTATION(AtomicOp();
1926 Возвращает Ret)
1927 Объявляет — bool bHasAddedCallstackFrame = false;
1928 Вызывает InstrumentAtomicAccess(Context, Atomic, sizeof(AtomicType), EMemoryAccessType::ACCESS_TYPE_ATOMIC_READ_WRITE, Order, AtomicOp, _ReturnAddress(), TEXT("FetchSub"), bHasAddedCallstackFrame)
1929 Если (bHasAddedCallstackFrame)
1931   Вызывает RemoveCallstackFrame(Context)
1933 Вызывает FINISH_HANDLE_INSTRUMENTATION()
1934 Возвращает Ret
```

<a id="sym-1202192"></a>

## InstrumentAtomicFetchSub::__anon58bc3f480d02

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1922 · function

```
InstrumentAtomicFetchSub::__anon58bc3f480d02()
```

Лямбда AST · строки 1922–1924

```
1922 Захват лямбды — [Atomic, Val, &Ret]
1923 Записывает в Ret значение UE::Core::Private::Atomic::SubExchange(Atomic, Val)
```

<a id="sym-1202193"></a>

## InstrumentAtomicFetchOr

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1938 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES AtomicType InstrumentAtomicFetchOr(AtomicType * Atomic,AtomicType Val,FAtomicMemoryOrder Order)
```

AST с фрагментами · строки 1938–1954

```
1940 Объявляет — AtomicType Ret;
1941 Объявляет — auto AtomicOp = [Atomic, Val, &Ret]() INSTRUMENTATION_FUNCTION_ATTRIBUTES { Ret = UE::Core::Private::Atomic::OrExchange(Atomic, Val); };
1945 Объявляет — BEGIN_HANDLE_INSTRUMENTATION(AtomicOp();
1945 Возвращает Ret)
1946 Объявляет — bool bHasAddedCallstackFrame = false;
1947 Вызывает InstrumentAtomicAccess(Context, Atomic, sizeof(AtomicType), EMemoryAccessType::ACCESS_TYPE_ATOMIC_READ_WRITE, Order, AtomicOp, _ReturnAddress(), TEXT("FetchOr"), bHasAddedCallstackFrame)
1948 Если (bHasAddedCallstackFrame)
1950   Вызывает RemoveCallstackFrame(Context)
1952 Вызывает FINISH_HANDLE_INSTRUMENTATION()
1953 Возвращает Ret
```

<a id="sym-1202194"></a>

## InstrumentAtomicFetchOr::__anon58bc3f480e02

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1941 · function

```
InstrumentAtomicFetchOr::__anon58bc3f480e02()
```

Лямбда AST · строки 1941–1943

```
1941 Захват лямбды — [Atomic, Val, &Ret]
1942 Записывает в Ret значение UE::Core::Private::Atomic::OrExchange(Atomic, Val)
```

<a id="sym-1202195"></a>

## InstrumentAtomicFetchXor

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1957 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES AtomicType InstrumentAtomicFetchXor(AtomicType * Atomic,AtomicType Val,FAtomicMemoryOrder Order)
```

AST с фрагментами · строки 1957–1973

```
1959 Объявляет — AtomicType Ret;
1960 Объявляет — auto AtomicOp = [Atomic, Val, &Ret]() INSTRUMENTATION_FUNCTION_ATTRIBUTES { Ret = UE::Core::Private::Atomic::XorExchange(Atomic, Val); };
1964 Объявляет — BEGIN_HANDLE_INSTRUMENTATION(AtomicOp();
1964 Возвращает Ret)
1965 Объявляет — bool bHasAddedCallstackFrame = false;
1966 Вызывает InstrumentAtomicAccess(Context, Atomic, sizeof(AtomicType), EMemoryAccessType::ACCESS_TYPE_ATOMIC_READ_WRITE, Order, AtomicOp, _ReturnAddress(), TEXT("FetchXor"), bHasAddedCallstackFrame)
1967 Если (bHasAddedCallstackFrame)
1969   Вызывает RemoveCallstackFrame(Context)
1971 Вызывает FINISH_HANDLE_INSTRUMENTATION()
1972 Возвращает Ret
```

<a id="sym-1202196"></a>

## InstrumentAtomicFetchXor::__anon58bc3f480f02

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1960 · function

```
InstrumentAtomicFetchXor::__anon58bc3f480f02()
```

Лямбда AST · строки 1960–1962

```
1960 Захват лямбды — [Atomic, Val, &Ret]
1961 Записывает в Ret значение UE::Core::Private::Atomic::XorExchange(Atomic, Val)
```

<a id="sym-1202197"></a>

## InstrumentAtomicFetchAnd

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1976 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES AtomicType InstrumentAtomicFetchAnd(AtomicType * Atomic,AtomicType Val,FAtomicMemoryOrder Order)
```

AST с фрагментами · строки 1976–1992

```
1978 Объявляет — AtomicType Ret;
1979 Объявляет — auto AtomicOp = [Atomic, Val, &Ret]() INSTRUMENTATION_FUNCTION_ATTRIBUTES { Ret = UE::Core::Private::Atomic::AndExchange(Atomic, Val); };
1983 Объявляет — BEGIN_HANDLE_INSTRUMENTATION(AtomicOp();
1983 Возвращает Ret)
1984 Объявляет — bool bHasAddedCallstackFrame = false;
1985 Вызывает InstrumentAtomicAccess(Context, Atomic, sizeof(AtomicType), EMemoryAccessType::ACCESS_TYPE_ATOMIC_READ_WRITE, Order, AtomicOp, _ReturnAddress(), TEXT("FetchAnd"), bHasAddedCallstackFrame)
1986 Если (bHasAddedCallstackFrame)
1988   Вызывает RemoveCallstackFrame(Context)
1990 Вызывает FINISH_HANDLE_INSTRUMENTATION()
1991 Возвращает Ret
```

<a id="sym-1202198"></a>

## InstrumentAtomicFetchAnd::__anon58bc3f481002

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 1979 · function

```
InstrumentAtomicFetchAnd::__anon58bc3f481002()
```

Лямбда AST · строки 1979–1981

```
1979 Захват лямбды — [Atomic, Val, &Ret]
1980 Записывает в Ret значение UE::Core::Private::Atomic::AndExchange(Atomic, Val)
```

<a id="sym-1202199"></a>

## AnnotateHappensBefore

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2071 · prototype

```
void AnnotateHappensBefore(const char * f,int l,void * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202200"></a>

## AnnotateHappensAfter

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2072 · prototype

```
void AnnotateHappensAfter(const char * f,int l,void * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202201"></a>

## __Instrument_FuncEntry

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2073 · prototype

```
void __Instrument_FuncEntry(void * ReturnAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202202"></a>

## __Instrument_FuncExit

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2074 · prototype

```
void __Instrument_FuncExit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1202203"></a>

## __Instrument_StoreRange

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2075 · prototype

```
void __Instrument_StoreRange(uint64 Address,uint32 Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202204"></a>

## __Instrument_LoadRange

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2076 · prototype

```
void __Instrument_LoadRange(uint64 Address,uint32 Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202205"></a>

## __Instrument_Store

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2077 · prototype

```
void __Instrument_Store(uint64 Address,uint32 Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202206"></a>

## __Instrument_Load

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2078 · prototype

```
void __Instrument_Load(uint64 Address,uint32 Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202207"></a>

## __Instrument_VPtr_Store

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2079 · prototype

```
void __Instrument_VPtr_Store(void ** Address,void * Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202208"></a>

## __Instrument_VPtr_Load

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2080 · prototype

```
void __Instrument_VPtr_Load(void ** Address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202209"></a>

## UE::Sanitizer::RaceDetector::PopulateHotPatchFunctions

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2093 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::PopulateHotPatchFunctions()
```

AST с фрагментами · строки 2093–2162

```
2095 Если (!HotpatchInstrumentationFunctions.IsEmpty())
2097   Завершает вызов без значения
2100 Вызывает AlwaysOnInstrumentationFunctions.Emplace(__Thunk__Instrument_FuncEntry, __RaceDetector__Instrument_FuncEntry)
2101 Вызывает AlwaysOnInstrumentationFunctions.Emplace(__Thunk__Instrument_FuncExit, __RaceDetector__Instrument_FuncExit)
2104 Вызывает HotpatchInstrumentationFunctionsFast.Emplace(__Thunk__AnnotateHappensBefore, __RaceDetector__AnnotateHappensBefore)
2105 Вызывает HotpatchInstrumentationFunctionsFast.Emplace(__Thunk__AnnotateHappensAfter, __RaceDetector__AnnotateHappensAfter)
2106 Вызывает HotpatchInstrumentationFunctionsFast.Emplace(__Thunk__Instrument_StoreRange, __RaceDetector__Instrument_StoreRange)
2107 Вызывает HotpatchInstrumentationFunctionsFast.Emplace(__Thunk__Instrument_LoadRange, __RaceDetector__Instrument_LoadRange)
2108 Вызывает HotpatchInstrumentationFunctionsFast.Emplace(__Thunk__Instrument_Store, __RaceDetector__Instrument_Store)
2109 Вызывает HotpatchInstrumentationFunctionsFast.Emplace(__Thunk__Instrument_Load, __RaceDetector__Instrument_Load)
2110 Вызывает HotpatchInstrumentationFunctionsFast.Emplace(__Thunk__Instrument_VPtr_Store, __RaceDetector__Instrument_VPtr_Store)
2111 Вызывает HotpatchInstrumentationFunctionsFast.Emplace(__Thunk__Instrument_VPtr_Load, __RaceDetector__Instrument_VPtr_Load)
2114 Ветка препроцессора — #if !IS_MONOLITHIC
2115   Вызывает AlwaysOnInstrumentationFunctions.Emplace(__Instrument_FuncEntry, __RaceDetector__Instrument_FuncEntry)
2116   Вызывает AlwaysOnInstrumentationFunctions.Emplace(__Instrument_FuncExit, __RaceDetector__Instrument_FuncExit)
2118   Вызывает HotpatchInstrumentationFunctionsFast.Emplace(AnnotateHappensBefore, __RaceDetector__AnnotateHappensBefore)
2119   Вызывает HotpatchInstrumentationFunctionsFast.Emplace(AnnotateHappensAfter, __RaceDetector__AnnotateHappensAfter)
2120   Вызывает HotpatchInstrumentationFunctionsFast.Emplace(__Instrument_StoreRange, __RaceDetector__Instrument_StoreRange)
2121   Вызывает HotpatchInstrumentationFunctionsFast.Emplace(__Instrument_LoadRange, __RaceDetector__Instrument_LoadRange)
2122   Вызывает HotpatchInstrumentationFunctionsFast.Emplace(__Instrument_Store, __RaceDetector__Instrument_Store)
2123   Вызывает HotpatchInstrumentationFunctionsFast.Emplace(__Instrument_Load, __RaceDetector__Instrument_Load)
2124   Вызывает HotpatchInstrumentationFunctionsFast.Emplace(__Instrument_VPtr_Store, __RaceDetector__Instrument_VPtr_Store)
2125   Вызывает HotpatchInstrumentationFunctionsFast.Emplace(__Instrument_VPtr_Load, __RaceDetector__Instrument_VPtr_Load)
2128 Операция — #define HOTPATCH_FUNC(Type) \ HotpatchInstrumentationFunctions.Emplace(__Thunk__Instrument_AtomicLoad_##Type, __RaceDetector__Instrument_AtomicLoad_##Type); \ HotpatchInstrumentationFunctions.Emplace(__Thunk__Instrument_AtomicStore_##Type, __RaceDetector__Instrument_AtomicStore_##Type); \ HotpatchInstrumentationFunctions.Emplace(__Thunk__Instrument_AtomicExchange_##Type, __RaceDetector__Instrument_AtomicExchange_##Type); \ HotpatchInstrumentationFunctions.Emplace(__Thunk__Instrument_AtomicCompareExchange_##Type, __RaceDetector__Instrument_AtomicCompareExchange_##Type);
2134 Операция — #define HOTPATCH_RMW_FUNC(Func, Type) \ HotpatchInstrumentationFunctions.Emplace(__Thunk__Instrument_Atomic##Func##_##Type, __RaceDetector__Instrument_Atomic##Func##_##Type);
2137 Вызывает HOTPATCH_FUNC(int8)
2138 Вызывает HOTPATCH_FUNC(int16)
2139 Вызывает HOTPATCH_FUNC(int32)
2140 Вызывает HOTPATCH_FUNC(int64)
2142 Вызывает HOTPATCH_RMW_FUNC(FetchAdd, int8)
2143 Вызывает HOTPATCH_RMW_FUNC(FetchAdd, int16)
2144 Вызывает HOTPATCH_RMW_FUNC(FetchAdd, int32)
2145 Вызывает HOTPATCH_RMW_FUNC(FetchAdd, int64)
2146 Вызывает HOTPATCH_RMW_FUNC(FetchSub, int8)
2147 Вызывает HOTPATCH_RMW_FUNC(FetchSub, int16)
2148 Вызывает HOTPATCH_RMW_FUNC(FetchSub, int32)
2149 Вызывает HOTPATCH_RMW_FUNC(FetchSub, int64)
2150 Вызывает HOTPATCH_RMW_FUNC(FetchOr, int8)
2151 Вызывает HOTPATCH_RMW_FUNC(FetchOr, int16)
2152 Вызывает HOTPATCH_RMW_FUNC(FetchOr, int32)
2153 Вызывает HOTPATCH_RMW_FUNC(FetchOr, int64)
2154 Вызывает HOTPATCH_RMW_FUNC(FetchXor, int8)
2155 Вызывает HOTPATCH_RMW_FUNC(FetchXor, int16)
2156 Вызывает HOTPATCH_RMW_FUNC(FetchXor, int32)
2157 Вызывает HOTPATCH_RMW_FUNC(FetchXor, int64)
2158 Вызывает HOTPATCH_RMW_FUNC(FetchAnd, int8)
2159 Вызывает HOTPATCH_RMW_FUNC(FetchAnd, int16)
2160 Вызывает HOTPATCH_RMW_FUNC(FetchAnd, int32)
2161 Вызывает HOTPATCH_RMW_FUNC(FetchAnd, int64)
```

<a id="sym-1202210"></a>

## UE::Sanitizer::RaceDetector::PrepareHotPatchFunctions

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2164 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::PrepareHotPatchFunctions()
```

AST · строки 2164–2182

```
2166 Объявляет — FInstrumentationScope Scope;
2168 Перебор — for (const auto [ThunkFn, DetouredFn] : AlwaysOnInstrumentationFunctions)
2170   Вызывает Platform::PrepareTrampoline(ThunkFn, DetouredFn, false /* bUseRETBypass */)
2173 Перебор — for (const auto [ThunkFn, DetouredFn] : HotpatchInstrumentationFunctions)
2175   Вызывает Platform::PrepareTrampoline(ThunkFn, DetouredFn, false /* bUseRETBypass */)
2178 Перебор — for (const auto [ThunkFn, DetouredFn] : HotpatchInstrumentationFunctionsFast)
2180   Вызывает Platform::PrepareTrampoline(ThunkFn, DetouredFn, true /* bUseRETBypass */)
```

<a id="sym-1202211"></a>

## UE::Sanitizer::RaceDetector::CleanupHotPatchFunctions

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2184 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::CleanupHotPatchFunctions()
```

AST · строки 2184–2202

```
2186 Объявляет — FInstrumentationScope Scope;
2188 Перебор — for (const auto [ThunkFn, DetouredFn] : AlwaysOnInstrumentationFunctions)
2190   Вызывает Platform::CleanupTrampoline(ThunkFn)
2193 Перебор — for (const auto [ThunkFn, DetouredFn] : HotpatchInstrumentationFunctions)
2195   Вызывает Platform::CleanupTrampoline(ThunkFn)
2198 Перебор — for (const auto [ThunkFn, DetouredFn] : HotpatchInstrumentationFunctionsFast)
2200   Вызывает Platform::CleanupTrampoline(ThunkFn)
```

<a id="sym-1202212"></a>

## UE::Sanitizer::RaceDetector::HookAlwaysOnInstrumentation

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2204 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::HookAlwaysOnInstrumentation()
```

AST · строки 2204–2214

```
2206 Объявляет — FInstrumentationScope Scope;
2208 Перебор — for (const auto [ThunkFn, DetouredFn] : AlwaysOnInstrumentationFunctions)
2210   Вызывает Platform::ActivateTrampoline(ThunkFn)
2213 Вызывает Platform::FlushInstructionCache()
```

<a id="sym-1202213"></a>

## UE::Sanitizer::RaceDetector::HookInstrumentation

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2216 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::HookInstrumentation()
```

AST · строки 2216–2231

```
2218 Объявляет — FInstrumentationScope Scope;
2220 Перебор — for (const auto [ThunkFn, DetouredFn] : HotpatchInstrumentationFunctions)
2222   Вызывает Platform::ActivateTrampoline(ThunkFn)
2225 Перебор — for (const auto [ThunkFn, DetouredFn] : HotpatchInstrumentationFunctionsFast)
2227   Вызывает Platform::ActivateTrampoline(ThunkFn)
2230 Вызывает Platform::FlushInstructionCache()
```

<a id="sym-1202214"></a>

## UE::Sanitizer::RaceDetector::UnhookAlwaysOnInstrumentation

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2233 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::UnhookAlwaysOnInstrumentation()
```

AST · строки 2233–2243

```
2235 Объявляет — FInstrumentationScope Scope;
2237 Перебор — for (const auto [ThunkFn, DetouredFn] : AlwaysOnInstrumentationFunctions)
2239   Вызывает Platform::DeactivateTrampoline(ThunkFn, false /* bUseRETBypass */)
2242 Вызывает Platform::FlushInstructionCache()
```

<a id="sym-1202215"></a>

## UE::Sanitizer::RaceDetector::UnhookInstrumentation

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2245 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::UnhookInstrumentation()
```

AST · строки 2245–2260

```
2247 Объявляет — FInstrumentationScope Scope;
2249 Перебор — for (const auto [ThunkFn, DetouredFn] : HotpatchInstrumentationFunctions)
2251   Вызывает Platform::DeactivateTrampoline(ThunkFn, false /* bUseRETBypass */)
2254 Перебор — for (const auto [ThunkFn, DetouredFn] : HotpatchInstrumentationFunctionsFast)
2256   Вызывает Platform::DeactivateTrampoline(ThunkFn, true /* bUseRETBypass */)
2259 Вызывает Platform::FlushInstructionCache()
```

<a id="sym-1202216"></a>

## UE::Sanitizer::RaceDetector::InitializeBoot

Source/Runtime/Core/Private/Sanitizer/RaceDetector.cpp, строка 2262 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::InitializeBoot()
```

AST · строки 2262–2270

```
2264 Записывает в ContextTLSIndex значение Platform::AllocTlsSlot()
2265 Записывает в ContextTLSValue значение 0x1480lu + (unsigned long)ContextTLSIndex * sizeof(void*)
2266 Вызывает EnsureCurrentContext()
2269 Вызывает FPlatformStackWalk::InitStackWalking()
```

<a id="sym-1202217"></a>

## UE::Sanitizer::RaceDetector::InitializeBoot

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 27 · prototype

```
void UE::Sanitizer::RaceDetector::InitializeBoot()
```

Реализация для этой записи пока не установлена.

<a id="sym-1202218"></a>

## UE::Sanitizer::RaceDetector::SanitizerThreadRun

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 28 · prototype

```
void UE::Sanitizer::RaceDetector::SanitizerThreadRun(volatile bool & bContinue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202219"></a>

## UE::Sanitizer::RaceDetector::GetContextByThreadId

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 29 · prototype

```
TRefCountPtr<FContext> UE::Sanitizer::RaceDetector::GetContextByThreadId(uint32 InThreadId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202220"></a>

## UE::Sanitizer::RaceDetector::WriteToLog

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 32 · prototype

```
void UE::Sanitizer::RaceDetector::WriteToLog(FString && Message)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 651](symbols-1203.md#sym-1202106)

<a id="sym-1202221"></a>

## ForEachTlsRegion

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 49 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool ForEachTlsRegion(CallbackType && Callback)
```

AST · строки 49–103

```
52 Объявляет — void** TlsArray = *(void***)((BYTE*)NtCurrentTeb() + 0x58);
53 Если (!TlsArray)
55   Возвращает false
58 Объявляет — PEB* Peb = NtCurrentTeb()->ProcessEnvironmentBlock;
59 Если (!Peb || !Peb->Ldr)
61   Возвращает false
64 Объявляет — LIST_ENTRY* Head = &Peb->Ldr->InMemoryOrderModuleList;
65 Цикл — for (LIST_ENTRY* Entry = Head->Flink; Entry != Head; Entry = Entry->Flink)
67   Объявляет — LDR_DATA_TABLE_ENTRY* LdrEntry = CONTAINING_RECORD(Entry, LDR_DATA_TABLE_ENTRY, InMemoryOrderLinks);
68   Объявляет — BYTE* DllBase = (BYTE*)LdrEntry->DllBase;
69   Если (!DllBase)
71     Переходит к следующей итерации — continue;
74   Объявляет — IMAGE_DOS_HEADER* DosHeader = (IMAGE_DOS_HEADER*)DllBase;
75   Если (DosHeader->e_magic != IMAGE_DOS_SIGNATURE)
77     Переходит к следующей итерации — continue;
79   Объявляет — IMAGE_NT_HEADERS64* NtHeaders = (IMAGE_NT_HEADERS64*)(DllBase + DosHeader->e_lfanew);
80   Если (NtHeaders->Signature != IMAGE_NT_SIGNATURE)
82     Переходит к следующей итерации — continue;
85   Объявляет — IMAGE_DATA_DIRECTORY& TlsDataDir = NtHeaders->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_TLS];
86   Если (TlsDataDir.VirtualAddress == 0)
88     Переходит к следующей итерации — continue;
91   Объявляет — IMAGE_TLS_DIRECTORY* TlsDir = (IMAGE_TLS_DIRECTORY*)(DllBase + TlsDataDir.VirtualAddress);
92   Объявляет — DWORD TlsIndex = *(DWORD*)TlsDir->AddressOfIndex;
93   Объявляет — SIZE_T TlsSize = TlsDir->EndAddressOfRawData - TlsDir->StartAddressOfRawData;
94   Объявляет — void* TlsBase = TlsArray[TlsIndex];
96   Если (TlsBase && TlsSize > 0)
98     Вызывает Callback(TlsBase, TlsSize)
102 Возвращает true
```

<a id="sym-1202222"></a>

## ValidateTlsCleanupAssumptions

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 107 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool ValidateTlsCleanupAssumptions()
```

AST · строки 107–122

```
109 Объявляет — const BYTE* SentinelAddr = (const BYTE*)&TlsValidationSentinel;
110 Объявляет — bool bFound = false;
112 Объявляет — bool bSuccess = ForEachTlsRegion([&](void* TlsBase, SIZE_T TlsSize) { const BYTE* Base = (const BYTE*)TlsBase; if (SentinelAddr >= Base && SentinelAddr < Base + TlsSize) { bFound = true; } });
121 Возвращает bSuccess && bFound
```

<a id="sym-1202223"></a>

## ValidateTlsCleanupAssumptions::__anon497ef9d30102

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 113 · function

```
ValidateTlsCleanupAssumptions::__anon497ef9d30102(void* TlsBase, SIZE_T TlsSize)
```

Лямбда AST · строки 113–119

```
112 Захват лямбды — [&]
114 Объявляет — const BYTE* Base = (const BYTE*)TlsBase;
115 Если (SentinelAddr >= Base && SentinelAddr < Base + TlsSize)
117   Записывает в bFound значение true
```

<a id="sym-1202224"></a>

## EnsureTlsCleanupValidated

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 126 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool EnsureTlsCleanupValidated()
```

AST · строки 126–142

```
128 Если (TlsCleanupState == 0)
130   Если (ValidateTlsCleanupAssumptions())
132     Записывает в TlsCleanupState значение 1
134   Иначе
136     Записывает в TlsCleanupState значение -1
137     Вызывает UE_LOGF(LogRaceDetector, Warning, "TLS shadow cleanup disabled: could not validate TEB/PE TLS assumptions on this OS version. " "TLS-related false positives may occur.")
141 Возвращает TlsCleanupState > 0
```

<a id="sym-1202225"></a>

## FInstrumentedStartThreadArgs::SAFE_OPERATOR_NEW_DELETE

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 160 · prototype

```
FInstrumentedStartThreadArgs::SAFE_OPERATOR_NEW_DELETE()
```

[Одноимённые определения макроса](macros.md#macro-1759)

<a id="sym-1202226"></a>

## FLastErrorPreservationScope::FLastErrorPreservationScope

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 182 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FLastErrorPreservationScope::FLastErrorPreservationScope()
```

Границы Ctags · строки 182–185

```
184 Пустое тело функции.
```

<a id="sym-1202227"></a>

## FLastErrorPreservationScope::~FLastErrorPreservationScope

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 187 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FLastErrorPreservationScope::~FLastErrorPreservationScope()
```

Передаёт управление SetLastError с аргументами OriginalError. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает SetLastError(OriginalError)
```

<a id="sym-1202228"></a>

## InstrumentEndThread

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 196 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void InstrumentEndThread()
```

AST с фрагментами · строки 196–252

```
201 Если (!bRuntimeInitialized)
203   Завершает вызов без значения
206 Объявляет — HANDLE Handle = nullptr;
207 Если (FContext* ContextPtr = GetThreadContext(); FContext::IsValid(ContextPtr))
209   Объявляет — FInstrumentedStartThreadArgs* ThreadArgs = (FInstrumentedStartThreadArgs*)ContextPtr->ThreadArgs;
210   Если (ThreadArgs)
215     Цикл с условием — while ((Handle = ThreadArgs->ThreadHandle) == nullptr)
217       Вызывает FPlatformProcess::YieldThread()
219     Операция — delete ThreadArgs
220     Записывает в ContextPtr->ThreadArgs значение nullptr
224 Объявляет — START_WINAPI_INSTRUMENTATION(ReleaseCurrentContext();
224 Возвращает )
225 Если (Handle)
227   Объявляет — FSyncObjectRef Sync = GetSyncObject(Context, Handle);
228   Вызывает Sync->SyncReleaseAsSoleOwner(Context, _ReturnAddress(), Handle, TEXT("InstrumentEndThread"))
229   Вызывает Context.IncrementClock()
233 Объявляет — ULONG_PTR LowLimit, HighLimit;
234 Вызывает GetCurrentThreadStackLimits(&LowLimit, &HighLimit)
235 Вызывает UE::Sanitizer::RaceDetector::FreeMemoryRange(reinterpret_cast<void*>(LowLimit), HighLimit - LowLimit)
239 Если (EnsureTlsCleanupValidated())
241   Вызывает ForEachTlsRegion([](void* TlsBase, SIZE_T TlsSize) { UE::Sanitizer::RaceDetector::FreeMemoryRange(TlsBase, TlsSize); })
247 Вызывает ReleaseCurrentContext()
```

<a id="sym-1202229"></a>

## InstrumentEndThread::__anon497ef9d30202

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 242 · function

```
InstrumentEndThread::__anon497ef9d30202(void* TlsBase, SIZE_T TlsSize)
```

Лямбда AST · строки 242–244

```
241 Захват лямбды — []
243 Вызывает UE::Sanitizer::RaceDetector::FreeMemoryRange(TlsBase, TlsSize)
```

<a id="sym-1202230"></a>

## InstrumentedStartThread

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 254 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES DWORD WINAPI InstrumentedStartThread(LPVOID Param)
```

AST · строки 254–289

```
256 Объявляет — FInstrumentedStartThreadArgs* ThreadArgs = (FInstrumentedStartThreadArgs*)Param;
258 Объявляет — FContext& Context = EnsureCurrentContext();
259 Записывает в Context.ThreadArgs значение ThreadArgs
261 Объявляет — FInstrumentationScope InstrumentationScope;
262 Вызывает Context.ClockBank.Acquire(ThreadArgs->ClockBank, _ReturnAddress())
266 Если (ThreadArgs->ThreadHandle && bRuntimeInitialized)
269   Объявляет — FSyncObjectRef Sync = GetSyncObject(Context, ThreadArgs->ThreadHandle);
270   Вызывает Sync->SyncAcquireAsSoleOwnerOrReadOwner(Context, _ReturnAddress(), ThreadArgs->ThreadHandle, TEXT("InstrumentedStartThread"))
278 Если (ThreadArgs->bDetailedLog)
280   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] Thread starting at clock %d\n"), Context.ThreadId, Context.CurrentClock())
284 Объявляет — DWORD Result = ThreadArgs->RealStartRoutine(ThreadArgs->RealThreadParameter);
286 Вызывает InstrumentEndThread()
288 Возвращает Result
```

<a id="sym-1202231"></a>

## HANDLE

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 291 · prototype

```
HANDLE(WINAPI * TrueCreateThread)
```

Явное объявление · строки 291–291

```
291 Объявляет указатель на функцию в поле TrueCreateThread. Тип результата — HANDLE. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-1202232"></a>

## DetouredCreateThread

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 292 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES HANDLE WINAPI DetouredCreateThread(LPSECURITY_ATTRIBUTES lpThreadAttributes,SIZE_T dwStackSize,LPTHREAD_START_ROUTINE lpStartAddress,LPVOID lpParameter,DWORD dwCreationFlags,LPDWORD lpThreadId)
```

AST · строки 292–329

```
294 Объявляет — FContext& Context = EnsureCurrentContext();
297 Если (dwStackSize != 0 && dwStackSize < UE::Sanitizer::RaceDetector::MinStackSize)
299   Записывает в dwStackSize значение UE::Sanitizer::RaceDetector::MinStackSize
305 Если (Context.ThreadCreationDepth > 0)
307   Возвращает TrueCreateThread(lpThreadAttributes, dwStackSize, lpStartAddress, lpParameter, dwCreationFlags, lpThreadId)
310 Объявляет — FInstrumentationScope InstrumentationScope;
311 Если (Context.DetailedLogDepth || bDetailedLogGlobal)
313   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] Creating thread (current clock %d)\n"), Context.ThreadId, Context.CurrentClock())
316 Объявляет — FInstrumentedStartThreadArgs* Args = new FInstrumentedStartThreadArgs;
317 Записывает в Args->RealThreadParameter значение lpParameter
318 Записывает в Args->RealStartRoutine значение lpStartAddress
319 Записывает в Args->ClockBank значение Context.ClockBank
320 Записывает в Args->bDetailedLog значение Context.DetailedLogDepth
321 Вызывает Context.IncrementClock()
323 Объявляет — HANDLE Handle = TrueCreateThread(lpThreadAttributes, dwStackSize, InstrumentedStartThread, Args, dwCreationFlags, lpThreadId);
324 Если (Handle)
326   Записывает в Args->ThreadHandle значение Handle
328 Возвращает Handle
```

<a id="sym-1202233"></a>

## UPTRINT

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 331 · prototype

```
UPTRINT(WINAPI * True_beginthreadex)
```

Явное объявление · строки 331–331

```
331 Объявляет указатель на функцию в поле True_beginthreadex. Тип результата — UPTRINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-1202234"></a>

## Detoured_beginthreadex

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 332 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UPTRINT WINAPI Detoured_beginthreadex(void * security,unsigned stack_size,unsigned (__stdcall * start_address)(void *),void * arglist,unsigned initflag,unsigned * thrdaddr)
```

AST · строки 332–362

```
334 Объявляет — FContext& Context = EnsureCurrentContext();
335 Объявляет — FInstrumentationScope InstrumentationScope;
336 Если (Context.DetailedLogDepth || bDetailedLogGlobal)
338   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] Creating thread (current clock %d)\n"), Context.ThreadId, Context.CurrentClock())
342 Если (stack_size != 0 && stack_size < UE::Sanitizer::RaceDetector::MinStackSize)
344   Записывает в stack_size значение UE::Sanitizer::RaceDetector::MinStackSize
347 Объявляет — FInstrumentedStartThreadArgs* Args = new FInstrumentedStartThreadArgs;
348 Записывает в Args->RealThreadParameter значение arglist
349 Записывает в Args->RealStartRoutine значение (LPTHREAD_START_ROUTINE)start_address
350 Записывает в Args->ClockBank значение Context.ClockBank
351 Записывает в Args->bDetailedLog значение Context.DetailedLogDepth
352 Вызывает Context.IncrementClock()
354 Операция — Context.ThreadCreationDepth++
355 Объявляет — UPTRINT Handle = True_beginthreadex(security, stack_size, (unsigned(__stdcall*)(void*))InstrumentedStartThread, Args, initflag, thrdaddr);
356 Операция — Context.ThreadCreationDepth--
357 Если (Handle)
359   Записывает в Args->ThreadHandle значение (HANDLE)Handle
361 Возвращает Handle
```

<a id="sym-1202235"></a>

## DetouredFreeLibraryAndExitThread

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 365 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void WINAPI DetouredFreeLibraryAndExitThread(HMODULE hLibModule,DWORD dwExitCode)
```

AST · строки 365–369

```
367 Вызывает InstrumentEndThread()
368 Вызывает TrueFreeLibraryAndExitThread(hLibModule, dwExitCode)
```

<a id="sym-1202236"></a>

## Detoured_Cnd_do_broadcast_at_thread_exit

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 372 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void WINAPI Detoured_Cnd_do_broadcast_at_thread_exit()
```

AST · строки 372–376

```
374 Вызывает InstrumentEndThread()
375 Вызывает True_Cnd_do_broadcast_at_thread_exit()
```

<a id="sym-1202237"></a>

## DetouredExitThread

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 379 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void WINAPI DetouredExitThread(DWORD dwExitCode)
```

AST · строки 379–383

```
381 Вызывает InstrumentEndThread()
382 Вызывает TrueExitThread(dwExitCode)
```

<a id="sym-1202238"></a>

## AcquireWaitHandle

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 385 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void AcquireWaitHandle(HANDLE Handle,void * ReturnAddress,const TCHAR * OpName)
```

AST · строки 385–392

```
387 Объявляет — FContext& Context = EnsureCurrentContext();
389 Объявляет — FSyncObjectRef Sync = GetSyncObject(Context, Handle);
390 Вызывает Sync->SyncAcquire(Context, []() {}, ReturnAddress, Handle, OpName)
391 Вызывает Context.IncrementClock()
```

<a id="sym-1202239"></a>

## AcquireWaitHandle::__anon497ef9d30302

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 390 · function

```
AcquireWaitHandle::__anon497ef9d30302()
```

Лямбда AST · строки 390–390

```
390 Захват лямбды — []
390 Пустое тело функции.
```

<a id="sym-1202240"></a>

## DWORD

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 394 · prototype

```
DWORD(WINAPI * TrueWaitForSingleObject)
```

Явное объявление · строки 394–394

```
394 Объявляет указатель на функцию в поле TrueWaitForSingleObject. Тип результата — DWORD. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-1202241"></a>

## DWORD

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 395 · prototype

```
DWORD(WINAPI * TrueWaitForSingleObjectEx)
```

Явное объявление · строки 395–395

```
395 Объявляет указатель на функцию в поле TrueWaitForSingleObjectEx. Тип результата — DWORD. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-1202242"></a>

## DetouredWaitForSingleObject

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 397 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES DWORD WINAPI DetouredWaitForSingleObject(HANDLE hHandle,DWORD dwMilliseconds)
```

AST с фрагментами · строки 397–411

```
400 Объявляет — DWORD Result = TrueWaitForSingleObjectEx(hHandle, dwMilliseconds, FALSE);
402 Фрагмент с неоднозначным синтаксисом — START_WINAPI_INSTRUMENTATION(return Result)
402 Операция — ;
403 Объявляет — FLastErrorPreservationScope LastErrorScope;
404 Если (Result == WAIT_OBJECT_0)
406   Вызывает AcquireWaitHandle(hHandle, _ReturnAddress(), TEXT("WaitForSingleObject"))
409 Вызывает FINISH_WINAPI_INSTRUMENTATION()
410 Возвращает Result
```

<a id="sym-1202243"></a>

## DetouredWaitForSingleObjectEx

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 413 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES DWORD WINAPI DetouredWaitForSingleObjectEx(HANDLE hHandle,DWORD dwMilliseconds,BOOL bAlertable)
```

AST с фрагментами · строки 413–427

```
415 Объявляет — DWORD Result = TrueWaitForSingleObjectEx(hHandle, dwMilliseconds, bAlertable);
417 Фрагмент с неоднозначным синтаксисом — START_WINAPI_INSTRUMENTATION(return Result)
417 Операция — ;
418 Объявляет — FLastErrorPreservationScope LastErrorScope;
420 Если (Result == WAIT_OBJECT_0)
422   Вызывает AcquireWaitHandle(hHandle, _ReturnAddress(), TEXT("WaitForSingleObjectEx"))
425 Вызывает FINISH_WINAPI_INSTRUMENTATION()
426 Возвращает Result
```

<a id="sym-1202244"></a>

## BOOL

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 429 · prototype

```
BOOL(WINAPI * TrueSetEvent)
```

Явное объявление · строки 429–429

```
429 Объявляет указатель на функцию в поле TrueSetEvent. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-1202245"></a>

## DetouredSetEvent

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 430 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES BOOL WINAPI DetouredSetEvent(HANDLE hHandle)
```

AST с фрагментами · строки 430–444

```
432 Вложенное определение — START_WINAPI_INSTRUMENTATION(return TrueSetEvent(hHandle));
440 Объявляет — BOOL Result = TrueSetEvent(hHandle);
442 Вызывает FINISH_WINAPI_INSTRUMENTATION()
443 Возвращает Result
```

<a id="sym-1202246"></a>

## DetouredSetEvent::__anon497ef9d30402

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 437 · function

```
DetouredSetEvent::__anon497ef9d30402()
```

Лямбда AST · строки 437–437

```
437 Захват лямбды — []
437 Пустое тело функции.
```

<a id="sym-1202247"></a>

## BOOL

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 446 · prototype

```
BOOL(WINAPI * TrueWaitOnAddress)
```

Явное объявление · строки 446–446

```
446 Объявляет указатель на функцию в поле TrueWaitOnAddress. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-1202248"></a>

## DetouredWaitOnAddress

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 447 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES BOOL WINAPI DetouredWaitOnAddress(volatile VOID * Address,PVOID CompareAddress,SIZE_T AddressSize,DWORD dwMilliseconds)
```

AST с фрагментами · строки 447–480

```
449 Объявляет — BOOL Result = TrueWaitOnAddress(Address, CompareAddress, AddressSize, dwMilliseconds);
451 Фрагмент с неоднозначным синтаксисом — START_WINAPI_INSTRUMENTATION(return Result)
451 Операция — ;
452 Объявляет — FLastErrorPreservationScope LastErrorScope;
454 Если (Result)
457   Объявляет — const uint8* Ptr1 = (const uint8*)Address;
458   Объявляет — const uint8* Ptr2 = (const uint8*)CompareAddress;
460   Объявляет — bool bIsValueChanged = false;
461   Цикл — for (SIZE_T Index = 0; Index < AddressSize; ++Index)
463     Если (Ptr1[Index] != Ptr2[Index])
465       Записывает в bIsValueChanged значение true
466       Выходит из ближайшего цикла или switch — break;
470   Если (bIsValueChanged)
472     Объявляет — FSyncObjectRef Sync = GetSyncObject(Context, (void*)Address);
473     Вызывает Sync->SyncAcquire(Context, []() {}, _ReturnAddress(), (void*)Address, TEXT("WaitOnAddress"))
474     Вызывает Context.IncrementClock()
478 Вызывает FINISH_WINAPI_INSTRUMENTATION()
479 Возвращает Result
```

<a id="sym-1202249"></a>

## DetouredWaitOnAddress::__anon497ef9d30502

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 473 · function

```
DetouredWaitOnAddress::__anon497ef9d30502()
```

Лямбда AST · строки 473–473

```
473 Захват лямбды — []
473 Пустое тело функции.
```

<a id="sym-1202250"></a>

## DetouredWakeByAddressSingle

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 483 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void WINAPI DetouredWakeByAddressSingle(PVOID Address)
```

AST с фрагментами · строки 483–497

```
485 Объявляет — START_WINAPI_INSTRUMENTATION(TrueWakeByAddressSingle(Address);
485 Возвращает )
488 Объявляет — FLastErrorPreservationScope LastErrorScope;
489 Объявляет — FSyncObjectRef Sync = GetSyncObject(Context, Address);
490 Вызывает Sync->SyncRelease(Context, []() {}, _ReturnAddress(), Address, TEXT("WakeByAddressSingle"))
491 Вызывает Context.IncrementClock()
494 Вызывает TrueWakeByAddressSingle(Address)
496 Вызывает FINISH_WINAPI_INSTRUMENTATION()
```

<a id="sym-1202251"></a>

## DetouredWakeByAddressSingle::__anon497ef9d30602

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 490 · function

```
DetouredWakeByAddressSingle::__anon497ef9d30602()
```

Лямбда AST · строки 490–490

```
490 Захват лямбды — []
490 Пустое тело функции.
```

<a id="sym-1202252"></a>

## BOOL

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 500 · prototype

```
BOOL(WINAPI * TrueTryEnterCriticalSection)
```

Явное объявление · строки 500–500

```
500 Объявляет указатель на функцию в поле TrueTryEnterCriticalSection. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-1202253"></a>

## DetouredTryEnterCriticalSection

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 501 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES BOOL WINAPI DetouredTryEnterCriticalSection(CRITICAL_SECTION * lpCriticalSection)
```

AST с фрагментами · строки 501–518

```
503 Объявляет — BOOL Result = TrueTryEnterCriticalSection(lpCriticalSection);
505 Фрагмент с неоднозначным синтаксисом — START_WINAPI_INSTRUMENTATION(return Result)
505 Операция — ;
506 Объявляет — FLastErrorPreservationScope LastErrorScope;
509 Если (Result)
511   Объявляет — FSyncObjectRef Sync = GetSyncObject(Context, lpCriticalSection);
512   Вызывает Sync->SyncAcquireAsSoleOwnerOrReadOwner(Context, _ReturnAddress(), lpCriticalSection, TEXT("TryEnterCriticalSection"))
513   Вызывает Context.IncrementClock()
516 Вызывает FINISH_WINAPI_INSTRUMENTATION()
517 Возвращает Result
```

<a id="sym-1202254"></a>

## DetouredEnterCriticalSection

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 521 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void WINAPI DetouredEnterCriticalSection(CRITICAL_SECTION * lpCriticalSection)
```

AST · строки 521–537

```
523 Вызывает TrueEnterCriticalSection(lpCriticalSection)
525 Вызывает START_WINAPI_INSTRUMENTATION(return)
526 Объявляет — FLastErrorPreservationScope LastErrorScope;
531 Объявляет — FSyncObjectRef Sync = GetSyncObject(Context, lpCriticalSection);
532 Вызывает Sync->SyncAcquireAsSoleOwnerOrReadOwner(Context, _ReturnAddress(), lpCriticalSection, TEXT("EnterCriticalSection"))
533 Вызывает Context.IncrementClock()
536 Вызывает FINISH_WINAPI_INSTRUMENTATION()
```

<a id="sym-1202255"></a>

## DetouredLeaveCriticalSection

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 540 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void WINAPI DetouredLeaveCriticalSection(CRITICAL_SECTION * lpCriticalSection)
```

AST с фрагментами · строки 540–555

```
542 Объявляет — START_WINAPI_INSTRUMENTATION(TrueLeaveCriticalSection(lpCriticalSection);
542 Возвращает )
545 Объявляет — FLastErrorPreservationScope LastErrorScope;
548 Объявляет — FSyncObjectRef Sync = GetSyncObject(Context, lpCriticalSection);
549 Вызывает Sync->SyncReleaseAsSoleOwner(Context, _ReturnAddress(), lpCriticalSection, TEXT("LeaveCriticalSection"))
550 Вызывает Context.IncrementClock()
552 Вызывает TrueLeaveCriticalSection(lpCriticalSection)
554 Вызывает FINISH_WINAPI_INSTRUMENTATION()
```

<a id="sym-1202256"></a>

## DetouredAcquireSRWLockShared

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 559 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void WINAPI DetouredAcquireSRWLockShared(PSRWLOCK SRWLock)
```

AST · строки 559–574

```
561 Вызывает TrueAcquireSRWLockShared(SRWLock)
563 Вызывает START_WINAPI_INSTRUMENTATION(return)
564 Объявляет — FLastErrorPreservationScope LastErrorScope;
568 Объявляет — FSyncObjectRef Sync = GetSyncObject(Context, SRWLock);
569 Вызывает Sync->SyncAcquireAsSoleOwnerOrReadOwner(Context, _ReturnAddress(), SRWLock, TEXT("AcquireSRWLockShared"))
570 Вызывает Context.IncrementClock()
573 Вызывает FINISH_WINAPI_INSTRUMENTATION()
```

<a id="sym-1202257"></a>

## BOOLEAN

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 576 · prototype

```
BOOLEAN(WINAPI * TrueTryAcquireSRWLockShared)
```

Явное объявление · строки 576–576

```
576 Объявляет указатель на функцию в поле TrueTryAcquireSRWLockShared. Тип результата — BOOLEAN. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-1202258"></a>

## DetouredTryAcquireSRWLockShared

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 577 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES BOOLEAN WINAPI DetouredTryAcquireSRWLockShared(PSRWLOCK SRWLock)
```

AST с фрагментами · строки 577–593

```
579 Объявляет — BOOLEAN Result = TrueTryAcquireSRWLockShared(SRWLock);
581 Фрагмент с неоднозначным синтаксисом — START_WINAPI_INSTRUMENTATION(return Result)
581 Операция — ;
583 Объявляет — FLastErrorPreservationScope LastErrorScope;
584 Если (Result)
586   Объявляет — FSyncObjectRef Sync = GetSyncObject(Context, SRWLock);
587   Вызывает Sync->SyncAcquireAsSoleOwnerOrReadOwner(Context, _ReturnAddress(), SRWLock, TEXT("TryAcquireSRWLockShared"))
588   Вызывает Context.IncrementClock()
591 Вызывает FINISH_WINAPI_INSTRUMENTATION()
592 Возвращает Result
```

<a id="sym-1202259"></a>

## DetouredReleaseSRWLockShared

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 596 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void WINAPI DetouredReleaseSRWLockShared(PSRWLOCK SRWLock)
```

AST с фрагментами · строки 596–610

```
598 Объявляет — START_WINAPI_INSTRUMENTATION(TrueReleaseSRWLockShared(SRWLock);
598 Возвращает )
601 Объявляет — FLastErrorPreservationScope LastErrorScope;
602 Объявляет — FSyncObjectRef Sync = GetSyncObject(Context, SRWLock);
603 Вызывает Sync->SyncRelease(Context, []() {}, _ReturnAddress(), SRWLock, TEXT("ReleaseSRWLockShared"))
604 Вызывает Context.IncrementClock()
607 Вызывает TrueReleaseSRWLockShared(SRWLock)
609 Вызывает FINISH_WINAPI_INSTRUMENTATION()
```

<a id="sym-1202260"></a>

## DetouredReleaseSRWLockShared::__anon497ef9d30702

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 603 · function

```
DetouredReleaseSRWLockShared::__anon497ef9d30702()
```

Лямбда AST · строки 603–603

```
603 Захват лямбды — []
603 Пустое тело функции.
```

<a id="sym-1202261"></a>

## DetouredAcquireSRWLockExclusive

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 613 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void WINAPI DetouredAcquireSRWLockExclusive(PSRWLOCK SRWLock)
```

AST · строки 613–628

```
615 Вызывает TrueAcquireSRWLockExclusive(SRWLock)
617 Вызывает START_WINAPI_INSTRUMENTATION(return)
618 Объявляет — FLastErrorPreservationScope LastErrorScope;
622 Объявляет — FSyncObjectRef Sync = GetSyncObject(Context, SRWLock);
623 Вызывает Sync->SyncAcquireAsSoleOwnerOrReadOwner(Context, _ReturnAddress(), SRWLock, TEXT("AcquireSRWLockExclusive"))
624 Вызывает Context.IncrementClock()
627 Вызывает FINISH_WINAPI_INSTRUMENTATION()
```

<a id="sym-1202262"></a>

## BOOLEAN

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 630 · prototype

```
BOOLEAN(WINAPI * TrueTryAcquireSRWLockExclusive)
```

Явное объявление · строки 630–630

```
630 Объявляет указатель на функцию в поле TrueTryAcquireSRWLockExclusive. Тип результата — BOOLEAN. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-1202263"></a>

## DetouredTryAcquireSRWLockExclusive

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 631 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES BOOLEAN WINAPI DetouredTryAcquireSRWLockExclusive(PSRWLOCK SRWLock)
```

AST с фрагментами · строки 631–647

```
633 Объявляет — BOOLEAN Result = TrueTryAcquireSRWLockExclusive(SRWLock);
635 Фрагмент с неоднозначным синтаксисом — START_WINAPI_INSTRUMENTATION(return Result)
635 Операция — ;
636 Объявляет — FLastErrorPreservationScope LastErrorScope;
638 Если (Result)
640   Объявляет — FSyncObjectRef Sync = GetSyncObject(Context, SRWLock);
641   Вызывает Sync->SyncAcquireAsSoleOwnerOrReadOwner(Context, _ReturnAddress(), SRWLock, TEXT("TryAcquireSRWLockExclusive"))
642   Вызывает Context.IncrementClock()
645 Вызывает FINISH_WINAPI_INSTRUMENTATION()
646 Возвращает Result
```

<a id="sym-1202264"></a>

## DetouredReleaseSRWLockExclusive

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 650 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void WINAPI DetouredReleaseSRWLockExclusive(PSRWLOCK SRWLock)
```

AST с фрагментами · строки 650–664

```
652 Объявляет — START_WINAPI_INSTRUMENTATION(TrueReleaseSRWLockExclusive(SRWLock);
652 Возвращает )
655 Объявляет — FLastErrorPreservationScope LastErrorScope;
656 Объявляет — FSyncObjectRef Sync = GetSyncObject(Context, SRWLock);
657 Вызывает Sync->SyncReleaseAsSoleOwner(Context, _ReturnAddress(), SRWLock, TEXT("ReleaseSRWLockExclusive"))
658 Вызывает Context.IncrementClock()
661 Вызывает TrueReleaseSRWLockExclusive(SRWLock)
663 Вызывает FINISH_WINAPI_INSTRUMENTATION()
```

<a id="sym-1202265"></a>

## DetouredRtlAllocateHeap

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 673 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES LPVOID STDAPICALLTYPE DetouredRtlAllocateHeap(HANDLE hHeap,DWORD dwFlags,SIZE_T dwBytes)
```

AST с фрагментами · строки 673–679

```
675 Фрагмент с неоднозначным синтаксисом — START_WINAPI_INSTRUMENTATION(return TrueRtlAllocateHeap(hHeap, dwFlags, dwBytes);)
675 Операция — ;
676 Объявляет — LPVOID Result = TrueRtlAllocateHeap(hHeap, dwFlags, dwBytes);
677 Вызывает FINISH_WINAPI_INSTRUMENTATION()
678 Возвращает Result
```

<a id="sym-1202266"></a>

## DetouredRtlFreeHeap

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 689 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES NTSTATUS STDAPICALLTYPE DetouredRtlFreeHeap(HANDLE hHeap,DWORD dwFlags,LPVOID lpMem)
```

AST с фрагментами · строки 689–711

```
691 Фрагмент с неоднозначным синтаксисом — START_WINAPI_INSTRUMENTATION(return TrueRtlFreeHeap(hHeap, dwFlags, lpMem);)
691 Операция — ;
693 Объявляет — SIZE_T Size = 0;
694 Если (lpMem)
696   Записывает в Size значение HeapSize(hHeap, dwFlags & HEAP_NO_SERIALIZE, lpMem)
701 Если (lpMem && Size)
703   Вызывает FreeMemoryRange(lpMem, Size)
706 Объявляет — NTSTATUS Result = TrueRtlFreeHeap(hHeap, dwFlags, lpMem);
708 Вызывает FINISH_WINAPI_INSTRUMENTATION()
710 Возвращает Result
```

<a id="sym-1202267"></a>

## DetouredRtlReallocateHeap

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 720 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES PVOID NTAPI DetouredRtlReallocateHeap(PVOID hHeap,ULONG dwFlags,PVOID lpMem,ULONG dwBytes)
```

AST с фрагментами · строки 720–774

```
726 Если (dwFlags & 0x800000)
728   Возвращает TrueRtlReallocateHeap(hHeap, dwFlags, lpMem, dwBytes)
731 Фрагмент с неоднозначным синтаксисом — START_WINAPI_INSTRUMENTATION(return TrueRtlReallocateHeap(hHeap, dwFlags, lpMem, dwBytes))
731 Операция — ;
733 Если (dwFlags & HEAP_REALLOC_IN_PLACE_ONLY)
740   Если (lpMem)
742     Объявляет — const SIZE_T OldSize = HeapSize(hHeap, dwFlags & HEAP_NO_SERIALIZE, lpMem);
744     Если (OldSize > dwBytes)
746       Вызывает FreeMemoryRange((void*)((UPTRINT)lpMem + dwBytes), OldSize - dwBytes)
750   Возвращает TrueRtlReallocateHeap(hHeap, dwFlags, lpMem, dwBytes)
754 Объявляет — void* NewPtr = TrueRtlAllocateHeap(hHeap, dwFlags, dwBytes);
756 Если (lpMem)
758   Объявляет — const SIZE_T OldSize = HeapSize(hHeap, dwFlags & HEAP_NO_SERIALIZE, lpMem);
759   Если (OldSize > 0)
761     Если (NewPtr)
763       Вызывает FMemory::Memcpy(NewPtr, lpMem, FMath::Min((ULONG)OldSize, dwBytes))
766     Вызывает FreeMemoryRange(lpMem, OldSize)
768   Вызывает TrueRtlFreeHeap(hHeap, dwFlags, lpMem)
771 Вызывает FINISH_WINAPI_INSTRUMENTATION()
773 Возвращает NewPtr
```

<a id="sym-1202268"></a>

## DetouredNtUnmapViewOfSectionEx

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 784 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES NTSTATUS NTAPI DetouredNtUnmapViewOfSectionEx(HANDLE ProcessHandle,PVOID BaseAddress,ULONG Flags)
```

AST с фрагментами · строки 784–809

```
787 Если (BaseAddress && ProcessHandle == GetCurrentProcess())
789   Фрагмент с неоднозначным синтаксисом — START_WINAPI_INSTRUMENTATION(return TrueNtUnmapViewOfSectionEx(ProcessHandle, BaseAddress, Flags))
789   Операция — ;
791   Объявляет — MEMORY_BASIC_INFORMATION MemInfo;
792   Объявляет — const uint8* Addr = (const uint8*)BaseAddress;
793   Цикл с условием — while (VirtualQuery(Addr, &MemInfo, sizeof(MemInfo)) && MemInfo.AllocationBase == BaseAddress)
795     Если (MemInfo.State == MEM_COMMIT)
797       Вызывает FreeMemoryRange((void*)Addr, MemInfo.RegionSize)
799     Обновляет Addr операцией += с MemInfo.RegionSize
802   Объявляет — NTSTATUS Result = TrueNtUnmapViewOfSectionEx(ProcessHandle, BaseAddress, Flags);
804   Вызывает FINISH_WINAPI_INSTRUMENTATION()
805   Возвращает Result
808 Возвращает TrueNtUnmapViewOfSectionEx(ProcessHandle, BaseAddress, Flags)
```

<a id="sym-1202269"></a>

## DetouredSuspendThread

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 818 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES DWORD NTAPI DetouredSuspendThread(HANDLE ThreadHandle)
```

AST с фрагментами · строки 818–840

```
820 Фрагмент с неоднозначным синтаксисом — START_WINAPI_INSTRUMENTATION(return TrueSuspendThread(ThreadHandle))
820 Операция — ;
826 Объявляет — DWORD result = TrueSuspendThread(ThreadHandle);
827 Если (result != (DWORD)-1)
829   Объявляет — DWORD ThreadId = ::GetThreadId(ThreadHandle);
830   Объявляет — TRefCountPtr<FContext> SuspendedThreadContext = GetContextByThreadId(ThreadId);
831   Если (SuspendedThreadContext)
833     Вызывает Context.ClockBank.Acquire(SuspendedThreadContext->ClockBank, _ReturnAddress())
837 Вызывает FINISH_WINAPI_INSTRUMENTATION()
839 Возвращает result
```

<a id="sym-1202270"></a>

## DetouredResumeThread

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 849 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES DWORD NTAPI DetouredResumeThread(HANDLE ThreadHandle)
```

AST с фрагментами · строки 849–872

```
851 Фрагмент с неоднозначным синтаксисом — START_WINAPI_INSTRUMENTATION(return TrueResumeThread(ThreadHandle))
851 Операция — ;
856 Объявляет — FSyncObjectRef Sync = GetSyncObject(Context, ThreadHandle);
857 Вызывает Sync->SyncReleaseAsSoleOwner(Context, _ReturnAddress(), ThreadHandle, TEXT("ResumeThread"))
861 Объявляет — DWORD ThreadId = ::GetThreadId(ThreadHandle);
862 Объявляет — TRefCountPtr<FContext> SuspendedThreadContext = GetContextByThreadId(ThreadId);
863 Если (SuspendedThreadContext)
865   Вызывает SuspendedThreadContext->ClockBank.Acquire(Context.ClockBank, _ReturnAddress())
867 Объявляет — DWORD result = TrueResumeThread(ThreadHandle);
869 Вызывает FINISH_WINAPI_INSTRUMENTATION()
871 Возвращает result
```

<a id="sym-1202271"></a>

## PopulateDetouredFunctions

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 877 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void PopulateDetouredFunctions()
```

AST · строки 877–937

```
879 Если (!DetouredFunctions.IsEmpty())
881   Завершает вызов без значения
884 Записывает в TrueSuspendThread значение ::SuspendThread
885 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueSuspendThread, DetouredSuspendThread)
886 Записывает в TrueResumeThread значение ::ResumeThread
887 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueResumeThread, DetouredResumeThread)
888 Записывает в TrueWaitForSingleObject значение ::WaitForSingleObject
889 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueWaitForSingleObject, DetouredWaitForSingleObject)
890 Записывает в TrueWaitForSingleObjectEx значение ::WaitForSingleObjectEx
891 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueWaitForSingleObjectEx, DetouredWaitForSingleObjectEx)
892 Записывает в TrueSetEvent значение ::SetEvent
893 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueSetEvent, DetouredSetEvent)
895 Записывает в TrueWaitOnAddress значение ::WaitOnAddress
896 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueWaitOnAddress, DetouredWaitOnAddress)
897 Записывает в TrueWakeByAddressSingle значение ::WakeByAddressSingle
898 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueWakeByAddressSingle, DetouredWakeByAddressSingle)
900 Записывает в TrueLeaveCriticalSection значение ::LeaveCriticalSection
901 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueLeaveCriticalSection, DetouredLeaveCriticalSection)
902 Записывает в TrueTryEnterCriticalSection значение ::TryEnterCriticalSection
903 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueTryEnterCriticalSection, DetouredTryEnterCriticalSection)
904 Записывает в TrueEnterCriticalSection значение ::EnterCriticalSection
905 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueEnterCriticalSection, DetouredEnterCriticalSection)
907 Записывает в TrueAcquireSRWLockShared значение ::AcquireSRWLockShared
908 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueAcquireSRWLockShared, DetouredAcquireSRWLockShared)
909 Записывает в TrueTryAcquireSRWLockShared значение ::TryAcquireSRWLockShared
910 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueTryAcquireSRWLockShared, DetouredTryAcquireSRWLockShared)
911 Записывает в TrueReleaseSRWLockShared значение ::ReleaseSRWLockShared
912 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueReleaseSRWLockShared, DetouredReleaseSRWLockShared)
913 Записывает в TrueAcquireSRWLockExclusive значение ::AcquireSRWLockExclusive
914 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueAcquireSRWLockExclusive, DetouredAcquireSRWLockExclusive)
915 Записывает в TrueTryAcquireSRWLockExclusive значение ::TryAcquireSRWLockExclusive
916 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueTryAcquireSRWLockExclusive, DetouredTryAcquireSRWLockExclusive)
917 Записывает в TrueReleaseSRWLockExclusive значение ::ReleaseSRWLockExclusive
918 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueReleaseSRWLockExclusive, DetouredReleaseSRWLockExclusive)
922 Записывает в TrueRtlFreeHeap значение (RTLFREEHEAP*)GetProcAddress(GetModuleHandleA("ntdll"), "RtlFreeHeap")
923 Записывает в TrueRtlReallocateHeap значение (RTLREALLOCATEHEAP*)GetProcAddress(GetModuleHandleA("ntdll"), "RtlReAllocateHeap")
924 Записывает в TrueRtlAllocateHeap значение (RTLALLOCATEHEAP*)GetProcAddress(GetModuleHandleA("ntdll"), "RtlAllocateHeap")
926 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueRtlFreeHeap, DetouredRtlFreeHeap)
927 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueRtlReallocateHeap, DetouredRtlReallocateHeap)
928 Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueRtlAllocateHeap, DetouredRtlAllocateHeap)
932 Записывает в TrueNtUnmapViewOfSectionEx значение (NTUNMAPVIEWOFSECTIONEX*)GetProcAddress(GetModuleHandleA("ntdll"), "NtUnmapViewOfSectionEx")
933 Если (TrueNtUnmapViewOfSectionEx)
935   Вызывает DetouredFunctions.Emplace(&(PVOID&)TrueNtUnmapViewOfSectionEx, DetouredNtUnmapViewOfSectionEx)
```

<a id="sym-1202272"></a>

## UE::Sanitizer::RaceDetector::Platform::SanitizerThreadProc

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 958 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES DWORD WINAPI UE::Sanitizer::RaceDetector::Platform::SanitizerThreadProc(LPVOID lpParameter)
```

AST · строки 958–962

```
960 Вызывает SanitizerThreadRun(bSanitizerThreadContinue)
961 Возвращает 0
```

<a id="sym-1202273"></a>

## UE::Sanitizer::RaceDetector::Platform::HasShadowMemoryMapped

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 964 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::Platform::HasShadowMemoryMapped()
```

AST · строки 964–967

```
966 Возвращает bHasShadowMemoryMapped
```

<a id="sym-1202274"></a>

## UE::Sanitizer::RaceDetector::Platform::SleepMS

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 969 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::SleepMS(uint32 MilliSeconds)
```

Передаёт управление Sleep с аргументами MilliSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 969–972

```
971 Вызывает Sleep(MilliSeconds)
```

<a id="sym-1202275"></a>

## UE::Sanitizer::RaceDetector::Platform::PrepareTrampoline

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 974 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::PrepareTrampoline(void * ThunkFunctionAddress,void * DestFunctionAddress,bool bUseRETBypass)
```

AST · строки 974–1020

```
976 Объявляет — UPTRINT ThunkFunctionStart = (UPTRINT)ThunkFunctionAddress;
978 Объявляет — uint8* PrefixStart = (uint8*)(ThunkFunctionStart - INSTRUMENTATION_HOTPATCH_PREFIX_NOPS);
979 Цикл — for (int32 Index = 0; Index < INSTRUMENTATION_HOTPATCH_PREFIX_NOPS; ++Index)
982   Если (PrefixStart[Index] != 0x90)
985     Вызывает UE_LOGF(LogRaceDetector, Fatal, "The function at address %p doesn't have a patchable prefix or was already patched by another system", ThunkFunctionAddress)
986     Завершает вызов без значения
990 Объявляет — uint16* FunctionStart = (uint16*)(ThunkFunctionStart);
991 Если (*FunctionStart != 0xC3C3 /* RETs */ && *FunctionStart != 0x9066 /* Two byte NOP */)
993   Вызывает UE_LOGF(LogRaceDetector, Fatal, "The function at address %p doesn't have a patchable entry or was already patched by another system", ThunkFunctionAddress)
994   Завершает вызов без значения
997 Объявляет — unsigned long OldProtection;
998 Если (!VirtualProtect(reinterpret_cast<void*>(PrefixStart), INSTRUMENTATION_HOTPATCH_TOTAL_NOPS, PAGE_EXECUTE_READWRITE, &OldProtection))
1000   Вызывает UE_LOGF(LogRaceDetector, Fatal, "Unable to change page protection for hotpatching at %p (error %d)", ThunkFunctionAddress, GetLastError())
1004 Объявляет — uint8* Trampoline = (uint8*)(ThunkFunctionStart - INSTRUMENTATION_HOTPATCH_PREFIX_NOPS);
1005 Записывает в *(uint16*)(Trampoline + 0) значение 0xB848
1006 Записывает в *(uint64*)(Trampoline + 2) значение (uint64)DestFunctionAddress
1007 Записывает в *(uint16*)(Trampoline + 10) значение 0xE0FF
1010 Если (bUseRETBypass)
1012   Записывает в *(uint16*)ThunkFunctionStart значение 0xC3C3
1016 Если (!VirtualProtect(reinterpret_cast<void*>(PrefixStart), INSTRUMENTATION_HOTPATCH_TOTAL_NOPS, OldProtection, &OldProtection))
1018   Вызывает UE_LOGF(LogRaceDetector, Fatal, "Unable to restore page protection for hotpatching at %p (error %d)", ThunkFunctionAddress, GetLastError())
```

<a id="sym-1202276"></a>

## UE::Sanitizer::RaceDetector::Platform::CleanupTrampoline

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1022 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::CleanupTrampoline(void * ThunkFunctionAddress)
```

AST · строки 1022–1046

```
1024 Объявляет — UPTRINT ThunkFunctionStart = (UPTRINT)ThunkFunctionAddress;
1026 Объявляет — uint8* PrefixStart = (uint8*)(ThunkFunctionStart - INSTRUMENTATION_HOTPATCH_PREFIX_NOPS);
1028 Объявляет — unsigned long OldProtection;
1029 Если (!VirtualProtect(PrefixStart, INSTRUMENTATION_HOTPATCH_TOTAL_NOPS, PAGE_EXECUTE_READWRITE, &OldProtection))
1031   Вызывает UE_LOGF(LogRaceDetector, Fatal, "Unable to change page protection for hotpatching at %p (error %d)", ThunkFunctionAddress, GetLastError())
1036 Записывает в *(uint16*)ThunkFunctionStart значение 0x9066
1039 Вызывает memset(PrefixStart, 0x90, INSTRUMENTATION_HOTPATCH_PREFIX_NOPS)
1042 Если (!VirtualProtect(PrefixStart, INSTRUMENTATION_HOTPATCH_TOTAL_NOPS, OldProtection, &OldProtection))
1044   Вызывает UE_LOGF(LogRaceDetector, Fatal, "Unable to restore page protection for hotpatching at %p (error %d)", ThunkFunctionAddress, GetLastError())
```

<a id="sym-1202277"></a>

## UE::Sanitizer::RaceDetector::Platform::ActivateTrampoline

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1048 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::ActivateTrampoline(void * ThunkFunctionAddress)
```

AST · строки 1048–1068

```
1050 Объявляет — UPTRINT ThunkFunctionStart = (UPTRINT)ThunkFunctionAddress;
1052 Объявляет — unsigned long OldProtection;
1053 Если (!VirtualProtect(reinterpret_cast<void*>(ThunkFunctionStart - INSTRUMENTATION_HOTPATCH_PREFIX_NOPS), INSTRUMENTATION_HOTPATCH_TOTAL_NOPS, PAGE_EXECUTE_READWRITE, &OldProtection))
1055   Вызывает UE_LOGF(LogRaceDetector, Fatal, "Unable to change page protection for hotpatching at %p (error %d)", ThunkFunctionAddress, GetLastError())
1060 Объявляет — uint16 JmpRelativeOperand = 0xFE - INSTRUMENTATION_HOTPATCH_PREFIX_NOPS;
1061 Записывает в *(uint16*)ThunkFunctionStart значение (uint16)(JmpRelativeOperand << 8) | 0xEB
1064 Если (!VirtualProtect(reinterpret_cast<void*>(ThunkFunctionStart - INSTRUMENTATION_HOTPATCH_PREFIX_NOPS), INSTRUMENTATION_HOTPATCH_TOTAL_NOPS, OldProtection, &OldProtection))
1066   Вызывает UE_LOGF(LogRaceDetector, Fatal, "Unable to restore page protection for hotpatching at %p (error %d)", ThunkFunctionAddress, GetLastError())
```

<a id="sym-1202278"></a>

## UE::Sanitizer::RaceDetector::Platform::DeactivateTrampoline

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1070 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::DeactivateTrampoline(void * ThunkFunctionAddress,bool bUseRETBypass)
```

AST · строки 1070–1096

```
1072 Объявляет — UPTRINT ThunkFunctionStart = (UPTRINT)ThunkFunctionAddress;
1074 Объявляет — unsigned long OldProtection;
1075 Если (!VirtualProtect(reinterpret_cast<void*>(ThunkFunctionStart - INSTRUMENTATION_HOTPATCH_PREFIX_NOPS), INSTRUMENTATION_HOTPATCH_TOTAL_NOPS, PAGE_EXECUTE_READWRITE, &OldProtection))
1077   Вызывает UE_LOGF(LogRaceDetector, Fatal, "Unable to change page protection for hotpatching at %p (error %d)", ThunkFunctionAddress, GetLastError())
1081 Если (bUseRETBypass)
1083   Записывает в *(uint16*)ThunkFunctionStart значение 0xC3C3
1085 Иначе
1088   Записывает в *(uint16*)ThunkFunctionStart значение 0x9066
1092 Если (!VirtualProtect(reinterpret_cast<void*>(ThunkFunctionStart - INSTRUMENTATION_HOTPATCH_PREFIX_NOPS), INSTRUMENTATION_HOTPATCH_TOTAL_NOPS, OldProtection, &OldProtection))
1094   Вызывает UE_LOGF(LogRaceDetector, Fatal, "Unable to restore page protection for hotpatching at %p (error %d)", ThunkFunctionAddress, GetLastError())
```

<a id="sym-1202279"></a>

## UE::Sanitizer::RaceDetector::Platform::HideFirstChanceExceptionInVisualStudio

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1098 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::HideFirstChanceExceptionInVisualStudio()
```

AST с фрагментами · строки 1098–1111

```
1103 Операция — __try { RaiseException(0x0E0736170, 0, 0, 0); } __except (EXCEPTION_EXECUTE_HANDLER) CA_SUPPRESS(6322) { }
```

<a id="sym-1202280"></a>

## UE::Sanitizer::RaceDetector::Platform::FlushInstructionCache

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1113 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::FlushInstructionCache()
```

AST · строки 1113–1116

```
1115 Вызывает ::FlushInstructionCache(GetCurrentProcess(), 0, 0)
```

<a id="sym-1202281"></a>

## UE::Sanitizer::RaceDetector::Platform::GetCurrentThreadId

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1118 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint32 UE::Sanitizer::RaceDetector::Platform::GetCurrentThreadId()
```

AST · строки 1118–1121

```
1120 Возвращает ::GetCurrentThreadId()
```

<a id="sym-1202282"></a>

## UE::Sanitizer::RaceDetector::Platform::GetTlsValue

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1123 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void * UE::Sanitizer::RaceDetector::Platform::GetTlsValue(uint32 Index)
```

AST · строки 1123–1126

```
1125 Возвращает ::TlsGetValue(Index)
```

<a id="sym-1202283"></a>

## UE::Sanitizer::RaceDetector::Platform::SetTlsValue

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1128 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::SetTlsValue(uint32 Index,void * Value)
```

AST · строки 1128–1131

```
1130 Вызывает ::TlsSetValue(Index, Value)
```

<a id="sym-1202284"></a>

## UE::Sanitizer::RaceDetector::Platform::AllocTlsSlot

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1133 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint32 UE::Sanitizer::RaceDetector::Platform::AllocTlsSlot()
```

AST · строки 1133–1136

```
1135 Возвращает ::TlsAlloc()
```

<a id="sym-1202285"></a>

## UE::Sanitizer::RaceDetector::Platform::FreeTlsSlot

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1138 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::FreeTlsSlot(uint32 Index)
```

AST · строки 1138–1141

```
1140 Вызывает ::TlsFree(Index)
```

<a id="sym-1202286"></a>

## UE::Sanitizer::RaceDetector::Platform::AsymmetricThreadFenceHeavy

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1143 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::AsymmetricThreadFenceHeavy()
```

Передаёт управление FlushProcessWriteBuffers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1143–1148

```
1147 Вызывает FlushProcessWriteBuffers()
```

<a id="sym-1202287"></a>

## UE::Sanitizer::RaceDetector::Platform::IsDebuggerPresent

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1150 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::Platform::IsDebuggerPresent()
```

AST · строки 1150–1153

```
1152 Возвращает ::IsDebuggerPresent()
```

<a id="sym-1202288"></a>

## UE::Sanitizer::RaceDetector::Platform::GetCurrentThreadStackLimits

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1155 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::GetCurrentThreadStackLimits(void ** LowLimit,void ** HighLimit)
```

AST · строки 1155–1158

```
1157 Вызывает ::GetCurrentThreadStackLimits(reinterpret_cast<PULONG_PTR>(LowLimit), reinterpret_cast<PULONG_PTR>(HighLimit))
```

<a id="sym-1202289"></a>

## UE::Sanitizer::RaceDetector::Platform::IsThreadAlive

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1160 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::Platform::IsThreadAlive(uint32 ThreadId)
```

AST · строки 1160–1172

```
1162 Объявляет — HANDLE ThreadHandle = ::OpenThread(THREAD_QUERY_LIMITED_INFORMATION, FALSE, ThreadId);
1163 Если (ThreadHandle != NULL)
1165   Объявляет — DWORD ExitCode = 0;
1166   Объявляет — BOOL bResult = ::GetExitCodeThread(ThreadHandle, &ExitCode);
1167   Вызывает ::CloseHandle(ThreadHandle)
1168   Возвращает bResult && ExitCode == STILL_ACTIVE
1171 Возвращает false
```

<a id="sym-1202290"></a>

## UE::Sanitizer::RaceDetector::Platform::SyncAllocEnsureCommitted

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1187 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::SyncAllocEnsureCommitted(SIZE_T RequiredSize)
```

AST · строки 1187–1210

```
1189 Цикл с условием — while ((SIZE_T)SyncAllocCommittedSize < RequiredSize)
1191   Объявляет — int64 OldCommitted = SyncAllocCommittedSize;
1192   Если ((SIZE_T)OldCommitted >= RequiredSize)
1194     Выходит из ближайшего цикла или switch — break;
1197   Объявляет — int64 NewCommitted = (int64)Align(RequiredSize, SyncAllocCommitGranularity);
1198   Записывает в NewCommitted значение FMath::Min(NewCommitted, (int64)SyncAllocReservedSize)
1203   Объявляет — void* Result = VirtualAlloc(SyncAllocBase + OldCommitted, (SIZE_T)(NewCommitted - OldCommitted), MEM_COMMIT, PAGE_READWRITE);
1204   Вызывает checkf(Result != nullptr, TEXT("SyncObjectAllocator: Failed to commit %llu bytes"), NewCommitted - OldCommitted)
1208   Вызывает FPlatformAtomics::InterlockedCompareExchange(&SyncAllocCommittedSize, NewCommitted, OldCommitted)
```

<a id="sym-1202291"></a>

## UE::Sanitizer::RaceDetector::Platform::InitSyncObjectAllocator

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1212 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::InitSyncObjectAllocator(SIZE_T ReservedSize,SIZE_T CommitGranularity)
```

AST · строки 1212–1218

```
1214 Записывает в SyncAllocReservedSize значение ReservedSize
1215 Записывает в SyncAllocCommitGranularity значение CommitGranularity
1216 Записывает в SyncAllocBase значение (uint8*)VirtualAlloc(NULL, ReservedSize, MEM_RESERVE, PAGE_NOACCESS)
1217 Вызывает checkf(SyncAllocBase != nullptr, TEXT("SyncObjectAllocator: Failed to reserve %llu bytes of virtual address space"), ReservedSize)
```

<a id="sym-1202292"></a>

## UE::Sanitizer::RaceDetector::Platform::ShutdownSyncObjectAllocator

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1220 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::ShutdownSyncObjectAllocator()
```

AST · строки 1220–1229

```
1222 Если (SyncAllocBase)
1224   Вызывает VirtualFree(SyncAllocBase, 0, MEM_RELEASE)
1225   Записывает в SyncAllocBase значение nullptr
1226   Записывает в SyncAllocCommittedSize значение 0
1227   Записывает в SyncAllocOffset значение 0
```

<a id="sym-1202293"></a>

## UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorAlloc

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1231 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void * UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorAlloc(SIZE_T Size)
```

AST · строки 1231–1242

```
1233 Объявляет — constexpr SIZE_T CacheLineSize = 64;
1234 Объявляет — const SIZE_T AlignedSize = Align(Size, CacheLineSize);
1235 Объявляет — const int64 OldOffset = FPlatformAtomics::InterlockedAdd(&SyncAllocOffset, (int64)AlignedSize);
1237 Вызывает checkf((SIZE_T)OldOffset + AlignedSize <= SyncAllocReservedSize, TEXT("SyncObjectAllocator: Exceeded reserved size of %llu bytes"), SyncAllocReservedSize)
1239 Вызывает SyncAllocEnsureCommitted((SIZE_T)OldOffset + AlignedSize)
1241 Возвращает SyncAllocBase + OldOffset
```

<a id="sym-1202294"></a>

## UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorReset

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1244 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorReset()
```

AST · строки 1244–1252

```
1246 Если (SyncAllocCommittedSize > 0)
1248   Вызывает VirtualFree(SyncAllocBase, (SIZE_T)SyncAllocCommittedSize, MEM_DECOMMIT)
1250 Записывает в SyncAllocOffset значение 0
1251 Записывает в SyncAllocCommittedSize значение 0
```

<a id="sym-1202295"></a>

## UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorAddRef

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1254 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorAddRef()
```

Передаёт управление FPlatformAtomics::InterlockedIncrement с аргументами &SyncAllocGlobalRefCount. Сам вызов записан как отдельная инструкция.

AST · строки 1254–1257

```
1256 Вызывает FPlatformAtomics::InterlockedIncrement(&SyncAllocGlobalRefCount)
```

<a id="sym-1202296"></a>

## UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorRelease

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1259 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorRelease()
```

Передаёт управление FPlatformAtomics::InterlockedDecrement с аргументами &SyncAllocGlobalRefCount. Сам вызов записан как отдельная инструкция.

AST · строки 1259–1262

```
1261 Вызывает FPlatformAtomics::InterlockedDecrement(&SyncAllocGlobalRefCount)
```

<a id="sym-1202297"></a>

## UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorGetRefCount

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1264 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES int32 UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorGetRefCount()
```

AST · строки 1264–1267

```
1266 Возвращает SyncAllocGlobalRefCount
```

<a id="sym-1202298"></a>

## UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorGetCommittedSize

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1269 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES SIZE_T UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorGetCommittedSize()
```

AST · строки 1269–1272

```
1271 Возвращает (SIZE_T)SyncAllocCommittedSize
```

<a id="sym-1202299"></a>

## UE::Sanitizer::RaceDetector::Platform::InitShadowMemory

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1274 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::InitShadowMemory()
```

AST · строки 1274–1333

```
1276 Объявляет — SYSTEM_INFO si;
1277 Вызывает GetSystemInfo(&si)
1279 Записывает в PageSize значение si.dwPageSize
1280 Записывает в PageSizeBitShift значение FPlatformMath::CeilLogTwo(PageSize)
1281 Записывает в PageSizeMask значение ~((1 << PageSizeBitShift) - 1)
1290 Объявляет — UPTRINT TotalAddressSpace = (UPTRINT)si.lpMaximumApplicationAddress - (UPTRINT)si.lpMinimumApplicationAddress;
1295 Записывает в ShadowSize значение Align(9 * (TotalAddressSpace / 10), PageSize)
1298 Объявляет — UPTRINT ShadowAccessSize = Align(8 * (TotalAddressSpace / 10), PageSize);
1305 Записывает в ShadowBitmapSize значение Align((ShadowSize / PageSize) >> 3, PageSize)
1310 Записывает в DirtyShadowBitmapSize значение Align((ShadowBitmapSize / PageSize) >> 3, PageSize)
1314 Записывает в ShadowBitmapBase значение (UPTRINT)VirtualAlloc(nullptr, ShadowSize + ShadowBitmapSize + DirtyShadowBitmapSize, MEM_RESERVE, PAGE_READWRITE)
1315 Если (!ShadowBitmapBase)
1317   Вызывает UE_LOGF(LogRaceDetector, Fatal, "Failed to reserve shadow memory (err: %d)", GetLastError())
1320 Если (!VirtualAlloc((LPVOID)ShadowBitmapBase, ShadowBitmapSize + DirtyShadowBitmapSize, MEM_COMMIT, PAGE_READWRITE))
1322   Вызывает UE_LOGF(LogRaceDetector, Fatal, "Failed to commit shadow memory bitmap (err: %d)", GetLastError())
1325 Записывает в ShadowBitmapEnd значение ShadowBitmapBase + ShadowBitmapSize
1326 Записывает в DirtyShadowBitmapBase значение ShadowBitmapEnd
1327 Записывает в DirtyShadowBitmapEnd значение DirtyShadowBitmapBase + DirtyShadowBitmapSize
1330 Записывает в ShadowBase значение DirtyShadowBitmapEnd
1331 Записывает в ShadowEnd значение ShadowBase + ShadowSize
1332 Записывает в ShadowClockBase значение ShadowBase + ShadowAccessSize
```

<a id="sym-1202300"></a>

## UE::Sanitizer::RaceDetector::Platform::DirtyShadowBitmapPage

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1335 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::DirtyShadowBitmapPage(UPTRINT ShadowBitmapAddress)
```

AST · строки 1335–1346

```
1337 Объявляет — UPTRINT BitmapPage = (ShadowBitmapAddress - ShadowBitmapBase) >> PageSizeBitShift;
1339 Объявляет — uint8* DirtyBitmapPtr = (uint8*)(DirtyShadowBitmapBase + (BitmapPage >> 3));
1340 Объявляет — uint8 PageBit = (uint8)(1 << (BitmapPage & 7));
1341 Вызывает checkSlow((UPTRINT)DirtyBitmapPtr < DirtyShadowBitmapEnd && (UPTRINT)DirtyBitmapPtr >= DirtyShadowBitmapBase)
1342 Если ((*DirtyBitmapPtr & PageBit) == 0)
1344   Вызывает FPlatformAtomics::InterlockedOr((volatile int8*)DirtyBitmapPtr, (int8)PageBit)
```

<a id="sym-1202301"></a>

## UE::Sanitizer::RaceDetector::Platform::ResetShadowBitmap

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1348 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::ResetShadowBitmap()
```

AST · строки 1348–1376

```
1353 Объявляет — constexpr int8 BitCount = sizeof(UPTRINT) << 3;
1354 Цикл — for (UPTRINT DirtyPtr = DirtyShadowBitmapBase; DirtyPtr < DirtyShadowBitmapEnd; DirtyPtr += sizeof(UPTRINT))
1356   Объявляет — UPTRINT DirtyBits = *(UPTRINT*)DirtyPtr;
1357   Если (DirtyBits)
1359     Объявляет — UPTRINT DirtyPage = ((DirtyPtr - DirtyShadowBitmapBase) << 3) << PageSizeBitShift;
1361     Тело цикла — do
1363       Если (DirtyBits & 1)
1365         Объявляет — UPTRINT ShadowBitmapAddr = ShadowBitmapBase + DirtyPage;
1366         Вызывает memset((void*)ShadowBitmapAddr, 0, PageSize)
1369       Обновляет DirtyBits операцией >>= с 1
1370       Обновляет DirtyPage операцией += с PageSize
1361     Условие продолжения — (DirtyBits)
1373     Записывает в *(UPTRINT*)DirtyPtr значение 0
```

<a id="sym-1202302"></a>

## UE::Sanitizer::RaceDetector::Platform::GetPageSize

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1378 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UPTRINT UE::Sanitizer::RaceDetector::Platform::GetPageSize()
```

AST · строки 1378–1381

```
1380 Возвращает PageSize
```

<a id="sym-1202303"></a>

## UE::Sanitizer::RaceDetector::Platform::AlignDown

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1384 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES T UE::Sanitizer::RaceDetector::Platform::AlignDown(T Val,uint64 Alignment)
```

AST · строки 1384–1389

```
1386 Операция — static_assert(TIsIntegral<T>::Value || TIsPointer<T>::Value, "AlignDown expects an integer or pointer type");
1388 Возвращает (T)(((uint64)Val) & ~(Alignment - 1))
```

<a id="sym-1202304"></a>

## UE::Sanitizer::RaceDetector::Platform::Align

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1392 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES T UE::Sanitizer::RaceDetector::Platform::Align(T Val,uint64 Alignment)
```

AST · строки 1392–1397

```
1394 Операция — static_assert(TIsIntegral<T>::Value || TIsPointer<T>::Value, "Align expects an integer or pointer type");
1396 Возвращает (T)(((uint64)Val + Alignment - 1) & ~(Alignment - 1))
```

<a id="sym-1202305"></a>

## UE::Sanitizer::RaceDetector::Platform::IsShadowMemoryMapped

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1399 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::Platform::IsShadowMemoryMapped(UPTRINT Base,UPTRINT Size)
```

AST · строки 1399–1418

```
1401 Объявляет — UPTRINT AlignedStart = AlignDown(Base, PageSize);
1402 Объявляет — UPTRINT AlignedEnd = Align(Base + Size, PageSize);
1404 Объявляет — UPTRINT ShadowPageStart = ((AlignedStart - ShadowBase) >> PageSizeBitShift);
1405 Объявляет — UPTRINT ShadowPageEnd = ((AlignedEnd - ShadowBase) >> PageSizeBitShift);
1407 Цикл — for (UPTRINT ShadowPage = ShadowPageStart; ShadowPage < ShadowPageEnd; ++ShadowPage)
1409   Объявляет — uint8* BitmapPtr = (uint8*)(ShadowBitmapBase + (ShadowPage >> 3));
1410   Объявляет — uint8 PageBit = (uint8)(1 << (ShadowPage & 7));
1411   Если ((*BitmapPtr & PageBit))
1413     Возвращает true
1417 Возвращает false
```

<a id="sym-1202306"></a>

## UE::Sanitizer::RaceDetector::Platform::GetCommandLine

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1420 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES const TCHAR * UE::Sanitizer::RaceDetector::Platform::GetCommandLine()
```

AST · строки 1420–1423

```
1422 Возвращает ::GetCommandLineW()
```

<a id="sym-1202307"></a>

## UE::Sanitizer::RaceDetector::Platform::CaptureStackBackTrace

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1425 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint16 UE::Sanitizer::RaceDetector::Platform::CaptureStackBackTrace(uint32 FrameToSkip,uint32 FrameToCapture,void ** Backtrace)
```

AST · строки 1425–1428

```
1427 Возвращает ::RtlCaptureStackBackTrace(FrameToSkip, FrameToCapture, Backtrace, 0)
```

<a id="sym-1202308"></a>

## UE::Sanitizer::RaceDetector::Platform::ThrottleMemoryAccessesDuringShadowReset

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1430 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::ThrottleMemoryAccessesDuringShadowReset()
```

AST · строки 1430–1441

```
1432 Если (bIsResettingShadow && !bIsResettingShadowThread)
1436   Цикл с условием — while (bIsResettingShadow)
1438     Вызывает Sleep(0)
```

<a id="sym-1202309"></a>

## UE::Sanitizer::RaceDetector::Platform::ShadowExceptionHandler

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1447 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES LONG CALLBACK UE::Sanitizer::RaceDetector::Platform::ShadowExceptionHandler(PEXCEPTION_POINTERS ExceptionPointers)
```

AST · строки 1447–1482

```
1449 Если (ExceptionPointers->ExceptionRecord->ExceptionCode == EXCEPTION_ACCESS_VIOLATION && ExceptionPointers->ExceptionRecord->NumberParameters >= 2)
1452   Объявляет — const uintptr_t Address = (uintptr_t)ExceptionPointers->ExceptionRecord->ExceptionInformation[1];
1455   Если (Address >= ShadowBase && Address < ShadowBase + ShadowSize)
1457     Вызывает ThrottleMemoryAccessesDuringShadowReset()
1459     Объявляет — uintptr_t BaseAddress = AlignDown(Address, PageSize);
1460     Объявляет — uintptr_t Result = (uintptr_t)::VirtualAlloc((LPVOID)BaseAddress, PageSize, MEM_COMMIT, PAGE_READWRITE);
1461     Если (Result == BaseAddress)
1463       Записывает в bHasShadowMemoryMapped значение true
1467       Объявляет — UPTRINT ShadowPage = (BaseAddress - ShadowBase) >> PageSizeBitShift;
1469       Объявляет — uint8* BitmapPtr = (uint8*)(ShadowBitmapBase + (ShadowPage >> 3));
1470       Объявляет — uint8 PageBit = (uint8)(1 << (ShadowPage & 7));
1472       Вызывает FPlatformAtomics::InterlockedOr((volatile int8*)BitmapPtr, (int8)PageBit)
1474       Вызывает DirtyShadowBitmapPage((UPTRINT)BitmapPtr)
1476       Возвращает EXCEPTION_CONTINUE_EXECUTION
1481 Возвращает EXCEPTION_CONTINUE_SEARCH
```

<a id="sym-1202310"></a>

## UE::Sanitizer::RaceDetector::Platform::MapShadowMemory

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1485 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::MapShadowMemory(UPTRINT Base,UPTRINT Size)
```

AST · строки 1485–1530

```
1487 Объявляет — UPTRINT AlignedStart = AlignDown(Base, PageSize);
1488 Объявляет — UPTRINT AlignedEnd = Align(Base + Size, PageSize);
1490 Объявляет — UPTRINT ShadowPageStart = ((AlignedStart - ShadowBase) >> PageSizeBitShift);
1491 Объявляет — UPTRINT ShadowPageEnd = ((AlignedEnd - ShadowBase) >> PageSizeBitShift);
1495 Объявляет — bool bNeedMapping = false;
1496 Цикл — for (UPTRINT ShadowPage = ShadowPageStart; ShadowPage < ShadowPageEnd; ++ShadowPage)
1498   Объявляет — uint8* BitmapPtr = (uint8*)(ShadowBitmapBase + (ShadowPage >> 3));
1499   Объявляет — uint8 PageBit = (uint8)(1 << (ShadowPage & 7));
1500   Если ((*BitmapPtr & PageBit) == 0)
1503     Записывает в bNeedMapping значение true
1504     Выходит из ближайшего цикла или switch — break;
1508 Если (bNeedMapping)
1510   Вызывает ThrottleMemoryAccessesDuringShadowReset()
1512   Вызывает VirtualAlloc((void*)AlignedStart, AlignedEnd - AlignedStart, MEM_COMMIT, PAGE_READWRITE)
1514   Записывает в bHasShadowMemoryMapped значение true
1518   Цикл — for (UPTRINT ShadowPage = ShadowPageStart; ShadowPage < ShadowPageEnd; ShadowPage++)
1520     Объявляет — uint8* BitmapPtr = (uint8*)(ShadowBitmapBase + (ShadowPage >> 3));
1521     Объявляет — uint8 PageBit = (uint8)(1 << (ShadowPage & 7));
1522     Если ((*BitmapPtr & PageBit) == 0)
1524       Вызывает FPlatformAtomics::InterlockedOr((volatile int8*)BitmapPtr, (int8)PageBit)
1526       Вызывает DirtyShadowBitmapPage((UPTRINT)BitmapPtr)
```

<a id="sym-1202311"></a>

## UE::Sanitizer::RaceDetector::Platform::UnmapShadowMemory

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1532 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::UnmapShadowMemory()
```

AST · строки 1532–1542

```
1534 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Sanitizer::UnmapShadowMemory)
1538 Записывает в bHasShadowMemoryMapped значение false
1540 Вызывает VirtualFree((LPVOID*)ShadowBase, ShadowSize, MEM_DECOMMIT)
1541 Вызывает ResetShadowBitmap()
```

<a id="sym-1202312"></a>

## UE::Sanitizer::RaceDetector::Platform::GetShadowMemoryBase

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1544 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UPTRINT UE::Sanitizer::RaceDetector::Platform::GetShadowMemoryBase()
```

AST · строки 1544–1547

```
1546 Возвращает ShadowBase
```

<a id="sym-1202313"></a>

## UE::Sanitizer::RaceDetector::Platform::GetShadowMemorySize

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1549 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UPTRINT UE::Sanitizer::RaceDetector::Platform::GetShadowMemorySize()
```

AST · строки 1549–1552

```
1551 Возвращает ShadowSize
```

<a id="sym-1202314"></a>

## UE::Sanitizer::RaceDetector::Platform::GetShadowClockBase

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1554 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UPTRINT UE::Sanitizer::RaceDetector::Platform::GetShadowClockBase()
```

AST · строки 1554–1557

```
1556 Возвращает ShadowClockBase
```

<a id="sym-1202315"></a>

## UE::Sanitizer::RaceDetector::Platform::GetShadowMemoryUsage

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1559 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint64 UE::Sanitizer::RaceDetector::Platform::GetShadowMemoryUsage()
```

AST · строки 1559–1596

```
1561 Объявляет — uint64 ShadowPageCount = 0;
1565 Объявляет — constexpr int8 BitCount = sizeof(UPTRINT) << 3;
1566 Цикл — for (UPTRINT DirtyPtr = DirtyShadowBitmapBase; DirtyPtr < DirtyShadowBitmapEnd; DirtyPtr += sizeof(UPTRINT))
1568   Объявляет — UPTRINT DirtyBits = *(UPTRINT*)DirtyPtr;
1569   Если (DirtyBits)
1571     Объявляет — UPTRINT DirtyPage = ((DirtyPtr - DirtyShadowBitmapBase) << 3) << PageSizeBitShift;
1573     Тело цикла — do
1575       Если (DirtyBits & 1)
1577         Объявляет — UPTRINT ShadowBitmapAddr = ShadowBitmapBase + DirtyPage;
1581         Цикл — for (UPTRINT Addr = 0; Addr < PageSize; Addr += 8)
1583           Объявляет — uint64* Bits = (uint64*)(ShadowBitmapAddr + Addr);
1585           Обновляет ShadowPageCount операцией += с FMath::CountBits64(*Bits)
1589       Обновляет DirtyBits операцией >>= с 1
1590       Обновляет DirtyPage операцией += с PageSize
1573     Условие продолжения — (DirtyBits)
1595 Возвращает ShadowPageCount << PageSizeBitShift
```

<a id="sym-1202316"></a>

## UE::Sanitizer::RaceDetector::Platform::InitializePlatform

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1598 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::Platform::InitializePlatform()
```

AST · строки 1598–1624

```
1600 Вызывает AddVectoredExceptionHandler(TRUE, &ShadowExceptionHandler)
1602 Вызывает HideFirstChanceExceptionInVisualStudio()
1604 Вызывает PopulateDetouredFunctions()
1606 Записывает в SanitizerThreadHandle значение CreateThread( nullptr, 0, SanitizerThreadProc, 0, 0, 0 )
1615 Вызывает DetourTransactionBegin()
1616 Вызывает DetourUpdateThread(GetCurrentThread())
1618 Перебор — for (const auto [RealFn, DetouredFn] : DetouredFunctions)
1620   Вызывает DetourAttach(RealFn, DetouredFn)
1623 Возвращает DetourTransactionCommit() == NO_ERROR
```

<a id="sym-1202317"></a>

## UE::Sanitizer::RaceDetector::Platform::CleanupPlatform

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1626 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::Platform::CleanupPlatform()
```

AST · строки 1626–1641

```
1628 Записывает в bSanitizerThreadContinue значение false
1629 Вызывает WaitForSingleObject(SanitizerThreadHandle, INFINITE)
1630 Вызывает CloseHandle(SanitizerThreadHandle)
1632 Вызывает DetourTransactionBegin()
1633 Вызывает DetourUpdateThread(GetCurrentThread())
1635 Перебор — for (const auto [RealFn, DetouredFn] : DetouredFunctions)
1637   Вызывает DetourDetach(RealFn, DetouredFn)
1640 Возвращает DetourTransactionCommit() == NO_ERROR
```

<a id="sym-1202318"></a>

## DllMain

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1646 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES BOOL WINAPI DllMain(HINSTANCE HinstDLL,DWORD dwReason,LPVOID LpvReserved)
```

AST · строки 1646–1663

```
1652 Выбор ветви — switch (dwReason)
1654   Ветка DLL_PROCESS_ATTACH
1655     Вызывает UE::Sanitizer::RaceDetector::Initialize()
1656     Выходит из ближайшего цикла или switch — break;
1657   Ветка DLL_PROCESS_DETACH
1658     Вызывает UE::Sanitizer::RaceDetector::Shutdown()
1659     Выходит из ближайшего цикла или switch — break;
1662 Возвращает TRUE
```

<a id="sym-1202319"></a>

## NTSTATUS

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1670 · prototype

```
NTSTATUS(NTAPI * TrueDbgUiRemoteBreakin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202320"></a>

## DetouredDbgUiRemoteBreakin

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1671 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES NTSTATUS NTAPI DetouredDbgUiRemoteBreakin(HANDLE hProcess)
```

AST · строки 1671–1678

```
1675 Вызывает Platform::HideFirstChanceExceptionInVisualStudio()
1677 Возвращает TrueDbgUiRemoteBreakin(hProcess)
```

<a id="sym-1202321"></a>

## DetourBootFunctions

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1680 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES int DetourBootFunctions()
```

AST · строки 1680–1706

```
1682 Вызывает DetourTransactionBegin()
1683 Вызывает DetourUpdateThread(GetCurrentThread())
1685 Записывает в TrueCreateThread значение ::CreateThread
1686 Вызывает DetourAttach(&TrueCreateThread, DetouredCreateThread)
1687 Записывает в True_beginthreadex значение ::_beginthreadex
1688 Вызывает DetourAttach(&True_beginthreadex, Detoured_beginthreadex)
1689 Записывает в TrueExitThread значение ::ExitThread
1690 Вызывает DetourAttach(&TrueExitThread, DetouredExitThread)
1691 Записывает в TrueDbgUiRemoteBreakin значение (DBGUIREMOTEBREAKIN*)GetProcAddress(GetModuleHandleA("ntdll"), "DbgUiRemoteBreakin")
1692 Вызывает DetourAttach(&TrueDbgUiRemoteBreakin, DetouredDbgUiRemoteBreakin)
1693 Записывает в TrueFreeLibraryAndExitThread значение ::FreeLibraryAndExitThread
1694 Вызывает DetourAttach(&TrueFreeLibraryAndExitThread, DetouredFreeLibraryAndExitThread)
1695 Записывает в True_Cnd_do_broadcast_at_thread_exit значение ::_Cnd_do_broadcast_at_thread_exit
1696 Вызывает DetourAttach(&True_Cnd_do_broadcast_at_thread_exit, Detoured_Cnd_do_broadcast_at_thread_exit)
1698 Объявляет — LONG Result = DetourTransactionCommit();
1699 Если (Result != NO_ERROR)
1701   Вызывает UE_LOGF(LogRaceDetector, Fatal, "Could not install detoured boot functions (error %d)", Result)
1702   Возвращает Result
1705 Возвращает 0
```

<a id="sym-1202322"></a>

## PreInit

Source/Runtime/Core/Private/Sanitizer/RaceDetectorWindows.cpp, строка 1708 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES int PreInit()
```

AST · строки 1708–1712

```
1710 Вызывает InitializeBoot()
1711 Возвращает DetourBootFunctions()
```

<a id="sym-1202323"></a>

## ArchiveUtil::SerializeByteOrderSwapped

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 37 · function

```
FArchive & ArchiveUtil::SerializeByteOrderSwapped(FArchive & Ar,T & Value)
```

Границы Ctags · строки 37–54

```
39 Операция — static_assert(!TIsSigned<T>::Value, "To reduce the number of template instances, cast 'Value' to a uint16&, uint32& or uint64& prior to the call.");
41 Если (Ar.IsLoading())
44   Вызывает Ar.Serialize(&Value, sizeof(T))
45   Записывает в Value значение ByteSwap(Value)
47 Иначе
50   Объявляет — T SwappedValue = ByteSwap(Value);
51   Вызывает Ar.Serialize(&SwappedValue, sizeof(T))
53 Возвращает Ar
```

<a id="sym-1202324"></a>

## FArchiveBoundsScope::FArchiveBoundsScope

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 59 · function

```
FArchiveBoundsScope::FArchiveBoundsScope(FArchive * InOwner,FArchiveBounds InOriginalBounds)
```

AST · строки 59–64

```
60 Инициализирует — : Owner(InOwner) , OriginalBounds(InOriginalBounds)
63 Вызывает check(Owner)
```

<a id="sym-1202325"></a>

## FArchiveBoundsScope::~FArchiveBoundsScope

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 66 · function

```
FArchiveBoundsScope::~FArchiveBoundsScope()
```

AST · строки 66–70

```
68 Вызывает check(Owner)
69 Вызывает Owner->SetBoundsImpl(OriginalBounds)
```

<a id="sym-1202326"></a>

## FArchive::SetBounds

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 72 · function

```
FArchiveBoundsScope FArchive::SetBounds(int64_t Size)
```

AST · строки 72–77

```
74 Объявляет — FArchiveBounds PrevBounds = GetBoundsImpl();
75 Вызывает SetBoundsImpl({ Tell(), Size})
76 Возвращает FArchiveBoundsScope(this, PrevBounds)
```

<a id="sym-1202327"></a>

## FArchive::SetBoundsImpl

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 79 · function

```
void FArchive::SetBoundsImpl(FArchiveBounds NewBounds)
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-1202328"></a>

## FArchive::GetBoundsImpl

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 83 · function

```
FArchiveBounds FArchive::GetBoundsImpl() const
```

AST · строки 83–86

```
85 Возвращает {}
```

<a id="sym-1202329"></a>

## FArchiveState::FArchiveState

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 93 · function

```
FArchiveState::FArchiveState()
```

AST · строки 93–105

```
95 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
96   Записывает в ActiveFPLB значение &InlineFPLB
98 Записывает в SerializedPropertyChain значение nullptr
100 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
101   Записывает в LocalizationNamespacePtr значение nullptr
104 Вызывает Reset()
```

<a id="sym-1202330"></a>

## FArchiveState::FArchiveState

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 107 · function

```
FArchiveState::FArchiveState(const FArchiveState & ArchiveToCopy)
```

AST · строки 107–133

```
109 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
110   Записывает в ActiveFPLB значение &InlineFPLB
112 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
113   Записывает в LocalizationNamespacePtr значение nullptr
116 Вызывает CopyTrivialFArchiveStatusMembers(ArchiveToCopy)
118 Записывает в SerializedPropertyChain значение nullptr
119 Вызывает SetSerializedPropertyChain(ArchiveToCopy.SerializedPropertyChain, ArchiveToCopy.SerializedProperty)
122 Записывает в ArIsFilterEditorOnly значение false
124 Записывает в bCustomVersionsAreReset значение ArchiveToCopy.bCustomVersionsAreReset
125 Если (ArchiveToCopy.CustomVersionContainer)
127   Записывает в CustomVersionContainer значение new FCustomVersionContainer(*ArchiveToCopy.CustomVersionContainer)
129 Иначе
131   Записывает в CustomVersionContainer значение nullptr
```

<a id="sym-1202331"></a>

## FArchiveState::operator =

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 135 · function

```
FArchiveState & FArchiveState::operator =(const FArchiveState & ArchiveToCopy)
```

Границы Ctags · строки 135–167

```
137 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
138   Записывает в ActiveFPLB значение &InlineFPLB
139   Вызывает ActiveFPLB->Reset()
141 Вызывает CopyTrivialFArchiveStatusMembers(ArchiveToCopy)
143 Вызывает SetSerializedPropertyChain(ArchiveToCopy.SerializedPropertyChain, ArchiveToCopy.SerializedProperty)
146 Записывает в ArIsFilterEditorOnly значение false
148 Записывает в bCustomVersionsAreReset значение ArchiveToCopy.bCustomVersionsAreReset
149 Если (ArchiveToCopy.CustomVersionContainer)
151   Если (!CustomVersionContainer)
153     Записывает в CustomVersionContainer значение new FCustomVersionContainer(*ArchiveToCopy.CustomVersionContainer)
155   Иначе
157     Записывает в *CustomVersionContainer значение *ArchiveToCopy.CustomVersionContainer
160 Иначе
160   Если (CustomVersionContainer)
162     Операция — delete CustomVersionContainer
163     Записывает в CustomVersionContainer значение nullptr
166 Возвращает *this
```

<a id="sym-1202332"></a>

## FArchiveState::~FArchiveState

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 169 · function

```
FArchiveState::~FArchiveState()
```

AST · строки 169–180

```
171 Вызывает checkf(NextProxy == nullptr, TEXT("Archive destroyed before its proxies"))
173 Операция — delete CustomVersionContainer
175 Операция — delete SerializedPropertyChain
177 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
178   Операция — delete LocalizationNamespacePtr
```

<a id="sym-1202333"></a>

## FArchiveState::Reset

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 182 · function

```
void FArchiveState::Reset()
```

AST · строки 182–250

```
184 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
185   Вызывает ActiveFPLB->Reset()
187 Записывает в ArUEVer значение GPackageFileUEVersion
188 Записывает в ArLicenseeUEVer значение GPackageFileLicenseeUEVersion
189 Записывает в ArEngineVer значение FEngineVersion::Current()
190 Записывает в ArIsLoading значение false
191 Записывает в ArIsLoadingFromCookedPackage значение false
192 Записывает в ArIsSaving значение false
193 Записывает в ArIsTransacting значение false
194 Записывает в ArIsTextFormat значение false
195 Записывает в ArWantBinaryPropertySerialization значение false
196 Записывает в ArUseUnversionedPropertySerialization значение false
197 Записывает в ArForceUnicode значение false
198 Записывает в ArIsPersistent значение false
199 Записывает в ArIsError значение false
200 Записывает в ArIsCriticalError значение false
201 Записывает в ArContainsCode значение false
202 Записывает в ArContainsMap значение false
203 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ArRequiresLocalizationGather = false;
205 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ArForceByteSwapping = false;
207 Записывает в ArSerializingDefaults значение false
208 Записывает в ArIgnoreArchetypeRef значение false
209 Записывает в ArNoDelta значение false
210 Записывает в ArNoIntraPropertyDelta значение false
211 Записывает в ArIgnoreOuterRef значение false
212 Записывает в ArIgnoreClassGeneratedByRef значение false
213 Записывает в ArIgnoreClassRef значение false
214 Записывает в ArAllowLazyLoading значение false
215 Записывает в ArIsObjectReferenceCollector значение false
216 Записывает в ArIsModifyingWeakAndStrongReferences значение false
217 Записывает в ArIsCountingMemory значение false
218 Записывает в ArPortFlags значение 0
219 Записывает в ArShouldSkipBulkData значение false
220 Записывает в ArShouldSkipCompilingAssets значение false
221 Записывает в ArMaxSerializeSize значение 0
222 Записывает в ArIsFilterEditorOnly значение false
223 Записывает в ArIsSavingOptionalObject значение false
224 Записывает в ArIsSaveGame значение false
225 Записывает в ArIsNetArchive значение false
226 Записывает в ArCustomPropertyList значение nullptr
227 Записывает в ArUseCustomPropertyList значение false
228 Записывает в ArMergeOverrides значение false
229 Записывает в ArPreserveArrayElements значение false
230 Записывает в ArShouldSkipUpdateCustomVersion значение false
231 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
232   Записывает в ArIsMigratingRemoteObjects значение false
234 Записывает в SavePackageData значение nullptr
235 Записывает в SerializedProperty значение nullptr
237 Операция — delete SerializedPropertyChain
238 Записывает в SerializedPropertyChain значение nullptr
240 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
241   Вызывает SetBaseLocalizationNamespace(FString())
244 Ветка препроцессора — #if WITH_EDITOR
245   Записывает в ArDebugSerializationFlags значение 0
249 Вызывает ResetCustomVersions()
```

<a id="sym-1202334"></a>

## FArchiveState::CopyTrivialFArchiveStatusMembers

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 252 · function

```
void FArchiveState::CopyTrivialFArchiveStatusMembers(const FArchiveState & ArchiveToCopy)
```

AST · строки 252–306

```
254 Записывает в ArUEVer значение ArchiveToCopy.ArUEVer
255 Записывает в ArLicenseeUEVer значение ArchiveToCopy.ArLicenseeUEVer
256 Записывает в ArEngineVer значение ArchiveToCopy.ArEngineVer
257 Записывает в ArIsLoading значение ArchiveToCopy.ArIsLoading
258 Записывает в ArIsLoadingFromCookedPackage значение ArchiveToCopy.ArIsLoadingFromCookedPackage
259 Записывает в ArIsSaving значение ArchiveToCopy.ArIsSaving
260 Записывает в ArIsTransacting значение ArchiveToCopy.ArIsTransacting
261 Записывает в ArIsTextFormat значение ArchiveToCopy.ArIsTextFormat
262 Записывает в ArWantBinaryPropertySerialization значение ArchiveToCopy.ArWantBinaryPropertySerialization
263 Записывает в ArUseUnversionedPropertySerialization значение ArchiveToCopy.ArUseUnversionedPropertySerialization
264 Записывает в ArForceUnicode значение ArchiveToCopy.ArForceUnicode
265 Записывает в ArIsPersistent значение ArchiveToCopy.ArIsPersistent
266 Записывает в ArIsError значение ArchiveToCopy.ArIsError
267 Записывает в ArIsCriticalError значение ArchiveToCopy.ArIsCriticalError
268 Записывает в ArContainsCode значение ArchiveToCopy.ArContainsCode
269 Записывает в ArContainsMap значение ArchiveToCopy.ArContainsMap
270 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ArRequiresLocalizationGather = ArchiveToCopy.ArRequiresLocalizationGather;
272 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ArForceByteSwapping = ArchiveToCopy.ArForceByteSwapping;
274 Записывает в ArSerializingDefaults значение ArchiveToCopy.ArSerializingDefaults
275 Записывает в ArIgnoreArchetypeRef значение ArchiveToCopy.ArIgnoreArchetypeRef
276 Записывает в ArNoDelta значение ArchiveToCopy.ArNoDelta
277 Записывает в ArNoIntraPropertyDelta значение ArchiveToCopy.ArNoIntraPropertyDelta
278 Записывает в ArIgnoreOuterRef значение ArchiveToCopy.ArIgnoreOuterRef
279 Записывает в ArIgnoreClassGeneratedByRef значение ArchiveToCopy.ArIgnoreClassGeneratedByRef
280 Записывает в ArIgnoreClassRef значение ArchiveToCopy.ArIgnoreClassRef
281 Записывает в ArAllowLazyLoading значение ArchiveToCopy.ArAllowLazyLoading
282 Записывает в ArIsObjectReferenceCollector значение ArchiveToCopy.ArIsObjectReferenceCollector
283 Записывает в ArIsModifyingWeakAndStrongReferences значение ArchiveToCopy.ArIsModifyingWeakAndStrongReferences
284 Записывает в ArIsCountingMemory значение ArchiveToCopy.ArIsCountingMemory
285 Записывает в ArPortFlags значение ArchiveToCopy.ArPortFlags
286 Записывает в ArShouldSkipBulkData значение ArchiveToCopy.ArShouldSkipBulkData
287 Записывает в ArShouldSkipCompilingAssets значение ArchiveToCopy.ArShouldSkipCompilingAssets
288 Записывает в ArMaxSerializeSize значение ArchiveToCopy.ArMaxSerializeSize
289 Записывает в ArIsFilterEditorOnly значение ArchiveToCopy.ArIsFilterEditorOnly
290 Записывает в ArIsSavingOptionalObject значение ArchiveToCopy.ArIsSavingOptionalObject
291 Записывает в ArIsSaveGame значение ArchiveToCopy.ArIsSaveGame
292 Записывает в ArIsNetArchive значение ArchiveToCopy.ArIsNetArchive
293 Записывает в ArCustomPropertyList значение ArchiveToCopy.ArCustomPropertyList
294 Записывает в ArUseCustomPropertyList значение ArchiveToCopy.ArUseCustomPropertyList
295 Записывает в ArMergeOverrides значение ArchiveToCopy.ArMergeOverrides
296 Записывает в ArPreserveArrayElements значение ArchiveToCopy.ArPreserveArrayElements
297 Записывает в ArShouldSkipUpdateCustomVersion значение ArchiveToCopy.ArShouldSkipUpdateCustomVersion
298 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
299   Записывает в ArIsMigratingRemoteObjects значение ArchiveToCopy.ArIsMigratingRemoteObjects
301 Записывает в SavePackageData значение ArchiveToCopy.SavePackageData
302 Записывает в SerializedProperty значение ArchiveToCopy.SerializedProperty
303 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
304   Вызывает SetBaseLocalizationNamespace(ArchiveToCopy.GetBaseLocalizationNamespace())
```

<a id="sym-1202335"></a>

## FArchiveState::LinkProxy

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 309 · function

```
void FArchiveState::LinkProxy(FArchiveState & Inner,FArchiveState & Proxy)
```

AST · строки 309–313

```
311 Записывает в Proxy.NextProxy значение Inner.NextProxy
312 Записывает в Inner.NextProxy значение &Proxy
```

<a id="sym-1202336"></a>

## FArchiveState::UnlinkProxy

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 315 · function

```
void FArchiveState::UnlinkProxy(FArchiveState & Inner,FArchiveState & Proxy)
```

AST · строки 315–326

```
317 Объявляет — FArchiveState* Prev = &Inner;
318 Цикл с условием — while (Prev->NextProxy != &Proxy)
320   Записывает в Prev значение Prev->NextProxy
321   Вызывает checkf(Prev, TEXT("Proxy link not found - likely  lifetime violation"))
324 Записывает в Prev->NextProxy значение Proxy.NextProxy
325 Записывает в Proxy.NextProxy значение nullptr
```

<a id="sym-1202337"></a>

## FArchiveState::ForEachState

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 329 · function

```
void FArchiveState::ForEachState(T Func)
```

AST · строки 329–338

```
331 Объявляет — FArchiveState& RootState = GetInnermostState();
332 Вызывает Func(RootState)
334 Цикл — for (FArchiveState* Proxy = RootState.NextProxy; Proxy; Proxy = Proxy->NextProxy)
336   Вызывает Func(*Proxy)
```

<a id="sym-1202338"></a>

## FArchiveState::SetArchiveState

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 340 · function

```
void FArchiveState::SetArchiveState(const FArchiveState & InState)
```

AST · строки 340–343

```
342 Вызывает ForEachState([&InState](FArchiveState& State) { State = InState; })
```

<a id="sym-1202339"></a>

## FArchiveState::SetArchiveState::__anonddbb9bba0102

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 342 · function

```
FArchiveState::SetArchiveState::__anonddbb9bba0102(FArchiveState& State)
```

Лямбда AST · строки 342–342

```
342 Захват лямбды — [&InState]
342 Записывает в State значение InState
```

<a id="sym-1202340"></a>

## FArchiveState::SetError

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 345 · function

```
void FArchiveState::SetError()
```

AST · строки 345–348

```
347 Вызывает ForEachState([](FArchiveState& State) { State.ArIsError = true; })
```

<a id="sym-1202341"></a>

## FArchiveState::SetError::__anonddbb9bba0202

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 347 · function

```
FArchiveState::SetError::__anonddbb9bba0202(FArchiveState& State)
```

Лямбда AST · строки 347–347

```
347 Захват лямбды — []
347 Записывает в State.ArIsError значение true
```

<a id="sym-1202342"></a>

## FArchiveState::SetCriticalError

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 350 · function

```
void FArchiveState::SetCriticalError()
```

AST · строки 350–353

```
352 Вызывает ForEachState([](FArchiveState& State) { State.ArIsError = State.ArIsCriticalError = true; })
```

<a id="sym-1202343"></a>

## FArchiveState::SetCriticalError::__anonddbb9bba0302

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 352 · function

```
FArchiveState::SetCriticalError::__anonddbb9bba0302(FArchiveState& State)
```

Лямбда AST · строки 352–352

```
352 Захват лямбды — []
352 Записывает в State.ArIsError значение State.ArIsCriticalError = true
```

<a id="sym-1202344"></a>

## FArchiveState::ClearCriticalError

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 356 · function

```
void FArchiveState::ClearCriticalError()
```

AST · строки 356–359

```
358 Вызывает ForEachState([](FArchiveState& State) { State.ArIsError = State.ArIsCriticalError = false; })
```

<a id="sym-1202345"></a>

## FArchiveState::ClearCriticalError::__anonddbb9bba0402

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 358 · function

```
FArchiveState::ClearCriticalError::__anonddbb9bba0402(FArchiveState& State)
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — []
358 Записывает в State.ArIsError значение State.ArIsCriticalError = false
```

<a id="sym-1202346"></a>

## FArchiveState::ClearError

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 362 · function

```
void FArchiveState::ClearError()
```

AST · строки 362–365

```
364 Вызывает ForEachState([](FArchiveState& State) { State.ArIsError = false; })
```

<a id="sym-1202347"></a>

## FArchiveState::ClearError::__anonddbb9bba0502

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 364 · function

```
FArchiveState::ClearError::__anonddbb9bba0502(FArchiveState& State)
```

Лямбда AST · строки 364–364

```
364 Захват лямбды — []
364 Записывает в State.ArIsError значение false
```

<a id="sym-1202348"></a>

## FArchiveState::GetArchiveName

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 373 · function

```
FString FArchiveState::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArchive". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает TEXT("FArchive")
```

<a id="sym-1202349"></a>

## FArchiveState::GetSerializedPropertyChain

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 378 · function

```
void FArchiveState::GetSerializedPropertyChain(TArray<class FProperty * > & OutProperties) const
```

AST · строки 378–390

```
380 Если (SerializedPropertyChain)
382   Объявляет — const int32 NumProperties = SerializedPropertyChain->GetNumProperties();
383   Вызывает OutProperties.Reserve(NumProperties)
385   Цикл — for (int32 PropertyIndex = 0; PropertyIndex < NumProperties; ++PropertyIndex)
387     Вызывает OutProperties.Add(SerializedPropertyChain->GetPropertyFromStack(PropertyIndex))
```

<a id="sym-1202350"></a>

## FArchiveState::SetSerializedPropertyChain

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 392 · function

```
void FArchiveState::SetSerializedPropertyChain(const FArchiveSerializedPropertyChain * InSerializedPropertyChain,class FProperty * InSerializedPropertyOverride)
```

AST · строки 392–420

```
394 Если (InSerializedPropertyChain && InSerializedPropertyChain->GetNumProperties() > 0)
396   Если (!SerializedPropertyChain)
398     Записывает в SerializedPropertyChain значение new FArchiveSerializedPropertyChain()
400   Записывает в *SerializedPropertyChain значение *InSerializedPropertyChain
402 Иначе
404   Операция — delete SerializedPropertyChain
405   Записывает в SerializedPropertyChain значение nullptr
408 Если (InSerializedPropertyOverride)
410   Записывает в SerializedProperty значение InSerializedPropertyOverride
412 Иначе
412   Если (SerializedPropertyChain && SerializedPropertyChain->GetNumProperties() > 0)
414     Записывает в SerializedProperty значение SerializedPropertyChain->GetPropertyFromStack(0)
416   Иначе
418     Записывает в SerializedProperty значение nullptr
```

<a id="sym-1202351"></a>

## FArchive::PushSerializedProperty

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 422 · function

```
void FArchive::PushSerializedProperty(class FProperty * InProperty,const bool bIsEditorOnlyProperty)
```

AST · строки 422–436

```
424 Если (InProperty)
427   Если (!SerializedPropertyChain)
429     Записывает в SerializedPropertyChain значение new FArchiveSerializedPropertyChain()
431   Вызывает SerializedPropertyChain->PushProperty(InProperty, bIsEditorOnlyProperty)
434   Записывает в SerializedProperty значение InProperty
```

<a id="sym-1202352"></a>

## FArchive::PopSerializedProperty

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 438 · function

```
void FArchive::PopSerializedProperty(class FProperty * InProperty,const bool bIsEditorOnlyProperty)
```

AST · строки 438–456

```
440 Если (InProperty)
443   Вызывает check(SerializedPropertyChain)
444   Вызывает SerializedPropertyChain->PopProperty(InProperty, bIsEditorOnlyProperty)
447   Если (SerializedPropertyChain->GetNumProperties() > 0)
449     Записывает в SerializedProperty значение SerializedPropertyChain->GetPropertyFromStack(0)
451   Иначе
453     Записывает в SerializedProperty значение nullptr
```

<a id="sym-1202353"></a>

## FArchiveState::IsEditorOnlyPropertyOnTheStack

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 459 · function

```
bool FArchiveState::IsEditorOnlyPropertyOnTheStack() const
```

AST · строки 459–462

```
461 Возвращает SerializedPropertyChain && SerializedPropertyChain->HasEditorOnlyProperty()
```

<a id="sym-1202354"></a>

## FArchiveState::SetBaseLocalizationNamespace

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 466 · function

```
void FArchiveState::SetBaseLocalizationNamespace(const FString & InLocalizationNamespace)
```

AST · строки 466–481

```
468 Если (InLocalizationNamespace.IsEmpty())
470   Операция — delete LocalizationNamespacePtr
471   Записывает в LocalizationNamespacePtr значение nullptr
473 Иначе
475   Если (!LocalizationNamespacePtr)
477     Записывает в LocalizationNamespacePtr значение new FString()
479   Записывает в *LocalizationNamespacePtr значение InLocalizationNamespace
```

<a id="sym-1202355"></a>

## FArchiveState::GetBaseLocalizationNamespace

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 482 · function

```
FString FArchiveState::GetBaseLocalizationNamespace() const
```

AST · строки 482–485

```
484 Возвращает LocalizationNamespacePtr ? *LocalizationNamespacePtr : FString()
```

<a id="sym-1202356"></a>

## FArchiveState::SetLocalizationNamespace

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 486 · function

```
void FArchiveState::SetLocalizationNamespace(const FString & InLocalizationNamespace)
```

Передаёт управление SetBaseLocalizationNamespace с аргументами InLocalizationNamespace. Сам вызов записан как отдельная инструкция.

AST · строки 486–489

```
488 Вызывает SetBaseLocalizationNamespace(InLocalizationNamespace)
```

<a id="sym-1202357"></a>

## FArchiveState::GetLocalizationNamespace

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 490 · function

```
FString FArchiveState::GetLocalizationNamespace() const
```

Возвращает результат GetBaseLocalizationNamespace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает GetBaseLocalizationNamespace()
```

<a id="sym-1202358"></a>

## FArchive::FScopeAddDebugData::FScopeAddDebugData

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 497 · function

```
FArchive::FScopeAddDebugData::FScopeAddDebugData(FArchive & InAr,const FName & DebugData)
```

Передаёт управление Ar.PushDebugDataString с аргументами DebugData. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 497–500

```
499 Вызывает Ar.PushDebugDataString(DebugData)
```

<a id="sym-1202359"></a>

## FArchive::PushDebugDataString

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 502 · function

```
void FArchive::PushDebugDataString(const FName & DebugData)
```

AST · строки 502–504

```
503 Пустое тело функции.
```

<a id="sym-1202360"></a>

## FArchive::operator <<

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 507 · function

```
FArchive & FArchive::operator <<(FText & Value)
```

Границы Ctags · строки 507–511

```
509 Вызывает FText::SerializeText(*this, Value)
510 Возвращает *this
```

<a id="sym-1202361"></a>

## FArchive::operator <<

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 513 · function

```
FArchive & FArchive::operator <<(struct FLazyObjectPtr & Value)
```

Границы Ctags · строки 513–518

```
516 Вызывает UE_LOGF(LogSerialization, Fatal, "FArchive does not support FLazyObjectPtr serialization. Use FArchiveUObject instead.")
517 Возвращает *this
```

<a id="sym-1202362"></a>

## FArchive::operator <<

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 520 · function

```
FArchive & FArchive::operator <<(struct FObjectPtr & Value)
```

Границы Ctags · строки 520–525

```
523 Вызывает UE_LOGF(LogSerialization, Fatal, "FArchive does not support FObjectPtr serialization. Use FArchiveUObject instead.")
524 Возвращает *this
```

<a id="sym-1202363"></a>

## FArchive::operator <<

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 527 · function

```
FArchive & FArchive::operator <<(struct FSoftObjectPtr & Value)
```

Границы Ctags · строки 527–532

```
530 Вызывает UE_LOGF(LogSerialization, Fatal, "FArchive does not support FSoftObjectPtr serialization. Use FArchiveUObject instead.")
531 Возвращает *this
```

<a id="sym-1202364"></a>

## FArchive::operator <<

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 534 · function

```
FArchive & FArchive::operator <<(struct FSoftObjectPath & Value)
```

Границы Ctags · строки 534–539

```
537 Вызывает UE_LOGF(LogSerialization, Fatal, "FArchive does not support FSoftObjectPath serialization. Use FArchiveUObject instead.")
538 Возвращает *this
```

<a id="sym-1202365"></a>

## FArchive::operator <<

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 541 · function

```
FArchive & FArchive::operator <<(struct FWeakObjectPtr & Value)
```

Границы Ctags · строки 541–546

```
544 Вызывает UE_LOGF(LogSerialization, Fatal, "FArchive does not support FWeakObjectPtr serialization. Use FArchiveUObject instead.")
545 Возвращает *this
```

<a id="sym-1202366"></a>

## FArchive::SerializeBool

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 549 · function

```
void FArchive::SerializeBool(bool & D)
```

AST с фрагментами · строки 549–581

```
552 Объявляет — uint32 OldUBoolValue;
553 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
554   Объявляет — const uint8 * RESTRICT Src = this->ActiveFPLB->StartFastPathLoadBuffer;
555   Если (Src + sizeof(uint32) <= this->ActiveFPLB->EndFastPathLoadBuffer)
557     Записывает в OldUBoolValue значение FPlatformMemory::ReadUnaligned<uint32>(Src)
558     Обновляет this->ActiveFPLB->StartFastPathLoadBuffer операцией += с 4
560   Фрагмент с неоднозначным синтаксисом — else
563 Записывает в OldUBoolValue значение D ? 1 : 0
564 Вызывает this->Serialize(&OldUBoolValue, sizeof(OldUBoolValue))
567 Если (OldUBoolValue > 1)
569   Вызывает UE_LOGFMT(LogSerialization, Error, "Invalid boolean encountered while reading archive {ArchiveName} - stream is most likely corrupted.", GetArchiveName())
571   Вызывает this->SetError()
574 Если (this->IsLoading())
579   Записывает в D значение !!OldUBoolValue
```

<a id="sym-1202367"></a>

## FArchiveState::GetCustomVersions

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 584 · function

```
const FCustomVersionContainer & FArchiveState::GetCustomVersions() const
```

Границы Ctags · строки 584–608

```
586 Если (!CustomVersionContainer)
588   Записывает в CustomVersionContainer значение new FCustomVersionContainer
591 Если (bCustomVersionsAreReset)
593   Записывает в bCustomVersionsAreReset значение false
597   Если (this->IsLoading())
599     Записывает в *CustomVersionContainer значение FCurrentCustomVersions::GetAll()
601   Иначе
603     Вызывает CustomVersionContainer->Empty()
607 Возвращает *CustomVersionContainer
```

<a id="sym-1202368"></a>

## FArchiveState::SetCustomVersions

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 610 · function

```
void FArchiveState::SetCustomVersions(const FCustomVersionContainer & NewVersions)
```

AST · строки 610–621

```
612 Если (!CustomVersionContainer)
614   Записывает в CustomVersionContainer значение new FCustomVersionContainer(NewVersions)
616 Иначе
618   Записывает в *CustomVersionContainer значение NewVersions
620 Записывает в bCustomVersionsAreReset значение false
```

<a id="sym-1202369"></a>

## FArchiveState::ResetCustomVersions

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 623 · function

```
void FArchiveState::ResetCustomVersions()
```

Выполняет присваивание bCustomVersionsAreReset из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 623–626

```
625 Записывает в bCustomVersionsAreReset значение true
```

<a id="sym-1202370"></a>

## FArchive::UsingCustomVersion

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 628 · function

```
void FArchive::UsingCustomVersion(const FGuid & Key)
```

AST · строки 628–638

```
631 Если (IsLoading())
633   Завершает вызов без значения
636 Объявляет — ESetCustomVersionFlags SetVersionFlags = ArShouldSkipUpdateCustomVersion ? ESetCustomVersionFlags::SkipUpdateExistingVersion : ESetCustomVersionFlags::None;
637 Вызывает const_cast<FCustomVersionContainer&>(GetCustomVersions()).SetVersionUsingRegistry(Key, SetVersionFlags)
```

<a id="sym-1202371"></a>

## FArchiveState::CustomVer

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 640 · function

```
int32 FArchiveState::CustomVer(const FGuid & Key) const
```

AST · строки 640–649

```
642 Объявляет — auto* CustomVersion = GetCustomVersions().GetVersion(Key);
646 Вызывает check(IsLoading() || CustomVersion)
648 Возвращает CustomVersion ? CustomVersion->Version : -1
```

<a id="sym-1202372"></a>

## FArchiveState::SetShouldSkipUpdateCustomVersion

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 651 · function

```
void FArchiveState::SetShouldSkipUpdateCustomVersion(bool bShouldSkip)
```

AST · строки 651–654

```
653 Вызывает ForEachState([bShouldSkip](FArchiveState& State) { State.ArShouldSkipUpdateCustomVersion = bShouldSkip; })
```

<a id="sym-1202373"></a>

## FArchiveState::SetShouldSkipUpdateCustomVersion::__anonddbb9bba0602

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 653 · function

```
FArchiveState::SetShouldSkipUpdateCustomVersion::__anonddbb9bba0602(FArchiveState& State)
```

Лямбда AST · строки 653–653

```
653 Захват лямбды — [bShouldSkip]
653 Записывает в State.ArShouldSkipUpdateCustomVersion значение bShouldSkip
```

<a id="sym-1202374"></a>

## FArchiveState::SetMigratingRemoteObjects

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 656 · function

```
void FArchiveState::SetMigratingRemoteObjects(bool bMigrating)
```

AST с фрагментами · строки 656–663

```
658 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
659   Вызывает ForEachState([bMigrating](FArchiveState& State) { State.ArIsMigratingRemoteObjects = bMigrating; })
660   Ветка препроцессора — #else
661     Вызывает checkf(false, TEXT("SetMigratingRemoteObjects() can only be used in a build with remote object handles enabled"))
```

<a id="sym-1202375"></a>

## FArchiveState::SetMigratingRemoteObjects::__anonddbb9bba0702

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 659 · function

```
FArchiveState::SetMigratingRemoteObjects::__anonddbb9bba0702(FArchiveState& State)
```

Лямбда AST · строки 659–659

```
659 Захват лямбды — [bMigrating]
659 Записывает в State.ArIsMigratingRemoteObjects значение bMigrating
```

<a id="sym-1202376"></a>

## FArchiveState::SetCustomVersion

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 665 · function

```
void FArchiveState::SetCustomVersion(const FGuid & Key,int32 Version,FName FriendlyName)
```

AST · строки 665–668

```
667 Вызывает const_cast<FCustomVersionContainer&>(GetCustomVersions()).SetVersion(Key, Version, FriendlyName)
```

<a id="sym-1202377"></a>

## FArchiveProxy::GetArchiveName

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 670 · function

```
FString FArchiveProxy::GetArchiveName() const
```

Возвращает результат InnerArchive.GetArchiveName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 670–673

```
672 Возвращает InnerArchive.GetArchiveName()
```

<a id="sym-1202378"></a>

## FArchiveProxy::SetLocalizationNamespace

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 676 · function

```
void FArchiveProxy::SetLocalizationNamespace(const FString & InLocalizationNamespace)
```

Передаёт управление InnerArchive.SetLocalizationNamespace с аргументами InLocalizationNamespace. Сам вызов записан как отдельная инструкция.

AST · строки 676–679

```
678 Вызывает InnerArchive.SetLocalizationNamespace(InLocalizationNamespace)
```

<a id="sym-1202379"></a>

## FArchiveProxy::GetLocalizationNamespace

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 680 · function

```
FString FArchiveProxy::GetLocalizationNamespace() const
```

Возвращает результат InnerArchive.GetLocalizationNamespace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–683

```
682 Возвращает InnerArchive.GetLocalizationNamespace()
```

<a id="sym-1202380"></a>

## FNameAsStringProxyArchive::~FNameAsStringProxyArchive

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 686 · prototype

```
FNameAsStringProxyArchive::~FNameAsStringProxyArchive()
```

Явное объявление · строки 686–686

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1202381"></a>

## FNameAsStringProxyArchive::operator <<

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 691 · function

```
FArchive & FNameAsStringProxyArchive::operator <<(class FName & N)
```

Границы Ctags · строки 691–705

```
693 Если (IsLoading())
695   Объявляет — FString LoadedString;
696   Операция — InnerArchive << LoadedString
697   Записывает в N значение FName(*LoadedString)
699 Иначе
701   Объявляет — FString SavedString(N.ToString());
702   Операция — InnerArchive << SavedString
704 Возвращает *this
```

<a id="sym-1202382"></a>

## FAsyncCompressionChunk::FAsyncCompressionChunk

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 737 · function

```
FAsyncCompressionChunk::FAsyncCompressionChunk()
```

AST · строки 737–746

```
738 Инициализирует — : UncompressedBuffer(0) , CompressedBuffer(0) , CompressedSize(0) , UncompressedSize(0) , BitWindow(DEFAULT_ZLIB_BIT_WINDOW) , CompressionFormat(NAME_None) , Flags(COMPRESS_NoFlags)
745 Пустое тело функции.
```

<a id="sym-1202383"></a>

## FAsyncCompressionChunk::DoWork

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 750 · function

```
void FAsyncCompressionChunk::DoWork()
```

AST · строки 750–754

```
753 Вызывает verify( FCompression::CompressMemory(CompressionFormat, CompressedBuffer, CompressedSize, UncompressedBuffer, UncompressedSize, Flags, BitWindow) )
```

<a id="sym-1202384"></a>

## FAsyncCompressionChunk::GetStatId

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 756 · function

```
TStatId FAsyncCompressionChunk::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncCompressionChunk, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 756–759

```
758 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncCompressionChunk, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1202385"></a>

## FArchive::SerializeCompressed

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 765 · function

```
void FArchive::SerializeCompressed(void * V,int64 Length,FName CompressionFormatCannotChange,ECompressionFlags Flags,bool bTreatBufferAsFileReader)
```

Передаёт управление SerializeCompressedNew с аргументами V,Length,CompressionFormatCannotChange,CompressionFormatCannotChange,Flags,bTreatBufferAsFileReader,nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 765–771

```
770 Вызывает SerializeCompressedNew(V,Length,CompressionFormatCannotChange,CompressionFormatCannotChange,Flags,bTreatBufferAsFileReader,nullptr)
```

<a id="sym-1202386"></a>

## FArchive::SerializeCompressedNew

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 773 · function

```
void FArchive::SerializeCompressedNew(void * V,int64 Length)
```

Передаёт управление SerializeCompressedNew с аргументами V,Length,NAME_Oodle,NAME_Zlib. Сам вызов записан как отдельная инструкция.

AST · строки 773–776

```
775 Вызывает SerializeCompressedNew(V,Length,NAME_Oodle,NAME_Zlib)
```

<a id="sym-1202387"></a>

## FArchive::SerializeCompressedNew

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 778 · function

```
void FArchive::SerializeCompressedNew(void * V,int64 Length,FName CompressionFormatToEncode,FName CompressionFormatToDecodeOldV1Files,ECompressionFlags Flags,bool bTreatBufferAsFileReader,int64 * OutPartialReadLength)
```

AST с фрагментами · строки 778–1319

```
780 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FArchive::SerializeCompressed)
785 Вызывает UE_CLOG(Length < 0, LogSerialization, Fatal, TEXT(" Archive SerializedCompressed Length (%lld) < 0"), Length)
787 Если ( IsLoading() )
790   Объявляет — FCompressedChunkInfo PackageFileTag;
791   Записывает в PackageFileTag.CompressedSize значение 0
792   Записывает в PackageFileTag.UncompressedSize значение 0
793   Операция — *this << PackageFileTag
797   Объявляет — FName CompressionFormatToDecode = CompressionFormatToDecodeOldV1Files;
799   Объявляет — bool bWasByteSwapped=false;
800   Объявляет — bool bReadCompressionFormat=false;
806   Операция — #define ARCHIVE_V2_HEADER_TAG (PACKAGE_FILE_TAG | ((uint64)0x22222222<<32) )
808   Если ( PackageFileTag.CompressedSize == PACKAGE_FILE_TAG )
812   Иначе
812     Если ( PackageFileTag.CompressedSize == PACKAGE_FILE_TAG_SWAPPED || PackageFileTag.CompressedSize == BYTESWAP_ORDER64((uint64)PACKAGE_FILE_TAG) )
816       Записывает в bWasByteSwapped значение true
818     Иначе
818       Если ( PackageFileTag.CompressedSize == ARCHIVE_V2_HEADER_TAG || PackageFileTag.CompressedSize == BYTESWAP_ORDER64((uint64)ARCHIVE_V2_HEADER_TAG) )
822         Записывает в bWasByteSwapped значение ( PackageFileTag.CompressedSize != ARCHIVE_V2_HEADER_TAG )
823         Записывает в bReadCompressionFormat значение true
826         Вызывает FCompressionUtil::SerializeCompressorName(*this,CompressionFormatToDecode)
828       Иначе
830         Вызывает UE_LOGF(LogSerialization, Log, "ArchiveName: %ls", *GetArchiveName())
831         Вызывает UE_LOGF(LogSerialization, Log, "Archive UE Version: %d", UEVer().ToValue())
832         Вызывает UE_LOGF(LogSerialization, Log, "Archive Licensee Version: %d", LicenseeUEVer())
833         Вызывает UE_LOGF(LogSerialization, Log, "Position: %lld", Tell())
834         Вызывает UE_LOGF(LogSerialization, Log, "Read Size: %lld", Length)
835         Вызывает UE_LOGF(LogSerialization, Fatal, "BulkData compressed header read error. This package may be corrupt!")
838   Если ( ! bReadCompressionFormat )
841     Если ((Flags & COMPRESS_DeprecatedFormatFlagsMask) != 0)
843       Вызывает UE_LOGF(LogSerialization, Warning, "Old style compression flags are being used with FAsyncCompressionChunk, please update any code using this!")
844       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CompressionFormatToDecode = FCompression::GetCompressionFormatFromDeprecatedFlags(Flags);
846       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
849     Если (CompressionFormatToDecode == NAME_Zlib && FPlatformProperties::GetZlibReplacementFormat() != nullptr)
852       Записывает в CompressionFormatToDecode значение FPlatformProperties::GetZlibReplacementFormat()
855   Иначе
859     Если (CompressionFormatToDecode == NAME_Zlib && FPlatformProperties::GetZlibReplacementFormat() != nullptr)
861       Объявляет — const char * ZlibReplacement = FPlatformProperties::GetZlibReplacementFormat();
864       Записывает в CompressionFormatToDecode значение FName(ZlibReplacement)
866       Вызывает UE_LOGF(LogSerialization, Warning, "Archive v2 header with ZLib not ZlibReplacement: %ls", *CompressionFormatToDecode.ToString())
871   Если ( ! FCompression::IsFormatValid(CompressionFormatToDecode) )
873     Вызывает UE_LOGF(LogSerialization, Log, "ArchiveName: %ls", *GetArchiveName())
874     Вызывает UE_LOGF(LogSerialization, Log, "Archive UE Version: %d", UEVer().ToValue())
875     Вызывает UE_LOGF(LogSerialization, Log, "Archive Licensee Version: %d", LicenseeUEVer())
876     Вызывает UE_LOGF(LogSerialization, Log, "Position: %lld", Tell())
877     Вызывает UE_LOGF(LogSerialization, Log, "Read Size: %lld", Length)
878     Вызывает UE_LOGF(LogSerialization, Log, "CompressionFormatToDecode not found : %ls", *CompressionFormatToDecode.ToString())
879     Вызывает UE_LOGF(LogSerialization, Fatal, "BulkData compressed header read error. This package may be corrupt!")
883   Объявляет — FCompressedChunkInfo Summary;
884   Операция — *this << Summary
886   Если (bWasByteSwapped)
888     Записывает в Summary.CompressedSize значение BYTESWAP_ORDER64(Summary.CompressedSize)
889     Записывает в Summary.UncompressedSize значение BYTESWAP_ORDER64(Summary.UncompressedSize)
890     Записывает в PackageFileTag.UncompressedSize значение BYTESWAP_ORDER64(PackageFileTag.UncompressedSize)
893   Вызывает UE_CLOGF(Summary.CompressedSize < 0 || Summary.CompressedSize > (INT64_MAX/2) , LogSerialization, Fatal, " Archive SerializedCompressed CompressedSize (%lld) invalid", (int64)Summary.CompressedSize)
894   Вызывает UE_CLOGF(Summary.UncompressedSize < 0 || Summary.UncompressedSize > (INT64_MAX/2) , LogSerialization, Fatal, " Archive SerializedCompressed UncompressedSize (%lld) invalid", (int64)Summary.UncompressedSize)
897   Объявляет — int64 LoadingCompressionChunkSize = PackageFileTag.UncompressedSize;
898   Если (LoadingCompressionChunkSize == PACKAGE_FILE_TAG)
900     Записывает в LoadingCompressionChunkSize значение LOADING_COMPRESSION_CHUNK_SIZE
903   Вызывает UE_CLOG(LoadingCompressionChunkSize <= 0, LogSerialization, Fatal, TEXT(" Archive SerializedCompressed LoadingCompressionChunkSize (%lld) <= 0"), LoadingCompressionChunkSize)
904   Вызывает UE_CLOGF(LoadingCompressionChunkSize >= INT32_MAX, LogSerialization, Fatal, " Archive SerializedCompressed LoadingCompressionChunkSize (%lld) >= INT32_MAX", LoadingCompressionChunkSize)
907   Если ( OutPartialReadLength == nullptr )
910     Вызывает UE_CLOGF( Summary.UncompressedSize != Length, LogSerialization, Fatal, " Archive SerializedCompressed UncompressedSize (%lld) != Length (%lld)", (int64)Summary.UncompressedSize, (int64) Length )
912   Иначе
915     Вызывает UE_CLOG( Summary.UncompressedSize > Length || Summary.UncompressedSize < 0, LogSerialization, Fatal, TEXT(" Archive SerializedCompressed UncompressedSize (%lld) > Length (%lld) or < 0"), (int64)Summary.UncompressedSize, (int64) Length )
916     Записывает в *OutPartialReadLength значение Summary.UncompressedSize
921   Объявляет — int64 TotalChunkCount = FMath::DivideAndRoundUp( Summary.UncompressedSize , LoadingCompressionChunkSize );
924   Объявляет — TArray64<FCompressedChunkInfo> CompressionChunks;
925   Вызывает CompressionChunks.SetNum(TotalChunkCount)
926   Объявляет — int64 MaxCompressedSize = 0;
927   Объявляет — int64 TotalChunkCompressedSize = 0;
928   Объявляет — int64 TotalChunkUncompressedSize = 0;
929   Цикл — for( int64 ChunkIndex=0; ChunkIndex<TotalChunkCount; ChunkIndex++ )
931     Операция — *this << CompressionChunks[ChunkIndex]
932     Если (bWasByteSwapped)
934       Записывает в CompressionChunks[ChunkIndex].CompressedSize значение BYTESWAP_ORDER64( CompressionChunks[ChunkIndex].CompressedSize )
935       Записывает в CompressionChunks[ChunkIndex].UncompressedSize значение BYTESWAP_ORDER64( CompressionChunks[ChunkIndex].UncompressedSize )
938     Вызывает UE_CLOG( CompressionChunks[ChunkIndex].CompressedSize < 0 || CompressionChunks[ChunkIndex].UncompressedSize < 0, LogSerialization, Fatal, TEXT(" Archive SerializedCompressed CompressionChunks[ChunkIndex].CompressedSize (%lld) < 0 || CompressionChunks[ChunkIndex].UncompressedSize (%lld) < 0"), CompressionChunks[ChunkIndex].CompressedSize, CompressionChunks[ChunkIndex].UncompressedSize )
941     Записывает в MaxCompressedSize значение FMath::Max( CompressionChunks[ChunkIndex].CompressedSize, MaxCompressedSize )
943     Обновляет TotalChunkCompressedSize операцией += с CompressionChunks[ChunkIndex].CompressedSize
944     Обновляет TotalChunkUncompressedSize операцией += с CompressionChunks[ChunkIndex].UncompressedSize
948   Вызывает UE_CLOGF( TotalChunkCompressedSize != Summary.CompressedSize, LogSerialization, Fatal, " Archive SerializedCompressed TotalChunkCompressedSize (%lld) != Summary.CompressedSize (%lld)", (int64)TotalChunkCompressedSize, (int64) Summary.CompressedSize )
949   Вызывает UE_CLOGF( TotalChunkUncompressedSize != Summary.UncompressedSize, LogSerialization, Fatal, " Archive SerializedCompressed TotalChunkUncompressedSize (%lld) != Summary.UnompressedSize (%lld)", (int64)TotalChunkUncompressedSize, (int64) Summary.UncompressedSize )
952   Вызывает check( ! bTreatBufferAsFileReader )
953   Объявляет — uint8* Dest = (uint8*) V;
954   Объявляет — void* CompressedBuffer = FMemory::Malloc( MaxCompressedSize );
957   Цикл — for( int64 ChunkIndex=0; ChunkIndex<TotalChunkCount; ChunkIndex++ )
959     Объявляет — const FCompressedChunkInfo& Chunk = CompressionChunks[ChunkIndex];
961     Вызывает Serialize( CompressedBuffer, Chunk.CompressedSize )
964     Если ( IsError() )
966       Вызывает UE_LOGF(LogSerialization,Error, "Failed to serialize compress chunk in %ls, Chunk.CompressedSize=%d", *GetArchiveName(), (int)Chunk.CompressedSize)
967       Выходит из ближайшего цикла или switch — break;
971     Объявляет — bool bUncompressMemorySucceeded = FCompression::UncompressMemory( CompressionFormatToDecode, Dest, Chunk.UncompressedSize, CompressedBuffer, Chunk.CompressedSize, COMPRESS_NoFlags);
973     Если ( ! bUncompressMemorySucceeded )
975       Вызывает UE_LOGF(LogSerialization,Error, "Failed to uncompress data in %ls, CompressionFormatToDecode=%ls", *GetArchiveName(), *CompressionFormatToDecode.ToString())
976       Вызывает SetError()
977       Выходит из ближайшего цикла или switch — break;
981     Обновляет Dest операцией += с Chunk.UncompressedSize
985   Вызывает FMemory::Free( CompressedBuffer )
987 Иначе
987   Если ( IsSaving() )
989     Вызывает SCOPE_SECONDS_COUNTER(GArchiveSerializedCompressedSavingTime)
990     Вызывает check( Length > 0 )
993     Если ((Flags & COMPRESS_DeprecatedFormatFlagsMask) != 0)
995       Вызывает check( CompressionFormatToEncode == NAME_Zlib )
996       Вызывает UE_LOGF(LogSerialization, Warning, "Old style compression flags are being used with FAsyncCompressionChunk, please update any code using this!")
997       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CompressionFormatToEncode = FCompression::GetCompressionFormatFromDeprecatedFlags(Flags);
999       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1004     Если (CompressionFormatToEncode == NAME_Zlib && IsCooking())
1007       Записывает в CompressionFormatToEncode значение CookingTarget()->GetZlibReplacementFormat()
1014     Вызывает check( GSavingCompressionChunkSize > 0 )
1015     Вызывает check( GSavingCompressionChunkSize < INT32_MAX )
1017     Вызывает check( Length <= (INT64_MAX/2) )
1020     Объявляет — FCompressedChunkInfo PackageFileTag;
1022     Записывает в PackageFileTag.CompressedSize значение ARCHIVE_V2_HEADER_TAG
1023     Записывает в PackageFileTag.UncompressedSize значение GSavingCompressionChunkSize
1024     Операция — *this << PackageFileTag
1027     Вызывает FCompressionUtil::SerializeCompressorName(*this,CompressionFormatToEncode)
1031     Объявляет — int64 TotalChunkCount = FMath::DivideAndRoundUp( Length, (int64)GSavingCompressionChunkSize );
1034     Обновляет TotalChunkCount операцией += с 1
1037     Объявляет — int64 StartPosition = Tell();
1040     Объявляет — TArray64<FCompressedChunkInfo> CompressionChunks;
1041     Вызывает CompressionChunks.SetNum(TotalChunkCount)
1042     Цикл — for( int64 ChunkIndex=0; ChunkIndex<TotalChunkCount; ChunkIndex++ )
1044       Операция — *this << CompressionChunks[ChunkIndex]
1048     Записывает в CompressionChunks[0].UncompressedSize значение Length
1050     Записывает в CompressionChunks[0].CompressedSize значение 0
1052     Ветка препроцессора — #if WITH_MULTI_THREADED_COMPRESSION
1054       Операция — #define MAX_COMPRESSION_JOBS (16)
1056       Объявляет — FAsyncTask<FAsyncCompressionChunk> AsyncChunks[MAX_COMPRESSION_JOBS];
1059       Объявляет — int64 AsyncChunkIndex[MAX_COMPRESSION_JOBS]={0};
1061       Объявляет — static uint32 GNumUnusedThreads_SerializeCompressed = -1;
1062       Если (GNumUnusedThreads_SerializeCompressed == (uint32)-1)
1065         Записывает в GNumUnusedThreads_SerializeCompressed значение 1
1067         Если ( FParse::Param(FCommandLine::Get(), TEXT("USEALLAVAILABLECORES")) == true )
1069           Записывает в GNumUnusedThreads_SerializeCompressed значение 0
1075       Объявляет — int32 MaxConcurrentAsyncChunks = FMath::Clamp<int32>( FPlatformMisc::NumberOfCores() - GNumUnusedThreads_SerializeCompressed, 1, MAX_COMPRESSION_JOBS );
1076       Если (FParse::Param(FCommandLine::Get(), TEXT("MTCHILD")))
1079         Записывает в MaxConcurrentAsyncChunks значение FMath::Min<int32>( MaxConcurrentAsyncChunks,4 )
1083       Объявляет — int64 NumChunksLeftToFinalize = TotalChunkCount -1;
1085       Объявляет — int64 NumChunksLeftToKickOff = NumChunksLeftToFinalize;
1087       Объявляет — int64 CurrentChunkIndex = 1;
1089       Объявляет — int64 RetireChunkIndex = 1;
1092       Объявляет — int64 BytesRemainingToKickOff = Length;
1094       Объявляет — uint8* SrcBuffer = bTreatBufferAsFileReader ? NULL : (uint8*)V;
1096       Вызывает check(!bTreatBufferAsFileReader || ((FArchive*)V)->IsLoading())
1097       Вызывает check(NumChunksLeftToFinalize)
1100       Цикл с условием — while( NumChunksLeftToFinalize )
1104         Объявляет — bool bNeedToWaitForAsyncTask = false;
1107         Если ( NumChunksLeftToKickOff )
1111           Объявляет — int32 FreeIndex = INDEX_NONE;
1112           Цикл — for( int32 i=0; i<MaxConcurrentAsyncChunks; i++ )
1114             Если ( !AsyncChunkIndex[i] )
1116               Записывает в FreeIndex значение i
1117               Вызывает check(AsyncChunks[FreeIndex].IsIdle())
1118               Выходит из ближайшего цикла или switch — break;
1123           Если ( FreeIndex != INDEX_NONE )
1125             Объявляет — FAsyncCompressionChunk& NewChunk = AsyncChunks[FreeIndex].GetTask();
1127             Записывает в NewChunk.CompressedSize значение FCompression::CompressMemoryBound(CompressionFormatToEncode, GSavingCompressionChunkSize)
1129             Если ( NewChunk.CompressedBuffer == NULL )
1131               Записывает в NewChunk.CompressedBuffer значение FMemory::Malloc( NewChunk.CompressedSize )
1135             Записывает в NewChunk.UncompressedSize значение FMath::Min( BytesRemainingToKickOff, (int64)GSavingCompressionChunkSize )
1136             Вызывает check(NewChunk.UncompressedSize>0)
1139             Если ( bTreatBufferAsFileReader )
1142               Если ( !NewChunk.UncompressedBuffer )
1144                 Записывает в NewChunk.UncompressedBuffer значение FMemory::Malloc(GSavingCompressionChunkSize)
1146               Вызывает ((FArchive*)V)->Serialize(NewChunk.UncompressedBuffer, NewChunk.UncompressedSize)
1148             Иначе
1151               Записывает в NewChunk.UncompressedBuffer значение SrcBuffer
1152               Обновляет SrcBuffer операцией += с NewChunk.UncompressedSize
1156             Обновляет BytesRemainingToKickOff операцией -= с NewChunk.UncompressedSize
1157             Записывает в AsyncChunkIndex[FreeIndex] значение CurrentChunkIndex++
1158             Записывает в NewChunk.Flags значение Flags
1159             Записывает в NewChunk.CompressionFormat значение CompressionFormatToEncode
1160             Операция — NumChunksLeftToKickOff--
1162             Вызывает AsyncChunks[FreeIndex].StartBackgroundTask()
1164           Иначе
1167             Записывает в bNeedToWaitForAsyncTask значение true
1172         Если (NumChunksLeftToKickOff == 0)
1174           Записывает в bNeedToWaitForAsyncTask значение true
1178         Объявляет — int32 OldestAsyncChunkIndex = INDEX_NONE;
1179         Цикл — for( int32 i=0; i<MaxConcurrentAsyncChunks; i++ )
1181           Вызывает check(AsyncChunkIndex[i] == 0 || AsyncChunkIndex[i] >= RetireChunkIndex)
1182           Вызывает check(AsyncChunkIndex[i] < RetireChunkIndex + MaxConcurrentAsyncChunks)
1183           Если (AsyncChunkIndex[i] == RetireChunkIndex)
1185             Записывает в OldestAsyncChunkIndex значение i
1188         Вызывает check(OldestAsyncChunkIndex != INDEX_NONE)
1191         Объявляет — bool ChunkReady;
1192         Если (bNeedToWaitForAsyncTask)
1195           Вызывает AsyncChunks[OldestAsyncChunkIndex].EnsureCompletion()
1196           Записывает в ChunkReady значение true
1198         Иначе
1200           Записывает в ChunkReady значение AsyncChunks[OldestAsyncChunkIndex].IsDone()
1202         Если (ChunkReady)
1204           Объявляет — FAsyncCompressionChunk& DoneChunk = AsyncChunks[OldestAsyncChunkIndex].GetTask();
1206           Вызывает Serialize( DoneChunk.CompressedBuffer, DoneChunk.CompressedSize )
1209           Объявляет — int64 CompressionChunkIndex = RetireChunkIndex++;
1210           Вызывает check(CompressionChunkIndex<TotalChunkCount)
1211           Записывает в CompressionChunks[CompressionChunkIndex].CompressedSize значение DoneChunk.CompressedSize
1212           Записывает в CompressionChunks[CompressionChunkIndex].UncompressedSize значение DoneChunk.UncompressedSize
1215           Обновляет CompressionChunks[0].CompressedSize операцией += с DoneChunk.CompressedSize
1218           Записывает в AsyncChunkIndex[OldestAsyncChunkIndex] значение 0
1219           Записывает в DoneChunk.CompressedSize значение 0
1220           Записывает в DoneChunk.UncompressedSize значение 0
1223           Операция — NumChunksLeftToFinalize--
1224           Записывает в bNeedToWaitForAsyncTask значение false
1229       Цикл — for( int32 i=0; i<MaxConcurrentAsyncChunks; i++ )
1232         Вызывает FMemory::Free( AsyncChunks[i].GetTask().CompressedBuffer )
1233         Записывает в AsyncChunks[i].GetTask().CompressedBuffer значение NULL
1235         Если ( bTreatBufferAsFileReader )
1237           Вызывает FMemory::Free( AsyncChunks[i].GetTask().UncompressedBuffer )
1238           Записывает в AsyncChunks[i].GetTask().UncompressedBuffer значение NULL
1242       Ветка препроцессора — #else
1244         Объявляет — uint8* Src;
1246         Если (bTreatBufferAsFileReader)
1248           Записывает в Src значение (uint8*)FMemory::Malloc(GSavingCompressionChunkSize)
1249           Вызывает check(((FArchive*)V)->IsLoading())
1251         Иначе
1253           Записывает в Src значение (uint8*) V
1255         Объявляет — int64 BytesRemaining = Length;
1257         Объявляет — int64 CurrentChunkIndex = 1;
1259         Объявляет — int64 CompressedBufferSize = FCompression::CompressMemoryBound(CompressionFormatToEncode, GSavingCompressionChunkSize);
1260         Объявляет — void* CompressedBuffer = FMemory::Malloc( CompressedBufferSize );
1262         Цикл с условием — while( BytesRemaining > 0 )
1264           Объявляет — int64 BytesToCompress = FMath::Min( BytesRemaining, (int64)GSavingCompressionChunkSize );
1265           Объявляет — int64 CompressedSize = CompressedBufferSize;
1268           Если (bTreatBufferAsFileReader)
1270             Вызывает ((FArchive*)V)->Serialize(Src, BytesToCompress)
1273           Вызывает check(CompressedSize < INT_MAX)
1274           Объявляет — int32 CompressedSizeInt = (int32)CompressedSize;
1276           Вызывает verify( FCompression::CompressMemory( CompressionFormatToEncode, CompressedBuffer, CompressedSizeInt, Src, BytesToCompress, Flags ) )
1277           Записывает в CompressedSize значение CompressedSizeInt
1279           Если (!bTreatBufferAsFileReader)
1281             Обновляет Src операцией += с BytesToCompress
1283           Вызывает Serialize( CompressedBuffer, CompressedSize )
1285           Обновляет CompressionChunks[0].CompressedSize операцией += с CompressedSize
1288           Вызывает check(CurrentChunkIndex<TotalChunkCount)
1289           Записывает в CompressionChunks[CurrentChunkIndex].CompressedSize значение CompressedSize
1290           Записывает в CompressionChunks[CurrentChunkIndex].UncompressedSize значение BytesToCompress
1291           Операция — CurrentChunkIndex++
1293           Обновляет BytesRemaining операцией -= с GSavingCompressionChunkSize
1297         Если (bTreatBufferAsFileReader)
1299           Вызывает FMemory::Free(Src)
1303         Вызывает FMemory::Free( CompressedBuffer )
1308     Объявляет — auto EndPosition = Tell();
1310     Вызывает Seek( StartPosition )
1312     Цикл — for( int64 ChunkIndex=0; ChunkIndex<TotalChunkCount; ChunkIndex++ )
1314       Операция — *this << CompressionChunks[ChunkIndex]
1317     Вызывает Seek( EndPosition )
```

<a id="sym-1202388"></a>

## FArchive::~FArchive

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1321 · prototype

```
FArchive::~FArchive()
```

Явное объявление · строки 1321–1321

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1202389"></a>

## FArchive::ByteSwap

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1323 · function

```
void FArchive::ByteSwap(void * V,int32 Length)
```

AST · строки 1323–1332

```
1325 Объявляет — uint8* Ptr = (uint8*)V;
1326 Объявляет — int32 Top = Length - 1;
1327 Объявляет — int32 Bottom = 0;
1328 Цикл с условием — while (Bottom < Top)
1330   Вызывает Swap(Ptr[Top--], Ptr[Bottom++])
```

<a id="sym-1202390"></a>

## FArchive::SerializeByteOrderSwapped

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1334 · function

```
FArchive & FArchive::SerializeByteOrderSwapped(void * V,int32 Length)
```

Границы Ctags · строки 1334–1349

```
1336 Если (IsLoading())
1338   Вызывает Serialize(V, Length)
1339   Вызывает ByteSwap(V, Length)
1341 Иначе
1343   Вызывает ByteSwap(V, Length)
1344   Вызывает Serialize(V, Length)
1345   Вызывает ByteSwap(V, Length)
1348 Возвращает *this
```

<a id="sym-1202391"></a>

## FArchive::SerializeByteOrderSwapped

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1351 · function

```
FArchive & FArchive::SerializeByteOrderSwapped(uint16 & Value)
```

Возвращает результат ArchiveUtil::SerializeByteOrderSwapped с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1351–1354

```
1353 Возвращает ArchiveUtil::SerializeByteOrderSwapped(*this, Value)
```

<a id="sym-1202392"></a>

## FArchive::SerializeByteOrderSwapped

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1356 · function

```
FArchive & FArchive::SerializeByteOrderSwapped(uint32 & Value)
```

Возвращает результат ArchiveUtil::SerializeByteOrderSwapped с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1356–1359

```
1358 Возвращает ArchiveUtil::SerializeByteOrderSwapped(*this, Value)
```

<a id="sym-1202393"></a>

## FArchive::SerializeByteOrderSwapped

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1361 · function

```
FArchive & FArchive::SerializeByteOrderSwapped(uint64 & Value)
```

Возвращает результат ArchiveUtil::SerializeByteOrderSwapped с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1361–1364

```
1363 Возвращает ArchiveUtil::SerializeByteOrderSwapped(*this, Value)
```

<a id="sym-1202394"></a>

## FArchive::SerializeIntPacked

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1366 · function

```
void FArchive::SerializeIntPacked(uint32 & Value)
```

AST · строки 1366–1419

```
1368 Если (IsLoading())
1371   Объявляет — constexpr size_t MaxBytes = 10;
1373   Объявляет — uint32 TempValue = 0;
1374   Объявляет — uint8 cnt = 0;
1375   Объявляет — uint8 more = 1;
1376   Цикл с условием — while(more)
1378     Если (!ensureMsgf(cnt < MaxBytes, TEXT("SerializeIntPacked tried to load more than %zu packed bytes for a 32-bit value"), MaxBytes))
1380       Вызывает SetError()
1381       Завершает вызов без значения
1384     Объявляет — uint8 NextByte;
1385     Вызывает Serialize(&NextByte, 1)
1387     Записывает в more значение NextByte & 1
1388     Записывает в NextByte значение NextByte >> 1
1389     Обновляет TempValue операцией += с (uint32)((uint64)NextByte << (7 * cnt++))
1392   Записывает в Value значение TempValue
1394 Иначе
1396   Объявляет — constexpr size_t MaxBytes = 5;
1398   Объявляет — uint8 PackedBytes[MaxBytes];
1399   Объявляет — int32 PackedByteCount = 0;
1400   Объявляет — uint32 Remaining = Value;
1401   Цикл с условием — while(true)
1403     Объявляет — uint8 nextByte = Remaining & 0x7f;
1404     Записывает в Remaining значение Remaining >> 7
1405     Записывает в nextByte значение nextByte << 1
1406     Если ( Remaining > 0)
1408       Обновляет nextByte операцией |= с 1
1409       Записывает в PackedBytes[PackedByteCount++] значение nextByte
1411     Иначе
1413       Записывает в PackedBytes[PackedByteCount++] значение nextByte
1414       Выходит из ближайшего цикла или switch — break;
1417   Вызывает Serialize(PackedBytes, PackedByteCount)
```

<a id="sym-1202395"></a>

## FArchive::SerializeIntPacked64

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1421 · function

```
void FArchive::SerializeIntPacked64(uint64 & Value)
```

AST · строки 1421–1471

```
1423 Объявляет — constexpr size_t MaxBytes = 10;
1425 Если (IsLoading())
1427   Объявляет — uint64 TempValue = 0;
1428   Объявляет — uint8 cnt = 0;
1429   Объявляет — uint8 more = 1;
1430   Цикл с условием — while (more)
1432     Если (!ensureMsgf(cnt < MaxBytes, TEXT("SerializeIntPacked64 tried to load more than %zu packed bytes for a 64-bit value"), MaxBytes))
1434       Вызывает SetError()
1435       Завершает вызов без значения
1438     Объявляет — uint8 NextByte;
1439     Вызывает Serialize(&NextByte, 1)
1441     Записывает в more значение NextByte & 1
1442     Записывает в NextByte значение NextByte >> 1
1443     Обновляет TempValue операцией += с (uint64)NextByte << (7 * cnt++)
1446   Записывает в Value значение TempValue
1448 Иначе
1450   Объявляет — uint8 PackedBytes[MaxBytes];
1451   Объявляет — int32 PackedByteCount = 0;
1452   Объявляет — uint64 Remaining = Value;
1453   Цикл с условием — while (true)
1455     Объявляет — uint8 nextByte = Remaining & 0x7f;
1456     Записывает в Remaining значение Remaining >> 7
1457     Записывает в nextByte значение nextByte << 1
1458     Если (Remaining > 0)
1460       Обновляет nextByte операцией |= с 1
1461       Записывает в PackedBytes[PackedByteCount++] значение nextByte
1463     Иначе
1465       Записывает в PackedBytes[PackedByteCount++] значение nextByte
1466       Выходит из ближайшего цикла или switch — break;
1469   Вызывает Serialize(PackedBytes, PackedByteCount)
```

<a id="sym-1202396"></a>

## FArchive::LogfImpl

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1473 · function

```
void FArchive::LogfImpl(const TCHAR * Fmt,...)
```

AST · строки 1473–1505

```
1476 Объявляет — int32 BufferSize = 1024;
1477 Объявляет — TCHAR* Buffer = NULL;
1478 Объявляет — int32 Result = -1;
1480 Цикл с условием — while(Result == -1)
1482   Вызывает FMemory::SystemFree(Buffer)
1483   Записывает в Buffer значение (TCHAR*) FMemory::SystemMalloc( BufferSize * sizeof(TCHAR) )
1484   Вызывает GET_TYPED_VARARGS_RESULT( TCHAR, Buffer, BufferSize, BufferSize-1, Fmt, Fmt, Result )
1485   Обновляет BufferSize операцией *= с 2
1486 Операция — ;
1487 Записывает в Buffer[Result] значение TEXT('\0')
1490 Цикл — for( int32 i=0; i<Result; i++ )
1492   Объявляет — ANSICHAR Char = CharCast<ANSICHAR>( Buffer[i] );
1493   Вызывает Serialize( &Char, 1 )
1497 Цикл — for( int32 i=0; LINE_TERMINATOR[i]; i++ )
1499   Объявляет — ANSICHAR Char = LINE_TERMINATOR[i];
1500   Вызывает Serialize( &Char, 1 )
1504 Вызывает FMemory::SystemFree( Buffer )
```

<a id="sym-1202397"></a>

## FArchiveState::ThisRequiresLocalizationGather

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1507 · function

```
void FArchiveState::ThisRequiresLocalizationGather()
```

AST с фрагментами · строки 1507–1512

```
1509 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ForEachState([](FArchiveState& State) { State.ArRequiresLocalizationGather = true; });
1511 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1202398"></a>

## FArchiveState::ThisRequiresLocalizationGather::__anonddbb9bba0802

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1510 · function

```
FArchiveState::ThisRequiresLocalizationGather::__anonddbb9bba0802(FArchiveState& State)
```

Лямбда AST · строки 1510–1510

```
1510 Захват лямбды — []
1510 Записывает в State.ArRequiresLocalizationGather значение true
```

<a id="sym-1202399"></a>

## FArchiveState::SetUEVer

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1514 · function

```
void FArchiveState::SetUEVer(FPackageFileVersion InVer)
```

Выполняет присваивание ArUEVer из InVer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1514–1517

```
1516 Записывает в ArUEVer значение InVer
```

<a id="sym-1202400"></a>

## FArchiveState::SetLicenseeUEVer

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1519 · function

```
void FArchiveState::SetLicenseeUEVer(int32 InVer)
```

Выполняет присваивание ArLicenseeUEVer из InVer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1519–1522

```
1521 Записывает в ArLicenseeUEVer значение InVer
```

<a id="sym-1202401"></a>

## FArchiveState::SetEngineVer

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1524 · function

```
void FArchiveState::SetEngineVer(const FEngineVersionBase & InVer)
```

Выполняет присваивание ArEngineVer из InVer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1524–1527

```
1526 Записывает в ArEngineVer значение InVer
```

<a id="sym-1202402"></a>

## FArchiveState::SetEngineNetVer

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1529 · function

```
void FArchiveState::SetEngineNetVer(const uint32 InEngineNetVer)
```

AST · строки 1529–1533

```
1531 Объявляет — static const FName EngineNetworkVersionName("EngineNetworkVersion");
1532 Вызывает SetCustomVersion(FEngineNetworkCustomVersion::Guid, InEngineNetVer, EngineNetworkVersionName)
```

<a id="sym-1202403"></a>

## FArchiveState::EngineNetVer

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1535 · function

```
uint32 FArchiveState::EngineNetVer() const
```

Возвращает результат CustomVer с аргументами FEngineNetworkCustomVersion::Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1535–1538

```
1537 Возвращает CustomVer(FEngineNetworkCustomVersion::Guid)
```

<a id="sym-1202404"></a>

## FArchiveState::SetGameNetVer

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1540 · function

```
void FArchiveState::SetGameNetVer(const uint32 InGameNetVer)
```

AST · строки 1540–1544

```
1542 Объявляет — static const FName GameNetworkVersionName("GameNetworkVersion");
1543 Вызывает SetCustomVersion(FGameNetworkCustomVersion::Guid, InGameNetVer, GameNetworkVersionName)
```

<a id="sym-1202405"></a>

## FArchiveState::GameNetVer

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1546 · function

```
uint32 FArchiveState::GameNetVer() const
```

Возвращает результат CustomVer с аргументами FGameNetworkCustomVersion::Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1546–1549

```
1548 Возвращает CustomVer(FGameNetworkCustomVersion::Guid)
```

<a id="sym-1202406"></a>

## FArchiveState::SetIsLoading

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1551 · function

```
void FArchiveState::SetIsLoading(bool bInIsLoading)
```

Выполняет присваивание ArIsLoading из bInIsLoading. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1551–1554

```
1553 Записывает в ArIsLoading значение bInIsLoading
```

<a id="sym-1202407"></a>

## FArchiveState::SetIsLoadingFromCookedPackage

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1556 · function

```
void FArchiveState::SetIsLoadingFromCookedPackage(bool bInIsLoadingFromCookedPackage)
```

Выполняет присваивание ArIsLoadingFromCookedPackage из bInIsLoadingFromCookedPackage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1556–1559

```
1558 Записывает в ArIsLoadingFromCookedPackage значение bInIsLoadingFromCookedPackage
```

<a id="sym-1202408"></a>

## FArchiveState::SetIsSaving

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1561 · function

```
void FArchiveState::SetIsSaving(bool bInIsSaving)
```

Выполняет присваивание ArIsSaving из bInIsSaving. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1561–1564

```
1563 Записывает в ArIsSaving значение bInIsSaving
```

<a id="sym-1202409"></a>

## FArchiveState::SetIsTransacting

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1566 · function

```
void FArchiveState::SetIsTransacting(bool bInIsTransacting)
```

Выполняет присваивание ArIsTransacting из bInIsTransacting. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1566–1569

```
1568 Записывает в ArIsTransacting значение bInIsTransacting
```

<a id="sym-1202410"></a>

## FArchiveState::SetIsTextFormat

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1571 · function

```
void FArchiveState::SetIsTextFormat(bool bInIsTextFormat)
```

Выполняет присваивание ArIsTextFormat из bInIsTextFormat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1571–1574

```
1573 Записывает в ArIsTextFormat значение bInIsTextFormat
```

<a id="sym-1202411"></a>

## FArchiveState::SetWantBinaryPropertySerialization

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1576 · function

```
void FArchiveState::SetWantBinaryPropertySerialization(bool bInWantBinaryPropertySerialization)
```

Выполняет присваивание ArWantBinaryPropertySerialization из bInWantBinaryPropertySerialization. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1576–1579

```
1578 Записывает в ArWantBinaryPropertySerialization значение bInWantBinaryPropertySerialization
```

<a id="sym-1202412"></a>

## FArchiveState::SetUseUnversionedPropertySerialization

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1581 · function

```
void FArchiveState::SetUseUnversionedPropertySerialization(bool bInUseUnversioned)
```

Выполняет присваивание ArUseUnversionedPropertySerialization из bInUseUnversioned. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1581–1584

```
1583 Записывает в ArUseUnversionedPropertySerialization значение bInUseUnversioned
```

<a id="sym-1202413"></a>

## FArchiveState::SetForceUnicode

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1586 · function

```
void FArchiveState::SetForceUnicode(bool bInForceUnicode)
```

Выполняет присваивание ArForceUnicode из bInForceUnicode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1586–1589

```
1588 Записывает в ArForceUnicode значение bInForceUnicode
```

<a id="sym-1202414"></a>

## FArchiveState::SetIsPersistent

Source/Runtime/Core/Private/Serialization/Archive.cpp, строка 1591 · function

```
void FArchiveState::SetIsPersistent(bool bInIsPersistent)
```

Выполняет присваивание ArIsPersistent из bInIsPersistent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1591–1594

```
1593 Записывает в ArIsPersistent значение bInIsPersistent
```

<a id="sym-1202415"></a>

## FArchiveFromStructuredArchiveImpl::FImpl::FImpl

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 10 · function

```
FArchiveFromStructuredArchiveImpl::FImpl::FImpl(FStructuredArchive::FSlot Slot)
```

AST · строки 10–13

```
11 Инициализирует — : RootSlot(Slot)
12 Пустое тело функции.
```

<a id="sym-1202416"></a>

## FArchiveFromStructuredArchiveImpl::FArchiveFromStructuredArchiveImpl

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 36 · function

```
FArchiveFromStructuredArchiveImpl::FArchiveFromStructuredArchiveImpl(FStructuredArchive::FSlot Slot)
```

AST · строки 36–44

```
37 Инициализирует — : FArchiveProxy(Slot.GetUnderlyingArchive()) , Pimpl(Slot)
42 Записывает в ArIsFilterEditorOnly значение InnerArchive.ArIsFilterEditorOnly
43 Вызывает SetIsTextFormat(false)
```

<a id="sym-1202417"></a>

## FArchiveFromStructuredArchiveImpl::~FArchiveFromStructuredArchiveImpl

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 46 · function

```
FArchiveFromStructuredArchiveImpl::~FArchiveFromStructuredArchiveImpl()
```

AST · строки 46–49

```
48 Вызывает checkf(!Pimpl->bPendingSerialize, TEXT("Archive adapters must be closed before destruction"))
```

<a id="sym-1202418"></a>

## FArchiveFromStructuredArchiveImpl::Flush

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 51 · function

```
void FArchiveFromStructuredArchiveImpl::Flush()
```

AST · строки 51–55

```
53 Вызывает Commit()
54 Вызывает FArchive::Flush()
```

<a id="sym-1202419"></a>

## FArchiveFromStructuredArchiveImpl::Close

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 57 · function

```
bool FArchiveFromStructuredArchiveImpl::Close()
```

AST · строки 57–61

```
59 Вызывает Commit()
60 Возвращает FArchive::Close()
```

<a id="sym-1202420"></a>

## FArchiveFromStructuredArchiveImpl::Tell

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 63 · function

```
int64 FArchiveFromStructuredArchiveImpl::Tell()
```

AST · строки 63–73

```
65 Если (InnerArchive.IsTextFormat())
67   Возвращает Pimpl->Pos
69 Иначе
71   Возвращает InnerArchive.Tell()
```

<a id="sym-1202421"></a>

## FArchiveFromStructuredArchiveImpl::TotalSize

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 75 · function

```
int64 FArchiveFromStructuredArchiveImpl::TotalSize()
```

AST · строки 75–79

```
77 Вызывает checkf(false, TEXT("FArchiveFromStructuredArchive does not support TotalSize()"))
78 Возвращает FArchive::TotalSize()
```

<a id="sym-1202422"></a>

## FArchiveFromStructuredArchiveImpl::Seek

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 81 · function

```
void FArchiveFromStructuredArchiveImpl::Seek(int64 InPos)
```

AST · строки 81–92

```
83 Если (InnerArchive.IsTextFormat())
85   Вызывает check(Pimpl->Pos >= 0 && Pimpl->Pos <= Pimpl->Buffer.Num())
86   Записывает в Pimpl->Pos значение (int32)InPos
88 Иначе
90   Вызывает InnerArchive.Seek(InPos)
```

<a id="sym-1202423"></a>

## FArchiveFromStructuredArchiveImpl::AtEnd

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 94 · function

```
bool FArchiveFromStructuredArchiveImpl::AtEnd()
```

AST · строки 94–104

```
96 Если (InnerArchive.IsTextFormat())
98   Возвращает Pimpl->Pos == Pimpl->Buffer.Num()
100 Иначе
102   Возвращает InnerArchive.AtEnd()
```

<a id="sym-1202424"></a>

## FArchiveFromStructuredArchiveImpl::operator <<

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 106 · function

```
FArchive & FArchiveFromStructuredArchiveImpl::operator <<(class FName & Value)
```

Границы Ctags · строки 106–134

```
108 Вызывает OpenArchive()
110 Если (InnerArchive.IsTextFormat())
112   Если (IsLoading())
114     Объявляет — int32 NameIdx = 0;
115     Вызывает Serialize(&NameIdx, sizeof(NameIdx))
116     Записывает в Value значение Pimpl->Names[NameIdx]
118   Иначе
120     Объявляет — int32* NameIdxPtr = Pimpl->NameToIndex.Find(Value);
121     Если (NameIdxPtr == nullptr)
123       Записывает в NameIdxPtr значение &Pimpl->NameToIndex.Add(Value)
124       Записывает в *NameIdxPtr значение Pimpl->Names.Add(Value)
126     Вызывает Serialize(NameIdxPtr, sizeof(*NameIdxPtr))
129 Иначе
131   Операция — InnerArchive << Value
133 Возвращает *this
```

<a id="sym-1202425"></a>

## FArchiveFromStructuredArchiveImpl::operator <<

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 136 · function

```
FArchive & FArchiveFromStructuredArchiveImpl::operator <<(class UObject * & Value)
```

Границы Ctags · строки 136–184

```
138 Вызывает OpenArchive()
140 Если (InnerArchive.IsTextFormat())
142   Если (IsLoading())
144     Объявляет — int32 ObjectIdx = 0;
145     Вызывает Serialize(&ObjectIdx, sizeof(ObjectIdx))
148     Если (Pimpl->ObjectsValid[ObjectIdx])
150       Записывает в Value значение Pimpl->Objects[ObjectIdx]
152     Иначе
154       Объявляет — FStructuredArchive::FStream Stream = Pimpl->Root->EnterStream(TEXT("Objects"));
157       Объявляет — FString Str;
158       Цикл — for (int32 Index = 0; Index < ObjectIdx; ++Index)
160         Операция — Stream.EnterElement() << Str
163       Операция — Stream.EnterElement() << Value
164       Записывает в Pimpl->Objects[ObjectIdx] значение Value
165       Записывает в Pimpl->ObjectsValid[ObjectIdx] значение true
168   Иначе
170     Объявляет — int32* ObjectIdxPtr = Pimpl->ObjectToIndex.Find(Value);
171     Если (ObjectIdxPtr == nullptr)
173       Записывает в ObjectIdxPtr значение &Pimpl->ObjectToIndex.Add(Value)
174       Записывает в *ObjectIdxPtr значение Pimpl->Objects.Add(Value)
176     Вызывает Serialize(ObjectIdxPtr, sizeof(*ObjectIdxPtr))
179 Иначе
181   Операция — InnerArchive << Value
183 Возвращает *this
```

<a id="sym-1202426"></a>

## FArchiveFromStructuredArchiveImpl::operator <<

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 187 · function

```
FArchive & FArchiveFromStructuredArchiveImpl::operator <<(Verse::VCell * & Value)
```

Границы Ctags · строки 187–202

```
189 Вызывает OpenArchive()
191 Если (InnerArchive.IsTextFormat())
195   Вызывает check(!IsLoading())
197 Иначе
199   Операция — InnerArchive << Value
201 Возвращает *this
```

<a id="sym-1202427"></a>

## FArchiveFromStructuredArchiveImpl::operator <<

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 205 · function

```
FArchive & FArchiveFromStructuredArchiveImpl::operator <<(class FText & Value)
```

Границы Ctags · строки 205–218

```
207 Вызывает OpenArchive()
209 Если (InnerArchive.IsTextFormat())
211   Вызывает FText::SerializeText(*this, Value)
213 Иначе
215   Операция — InnerArchive << Value
217 Возвращает *this
```

<a id="sym-1202428"></a>

## FArchiveFromStructuredArchiveImpl::Serialize

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 220 · function

```
void FArchiveFromStructuredArchiveImpl::Serialize(void * V,int64 Length)
```

AST · строки 220–249

```
222 Вызывает OpenArchive()
224 Если (InnerArchive.IsTextFormat())
226   Если (IsLoading())
228     Если (Pimpl->Pos + Length > Pimpl->Buffer.Num())
230       Вызывает checkf(false, TEXT("Attempt to read past end of archive"))
232     Вызывает FMemory::Memcpy(V, Pimpl->Buffer.GetData() + Pimpl->Pos, Length)
233     Обновляет Pimpl->Pos операцией += с (int32)Length
235   Иначе
237     Если (Pimpl->Pos + Length > Pimpl->Buffer.Num())
239       Вызывает Pimpl->Buffer.AddUninitialized((int32)(Pimpl->Pos + Length - Pimpl->Buffer.Num()))
241     Вызывает FMemory::Memcpy(Pimpl->Buffer.GetData() + Pimpl->Pos, V, Length)
242     Обновляет Pimpl->Pos операцией += с (int32)Length
245 Иначе
247   Вызывает InnerArchive.Serialize(V, Length)
```

<a id="sym-1202429"></a>

## FArchiveFromStructuredArchiveImpl::Commit

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 251 · function

```
void FArchiveFromStructuredArchiveImpl::Commit()
```

AST · строки 251–257

```
253 Если (Pimpl->bWasOpened && InnerArchive.IsTextFormat())
255   Вызывает Finalize(Pimpl->Root.GetValue())
```

<a id="sym-1202430"></a>

## FArchiveFromStructuredArchiveImpl::Finalize

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 259 · function

```
bool FArchiveFromStructuredArchiveImpl::Finalize(FStructuredArchive::FRecord Record)
```

AST · строки 259–303

```
261 Вызывает check(Pimpl->bWasOpened)
262 Объявляет — bool bShouldSerialize = Pimpl->bPendingSerialize;
263 Записывает в Pimpl->bPendingSerialize значение false
265 Если (bShouldSerialize)
267   Объявляет — FStructuredArchive::FSlot DataSlot = Record.EnterField(TEXT("Data"));
268   Вызывает DataSlot.Serialize(Pimpl->Buffer)
270   Объявляет — TOptional<FStructuredArchive::FSlot> ObjectsSlot = Record.TryEnterField(TEXT("Objects"), Pimpl->Objects.Num() > 0);
271   Если (ObjectsSlot.IsSet())
273     Если (IsLoading())
283       Операция — ObjectsSlot.GetValue() << Pimpl->ObjectNames
286       Вызывает Pimpl->Objects.AddUninitialized(Pimpl->ObjectNames.Num())
287       Вызывает Pimpl->ObjectsValid.Init(false, Pimpl->ObjectNames.Num())
289     Иначе
291       Операция — ObjectsSlot.GetValue() << Pimpl->Objects
295   Объявляет — TOptional<FStructuredArchive::FSlot> NamesSlot = Record.TryEnterField(TEXT("Names"), Pimpl->Names.Num() > 0);
296   Если (NamesSlot.IsSet())
298     Операция — NamesSlot.GetValue() << Pimpl->Names
302 Возвращает bShouldSerialize
```

<a id="sym-1202431"></a>

## FArchiveFromStructuredArchiveImpl::OpenArchive

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 305 · function

```
void FArchiveFromStructuredArchiveImpl::OpenArchive()
```

AST · строки 305–326

```
307 Если (!Pimpl->bWasOpened)
309   Записывает в Pimpl->bWasOpened значение true
311   Если (InnerArchive.IsTextFormat())
313     Записывает в Pimpl->bPendingSerialize значение true
314     Записывает в Pimpl->Root значение Pimpl->RootSlot.EnterRecord()
316     Если (IsLoading())
318       Вызывает Finalize(Pimpl->Root.GetValue())
321   Иначе
323     Вызывает Pimpl->RootSlot.EnterStream()
```

<a id="sym-1202432"></a>

## FArchiveFromStructuredArchiveImpl::GetCacheableArchive

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 328 · function

```
FArchive * FArchiveFromStructuredArchiveImpl::GetCacheableArchive()
```

AST · строки 328–338

```
330 Если (IsTextFormat())
332   Возвращает nullptr
334 Иначе
336   Возвращает InnerArchive.GetCacheableArchive()
```

<a id="sym-1202433"></a>

## FArchiveFromStructuredArchiveImpl::ContainsData

Source/Runtime/Core/Private/Serialization/ArchiveFromStructuredArchive.cpp, строка 340 · function

```
bool FArchiveFromStructuredArchiveImpl::ContainsData() const
```

AST · строки 340–343

```
342 Возвращает Pimpl->Buffer.Num() > 0
```

<a id="sym-1202434"></a>

## FArchiveLoadCompressedProxy::FArchiveLoadCompressedProxy

Source/Runtime/Core/Private/Serialization/ArchiveLoadCompressedProxy.cpp, строка 17 · function

```
PRAGMA_DISABLE_UNSAFE_TYPECAST_WARNINGS FArchiveLoadCompressedProxy::FArchiveLoadCompressedProxy(const TArray<uint8> & InCompressedData,FName InCompressionFormat,ECompressionFlags InCompressionFlags)
```

AST · строки 17–33

```
18 Инициализирует — : CompressedData(InCompressedData) , CompressionFormat(InCompressionFormat) , CompressionFlags(InCompressionFlags)
22 Вызывает this->SetIsLoading(true)
23 Вызывает this->SetIsPersistent(true)
24 Вызывает this->SetWantBinaryPropertySerialization(true)
25 Записывает в bShouldSerializeFromArray значение false
26 Записывает в RawBytesSerialized значение 0
27 Записывает в CurrentIndex значение 0
30 Записывает в TmpDataStart значение (uint8*) FMemory::Malloc(LOADING_COMPRESSION_CHUNK_SIZE)
31 Записывает в TmpDataEnd значение TmpDataStart + LOADING_COMPRESSION_CHUNK_SIZE
32 Записывает в TmpData значение TmpDataEnd
```

<a id="sym-1202435"></a>

## FArchiveLoadCompressedProxy::~FArchiveLoadCompressedProxy

Source/Runtime/Core/Private/Serialization/ArchiveLoadCompressedProxy.cpp, строка 35 · function

```
FArchiveLoadCompressedProxy::~FArchiveLoadCompressedProxy()
```

AST · строки 35–42

```
38 Вызывает FMemory::Free( TmpDataStart )
39 Записывает в TmpDataStart значение NULL
40 Записывает в TmpDataEnd значение NULL
41 Записывает в TmpData значение NULL
```

<a id="sym-1202436"></a>

## FArchiveLoadCompressedProxy::DecompressMoreData

Source/Runtime/Core/Private/Serialization/ArchiveLoadCompressedProxy.cpp, строка 47 · function

```
void FArchiveLoadCompressedProxy::DecompressMoreData()
```

AST · строки 47–68

```
49 Если ( IsError() )
52   Записывает в TmpData значение TmpDataStart
53   Записывает в TmpDataEnd значение TmpDataStart
54   Завершает вызов без значения
58 Записывает в bShouldSerializeFromArray значение true
59 Объявляет — int64 DecompressedLength = 0;
60 Вызывает SerializeCompressedNew( TmpDataStart, LOADING_COMPRESSION_CHUNK_SIZE, CompressionFormat,CompressionFormat, CompressionFlags, false, &DecompressedLength)
63 Вызывает check( DecompressedLength <= LOADING_COMPRESSION_CHUNK_SIZE )
64 Записывает в bShouldSerializeFromArray значение false
66 Записывает в TmpData значение TmpDataStart
67 Записывает в TmpDataEnd значение TmpDataStart + DecompressedLength
```

<a id="sym-1202437"></a>

## FArchiveLoadCompressedProxy::Serialize

Source/Runtime/Core/Private/Serialization/ArchiveLoadCompressedProxy.cpp, строка 77 · function

```
void FArchiveLoadCompressedProxy::Serialize(void * InData,int64 Count)
```

AST · строки 77–124

```
79 Объявляет — uint8* DstData = (uint8*) InData;
81 Если ( bShouldSerializeFromArray )
84   Вызывает check(CurrentIndex+Count<=CompressedData.Num())
85   Вызывает FMemory::Memcpy( DstData, &CompressedData[CurrentIndex], Count )
86   Обновляет CurrentIndex операцией += с Count
89 Иначе
91   Цикл с условием — while( Count )
93     Объявляет — int32 BytesToCopy = FMath::Min<int32>( Count, (int32)(TmpDataEnd - TmpData) );
95     Если ( BytesToCopy )
99       Если ( DstData )
101         Вызывает FMemory::Memcpy( DstData, TmpData, BytesToCopy )
102         Обновляет DstData операцией += с BytesToCopy
104       Обновляет Count операцией -= с BytesToCopy
105       Обновляет TmpData операцией += с BytesToCopy
106       Обновляет RawBytesSerialized операцией += с BytesToCopy
109     Иначе
112       Вызывает DecompressMoreData()
114       Если ( TmpDataEnd == TmpData )
118         Вызывает SetError()
119         Завершает вызов без значения
```

<a id="sym-1202438"></a>

## FArchiveLoadCompressedProxy::Seek

Source/Runtime/Core/Private/Serialization/ArchiveLoadCompressedProxy.cpp, строка 130 · function

```
void FArchiveLoadCompressedProxy::Seek(int64 InPos)
```

AST · строки 130–138

```
132 Объявляет — int64 CurrentPos = Tell();
133 Объявляет — int64 Difference = InPos - CurrentPos;
135 Вызывает check(Difference>=0)
137 Вызывает Serialize( NULL, Difference )
```

<a id="sym-1202439"></a>

## FArchiveLoadCompressedProxy::Tell

Source/Runtime/Core/Private/Serialization/ArchiveLoadCompressedProxy.cpp, строка 143 · function

```
int64 FArchiveLoadCompressedProxy::Tell()
```

AST · строки 143–146

```
145 Возвращает RawBytesSerialized
```

<a id="sym-1202440"></a>

## FArchiveProxy::FArchiveProxy

Source/Runtime/Core/Private/Serialization/ArchiveProxy.cpp, строка 9 · function

```
FArchiveProxy::FArchiveProxy(FArchive & InInnerArchive)
```

AST · строки 9–14

```
10 Инициализирует — : FArchive (InInnerArchive) , InnerArchive(InInnerArchive)
13 Вызывает LinkProxy(InnerArchive.GetArchiveState(), GetArchiveState())
```

<a id="sym-1202441"></a>

## FArchiveProxy::~FArchiveProxy

Source/Runtime/Core/Private/Serialization/ArchiveProxy.cpp, строка 16 · function

```
FArchiveProxy::~FArchiveProxy()
```

AST · строки 16–19

```
18 Вызывает UnlinkProxy(InnerArchive.GetArchiveState(), GetArchiveState())
```

<a id="sym-1202442"></a>

## FArchiveSaveCompressedProxy::FArchiveSaveCompressedProxy

Source/Runtime/Core/Private/Serialization/ArchiveSaveCompressedProxy.cpp, строка 18 · function

```
PRAGMA_DISABLE_UNSAFE_TYPECAST_WARNINGS FArchiveSaveCompressedProxy::FArchiveSaveCompressedProxy(TArray<uint8> & InCompressedData,FName InCompressionFormat,ECompressionFlags InCompressionFlags)
```

AST · строки 18–34

```
19 Инициализирует — : CompressedData(InCompressedData) , CompressionFormat(InCompressionFormat) , CompressionFlags(InCompressionFlags)
23 Вызывает this->SetIsSaving(true)
24 Вызывает this->SetIsPersistent(true)
25 Вызывает this->SetWantBinaryPropertySerialization(true)
26 Записывает в bShouldSerializeToArray значение false
27 Записывает в RawBytesSerialized значение 0
28 Записывает в CurrentIndex значение 0
31 Записывает в TmpDataStart значение (uint8*) FMemory::Malloc(LOADING_COMPRESSION_CHUNK_SIZE)
32 Записывает в TmpDataEnd значение TmpDataStart + LOADING_COMPRESSION_CHUNK_SIZE
33 Записывает в TmpData значение TmpDataStart
```

<a id="sym-1202443"></a>

## FArchiveSaveCompressedProxy::~FArchiveSaveCompressedProxy

Source/Runtime/Core/Private/Serialization/ArchiveSaveCompressedProxy.cpp, строка 37 · function

```
FArchiveSaveCompressedProxy::~FArchiveSaveCompressedProxy()
```

AST · строки 37–46

```
40 Вызывает Flush()
42 Вызывает FMemory::Free( TmpDataStart )
43 Записывает в TmpDataStart значение NULL
44 Записывает в TmpDataEnd значение NULL
45 Записывает в TmpData значение NULL
```

<a id="sym-1202444"></a>

## FArchiveSaveCompressedProxy::Flush

Source/Runtime/Core/Private/Serialization/ArchiveSaveCompressedProxy.cpp, строка 51 · function

```
void FArchiveSaveCompressedProxy::Flush()
```

AST · строки 51–62

```
53 Если ( TmpData - TmpDataStart > 0 )
56   Записывает в bShouldSerializeToArray значение true
57   Вызывает SerializeCompressed( TmpDataStart, TmpData - TmpDataStart, CompressionFormat, CompressionFlags)
58   Записывает в bShouldSerializeToArray значение false
60   Записывает в TmpData значение TmpDataStart
```

<a id="sym-1202445"></a>

## FArchiveSaveCompressedProxy::Serialize

Source/Runtime/Core/Private/Serialization/ArchiveSaveCompressedProxy.cpp, строка 71 · function

```
void FArchiveSaveCompressedProxy::Serialize(void * InData,int64 Count)
```

AST · строки 71–111

```
73 Объявляет — uint8* SrcData = (uint8*) InData;
75 Если ( bShouldSerializeToArray )
78   Объявляет — int32 BytesToAdd = CurrentIndex + Count - CompressedData.Num();
79   Если ( BytesToAdd > 0 )
81     Вызывает CompressedData.AddUninitialized(BytesToAdd)
84   Вызывает FMemory::Memcpy( &CompressedData[CurrentIndex], SrcData, Count )
85   Обновляет CurrentIndex операцией += с Count
88 Иначе
90   Цикл с условием — while( Count )
92     Объявляет — int32 BytesToCopy = FMath::Min<int32>( Count, (int32)(TmpDataEnd - TmpData) );
94     Если ( BytesToCopy )
96       Вызывает FMemory::Memcpy( TmpData, SrcData, BytesToCopy )
97       Обновляет Count операцией -= с BytesToCopy
98       Обновляет TmpData операцией += с BytesToCopy
99       Обновляет SrcData операцией += с BytesToCopy
100       Обновляет RawBytesSerialized операцией += с BytesToCopy
103     Иначе
107       Вызывает Flush()
```

<a id="sym-1202446"></a>

## FArchiveSaveCompressedProxy::Seek

Source/Runtime/Core/Private/Serialization/ArchiveSaveCompressedProxy.cpp, строка 118 · function

```
void FArchiveSaveCompressedProxy::Seek(int64 InPos)
```

AST · строки 118–129

```
121 Если ( bShouldSerializeToArray )
123   Записывает в CurrentIndex значение InPos
125 Иначе
127   Вызывает UE_LOGF(LogSerialization, Fatal,"Seeking not supported with FArchiveSaveCompressedProxy")
```

<a id="sym-1202447"></a>

## FArchiveSaveCompressedProxy::Tell

Source/Runtime/Core/Private/Serialization/ArchiveSaveCompressedProxy.cpp, строка 134 · function

```
int64 FArchiveSaveCompressedProxy::Tell()
```

AST · строки 134–146

```
137 Если ( bShouldSerializeToArray )
139   Возвращает CurrentIndex
142 Иначе
144   Возвращает RawBytesSerialized
```

<a id="sym-1202448"></a>

## FBitArchive::FBitArchive

Source/Runtime/Core/Private/Serialization/BitArchive.cpp, строка 11 · function

```
FBitArchive::FBitArchive()
```

AST · строки 11–14

```
13 Записывает в ArMaxSerializeSize значение CVarMaxNetStringSize.GetValueOnAnyThread()
```

<a id="sym-1202449"></a>

## appBitsCpy

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 39 · function

```
void appBitsCpy(uint8 * Dest,int32 DestBit,uint8 * Src,int32 SrcBit,int32 BitCount)
```

AST · строки 39–134

```
41 Если ( BitCount==0 )
41   Завершает вызов без значения
45 Если ( BitCount <= 8 )
47   Объявляет — uint32 DestIndex = DestBit/8;
48   Объявляет — uint32 SrcIndex = SrcBit /8;
49   Объявляет — uint32 LastDest =( DestBit+BitCount-1 )/8;
50   Объявляет — uint32 LastSrc =( SrcBit +BitCount-1 )/8;
51   Объявляет — uint32 ShiftSrc = SrcBit & 7;
52   Объявляет — uint32 ShiftDest = DestBit & 7;
53   Объявляет — uint32 FirstMask = 0xFF << ShiftDest;
54   Объявляет — uint32 LastMask = 0xFE << ((DestBit + BitCount-1) & 7) ;
55   Объявляет — uint32 Accu;
57   Если ( SrcIndex == LastSrc )
58     Записывает в Accu значение (Src[SrcIndex] >> ShiftSrc)
59   Иначе
60     Записывает в Accu значение ( (Src[SrcIndex] >> ShiftSrc) | (Src[LastSrc ] << (8-ShiftSrc)) )
62   Если ( DestIndex == LastDest )
64     Объявляет — uint32 MultiMask = FirstMask & ~LastMask;
65     Записывает в Dest[DestIndex] значение ( ( Dest[DestIndex] & ~MultiMask ) | ((Accu << ShiftDest) & MultiMask) )
67   Иначе
69     Записывает в Dest[DestIndex] значение (uint8)( ( Dest[DestIndex] & ~FirstMask ) | (( Accu << ShiftDest) & FirstMask) )
70     Записывает в Dest[LastDest ] значение (uint8)( ( Dest[LastDest ] & LastMask ) | (( Accu >> (8-ShiftDest)) & ~LastMask) )
73   Завершает вызов без значения
77 Объявляет — uint32 DestIndex = DestBit/8;
78 Объявляет — uint32 FirstSrcMask = 0xFF << ( DestBit & 7);
79 Объявляет — uint32 LastDest = ( DestBit+BitCount )/8;
80 Объявляет — uint32 LastSrcMask = 0xFF << ((DestBit + BitCount) & 7);
81 Объявляет — uint32 SrcIndex = SrcBit/8;
82 Объявляет — uint32 LastSrc = ( SrcBit+BitCount )/8;
83 Объявляет — int32 ShiftCount = (DestBit & 7) - (SrcBit & 7);
84 Объявляет — int32 DestLoop = LastDest-DestIndex;
85 Объявляет — int32 SrcLoop = LastSrc -SrcIndex;
86 Объявляет — uint32 FullLoop;
87 Объявляет — uint32 BitAccu;
90 Если ( ShiftCount>=0 )
92   Записывает в FullLoop значение FMath::Max(DestLoop, SrcLoop)
93   Записывает в BitAccu значение Src[SrcIndex] << ShiftCount
94   Обновляет ShiftCount операцией += с 8
96 Иначе
98   Обновляет ShiftCount операцией += с 8
99   Записывает в FullLoop значение FMath::Max(DestLoop, SrcLoop-1)
100   Записывает в BitAccu значение Src[SrcIndex] << ShiftCount
101   Операция — SrcIndex++
102   Обновляет ShiftCount операцией += с 8
103   Записывает в BitAccu значение ( ( (uint32)Src[SrcIndex] << ShiftCount ) + (BitAccu)) >> 8
107 Записывает в Dest[DestIndex] значение (uint8) (( BitAccu & FirstSrcMask) | ( Dest[DestIndex] & ~FirstSrcMask ) )
108 Операция — SrcIndex++
109 Операция — DestIndex++
112 Цикл — for(; FullLoop>1; FullLoop--)
114   Записывает в BitAccu значение (( (uint32)Src[SrcIndex] << ShiftCount ) + (BitAccu)) >> 8
115   Операция — SrcIndex++
116   Записывает в Dest[DestIndex] значение (uint8) BitAccu
117   Операция — DestIndex++
121 Если ( LastSrcMask != 0xFF)
123   Если ((uint32)(SrcBit+BitCount-1)/8 == SrcIndex )
125     Записывает в BitAccu значение ( ( (uint32)Src[SrcIndex] << ShiftCount ) + (BitAccu)) >> 8
127   Иначе
129     Записывает в BitAccu значение BitAccu >> 8
132   Записывает в Dest[DestIndex] значение (uint8)( ( Dest[DestIndex] & LastSrcMask ) | (BitAccu & ~LastSrcMask) )
```

<a id="sym-1202450"></a>

## FBitReader::FBitReader

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 143 · function

```
FBitReader::FBitReader(const uint8 * Src,int64 CountBits)
```

AST · строки 143–164

```
144 Инициализирует — : Num(CountBits) , Pos(0)
147 Вызывает Buffer.AddUninitialized((CountBits + 7) >> 3)
149 Вызывает this->SetIsLoading(true)
150 Вызывает this->SetIsPersistent(true)
153 Записывает в ArIsNetArchive значение true
155 Если (Src != nullptr)
157   Вызывает FMemory::Memcpy(Buffer.GetData(), Src, (CountBits + 7) >> 3)
159   Если (Num & 7)
161     Обновляет Buffer[Num >> 3] операцией &= с GMask[Num & 7]
```

<a id="sym-1202451"></a>

## FBitReader::~FBitReader

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 166 · prototype

```
FBitReader::~FBitReader()
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1202452"></a>

## FBitReader::FBitReader

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 167 · prototype

```
FBitReader::FBitReader(const FBitReader &)
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1202453"></a>

## FBitReader::operator =

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 168 · prototype

```
FBitReader & FBitReader::operator =(const FBitReader &)
```

Явное объявление · строки 168–168

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1202454"></a>

## FBitReader::FBitReader

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 169 · prototype

```
FBitReader::FBitReader(FBitReader &&)
```

Явное объявление · строки 169–169

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1202455"></a>

## FBitReader::operator =

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 170 · prototype

```
FBitReader & FBitReader::operator =(FBitReader &&)
```

Явное объявление · строки 170–170

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1202456"></a>

## FBitReader::SetData

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 172 · function

```
void FBitReader::SetData(uint8 * Src,int64 CountBits)
```

AST · строки 172–190

```
174 Записывает в Num значение CountBits
175 Записывает в Pos значение 0
176 Вызывает ClearError()
178 Вызывает Buffer.Empty()
179 Вызывает Buffer.AddUninitialized( (Num+7)>>3 )
181 Если (Src != nullptr)
183   Вызывает FMemory::Memcpy(Buffer.GetData(), Src, (Num + 7) >> 3)
185   Если (Num & 7)
187     Обновляет Buffer[Num >> 3] операцией &= с GMask[Num & 7]
```

<a id="sym-1202457"></a>

## FBitReader::SetData

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 192 · function

```
void FBitReader::SetData(TArray<uint8> && Src,int64 CountBits)
```

AST · строки 192–204

```
194 Записывает в Num значение CountBits
195 Записывает в Pos значение 0
196 Вызывает ClearError()
198 Записывает в Buffer значение MoveTemp(Src)
200 Если (Num & 7)
202   Обновляет Buffer[Num >> 3] операцией &= с GMask[Num & 7]
```

<a id="sym-1202458"></a>

## FBitReader::SetData

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 206 · function

```
void FBitReader::SetData(FBitReader & Src,int64 CountBits)
```

AST · строки 206–218

```
208 Записывает в Num значение CountBits
209 Записывает в Pos значение 0
210 Вызывает ClearError()
213 Вызывает SetNetVersionsFromArchive(Src)
215 Вызывает Buffer.Empty()
216 Вызывает Buffer.AddUninitialized( (CountBits+7)>>3 )
217 Вызывает Src.SerializeBits(Buffer.GetData(), CountBits)
```

<a id="sym-1202459"></a>

## FBitReader::ResetData

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 220 · function

```
void FBitReader::ResetData(FBitReader & Src,int64 CountBits,int64 CountBitsWithSlack)
```

AST · строки 220–232

```
222 Записывает в Num значение CountBits
223 Записывает в Pos значение 0
224 Вызывает ClearError()
227 Вызывает this->SetNetVersionsFromArchive(Src)
229 Вызывает Buffer.Reset((CountBitsWithSlack + 7) >> 3)
230 Вызывает Buffer.AddUninitialized((CountBits + 7) >> 3)
231 Вызывает Src.SerializeBits(Buffer.GetData(), CountBits)
```

<a id="sym-1202460"></a>

## FBitReader::AppendDataFromChecked

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 237 · function

```
void FBitReader::AppendDataFromChecked(FBitReader & Src)
```

AST · строки 237–242

```
239 Вызывает check(Num % 8 == 0)
240 Вызывает Src.AppendTo(Buffer)
241 Обновляет Num операцией += с Src.GetNumBits()
```

<a id="sym-1202461"></a>

## FBitReader::AppendDataFromChecked

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 243 · function

```
void FBitReader::AppendDataFromChecked(uint8 * Src,uint32 NumBits)
```

AST · строки 243–258

```
245 Вызывает check(Num % 8 == 0)
247 Объявляет — uint32 NumBytes = (NumBits+7) >> 3;
249 Вызывает Buffer.AddUninitialized(NumBytes)
250 Вызывает FMemory::Memcpy( &Buffer[Num >> 3], Src, NumBytes )
252 Обновляет Num операцией += с NumBits
254 Если (Num & 7)
256   Обновляет Buffer[Num >> 3] операцией &= с GMask[Num & 7]
```

<a id="sym-1202462"></a>

## FBitReader::AppendTo

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 260 · function

```
void FBitReader::AppendTo(TArray<uint8> & DestBuffer)
```

Передаёт управление DestBuffer.Append с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает DestBuffer.Append(Buffer)
```

<a id="sym-1202463"></a>

## FBitReader::CountMemory

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 265 · function

```
void FBitReader::CountMemory(FArchive & Ar) const
```

AST · строки 265–269

```
267 Вызывает Buffer.CountBytes(Ar)
268 Вызывает Ar.CountBytes(sizeof(*this), sizeof(*this))
```

<a id="sym-1202464"></a>

## FBitReader::SetOverflowed

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 271 · function

```
void FBitReader::SetOverflowed(int64 LengthBits)
```

AST с фрагментами · строки 271–292

```
273 Объявляет — using namespace UE::Net;
275 Если (GLogFatalOnOverflow)
277   Вызывает UE_LOG(LogNetSerialization, Fatal, TEXT("FBitReader::SetOverflowed() called! (ReadLen: %" INT64_X_FMT ", Remaining: %" INT64_X_FMT ", Max: %" INT64_X_FMT ")"), LengthBits, (Num - Pos), Num)
280 Иначе
280   Если (GEnsureOnOverflow)
282     Вызывает ensureMsgf(false, TEXT("FBitReader::SetOverflowed() called! (ReadLen: %" INT64_X_FMT ", Remaining: %" INT64_X_FMT ", Max: %" INT64_X_FMT ")"), LengthBits, (Num - Pos), Num)
285   Иначе
287     Вызывает UE_LOG(LogNetSerialization, Error, TEXT("FBitReader::SetOverflowed() called! (ReadLen: %" INT64_X_FMT ", Remaining: %" INT64_X_FMT ", Max: %" INT64_X_FMT ")"), LengthBits, (Num - Pos), Num)
291 Вызывает SetError()
```

<a id="sym-1202465"></a>

## FBitReader::SerializeBitsWithOffset

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 294 · function

```
void FBitReader::SerializeBitsWithOffset(void * Dest,int32 DestBit,int64 LengthBits)
```

AST · строки 294–310

```
296 Если ( IsError() || Pos+LengthBits > Num)
298   Если (!IsError())
300     Вызывает SetOverflowed(LengthBits)
302   Завершает вызов без значения
305 Если (LengthBits != 0)
307   Вызывает appBitsCpy((uint8*)Dest, DestBit, Buffer.GetData(), (int32)Pos, (int32)LengthBits)
308   Обновляет Pos операцией += с LengthBits
```

<a id="sym-1202466"></a>

## FBitReader::SerializeIntPacked

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 313 · function

```
void FBitReader::SerializeIntPacked(uint32 & OutValue)
```

AST · строки 313–352

```
315 Если (IsError())
317   Записывает в OutValue значение 0
318   Завершает вызов без значения
321 Объявляет — const uint8* Src = Buffer.GetData() + (Pos >> 3U);
322 Объявляет — const uint32 BitCountUsedInByte = Pos & 7;
323 Объявляет — const uint32 BitCountLeftInByte = 8 - (Pos & 7);
324 Объявляет — const uint8 SrcMaskByte0 = uint8((1U << BitCountLeftInByte) - 1U);
325 Объявляет — const uint8 SrcMaskByte1 = uint8((1U << BitCountUsedInByte) - 1U);
326 Объявляет — const uint32 NextSrcIndex = (BitCountUsedInByte != 0);
328 Объявляет — uint32 Value = 0;
329 Цикл — for (unsigned It = 0, ShiftCount = 0; It < 5; ++It, ShiftCount += 7)
331   Если (Pos + 8 > Num)
333     Вызывает SetOverflowed(8)
334     Выходит из ближайшего цикла или switch — break;
337   Обновляет Pos операцией += с 8
339   Объявляет — const uint8 Byte = ((Src[0] >> BitCountUsedInByte) & SrcMaskByte0) | ((Src[NextSrcIndex] & SrcMaskByte1) << (BitCountLeftInByte & 7));
340   Объявляет — const uint8 NextByteIndicator = Byte & 1;
341   Объявляет — const uint32 ByteAsWord = Byte >> 1U;
342   Записывает в Value значение (ByteAsWord << ShiftCount) | Value
343   Операция — ++Src
345   Если (!NextByteIndicator)
347     Выходит из ближайшего цикла или switch — break;
351 Записывает в OutValue значение Value
```

<a id="sym-1202467"></a>

## FBitReader::SetNetVersionsFromArchive

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 354 · function

```
void FBitReader::SetNetVersionsFromArchive(FArchive & Source)
```

AST · строки 354–361

```
356 Вызывает SetEngineNetVer(Source.EngineNetVer())
357 Вызывает SetGameNetVer(Source.GameNetVer())
358 Вызывает SetUEVer(Source.UEVer())
359 Вызывает SetLicenseeUEVer(Source.LicenseeUEVer())
360 Вызывает SetEngineVer(Source.EngineVer())
```

<a id="sym-1202468"></a>

## FBitReaderMark::Copy

Source/Runtime/Core/Private/Serialization/BitReader.cpp, строка 367 · function

```
void FBitReaderMark::Copy(FBitReader & Reader,TArray<uint8> & Buffer)
```

AST · строки 367–378

```
369 Вызывает checkSlow(Pos<=Reader.Pos)
371 Объявляет — int32 Bytes = (Reader.Pos - Pos + 7) >> 3;
372 Если ( Bytes > 0 )
374   Вызывает Buffer.SetNumUninitialized(Bytes)
375   Записывает в Buffer[Bytes-1] значение 0
376   Вызывает appBitsCpy(Buffer.GetData(), 0, Reader.Buffer.GetData(), Pos, Reader.Pos - Pos)
```

<a id="sym-1202469"></a>

## appBitsCpy

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 21 · prototype

```
void appBitsCpy(uint8 * Dest,int32 DestBit,uint8 * Src,int32 SrcBit,int32 BitCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1202470"></a>

## FBitWriter::FBitWriter

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 30 · function

```
FBitWriter::FBitWriter(int64 InMaxBits,bool InAllowResize)
```

AST · строки 30–44

```
31 Инициализирует — : Num(0) , Max(InMaxBits) , bAllowOverflow(false)
35 Вызывает Buffer.AddUninitialized( (InMaxBits+7)>>3 )
37 Записывает в bAllowResize значение InAllowResize
38 Вызывает FMemory::Memzero(Buffer.GetData(), Buffer.Num())
39 Вызывает this->SetIsSaving(true)
40 Вызывает this->SetIsPersistent(true)
43 Записывает в ArIsNetArchive значение true
```

<a id="sym-1202471"></a>

## FBitWriter::FBitWriter

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 49 · function

```
FBitWriter::FBitWriter(void)
```

AST · строки 49–60

```
50 Инициализирует — : Num(0) , Max(0) , bAllowResize(false) , bAllowOverflow(false)
55 Вызывает this->SetIsSaving(true)
56 Вызывает this->SetIsPersistent(true)
59 Записывает в ArIsNetArchive значение true
```

<a id="sym-1202472"></a>

## FBitWriter::FBitWriter

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 62 · prototype

```
FBitWriter::FBitWriter(const FBitWriter &)
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1202473"></a>

## FBitWriter::operator =

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 63 · prototype

```
FBitWriter & FBitWriter::operator =(const FBitWriter &)
```

Явное объявление · строки 63–63

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1202474"></a>

## FBitWriter::FBitWriter

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 64 · prototype

```
FBitWriter::FBitWriter(FBitWriter &&)
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1202475"></a>

## FBitWriter::operator =

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 65 · prototype

```
FBitWriter & FBitWriter::operator =(FBitWriter &&)
```

Явное объявление · строки 65–65

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1202476"></a>

## FBitWriter::~FBitWriter

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 66 · prototype

```
FBitWriter::~FBitWriter()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1202477"></a>

## FBitWriter::Reset

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 71 · function

```
void FBitWriter::Reset(void)
```

AST · строки 71–82

```
73 Вызывает FArchive::Reset()
74 Записывает в Num значение 0
75 Вызывает FMemory::Memzero(Buffer.GetData(), Buffer.Num())
76 Вызывает this->SetIsSaving(true)
77 Вызывает this->SetIsPersistent(true)
80 Записывает в ArIsNetArchive значение true
81 Записывает в ArMaxSerializeSize значение CVarMaxNetStringSize.GetValueOnAnyThread()
```

<a id="sym-1202478"></a>

## FBitWriter::SerializeBits

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 84 · function

```
void FBitWriter::SerializeBits(void * Src,int64 LengthBits)
```

AST · строки 84–113

```
86 Если ( AllowAppend(LengthBits) )
91   Если ( LengthBits == 1 )
93     Если ( ((uint8*)Src)[0] & 0x01 )
94       Обновляет Buffer[Num>>3] операцией |= с GShift[Num&7]
95     Операция — Num++
97   Иначе
97     Если (Num == 0)
100       Вызывает FMemory::Memcpy(Buffer.GetData(), Src, (LengthBits + 7) / 8)
101       Записывает в Num значение LengthBits
103     Иначе
105       Вызывает appBitsCpy(Buffer.GetData(), Num, (uint8*)Src, 0, LengthBits)
106       Обновляет Num операцией += с LengthBits
109 Иначе
111   Вызывает SetOverflowed(LengthBits)
```

<a id="sym-1202479"></a>

## FBitWriter::SerializeBitsWithOffset

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 114 · function

```
void FBitWriter::SerializeBitsWithOffset(void * Src,int32 SourceBit,int64 LengthBits)
```

AST · строки 114–125

```
116 Если ( AllowAppend(LengthBits) )
118   Вызывает appBitsCpy(Buffer.GetData(), Num, (uint8*)Src, SourceBit, LengthBits)
119   Обновляет Num операцией += с LengthBits
121 Иначе
123   Вызывает SetOverflowed(LengthBits)
```

<a id="sym-1202480"></a>

## FBitWriter::Serialize

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 127 · function

```
void FBitWriter::Serialize(void * Src,int64 LengthBytes)
```

AST · строки 127–140

```
130 Объявляет — int64 LengthBits = LengthBytes*8;
131 Если ( AllowAppend(LengthBits) )
133   Вызывает appBitsCpy(Buffer.GetData(), Num, (uint8*)Src, 0, LengthBits)
134   Обновляет Num операцией += с LengthBits
136 Иначе
138   Вызывает SetOverflowed(LengthBits)
```

<a id="sym-1202481"></a>

## FBitWriter::SerializeInt

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 142 · function

```
void FBitWriter::SerializeInt(uint32 & Value,uint32 ValueMax)
```

AST · строки 142–179

```
144 Вызывает check(ValueMax >= 2)
146 Объявляет — const int32 LengthBits = FMath::CeilLogTwo(ValueMax);
147 Объявляет — uint32 WriteValue = Value;
149 Если (WriteValue >= ValueMax)
151   Объявляет — constexpr static const auto& Msg = TEXT("FBitWriter::SerializeInt(): Value out of bounds (Value: %u, ValueMax: %u)");
153   Вызывает UE_LOG(LogSerialization, Error, Msg, WriteValue, ValueMax)
154   Вызывает ensureMsgf(false, Msg, WriteValue, ValueMax)
156   Записывает в WriteValue значение ValueMax - 1
159 Если (AllowAppend(LengthBits))
161   Объявляет — uint32 NewValue = 0;
162   Объявляет — int64 LocalNum = Num;
164   Цикл — for (uint32 Mask=1; (NewValue + Mask) < ValueMax && Mask; Mask*=2, LocalNum++)
166     Если (WriteValue & Mask)
168       Обновляет Buffer[LocalNum >> 3] операцией += с GShift[LocalNum & 7]
169       Обновляет NewValue операцией += с Mask
173   Записывает в Num значение LocalNum
175 Иначе
177   Вызывает SetOverflowed(LengthBits)
```

<a id="sym-1202482"></a>

## FBitWriter::WriteIntWrapped

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 181 · function

```
void FBitWriter::WriteIntWrapped(uint32 Value,uint32 ValueMax)
```

AST · строки 181–204

```
183 Вызывает check(ValueMax >= 2)
185 Объявляет — const int32 LengthBits = FMath::CeilLogTwo(ValueMax);
187 Если (AllowAppend(LengthBits))
189   Объявляет — uint32 NewValue = 0;
191   Цикл — for (uint32 Mask=1; NewValue+Mask < ValueMax && Mask; Mask*=2, Num++)
193     Если (Value & Mask)
195       Обновляет Buffer[Num>>3] операцией += с GShift[Num&7]
196       Обновляет NewValue операцией += с Mask
200 Иначе
202   Вызывает SetOverflowed(LengthBits)
```

<a id="sym-1202483"></a>

## FBitWriter::WriteBit

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 205 · function

```
void FBitWriter::WriteBit(uint8 In)
```

AST · строки 205–217

```
207 Если ( AllowAppend(1) )
209   Если ( In )
210     Обновляет Buffer[Num>>3] операцией |= с GShift[Num&7]
211   Операция — Num++
213 Иначе
215   Вызывает SetOverflowed(1)
```

<a id="sym-1202484"></a>

## FBitWriter::SetOverflowed

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 219 · function

```
void FBitWriter::SetOverflowed(int32 LengthBits)
```

AST с фрагментами · строки 219–228

```
221 Если (!bAllowOverflow)
223   Вызывает UE_LOG(LogNetSerialization, Error, TEXT("FBitWriter overflowed! (WriteLen: %X, Remaining: %" INT64_X_FMT ", Max: %" INT64_X_FMT ")"), LengthBits, (Max-Num), Max)
227 Вызывает SetError()
```

<a id="sym-1202485"></a>

## FBitWriter::CountMemory

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 230 · function

```
void FBitWriter::CountMemory(FArchive & Ar) const
```

AST · строки 230–234

```
232 Вызывает Buffer.CountBytes(Ar)
233 Вызывает Ar.CountBytes(sizeof(*this), sizeof(*this))
```

<a id="sym-1202486"></a>

## FBitWriter::SerializeIntPacked

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 245 · function

```
void FBitWriter::SerializeIntPacked(uint32 & InValue)
```

AST · строки 245–281

```
247 Объявляет — uint32 Value = InValue;
248 Объявляет — uint32 BytesAsWords[5];
249 Объявляет — uint32 ByteCount = 0;
250 Цикл — for (unsigned It = 0; (It == 0) | (Value != 0); ++It, Value = Value >> 7U)
252   Объявляет — const uint32 NextByteIndicator = (Value & ~0x7FU) != 0;
253   Объявляет — const uint32 ByteAsWord = ((Value & 0x7FU) << 1U) | NextByteIndicator;
254   Записывает в BytesAsWords[ByteCount++] значение ByteAsWord
257 Объявляет — const int64 LengthBits = ByteCount * 8;
258 Если (!AllowAppend(LengthBits))
260   Вызывает SetOverflowed(LengthBits)
261   Завершает вызов без значения
264 Объявляет — const uint32 BitCountUsedInByte = Num & 7;
265 Объявляет — const uint32 BitCountLeftInByte = 8 - (Num & 7);
266 Объявляет — const uint8 DestMaskByte0 = uint8((1U << BitCountUsedInByte) - 1U);
267 Объявляет — const uint8 DestMaskByte1 = 0xFFU ^ DestMaskByte0;
268 Объявляет — const bool bStraddlesTwoBytes = (BitCountUsedInByte != 0);
269 Объявляет — uint8* Dest = Buffer.GetData() + (Num >> 3U);
271 Обновляет Num операцией += с LengthBits
272 Цикл — for (uint32 ByteIt = 0; ByteIt != ByteCount; ++ByteIt)
274   Объявляет — const uint32 ByteAsWord = BytesAsWords[ByteIt];
276   Записывает в *Dest значение (*Dest & DestMaskByte0) | uint8(ByteAsWord << BitCountUsedInByte)
277   Операция — ++Dest
278   Если (bStraddlesTwoBytes)
279     Записывает в *Dest значение (*Dest & DestMaskByte1) | uint8(ByteAsWord >> BitCountLeftInByte)
```

<a id="sym-1202487"></a>

## FBitWriterMark::Pop

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 287 · function

```
void FBitWriterMark::Pop(FBitWriter & Writer)
```

AST · строки 287–314

```
289 Вызывает checkSlow(Num<=Writer.Num)
290 Вызывает checkSlow(Num<=Writer.Max)
292 Если ( Num&7 )
294   Обновляет Writer.Buffer[Num>>3] операцией &= с GMask[Num&7]
296 Объявляет — int32 Start = (Num +7)>>3;
297 Объявляет — int32 End = (Writer.Num+7)>>3;
298 Если ( End != Start )
300   Вызывает checkSlow(Start<Writer.Buffer.Num())
301   Вызывает checkSlow(End<=Writer.Buffer.Num())
302   Вызывает FMemory::Memzero( &Writer.Buffer[Start], End-Start )
305 Если (Overflowed)
307   Вызывает Writer.SetError()
309 Иначе
311   Вызывает Writer.ClearError()
313 Записывает в Writer.Num значение Num
```

<a id="sym-1202488"></a>

## FBitWriterMark::Copy

Source/Runtime/Core/Private/Serialization/BitWriter.cpp, строка 317 · function

```
void FBitWriterMark::Copy(FBitWriter & Writer,TArray<uint8> & Buffer)
```

AST · строки 317–329

```
319 Вызывает checkSlow(Num<=Writer.Num)
320 Вызывает checkSlow(Num<=Writer.Max)
322 Объявляет — int32 Bytes = (Writer.Num - Num + 7) >> 3;
323 Если ( Bytes > 0 )
325   Вызывает Buffer.SetNumUninitialized(Bytes)
326   Записывает в Buffer[Bytes-1] значение 0
327   Вызывает appBitsCpy(Buffer.GetData(), 0, Writer.Buffer.GetData(), Num, Writer.Num - Num)
```

<a id="sym-1202489"></a>

## FCbFieldType::StaticAssertTypeConstants

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 36 · function

```
void FCbFieldType::StaticAssertTypeConstants()
```

AST · строки 36–70

```
38 Объявляет — constexpr ECbFieldType AllFlags = ECbFieldType::HasFieldName | ECbFieldType::HasFieldType;
39 Операция — static_assert(!(TypeMask & AllFlags), "TypeMask is invalid!");
41 Операция — static_assert(ObjectBase == ECbFieldType::Object, "ObjectBase is invalid!");
42 Операция — static_assert((ObjectMask & (AllFlags | ECbFieldType::UniformObject)) == ECbFieldType::Object, "ObjectMask is invalid!");
43 Операция — static_assert(!(ObjectMask & (ObjectBase ^ ECbFieldType::UniformObject)), "ObjectMask or ObjectBase is invalid!");
44 Операция — static_assert(TypeMask == (ObjectMask | (ObjectBase ^ ECbFieldType::UniformObject)), "ObjectMask or ObjectBase is invalid!");
46 Операция — static_assert(ArrayBase == ECbFieldType::Array, "ArrayBase is invalid!");
47 Операция — static_assert((ArrayMask & (AllFlags | ECbFieldType::UniformArray)) == ECbFieldType::Array, "ArrayMask is invalid!");
48 Операция — static_assert(!(ArrayMask & (ArrayBase ^ ECbFieldType::UniformArray)), "ArrayMask or ArrayBase is invalid!");
49 Операция — static_assert(TypeMask == (ArrayMask | (ArrayBase ^ ECbFieldType::UniformArray)), "ArrayMask or ArrayBase is invalid!");
51 Операция — static_assert(IntegerBase == ECbFieldType::IntegerPositive, "IntegerBase is invalid!");
52 Операция — static_assert((IntegerMask & (AllFlags | ECbFieldType::IntegerNegative)) == ECbFieldType::IntegerPositive, "IntegerMask is invalid!");
53 Операция — static_assert(!(IntegerMask & (IntegerBase ^ ECbFieldType::IntegerNegative)), "IntegerMask or IntegerBase is invalid!");
54 Операция — static_assert(TypeMask == (IntegerMask | (IntegerBase ^ ECbFieldType::IntegerNegative)), "IntegerMask or IntegerBase is invalid!");
56 Операция — static_assert(FloatBase == ECbFieldType::IntegerPositive, "FloatBase is invalid!");
57 Операция — static_assert((FloatMask & (AllFlags | ECbFieldType::IntegerPositive)) == ECbFieldType::IntegerPositive, "FloatMask is invalid!");
58 Операция — static_assert(!(FloatMask & (FloatBase ^ ECbFieldType::Float64)), "FloatMask or FloatBase is invalid!");
59 Операция — static_assert(TypeMask == (FloatMask | (FloatBase ^ ECbFieldType::Float64)), "FloatMask or FloatBase is invalid!");
61 Операция — static_assert(BoolBase == ECbFieldType::BoolFalse, "BoolBase is invalid!");
62 Операция — static_assert((BoolMask & (AllFlags | ECbFieldType::BoolTrue)) == ECbFieldType::BoolFalse, "BoolMask is invalid!");
63 Операция — static_assert(!(BoolMask & (BoolBase ^ ECbFieldType::BoolTrue)), "BoolMask or BoolBase is invalid!");
64 Операция — static_assert(TypeMask == (BoolMask | (BoolBase ^ ECbFieldType::BoolTrue)), "BoolMask or BoolBase is invalid!");
66 Операция — static_assert(AttachmentBase == ECbFieldType::ObjectAttachment, "AttachmentBase is invalid!");
67 Операция — static_assert((AttachmentMask & (AllFlags | ECbFieldType::BinaryAttachment)) == ECbFieldType::ObjectAttachment, "AttachmentMask is invalid!");
68 Операция — static_assert(!(AttachmentMask & (AttachmentBase ^ ECbFieldType::BinaryAttachment)), "AttachmentMask or AttachmentBase is invalid!");
69 Операция — static_assert(TypeMask == (AttachmentMask | (AttachmentBase ^ ECbFieldType::BinaryAttachment)), "AttachmentMask or AttachmentBase is invalid!");
```

<a id="sym-1202490"></a>

## FCbObjectId::FCbObjectId

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 74 · function

```
FCbObjectId::FCbObjectId(const FMemoryView ObjectId)
```

AST с фрагментами · строки 74–79

```
76 Вызывает checkf(ObjectId.GetSize() == sizeof(Bytes), TEXT("FCbObjectId cannot be constructed from a view of %" UINT64_FMT " bytes."), ObjectId.GetSize())
78 Вызывает FMemory::Memcpy(Bytes, ObjectId.GetData(), sizeof(Bytes))
```

<a id="sym-1202491"></a>

## FCbObjectId::NewObjectId

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 81 · function

```
FCbObjectId FCbObjectId::NewObjectId()
```

AST · строки 81–107

```
83 Объявляет — using namespace UE::CompactBinary::Private;
85 Объявляет — FCbObjectId ObjectId;
86 Объявляет — uint32* Components = reinterpret_cast<uint32*>(ObjectId.Bytes);
88 Объявляет — const int64 Offset = 1'609'459'200;
89 Объявляет — const int64 Time = FDateTime::Now().ToUnixTimestamp() - Offset;
91 Объявляет — uint32 RunId = GObjectIdRunId.load(std::memory_order_relaxed);
92 Если (RunId == 0)
95   Объявляет — const FGuid Guid = FGuid::NewGuid();
96   Объявляет — const uint64 Hash = FXxHash64::HashBuffer(&Guid, sizeof(FGuid)).Hash;
97   Объявляет — uint32 ZeroSerial = 0;
98   Вызывает GObjectIdSerial.compare_exchange_strong(ZeroSerial, uint32(Hash), std::memory_order_relaxed)
99   Вызывает GObjectIdRunId.compare_exchange_strong(RunId, uint32(Hash >> 32), std::memory_order_relaxed)
102 Записывает в Components[0] значение static_cast<uint32>(Time)
103 Записывает в Components[1] значение GObjectIdSerial.fetch_add(1, std::memory_order_relaxed)
104 Записывает в Components[2] значение RunId
106 Возвращает ObjectId
```

<a id="sym-1202492"></a>

## ToGuid

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 109 · function

```
FGuid ToGuid(const FCbObjectId & Id)
```

AST · строки 109–119

```
111 Объявляет — const FCbObjectId::ByteArray& Bytes = Id.GetBytes();
112 Объявляет — uint32 A = static_cast<uint32>(Bytes[0]) << 24 | static_cast<uint32>(Bytes[1]) << 16 | static_cast<uint32>(Bytes[2]) << 8 | static_cast<uint32>(Bytes[3]);
113 Объявляет — uint32 B = static_cast<uint32>(Bytes[4]) << 24 | static_cast<uint32>(Bytes[5]) << 16 | static_cast<uint32>(Bytes[6]) << 8 | static_cast<uint32>(Bytes[7]);
114 Объявляет — uint32 C = static_cast<uint32>(Bytes[8]) << 24 | static_cast<uint32>(Bytes[9]) << 16 | static_cast<uint32>(Bytes[10]) << 8 | static_cast<uint32>(Bytes[11]);
115 Объявляет — uint32 D = (B & 0x0000ff00u) | (C & 0xff000000u);
115 Операция — ;
116 Записывает в B значение (B & ~0x0000f000u) | 0x00004000u
117 Записывает в C значение (C & ~0xc0000000u) | 0x80000000u
118 Возвращает FGuid(A, B, C, D)
```

<a id="sym-1202493"></a>

## FromGuid

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 121 · function

```
FCbObjectId FromGuid(const FGuid & Id)
```

AST · строки 121–141

```
123 Объявляет — uint32 Bits0 = Id.A;
124 Объявляет — uint32 Bits1 = (Id.B & ~0x0000ff00u) | (Id.D & 0x0000ff00u);
125 Объявляет — uint32 Bits2 = (Id.C & ~0xff000000u) | (Id.D & 0xff000000u);
126 Объявляет — FCbObjectId::ByteArray Bytes = { static_cast<uint8>((Bits0 >> 24) & 0xff), static_cast<uint8>((Bits0 >> 16) & 0xff), static_cast<uint8>((Bits0 >> 8) & 0xff), static_cast<uint8>(Bits0 & 0xff), static_cast<uint8>((Bits1 >> 24) & 0xff), static_cast<uint8>((Bits1 >> 16) & 0xff), static_cast<uint8>((Bits1 >> 8) & 0xff), static_cast<uint8>(Bits1 & 0xff), static_cast<uint8>((Bits2 >> 24) & 0xff), static_cast<uint8>((Bits2 >> 16) & 0xff), static_cast<uint8>((Bits2 >> 8) & 0xff), static_cast<uint8>(Bits2 & 0xff) };
140 Возвращает FCbObjectId(Bytes)
```

<a id="sym-1202494"></a>

## FCbFieldView::FCbFieldView

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 145 · function

```
FCbFieldView::FCbFieldView(const void * const Data,ECbFieldType Type)
```

AST · строки 145–156

```
147 Объявляет — const uint8* Bytes = static_cast<const uint8*>(Data);
148 Записывает в Type значение FCbFieldType::HasFieldType(Type) ? (ECbFieldType(*Bytes++) | ECbFieldType::HasFieldType) : Type
149 Объявляет — uint32 NameLenByteCount = 0;
150 Объявляет — const uint64 NameLen64 = FCbFieldType::HasFieldName(Type) ? ReadVarUInt(Bytes, NameLenByteCount) : 0;
151 Обновляет Bytes операцией += с NameLen64 + NameLenByteCount
153 Записывает в TypeWithFlags значение Type
154 Записывает в NameLen значение uint32(FMath::Clamp<uint64>(NameLen64, 0, ~uint32(0)))
155 Записывает в Value значение Bytes
```

<a id="sym-1202495"></a>

## FCbFieldView::AsObjectView

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 158 · function

```
FCbObjectView FCbFieldView::AsObjectView()
```

AST · строки 158–170

```
160 Если (FCbFieldType::IsObject(TypeWithFlags))
162   Записывает в Error значение ECbFieldError::None
163   Возвращает FCbObjectView::FromFieldNoCheck(*this)
165 Иначе
167   Записывает в Error значение ECbFieldError::TypeError
168   Возвращает FCbObjectView()
```

<a id="sym-1202496"></a>

## FCbFieldView::AsArrayView

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 172 · function

```
FCbArrayView FCbFieldView::AsArrayView()
```

AST · строки 172–184

```
174 Если (FCbFieldType::IsArray(TypeWithFlags))
176   Записывает в Error значение ECbFieldError::None
177   Возвращает FCbArrayView::FromFieldNoCheck(*this)
179 Иначе
181   Записывает в Error значение ECbFieldError::TypeError
182   Возвращает FCbArrayView()
```

<a id="sym-1202497"></a>

## FCbFieldView::AsBinaryView

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 186 · function

```
FMemoryView FCbFieldView::AsBinaryView(const FMemoryView Default)
```

AST · строки 186–198

```
188 Если (FCbValue Accessor = GetValue(); FCbFieldType::IsBinary(Accessor.GetType()))
190   Записывает в Error значение ECbFieldError::None
191   Возвращает Accessor.AsBinary()
193 Иначе
195   Записывает в Error значение ECbFieldError::TypeError
196   Возвращает Default
```

<a id="sym-1202498"></a>

## FCbFieldView::AsString

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 200 · function

```
FUtf8StringView FCbFieldView::AsString(const FUtf8StringView Default)
```

AST · строки 200–211

```
202 Если (FCbValue Accessor = GetValue(); FCbFieldType::IsString(Accessor.GetType()))
204   Возвращает Accessor.AsString(&Error, Default)
206 Иначе
208   Записывает в Error значение ECbFieldError::TypeError
209   Возвращает Default
```

<a id="sym-1202499"></a>

## FCbFieldView::AsInteger

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 213 · function

```
uint64 FCbFieldView::AsInteger(const uint64 Default,const UE::CompactBinary::Private::FIntegerParams Params)
```

AST · строки 213–224

```
215 Если (FCbValue Accessor = GetValue(); FCbFieldType::IsInteger(Accessor.GetType()))
217   Возвращает Accessor.AsInteger(Params, &Error, Default)
219 Иначе
221   Записывает в Error значение ECbFieldError::TypeError
222   Возвращает Default
```

<a id="sym-1202500"></a>

## FCbFieldView::AsFloat

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 226 · function

```
float FCbFieldView::AsFloat(const float Default)
```

AST · строки 226–254

```
228 Выбор ветви — switch (FCbValue Accessor = GetValue(); Accessor.GetType())
230   Ветка ECbFieldType::IntegerPositive
231   Ветка ECbFieldType::IntegerNegative
233     Объявляет — const uint64 IsNegative = uint8(Accessor.GetType()) & 1;
234     Объявляет — constexpr uint64 OutOfRangeMask = ~((uint64(1) << /*FLT_MANT_DIG*/ 24) - 1);
236     Объявляет — uint32 MagnitudeByteCount;
237     Объявляет — const int64 Magnitude = ReadVarUInt(Accessor.GetData(), MagnitudeByteCount) + IsNegative;
238     Объявляет — const uint64 IsInRange = !(Magnitude & OutOfRangeMask);
239     Записывает в Error значение IsInRange ? ECbFieldError::None : ECbFieldError::RangeError
240     Возвращает IsInRange ? float(IsNegative ? -Magnitude : Magnitude) : Default
242   Ветка ECbFieldType::Float32
244     Записывает в Error значение ECbFieldError::None
245     Возвращает Accessor.AsFloat32()
247   Ветка ECbFieldType::Float64
248     Записывает в Error значение ECbFieldError::RangeError
249     Возвращает Default
250   Ветка default
251     Записывает в Error значение ECbFieldError::TypeError
252     Возвращает Default
```

<a id="sym-1202501"></a>

## FCbFieldView::AsDouble

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 256 · function

```
double FCbFieldView::AsDouble(const double Default)
```

AST · строки 256–286

```
258 Выбор ветви — switch (FCbValue Accessor = GetValue(); Accessor.GetType())
260   Ветка ECbFieldType::IntegerPositive
261   Ветка ECbFieldType::IntegerNegative
263     Объявляет — const uint64 IsNegative = uint8(Accessor.GetType()) & 1;
264     Объявляет — constexpr uint64 OutOfRangeMask = ~((uint64(1) << /*DBL_MANT_DIG*/ 53) - 1);
266     Объявляет — uint32 MagnitudeByteCount;
267     Объявляет — const int64 Magnitude = ReadVarUInt(Accessor.GetData(), MagnitudeByteCount) + IsNegative;
268     Объявляет — const uint64 IsInRange = !(Magnitude & OutOfRangeMask);
269     Записывает в Error значение IsInRange ? ECbFieldError::None : ECbFieldError::RangeError
270     Возвращает IsInRange ? double(IsNegative ? -Magnitude : Magnitude) : Default
272   Ветка ECbFieldType::Float32
274     Записывает в Error значение ECbFieldError::None
275     Возвращает Accessor.AsFloat32()
277   Ветка ECbFieldType::Float64
279     Записывает в Error значение ECbFieldError::None
280     Возвращает Accessor.AsFloat64()
282   Ветка default
283     Записывает в Error значение ECbFieldError::TypeError
284     Возвращает Default
```

<a id="sym-1202502"></a>

## FCbFieldView::AsBool

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 288 · function

```
bool FCbFieldView::AsBool(const bool bDefault)
```

AST · строки 288–294

```
290 Объявляет — FCbValue Accessor = GetValue();
291 Объявляет — const bool bIsBool = FCbFieldType::IsBool(Accessor.GetType());
292 Записывает в Error значение bIsBool ? ECbFieldError::None : ECbFieldError::TypeError
293 Возвращает (uint8(bIsBool) & Accessor.AsBool()) | ((!bIsBool) & bDefault)
```

<a id="sym-1202503"></a>

## FCbFieldView::AsObjectAttachment

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 296 · function

```
FIoHash FCbFieldView::AsObjectAttachment(const FIoHash & Default)
```

AST · строки 296–308

```
298 Если (FCbValue Accessor = GetValue(); FCbFieldType::IsObjectAttachment(Accessor.GetType()))
300   Записывает в Error значение ECbFieldError::None
301   Возвращает Accessor.AsObjectAttachment()
303 Иначе
305   Записывает в Error значение ECbFieldError::TypeError
306   Возвращает Default
```

<a id="sym-1202504"></a>

## FCbFieldView::AsBinaryAttachment

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 310 · function

```
FIoHash FCbFieldView::AsBinaryAttachment(const FIoHash & Default)
```

AST · строки 310–322

```
312 Если (FCbValue Accessor = GetValue(); FCbFieldType::IsBinaryAttachment(Accessor.GetType()))
314   Записывает в Error значение ECbFieldError::None
315   Возвращает Accessor.AsBinaryAttachment()
317 Иначе
319   Записывает в Error значение ECbFieldError::TypeError
320   Возвращает Default
```

<a id="sym-1202505"></a>

## FCbFieldView::AsAttachment

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 324 · function

```
FIoHash FCbFieldView::AsAttachment(const FIoHash & Default)
```

AST · строки 324–336

```
326 Если (FCbValue Accessor = GetValue(); FCbFieldType::IsAttachment(Accessor.GetType()))
328   Записывает в Error значение ECbFieldError::None
329   Возвращает Accessor.AsAttachment()
331 Иначе
333   Записывает в Error значение ECbFieldError::TypeError
334   Возвращает Default
```

<a id="sym-1202506"></a>

## FCbFieldView::AsHash

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 338 · function

```
FIoHash FCbFieldView::AsHash(const FIoHash & Default)
```

AST · строки 338–350

```
340 Если (FCbValue Accessor = GetValue(); FCbFieldType::IsHash(Accessor.GetType()))
342   Записывает в Error значение ECbFieldError::None
343   Возвращает Accessor.AsHash()
345 Иначе
347   Записывает в Error значение ECbFieldError::TypeError
348   Возвращает Default
```

<a id="sym-1202507"></a>

## FCbFieldView::AsUuid

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 352 · function

```
FGuid FCbFieldView::AsUuid()
```

AST · строки 352–355

```
354 Возвращает AsUuid(FGuid())
```

<a id="sym-1202508"></a>

## FCbFieldView::AsUuid

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 357 · function

```
FGuid FCbFieldView::AsUuid(const FGuid & Default)
```

AST · строки 357–369

```
359 Если (FCbValue Accessor = GetValue(); FCbFieldType::IsUuid(Accessor.GetType()))
361   Записывает в Error значение ECbFieldError::None
362   Возвращает Accessor.AsUuid()
364 Иначе
366   Записывает в Error значение ECbFieldError::TypeError
367   Возвращает Default
```

<a id="sym-1202509"></a>

## FCbFieldView::AsDateTimeTicks

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 371 · function

```
int64 FCbFieldView::AsDateTimeTicks(const int64 Default)
```

AST · строки 371–383

```
373 Если (FCbValue Accessor = GetValue(); FCbFieldType::IsDateTime(Accessor.GetType()))
375   Записывает в Error значение ECbFieldError::None
376   Возвращает Accessor.AsDateTimeTicks()
378 Иначе
380   Записывает в Error значение ECbFieldError::TypeError
381   Возвращает Default
```

<a id="sym-1202510"></a>

## FCbFieldView::AsDateTime

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 385 · function

```
FDateTime FCbFieldView::AsDateTime()
```

AST · строки 385–388

```
387 Возвращает FDateTime(AsDateTimeTicks(0))
```

<a id="sym-1202511"></a>

## FCbFieldView::AsDateTime

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 390 · function

```
FDateTime FCbFieldView::AsDateTime(FDateTime Default)
```

AST · строки 390–393

```
392 Возвращает FDateTime(AsDateTimeTicks(Default.GetTicks()))
```

<a id="sym-1202512"></a>

## FCbFieldView::AsTimeSpanTicks

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 395 · function

```
int64 FCbFieldView::AsTimeSpanTicks(const int64 Default)
```

AST · строки 395–407

```
397 Если (FCbValue Accessor = GetValue(); FCbFieldType::IsTimeSpan(Accessor.GetType()))
399   Записывает в Error значение ECbFieldError::None
400   Возвращает Accessor.AsTimeSpanTicks()
402 Иначе
404   Записывает в Error значение ECbFieldError::TypeError
405   Возвращает Default
```

<a id="sym-1202513"></a>

## FCbFieldView::AsTimeSpan

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 409 · function

```
FTimespan FCbFieldView::AsTimeSpan()
```

AST · строки 409–412

```
411 Возвращает FTimespan(AsTimeSpanTicks(0))
```

<a id="sym-1202514"></a>

## FCbFieldView::AsTimeSpan

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 414 · function

```
FTimespan FCbFieldView::AsTimeSpan(FTimespan Default)
```

AST · строки 414–417

```
416 Возвращает FTimespan(AsTimeSpanTicks(Default.GetTicks()))
```

<a id="sym-1202515"></a>

## FCbFieldView::AsObjectId

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 419 · function

```
FCbObjectId FCbFieldView::AsObjectId(const FCbObjectId & Default)
```

AST · строки 419–432

```
421 Операция — static_assert(sizeof(FCbObjectId) == 12, "FCbObjectId is expected to be 12 bytes.");
422 Если (FCbValue Accessor = GetValue(); FCbFieldType::IsObjectId(Accessor.GetType()))
424   Записывает в Error значение ECbFieldError::None
425   Возвращает Accessor.AsObjectId()
427 Иначе
429   Записывает в Error значение ECbFieldError::TypeError
430   Возвращает Default
```

<a id="sym-1202516"></a>

## FCbFieldView::AsCustomById

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 434 · function

```
FCbCustomById FCbFieldView::AsCustomById(FCbCustomById Default)
```

AST · строки 434–446

```
436 Если (FCbValue Accessor = GetValue(); FCbFieldType::IsCustomById(Accessor.GetType()))
438   Записывает в Error значение ECbFieldError::None
439   Возвращает Accessor.AsCustomById()
441 Иначе
443   Записывает в Error значение ECbFieldError::TypeError
444   Возвращает Default
```

<a id="sym-1202517"></a>

## FCbFieldView::AsCustomByName

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 448 · function

```
FCbCustomByName FCbFieldView::AsCustomByName(FCbCustomByName Default)
```

AST · строки 448–460

```
450 Если (FCbValue Accessor = GetValue(); FCbFieldType::IsCustomByName(Accessor.GetType()))
452   Записывает в Error значение ECbFieldError::None
453   Возвращает Accessor.AsCustomByName()
455 Иначе
457   Записывает в Error значение ECbFieldError::TypeError
458   Возвращает Default
```

<a id="sym-1202518"></a>

## FCbFieldView::AsCustom

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 462 · function

```
FMemoryView FCbFieldView::AsCustom(uint64 Id,FMemoryView Default)
```

AST · строки 462–474

```
464 Объявляет — FCbCustomById Custom = AsCustomById(FCbCustomById{Id, Default});
465 Если (Custom.Id == Id)
467   Возвращает Custom.Data
469 Иначе
471   Записывает в Error значение ECbFieldError::RangeError
472   Возвращает Default
```

<a id="sym-1202519"></a>

## FCbFieldView::AsCustom

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 476 · function

```
FMemoryView FCbFieldView::AsCustom(FUtf8StringView Name,FMemoryView Default)
```

AST · строки 476–488

```
478 Объявляет — const FCbCustomByName Custom = AsCustomByName(FCbCustomByName{Name, Default});
479 Если (Custom.Name.Equals(Name, ESearchCase::CaseSensitive))
481   Возвращает Custom.Data
483 Иначе
485   Записывает в Error значение ECbFieldError::RangeError
486   Возвращает Default
```

<a id="sym-1202520"></a>

## FCbFieldView::GetSize

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 490 · function

```
uint64 FCbFieldView::GetSize() const
```

AST · строки 490–493

```
492 Возвращает sizeof(ECbFieldType) + GetViewNoType().GetSize()
```

<a id="sym-1202521"></a>

## FCbFieldView::GetValueSize

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 495 · function

```
uint64 FCbFieldView::GetValueSize() const
```

AST · строки 495–539

```
497 Выбор ветви — switch (GetType())
499   Ветка ECbFieldType::None
500   Ветка ECbFieldType::Null
501     Возвращает 0
502   Ветка ECbFieldType::Object
503   Ветка ECbFieldType::UniformObject
504   Ветка ECbFieldType::Array
505   Ветка ECbFieldType::UniformArray
506   Ветка ECbFieldType::Binary
507   Ветка ECbFieldType::String
508   Ветка ECbFieldType::CustomById
509   Ветка ECbFieldType::CustomByName
511     Объявляет — uint32 ValueSizeByteCount;
512     Объявляет — const uint64 ValueSize = ReadVarUInt(Value, ValueSizeByteCount);
513     Возвращает ValueSize + ValueSizeByteCount
515   Ветка ECbFieldType::IntegerPositive
516   Ветка ECbFieldType::IntegerNegative
517     Возвращает MeasureVarUInt(Value)
518   Ветка ECbFieldType::Float32
519     Возвращает 4
520   Ветка ECbFieldType::Float64
521     Возвращает 8
522   Ветка ECbFieldType::BoolFalse
523   Ветка ECbFieldType::BoolTrue
524     Возвращает 0
525   Ветка ECbFieldType::ObjectAttachment
526   Ветка ECbFieldType::BinaryAttachment
527   Ветка ECbFieldType::Hash
528     Возвращает 20
529   Ветка ECbFieldType::Uuid
530     Возвращает 16
531   Ветка ECbFieldType::DateTime
532   Ветка ECbFieldType::TimeSpan
533     Возвращает 8
534   Ветка ECbFieldType::ObjectId
535     Возвращает 12
536   Ветка default
537     Возвращает 0
```

<a id="sym-1202522"></a>

## FCbFieldView::GetHash

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 541 · function

```
FIoHash FCbFieldView::GetHash() const
```

AST · строки 541–546

```
543 Объявляет — FIoHashBuilder Hash;
544 Вызывает AppendHash(Hash)
545 Возвращает Hash.Finalize()
```

<a id="sym-1202523"></a>

## FCbFieldView::AppendHash

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 548 · function

```
void FCbFieldView::AppendHash(FIoHashBuilder & Builder) const
```

AST · строки 548–553

```
550 Объявляет — const ECbFieldType SerializedType = FCbFieldType::GetSerializedType(TypeWithFlags);
551 Вызывает Builder.Update(&SerializedType, sizeof(SerializedType))
552 Вызывает Builder.Update(GetViewNoType())
```

<a id="sym-1202524"></a>

## FCbFieldView::Equals

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 555 · function

```
bool FCbFieldView::Equals(const FCbFieldView & Other) const
```

AST · строки 555–559

```
557 Возвращает FCbFieldType::GetSerializedType(TypeWithFlags) == FCbFieldType::GetSerializedType(Other.TypeWithFlags) && GetViewNoType().EqualBytes(Other.GetViewNoType())
```

<a id="sym-1202525"></a>

## FCbFieldView::CopyTo

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 561 · function

```
void FCbFieldView::CopyTo(FMutableMemoryView Buffer) const
```

AST с фрагментами · строки 561–569

```
563 Объявляет — const FMemoryView Source = GetViewNoType();
564 Вызывает checkf(Buffer.GetSize() == sizeof(ECbFieldType) + Source.GetSize(), TEXT("Buffer is %" UINT64_FMT " bytes but %" UINT64_FMT " is required."), Buffer.GetSize(), sizeof(ECbFieldType) + Source.GetSize())
567 Объявляет — const ECbFieldType SerializedType = FCbFieldType::GetSerializedType(TypeWithFlags);
568 Вызывает Buffer.CopyFrom(MakeMemoryView(&SerializedType, 1)).CopyFrom(Source)
```

<a id="sym-1202526"></a>

## FCbFieldView::CopyTo

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 571 · function

```
void FCbFieldView::CopyTo(FArchive & Ar) const
```

AST · строки 571–578

```
573 Вызывает check(Ar.IsSaving())
574 Объявляет — const FMemoryView Source = GetViewNoType();
575 Объявляет — ECbFieldType SerializedType = FCbFieldType::GetSerializedType(TypeWithFlags);
576 Вызывает Ar.Serialize(&SerializedType, sizeof(SerializedType))
577 Вызывает Ar.Serialize(const_cast<void*>(Source.GetData()), static_cast<int64>(Source.GetSize()))
```

<a id="sym-1202527"></a>

## FCbFieldView::IterateAttachments

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 580 · function

```
void FCbFieldView::IterateAttachments(FCbFieldVisitor Visitor) const
```

AST · строки 580–596

```
582 Выбор ветви — switch (GetType())
584   Ветка ECbFieldType::Object
585   Ветка ECbFieldType::UniformObject
586     Возвращает FCbObjectView::FromFieldNoCheck(*this).IterateAttachments(Visitor)
587   Ветка ECbFieldType::Array
588   Ветка ECbFieldType::UniformArray
589     Возвращает FCbArrayView::FromFieldNoCheck(*this).IterateAttachments(Visitor)
590   Ветка ECbFieldType::ObjectAttachment
591   Ветка ECbFieldType::BinaryAttachment
592     Возвращает Visitor(*this)
593   Ветка default
594     Завершает вызов без значения
```

<a id="sym-1202528"></a>

## FCbFieldView::GetView

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 598 · function

```
FMemoryView FCbFieldView::GetView() const
```

AST · строки 598–604

```
600 Объявляет — const uint32 TypeSize = FCbFieldType::HasFieldType(TypeWithFlags) ? sizeof(ECbFieldType) : 0;
601 Объявляет — const uint32 NameSize = FCbFieldType::HasFieldName(TypeWithFlags) ? NameLen + MeasureVarUInt(NameLen) : 0;
602 Объявляет — const uint64 ValueSize = GetValueSize();
603 Возвращает MakeMemoryView(static_cast<const uint8*>(Value) - TypeSize - NameSize, TypeSize + NameSize + ValueSize)
```

<a id="sym-1202529"></a>

## FCbFieldView::GetViewNoType

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 606 · function

```
FMemoryView FCbFieldView::GetViewNoType() const
```

AST · строки 606–611

```
608 Объявляет — const uint32 NameSize = FCbFieldType::HasFieldName(TypeWithFlags) ? NameLen + MeasureVarUInt(NameLen) : 0;
609 Объявляет — const uint64 ValueSize = GetValueSize();
610 Возвращает MakeMemoryView(static_cast<const uint8*>(Value) - NameSize, NameSize + ValueSize)
```

<a id="sym-1202530"></a>

## FCbFieldView::operator []

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 613 · function

```
FCbFieldView FCbFieldView::operator [](FUtf8StringView Name) const
```

AST · строки 613–623

```
615 Выбор ветви — switch (GetType())
617   Ветка ECbFieldType::Object
618   Ветка ECbFieldType::UniformObject
619     Возвращает FCbObjectView::FromFieldNoCheck(*this).FindView(Name)
620   Ветка default
621     Возвращает FCbFieldView()
```

<a id="sym-1202531"></a>

## FCbFieldView::CreateViewIterator

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 625 · function

```
FCbFieldViewIterator FCbFieldView::CreateViewIterator() const
```

AST · строки 625–645

```
627 Объявляет — const ECbFieldType LocalTypeWithFlags = TypeWithFlags;
628 Если (FCbFieldType::HasFields(LocalTypeWithFlags))
630   Объявляет — const uint8* ValueBytes = static_cast<const uint8*>(Value);
631   Объявляет — uint32 ValueSizeByteCount;
632   Объявляет — const uint64 ValueSize = ReadVarUInt(ValueBytes, ValueSizeByteCount);
633   Обновляет ValueBytes операцией += с ValueSizeByteCount
634   Объявляет — const uint64 NumByteCount = FCbFieldType::IsArray(LocalTypeWithFlags) ? MeasureVarUInt(ValueBytes) : 0;
635   Если (ValueSize > NumByteCount)
637     Объявляет — const void* const ValueEnd = ValueBytes + ValueSize;
638     Обновляет ValueBytes операцией += с NumByteCount
639     Объявляет — const ECbFieldType UniformType = FCbFieldType::HasUniformFields(LocalTypeWithFlags) ? ECbFieldType(*ValueBytes++) : ECbFieldType::HasFieldType;
641     Возвращает FCbFieldViewIterator::MakeRange(MakeMemoryView(ValueBytes, ValueEnd), UniformType)
644 Возвращает FCbFieldViewIterator()
```

<a id="sym-1202532"></a>

## FCbArrayView::FCbArrayView

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 649 · function

```
FCbArrayView::FCbArrayView()
```

AST · строки 649–652

```
650 Инициализирует — : FCbFieldView(UE::CompactBinary::Private::GEmptyArrayValue)
651 Пустое тело функции.
```

<a id="sym-1202533"></a>

## FCbArrayView::Num

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 654 · function

```
uint64 FCbArrayView::Num() const
```

AST · строки 654–660

```
656 Объявляет — const uint8* ValueBytes = static_cast<const uint8*>(GetValueData());
657 Обновляет ValueBytes операцией += с MeasureVarUInt(ValueBytes)
658 Объявляет — uint32 NumByteCount;
659 Возвращает ReadVarUInt(ValueBytes, NumByteCount)
```

<a id="sym-1202534"></a>

## FCbArrayView::GetSize

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 662 · function

```
uint64 FCbArrayView::GetSize() const
```

AST · строки 662–665

```
664 Возвращает sizeof(ECbFieldType) + GetValueSize()
```

<a id="sym-1202535"></a>

## FCbArrayView::GetHash

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 667 · function

```
FIoHash FCbArrayView::GetHash() const
```

AST · строки 667–672

```
669 Объявляет — FIoHashBuilder Hash;
670 Вызывает AppendHash(Hash)
671 Возвращает Hash.Finalize()
```

<a id="sym-1202536"></a>

## FCbArrayView::AppendHash

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 674 · function

```
void FCbArrayView::AppendHash(FIoHashBuilder & Builder) const
```

AST · строки 674–679

```
676 Объявляет — const ECbFieldType SerializedType = GetType();
677 Вызывает Builder.Update(&SerializedType, sizeof(SerializedType))
678 Вызывает Builder.Update(GetValueView())
```

<a id="sym-1202537"></a>

## FCbArrayView::Equals

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 681 · function

```
bool FCbArrayView::Equals(const FCbArrayView & Other) const
```

AST · строки 681–685

```
683 Возвращает GetType() == Other.GetType() && GetValueView().EqualBytes(Other.GetValueView())
```

<a id="sym-1202538"></a>

## FCbArrayView::CopyTo

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 687 · function

```
void FCbArrayView::CopyTo(const FMutableMemoryView Buffer) const
```

AST с фрагментами · строки 687–695

```
689 Объявляет — const FMemoryView Source = GetValueView();
690 Вызывает checkf(Buffer.GetSize() == sizeof(ECbFieldType) + Source.GetSize(), TEXT("Buffer is %" UINT64_FMT " bytes but %" UINT64_FMT " is required."), Buffer.GetSize(), sizeof(ECbFieldType) + Source.GetSize())
693 Объявляет — const ECbFieldType SerializedType = GetType();
694 Вызывает Buffer.CopyFrom(MakeMemoryView(&SerializedType, 1)).CopyFrom(Source)
```

<a id="sym-1202539"></a>

## FCbArrayView::CopyTo

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 697 · function

```
void FCbArrayView::CopyTo(FArchive & Ar) const
```

AST · строки 697–704

```
699 Вызывает check(Ar.IsSaving())
700 Объявляет — const FMemoryView Source = GetValueView();
701 Объявляет — ECbFieldType SerializedType = GetType();
702 Вызывает Ar.Serialize(&SerializedType, sizeof(SerializedType))
703 Вызывает Ar.Serialize(const_cast<void*>(Source.GetData()), static_cast<int64>(Source.GetSize()))
```

<a id="sym-1202540"></a>

## FCbObjectView::FCbObjectView

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 708 · function

```
FCbObjectView::FCbObjectView()
```

AST · строки 708–711

```
709 Инициализирует — : FCbFieldView(UE::CompactBinary::Private::GEmptyObjectValue)
710 Пустое тело функции.
```

<a id="sym-1202541"></a>

## FCbObjectView::FindView

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 713 · function

```
FCbFieldView FCbObjectView::FindView(const FUtf8StringView Name) const
```

AST · строки 713–723

```
715 Перебор — for (const FCbFieldView& Field : *this)
717   Если (Name.Equals(Field.GetName(), ESearchCase::CaseSensitive))
719     Возвращает Field
722 Возвращает FCbFieldView()
```

<a id="sym-1202542"></a>

## FCbObjectView::FindViewIgnoreCase

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 725 · function

```
FCbFieldView FCbObjectView::FindViewIgnoreCase(const FUtf8StringView Name) const
```

AST · строки 725–735

```
727 Перебор — for (const FCbFieldView& Field : *this)
729   Если (Name.Equals(Field.GetName(), ESearchCase::IgnoreCase))
731     Возвращает Field
734 Возвращает FCbFieldView()
```

<a id="sym-1202543"></a>

## FCbObjectView::operator bool

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 737 · function

```
FCbObjectView::operator bool() const
```

Границы Ctags · строки 737–740

```
739 Возвращает GetSize() > sizeof(UE::CompactBinary::Private::GEmptyObjectValue)
```

<a id="sym-1202544"></a>

## FCbObjectView::GetSize

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 742 · function

```
uint64 FCbObjectView::GetSize() const
```

AST · строки 742–745

```
744 Возвращает sizeof(ECbFieldType) + GetValueSize()
```

<a id="sym-1202545"></a>

## FCbObjectView::GetHash

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 747 · function

```
FIoHash FCbObjectView::GetHash() const
```

AST · строки 747–752

```
749 Объявляет — FIoHashBuilder Hash;
750 Вызывает AppendHash(Hash)
751 Возвращает Hash.Finalize()
```

<a id="sym-1202546"></a>

## FCbObjectView::AppendHash

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 754 · function

```
void FCbObjectView::AppendHash(FIoHashBuilder & Builder) const
```

AST · строки 754–759

```
756 Объявляет — const ECbFieldType SerializedType = GetType();
757 Вызывает Builder.Update(&SerializedType, sizeof(SerializedType))
758 Вызывает Builder.Update(GetValueView())
```

<a id="sym-1202547"></a>

## FCbObjectView::Equals

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 761 · function

```
bool FCbObjectView::Equals(const FCbObjectView & Other) const
```

AST · строки 761–765

```
763 Возвращает GetType() == Other.GetType() && GetValueView().EqualBytes(Other.GetValueView())
```

<a id="sym-1202548"></a>

## FCbObjectView::CopyTo

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 767 · function

```
void FCbObjectView::CopyTo(const FMutableMemoryView Buffer) const
```

AST с фрагментами · строки 767–775

```
769 Объявляет — const FMemoryView Source = GetValueView();
770 Вызывает checkf(Buffer.GetSize() == sizeof(ECbFieldType) + Source.GetSize(), TEXT("Buffer is %" UINT64_FMT " bytes but %" UINT64_FMT " is required."), Buffer.GetSize(), sizeof(ECbFieldType) + Source.GetSize())
773 Объявляет — const ECbFieldType SerializedType = GetType();
774 Вызывает Buffer.CopyFrom(MakeMemoryView(&SerializedType, 1)).CopyFrom(Source)
```

<a id="sym-1202549"></a>

## FCbObjectView::CopyTo

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 777 · function

```
void FCbObjectView::CopyTo(FArchive & Ar) const
```

AST · строки 777–784

```
779 Вызывает check(Ar.IsSaving())
780 Объявляет — const FMemoryView Source = GetValueView();
781 Объявляет — ECbFieldType SerializedType = GetType();
782 Вызывает Ar.Serialize(&SerializedType, sizeof(SerializedType))
783 Вызывает Ar.Serialize(const_cast<void*>(Source.GetData()), static_cast<int64>(Source.GetSize()))
```

<a id="sym-1202550"></a>

## TCbFieldIterator::operator ++

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 789 · function

```
TCbFieldIterator<FieldType> & TCbFieldIterator::operator ++()
```

Границы Ctags · строки 789–799

```
791 Объявляет — const void* const ValueEnd = FieldType::GetValueEnd();
792 Объявляет — const int64 AtEndMask = int64(ValueEnd == FieldsEnd) - 1;
793 Объявляет — const ECbFieldType NextType = ECbFieldType(int64(FieldType::GetTypeWithFlags()) & AtEndMask);
794 Объявляет — const void* const NextField = reinterpret_cast<const void*>(int64(ValueEnd) & AtEndMask);
795 Объявляет — const void* const NextFieldsEnd = reinterpret_cast<const void*>(int64(FieldsEnd) & AtEndMask);
796 Вызывает FieldType::Assign(NextField, NextType)
797 Записывает в FieldsEnd значение NextFieldsEnd
798 Возвращает *this
```

<a id="sym-1202551"></a>

## TCbFieldIterator::GetRangeSize

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 802 · function

```
uint64 TCbFieldIterator::GetRangeSize() const
```

AST · строки 802–818

```
804 Объявляет — FMemoryView View;
805 Если (TryGetRangeView(View))
807   Возвращает View.GetSize()
809 Иначе
811   Объявляет — uint64 Size = 0;
812   Цикл — for (TCbFieldIterator It(*this); It; ++It)
814     Обновляет Size операцией += с It.GetSize()
816   Возвращает Size
```

<a id="sym-1202552"></a>

## TCbFieldIterator::GetRangeHash

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 821 · function

```
FIoHash TCbFieldIterator::GetRangeHash() const
```

AST · строки 821–826

```
823 Объявляет — FIoHashBuilder Hash;
824 Вызывает AppendRangeHash(Hash)
825 Возвращает Hash.Finalize()
```

<a id="sym-1202553"></a>

## TCbFieldIterator::AppendRangeHash

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 829 · function

```
void TCbFieldIterator::AppendRangeHash(FIoHashBuilder & Builder) const
```

AST · строки 829–843

```
831 Объявляет — FMemoryView View;
832 Если (TryGetRangeView(View))
834   Вызывает Builder.Update(View)
836 Иначе
838   Цикл — for (TCbFieldIterator It(*this); It; ++It)
840     Вызывает It.AppendHash(Builder)
```

<a id="sym-1202554"></a>

## TCbFieldIterator::CopyRangeTo

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 846 · function

```
void TCbFieldIterator::CopyRangeTo(FMutableMemoryView InBuffer) const
```

AST с фрагментами · строки 846–865

```
848 Объявляет — FMemoryView Source;
849 Если (TryGetRangeView(Source))
851   Вызывает checkf(InBuffer.GetSize() == Source.GetSize(), TEXT("Buffer is %" UINT64_FMT " bytes but %" UINT64_FMT " is required."), InBuffer.GetSize(), Source.GetSize())
854   Вызывает InBuffer.CopyFrom(Source)
856 Иначе
858   Цикл — for (TCbFieldIterator It(*this); It; ++It)
860     Объявляет — const uint64 Size = It.GetSize();
861     Вызывает It.CopyTo(InBuffer.Left(Size))
862     Обновляет InBuffer операцией += с Size
```

<a id="sym-1202555"></a>

## TCbFieldIterator::CopyRangeTo

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 868 · function

```
void TCbFieldIterator::CopyRangeTo(FArchive & Ar) const
```

AST · строки 868–883

```
870 Вызывает check(Ar.IsSaving())
871 Объявляет — FMemoryView Source;
872 Если (TryGetRangeView(Source))
874   Вызывает Ar.Serialize(const_cast<void*>(Source.GetData()), static_cast<int64>(Source.GetSize()))
876 Иначе
878   Цикл — for (TCbFieldIterator It(*this); It; ++It)
880     Вызывает It.CopyTo(Ar)
```

<a id="sym-1202556"></a>

## TCbFieldIterator::IterateRangeAttachments

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 886 · function

```
void TCbFieldIterator::IterateRangeAttachments(FCbFieldVisitor Visitor) const
```

AST · строки 886–910

```
889 Если (FCbFieldType::HasFieldType(FieldType::GetTypeWithFlags()))
891   Цикл — for (TCbFieldIterator It(*this); It; ++It)
893     Если (FCbFieldType::MayContainAttachments(It.GetTypeWithFlags()))
895       Вызывает It.IterateAttachments(Visitor)
900 Иначе
902   Если (FCbFieldType::MayContainAttachments(FieldType::GetTypeWithFlags()))
904     Цикл — for (TCbFieldIterator It(*this); It; ++It)
906       Вызывает It.IterateAttachments(Visitor)
```

<a id="sym-1202557"></a>

## FCbFieldIterator::CloneRange

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 917 · function

```
FCbFieldIterator FCbFieldIterator::CloneRange(const FCbFieldViewIterator & It)
```

AST · строки 917–930

```
919 Объявляет — FMemoryView View;
920 Если (It.TryGetRangeView(View))
922   Возвращает MakeRange(FSharedBuffer::Clone(View))
924 Иначе
926   Объявляет — FUniqueBuffer Buffer = FUniqueBuffer::Alloc(It.GetRangeSize());
927   Вызывает It.CopyRangeTo(Buffer)
928   Возвращает MakeRange(Buffer.MoveToShared())
```

<a id="sym-1202558"></a>

## FCbField::GetBuffer

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 934 · function

```
FCompositeBuffer FCbField::GetBuffer() const
```

AST · строки 934–947

```
936 Объявляет — FMemoryView View;
937 Если (TryGetView(View))
939   Возвращает FCompositeBuffer(FSharedBuffer::MakeView(View, GetOuterBuffer()))
941 Иначе
943   Объявляет — const ECbFieldType SerializedType = FCbFieldType::GetSerializedType(GetTypeWithFlags());
944   Возвращает FCompositeBuffer(MakeSharedBufferFromArray(TArray<ECbFieldType, TInlineAllocator<1>>{SerializedType}), FSharedBuffer::MakeView(GetViewNoType(), GetOuterBuffer()))
```

<a id="sym-1202559"></a>

## FCbArray::GetBuffer

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 949 · function

```
FCompositeBuffer FCbArray::GetBuffer() const
```

AST · строки 949–961

```
951 Объявляет — FMemoryView View;
952 Если (TryGetView(View))
954   Возвращает FCompositeBuffer(FSharedBuffer::MakeView(View, GetOuterBuffer()))
956 Иначе
958   Возвращает FCompositeBuffer(MakeSharedBufferFromArray(TArray<ECbFieldType, TInlineAllocator<1>>{GetType()}), FSharedBuffer::MakeView(GetValueView(), GetOuterBuffer()))
```

<a id="sym-1202560"></a>

## FCbObject::GetBuffer

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 963 · function

```
FCompositeBuffer FCbObject::GetBuffer() const
```

AST · строки 963–975

```
965 Объявляет — FMemoryView View;
966 Если (TryGetView(View))
968   Возвращает FCompositeBuffer(FSharedBuffer::MakeView(View, GetOuterBuffer()))
970 Иначе
972   Возвращает FCompositeBuffer(MakeSharedBufferFromArray(TArray<ECbFieldType, TInlineAllocator<1>>{GetType()}), FSharedBuffer::MakeView(GetValueView(), GetOuterBuffer()))
```

<a id="sym-1202561"></a>

## UE::CompactBinary::Private::ReferenceDebugTypes

Source/Runtime/Core/Private/Serialization/CompactBinary.cpp, строка 983 · function

```
FORCENOINLINE void UE::CompactBinary::Private::ReferenceDebugTypes(FDebugCb *,FDebugCbObject *,FDebugCbUniformObject *,FDebugCbArray *,FDebugCbUniformArray *,FDebugCbBinary *,FDebugCbString *,FDebugCbIntegerPositive *,FDebugCbIntegerNegative *,FDebugCbFloat32 *,FDebugCbFloat64 *,FDebugCbObjectAttachment *,FDebugCbBinaryAttachment *,FDebugCbHash *,FDebugCbUuid *,FDebugCbDateTime *,FDebugCbTimeSpan *,FDebugCbObjectId *,FDebugCbCustomById *,FDebugCbCustomByName *)
```

AST · строки 983–1005

```
1004 Пустое тело функции.
```

<a id="sym-1202562"></a>

## TryLoadAttachmentFromArchive

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 16 · function

```
bool TryLoadAttachmentFromArchive(FCbAttachment & OutAttachment,FCbField && Field,FArchive & Ar,FCbBufferAllocator Allocator)
```

AST · строки 16–65

```
18 Если (const FCbObjectView Object = Field.AsObjectView(); !Field.HasError())
21   Если (!Object)
23     Записывает в OutAttachment значение FCbAttachment(FCbObject(), FCbObject().GetHash())
24     Возвращает true
27 Иначе
27   Если (const FIoHash ObjectHash = Field.AsObjectAttachment(); !Field.HasError())
30     Записывает в Field значение LoadCompactBinary(Ar, Allocator)
31     Если (Field.IsObject())
33       Записывает в OutAttachment значение FCbAttachment(MoveTemp(Field).AsObject(), ObjectHash)
34       Возвращает true
37   Иначе
37     Если (const FIoHash BinaryHash = Field.AsBinaryAttachment(); !Field.HasError())
40       Записывает в Field значение LoadCompactBinary(Ar, Allocator)
41       Если (FSharedBuffer Buffer = Field.AsBinary(); !Field.HasError())
43         Записывает в OutAttachment значение FCbAttachment(FCompositeBuffer(MoveTemp(Buffer)), BinaryHash)
44         Возвращает true
47     Иначе
47       Если (Field.IsBinary())
49         Объявляет — FSharedBuffer Buffer = MoveTemp(Field).AsBinary();
50         Если (Buffer.GetSize() == 0)
53           Записывает в OutAttachment значение FCbAttachment(FCompositeBuffer(MoveTemp(Buffer)))
54           Возвращает true
56         Иначе
56           Если (FCompressedBuffer CompressedBuffer{FCompressedBuffer::FromCompressed(MoveTemp(Buffer))})
59             Записывает в OutAttachment значение FCbAttachment(MoveTemp(CompressedBuffer))
60             Возвращает true
63 Вызывает Ar.SetError()
64 Возвращает false
```

<a id="sym-1202563"></a>

## FCbAttachment::FObjectValue::FObjectValue

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 67 · function

```
FCbAttachment::FObjectValue::FObjectValue(FCbObject && InObject,const FIoHash * const InHash)
```

Границы Ctags · строки 67–87

```
69 Объявляет — FMemoryView View;
70 Если (!InObject.IsOwned() || !InObject.TryGetView(View))
72   Записывает в Object значение FCbObject::Clone(InObject)
74 Иначе
76   Записывает в Object значение MoveTemp(InObject)
78 Если (InHash)
80   Вызывает checkSlow(*InHash == Object.GetHash())
81   Записывает в Hash значение *InHash
83 Иначе
85   Записывает в Hash значение Object.GetHash()
```

<a id="sym-1202564"></a>

## FCbAttachment::GetHash

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 89 · function

```
FIoHash FCbAttachment::GetHash() const
```

AST · строки 89–107

```
91 Если (const FCompressedBinaryValue* CompressedValue = Value.TryGet<FCompressedBinaryValue>())
93   Возвращает CompressedValue->Hash
95 Иначе
95   Если (const FBinaryValue* BinaryValue = Value.TryGet<FBinaryValue>())
97     Возвращает BinaryValue->Hash
99   Иначе
99     Если (const FObjectValue* ObjectValue = Value.TryGet<FObjectValue>())
101       Возвращает ObjectValue->Hash
103     Иначе
105       Возвращает FIoHash::Zero
```

<a id="sym-1202565"></a>

## FCbAttachment::TryLoad

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 109 · function

```
bool FCbAttachment::TryLoad(FCbFieldIterator & Fields)
```

AST · строки 109–162

```
111 Если (const FCbObjectView Object = Fields.AsObjectView(); !Fields.HasError())
114   Если (!Object)
116     Вызывает Value.Emplace<FObjectValue>(FCbObject(), nullptr)
117     Операция — ++Fields
118     Возвращает true
121 Иначе
121   Если (const FIoHash ObjectHash = Fields.AsObjectAttachment(); !Fields.HasError())
124     Операция — ++Fields
125     Если (Fields.IsObject())
127       Вызывает Value.Emplace<FObjectValue>(Fields.AsObject(), &ObjectHash)
128       Операция — ++Fields
129       Возвращает true
132   Иначе
132     Если (const FIoHash BinaryHash = Fields.AsBinaryAttachment(); !Fields.HasError())
135       Операция — ++Fields
136       Если (FSharedBuffer Buffer = Fields.AsBinary(); !Fields.HasError())
138         Вызывает Value.Emplace<FBinaryValue>(MoveTemp(Buffer), BinaryHash)
139         Операция — ++Fields
140         Возвращает true
143     Иначе
143       Если (Fields.IsBinary())
145         Объявляет — FSharedBuffer Buffer = Fields.AsBinary();
146         Если (Buffer.GetSize() == 0)
149           Вызывает Value.Emplace<FBinaryValue>(MoveTemp(Buffer))
150           Операция — ++Fields
151           Возвращает true
153         Иначе
153           Если (FCompressedBuffer CompressedBuffer{FCompressedBuffer::FromCompressed(MoveTemp(Buffer))})
156             Вызывает Value.Emplace<FCompressedBinaryValue>(MoveTemp(CompressedBuffer))
157             Операция — ++Fields
158             Возвращает true
161 Возвращает false
```

<a id="sym-1202566"></a>

## FCbAttachment::TryLoad

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 164 · function

```
bool FCbAttachment::TryLoad(FArchive & Ar,FCbBufferAllocator Allocator)
```

AST · строки 164–168

```
166 Объявляет — FCbField Field = LoadCompactBinary(Ar, Allocator);
167 Возвращает TryLoadAttachmentFromArchive(*this, MoveTemp(Field), Ar, Allocator)
```

<a id="sym-1202567"></a>

## FCbAttachment::Save

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 170 · function

```
void FCbAttachment::Save(FCbWriter & Writer) const
```

AST с фрагментами · строки 170–196

```
172 Если (const FObjectValue* ObjectValue = Value.TryGet<FObjectValue>())
174   Если (ObjectValue->Object)
176     Вызывает Writer.AddObjectAttachment(ObjectValue->Hash)
178   Вызывает Writer.AddObject(ObjectValue->Object)
180 Иначе
180   Если (const FBinaryValue* BinaryValue = Value.TryGet<FBinaryValue>())
182     Если (BinaryValue->Buffer.GetSize() > 0)
184       Вызывает Writer.AddBinaryAttachment(BinaryValue->Hash)
186     Вызывает Writer.AddBinary(BinaryValue->Buffer)
188   Иначе
188     Если (const FCompressedBinaryValue* CompressedValue = Value.TryGet<FCompressedBinaryValue>())
190       Вызывает Writer.AddBinary(CompressedValue->Buffer.GetCompressed())
192     Иначе
194       Вызывает checkf(false, TEXT("Null attachments cannot be serialized."))
```

<a id="sym-1202568"></a>

## FCbAttachment::Save

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 198 · function

```
void FCbAttachment::Save(FArchive & Ar) const
```

AST · строки 198–203

```
200 Объявляет — FCbWriter Writer;
201 Вызывает Save(Writer)
202 Вызывает Writer.Save(Ar)
```

<a id="sym-1202569"></a>

## FCbPackage::SetObject

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 207 · function

```
void FCbPackage::SetObject(FCbObject InObject,const FIoHash * InObjectHash,FAttachmentResolver * InResolver)
```

AST · строки 207–231

```
209 Если (InObject)
211   Записывает в Object значение InObject.IsOwned() ? MoveTemp(InObject) : FCbObject::Clone(InObject)
212   Если (InObjectHash)
214     Записывает в ObjectHash значение *InObjectHash
215     Вызывает checkSlow(ObjectHash == Object.GetHash())
217   Иначе
219     Записывает в ObjectHash значение Object.GetHash()
221   Если (InResolver)
223     Вызывает GatherAttachments(Object, *InResolver)
226 Иначе
228   Вызывает Object.Reset()
229   Вызывает ObjectHash.Reset()
```

<a id="sym-1202570"></a>

## FCbPackage::AddAttachment

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 233 · function

```
void FCbPackage::AddAttachment(const FCbAttachment & Attachment,FAttachmentResolver * Resolver)
```

AST · строки 233–252

```
235 Если (!Attachment.IsNull())
237   Объявляет — const int32 Index = Algo::LowerBound(Attachments, Attachment);
238   Если (Attachments.IsValidIndex(Index) && Attachments[Index] == Attachment)
240     Объявляет — FCbAttachment& Existing = Attachments[Index];
241     Записывает в Existing значение Attachment
243   Иначе
245     Вызывает Attachments.Insert(Attachment, Index)
247   Если (Attachment.IsObject() && Resolver)
249     Вызывает GatherAttachments(Attachment.AsObject(), *Resolver)
```

<a id="sym-1202571"></a>

## FCbPackage::RemoveAttachment

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 254 · function

```
int32 FCbPackage::RemoveAttachment(const FIoHash & Hash)
```

AST · строки 254–263

```
256 Объявляет — const int32 Index = Algo::BinarySearchBy(Attachments, Hash, &FCbAttachment::GetHash);
257 Если (Attachments.IsValidIndex(Index))
259   Вызывает Attachments.RemoveAt(Index)
260   Возвращает 1
262 Возвращает 0
```

<a id="sym-1202572"></a>

## FCbPackage::Equals

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 265 · function

```
bool FCbPackage::Equals(const FCbPackage & Package) const
```

AST · строки 265–268

```
267 Возвращает ObjectHash == Package.ObjectHash && Attachments == Package.Attachments
```

<a id="sym-1202573"></a>

## FCbPackage::FindAttachment

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 270 · function

```
const FCbAttachment * FCbPackage::FindAttachment(const FIoHash & Hash) const
```

AST · строки 270–274

```
272 Объявляет — const int32 Index = Algo::BinarySearchBy(Attachments, Hash, &FCbAttachment::GetHash);
273 Возвращает Attachments.IsValidIndex(Index) ? &Attachments[Index] : nullptr
```

<a id="sym-1202574"></a>

## FCbPackage::GatherAttachments

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 276 · function

```
void FCbPackage::GatherAttachments(const FCbObject & Value,FAttachmentResolver Resolver)
```

AST · строки 276–293

```
278 Вызывает Value.IterateAttachments([this, &Resolver](FCbFieldView Field) { const FIoHash& Hash = Field.AsAttachment(); if (FSharedBuffer Buffer = Resolver(Hash)) { if (Field.IsObjectAttachment()) { AddAttachment(FCbAttachment(FCbObject(MoveTemp(Buffer)), Hash), &Resolver); } else { AddAttachment(FCbAttachment(MoveTemp(Buffer))); } } })
```

<a id="sym-1202575"></a>

## FCbPackage::GatherAttachments::__anon609713100102

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 279 · function

```
FCbPackage::GatherAttachments::__anon609713100102(FCbFieldView Field)
```

Лямбда AST · строки 279–292

```
278 Захват лямбды — [this, &Resolver]
280 Объявляет — const FIoHash& Hash = Field.AsAttachment();
281 Если (FSharedBuffer Buffer = Resolver(Hash))
283   Если (Field.IsObjectAttachment())
285     Вызывает AddAttachment(FCbAttachment(FCbObject(MoveTemp(Buffer)), Hash), &Resolver)
287   Иначе
289     Вызывает AddAttachment(FCbAttachment(MoveTemp(Buffer)))
```

<a id="sym-1202576"></a>

## FCbPackage::TryLoad

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 295 · function

```
bool FCbPackage::TryLoad(FCbFieldIterator & Fields)
```

AST · строки 295–328

```
297 Записывает в *this значение FCbPackage()
298 Цикл с условием — while (Fields)
300   Если (Fields.IsNull())
302     Операция — ++Fields
303     Возвращает true
305   Иначе
305     Если (FIoHash Hash = Fields.AsHash(); !Fields.HasError() && !Fields.IsAttachment())
307       Операция — ++Fields
308       Записывает в Object значение Fields.AsObject()
309       Вызывает Object.MakeOwned()
310       Записывает в ObjectHash значение Hash
311       Если (Fields.HasError())
313         Возвращает false
315       Операция — ++Fields
317     Иначе
319       Объявляет — FCbAttachment Attachment;
320       Если (!Attachment.TryLoad(Fields))
322         Возвращает false
324       Вызывает AddAttachment(Attachment)
327 Возвращает false
```

<a id="sym-1202577"></a>

## FCbPackage::TryLoad

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 330 · function

```
bool FCbPackage::TryLoad(FArchive & Ar,FCbBufferAllocator Allocator)
```

AST · строки 330–366

```
332 Записывает в *this значение FCbPackage()
333 Цикл — for (;;)
335   Объявляет — FCbField Field = LoadCompactBinary(Ar, Allocator);
336   Если (!Field)
338     Вызывает Ar.SetError()
339     Возвращает false
342   Если (Field.IsNull())
344     Возвращает true
346   Иначе
346     Если (FIoHash Hash = Field.AsHash(); !Field.HasError() && !Field.IsAttachment())
348       Записывает в Field значение LoadCompactBinary(Ar, Allocator)
349       Записывает в Object значение MoveTemp(Field).AsObject()
350       Записывает в ObjectHash значение Hash
351       Если (Field.HasError())
353         Возвращает false
356     Иначе
358       Объявляет — FCbAttachment Attachment;
359       Если (!TryLoadAttachmentFromArchive(Attachment, MoveTemp(Field), Ar, Allocator))
361         Возвращает false
363       Вызывает AddAttachment(Attachment)
```

<a id="sym-1202578"></a>

## FCbPackage::Save

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 368 · function

```
void FCbPackage::Save(FCbWriter & Writer) const
```

AST · строки 368–380

```
370 Если (Object)
372   Вызывает Writer.AddHash(ObjectHash)
373   Вызывает Writer.AddObject(Object)
375 Перебор — for (const FCbAttachment& Attachment : Attachments)
377   Вызывает Attachment.Save(Writer)
379 Вызывает Writer.AddNull()
```

<a id="sym-1202579"></a>

## FCbPackage::Save

Source/Runtime/Core/Private/Serialization/CompactBinaryPackage.cpp, строка 382 · function

```
void FCbPackage::Save(FArchive & Ar) const
```

AST · строки 382–387

```
384 Объявляет — FCbWriter Writer;
385 Вызывает Save(Writer)
386 Вызывает Writer.Save(Ar)
```

<a id="sym-1202580"></a>

## UE::Serialization::Private::AppendQuotedJsonString

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 104 · function

```
void UE::Serialization::Private::AppendQuotedJsonString(TStringBuilderBase<CharType> & Builder,FUtf8StringView Value)
```

AST · строки 104–136

```
106 Операция — using FConstants = TCbJsonWriterConstants<CharType>;
107 Объявляет — const FAsciiSet EscapeSet("\\\"\b\f\n\r\t" "\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f" "\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f");
110 Операция — Builder << '\"'
111 Цикл с условием — while (!Value.IsEmpty())
113   Объявляет — FUtf8StringView Verbatim = FAsciiSet::FindPrefixWithout(Value, EscapeSet);
114   Операция — Builder << Verbatim
115   Вызывает Value.RightChopInline(Verbatim.Len())
116   Объявляет — FUtf8StringView Escape = FAsciiSet::FindPrefixWith(Value, EscapeSet);
117   Перебор — for (UTF8CHAR Char : Escape)
119     Выбор ветви — switch (Char)
121       Ветка UTF8CHAR('\\')
121         Операция — Builder << FConstants::EscapeBackslash
121         Выходит из ближайшего цикла или switch — break;
122       Ветка UTF8CHAR('\"')
122         Операция — Builder << FConstants::EscapeDoubleQuote
122         Выходит из ближайшего цикла или switch — break;
123       Ветка UTF8CHAR('\b')
123         Операция — Builder << FConstants::EscapeBell
123         Выходит из ближайшего цикла или switch — break;
124       Ветка UTF8CHAR('\f')
124         Операция — Builder << FConstants::EscapeFormFeed
124         Выходит из ближайшего цикла или switch — break;
125       Ветка UTF8CHAR('\n')
125         Операция — Builder << FConstants::EscapeLineFeed
125         Выходит из ближайшего цикла или switch — break;
126       Ветка UTF8CHAR('\r')
126         Операция — Builder << FConstants::EscapeCarriageReturn
126         Выходит из ближайшего цикла или switch — break;
127       Ветка UTF8CHAR('\t')
127         Операция — Builder << FConstants::EscapeTab
127         Выходит из ближайшего цикла или switch — break;
128       Ветка default
129         Вызывает Builder.Appendf(FConstants::FormatEscapeUnicode4, uint32(Char))
130         Выходит из ближайшего цикла или switch — break;
133   Вызывает Value.RightChopInline(Escape.Len())
135 Операция — Builder << '\"'
```

<a id="sym-1202581"></a>

## UE::Serialization::Private::AppendQuotedJsonString

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 138 · prototype

```
void UE::Serialization::Private::AppendQuotedJsonString(FUtf8StringBuilderBase & Builder,FUtf8StringView Value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 698](symbols-1203.md#sym-1202614)

<a id="sym-1202582"></a>

## UE::Serialization::Private::AppendQuotedJsonString

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 139 · prototype

```
void UE::Serialization::Private::AppendQuotedJsonString(FWideStringBuilderBase & Builder,FUtf8StringView Value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 698](symbols-1203.md#sym-1202614)

<a id="sym-1202583"></a>

## UE::Serialization::Private::LogFieldTooLargeForArrayWarning

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 148 · function

```
void UE::Serialization::Private::LogFieldTooLargeForArrayWarning(uint64 ArraySize)
```

AST · строки 148–151

```
150 Вызывает UE_LOGFMT(LogSerialization, Warning, "Attempting to load a FCbFieldView that has too many elements ({ArraySize}) to fit in TArray.", ArraySize)
```

<a id="sym-1202584"></a>

## MeasureCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 157 · function

```
uint64 MeasureCompactBinary(FMemoryView View,ECbFieldType Type)
```

AST · строки 157–161

```
159 Объявляет — uint64 Size;
160 Возвращает TryMeasureCompactBinary(View, Type, Size, Type) ? Size : 0
```

<a id="sym-1202585"></a>

## TryMeasureCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 165 · function

```
bool TryMeasureCompactBinary(FMemoryView View,ECbFieldType & OutType,uint64 & OutSize,ECbFieldType Type)
```

AST · строки 165–302

```
167 Объявляет — uint64 Size = 0;
169 Если (FCbFieldType::HasFieldType(Type))
171   Если (View.GetSize() == 0)
173     Записывает в OutType значение ECbFieldType::None
174     Записывает в OutSize значение 1
175     Возвращает false
178   Записывает в Type значение *static_cast<const ECbFieldType*>(View.GetData())
179   Обновляет View операцией += с 1
180   Обновляет Size операцией += с 1
183 Объявляет — bool bDynamicSize = false;
184 Объявляет — uint64 FixedSize = 0;
185 Выбор ветви — switch (FCbFieldType::GetType(Type))
187   Ветка ECbFieldType::Null
188     Выходит из ближайшего цикла или switch — break;
189   Ветка ECbFieldType::Object
190   Ветка ECbFieldType::UniformObject
191   Ветка ECbFieldType::Array
192   Ветка ECbFieldType::UniformArray
193   Ветка ECbFieldType::Binary
194   Ветка ECbFieldType::String
195   Ветка ECbFieldType::IntegerPositive
196   Ветка ECbFieldType::IntegerNegative
197   Ветка ECbFieldType::CustomById
198   Ветка ECbFieldType::CustomByName
199     Записывает в bDynamicSize значение true
200     Выходит из ближайшего цикла или switch — break;
201   Ветка ECbFieldType::Float32
202     Записывает в FixedSize значение 4
203     Выходит из ближайшего цикла или switch — break;
204   Ветка ECbFieldType::Float64
205     Записывает в FixedSize значение 8
206     Выходит из ближайшего цикла или switch — break;
207   Ветка ECbFieldType::BoolFalse
208   Ветка ECbFieldType::BoolTrue
209     Выходит из ближайшего цикла или switch — break;
210   Ветка ECbFieldType::ObjectAttachment
211   Ветка ECbFieldType::BinaryAttachment
212   Ветка ECbFieldType::Hash
213     Записывает в FixedSize значение 20
214     Выходит из ближайшего цикла или switch — break;
215   Ветка ECbFieldType::Uuid
216     Записывает в FixedSize значение 16
217     Выходит из ближайшего цикла или switch — break;
218   Ветка ECbFieldType::DateTime
219   Ветка ECbFieldType::TimeSpan
220     Записывает в FixedSize значение 8
221     Выходит из ближайшего цикла или switch — break;
222   Ветка ECbFieldType::ObjectId
223     Записывает в FixedSize значение 12
224     Выходит из ближайшего цикла или switch — break;
225   Ветка ECbFieldType::None
226   Ветка default
227     Записывает в OutType значение ECbFieldType::None
228     Записывает в OutSize значение 0
229     Возвращает false
232 Записывает в OutType значение Type
234 Если (FCbFieldType::HasFieldName(Type))
236   Если (View.GetSize() == 0)
238     Записывает в OutSize значение Size + 1
239     Возвращает false
242   Объявляет — uint32 NameLenByteCount = MeasureVarUInt(View.GetData());
243   Если (View.GetSize() < NameLenByteCount)
245     Записывает в OutSize значение Size + NameLenByteCount
246     Возвращает false
249   Объявляет — const uint64 NameLen = ReadVarUInt(View.GetData(), NameLenByteCount);
250   Объявляет — const uint64 NameSize = NameLen + NameLenByteCount;
252   Если (bDynamicSize && View.GetSize() < NameSize)
254     Записывает в OutSize значение Size + NameSize
255     Возвращает false
258   Обновляет View операцией += с NameSize
259   Обновляет Size операцией += с NameSize
262 Выбор ветви — switch (FCbFieldType::GetType(Type))
264   Ветка ECbFieldType::Object
265   Ветка ECbFieldType::UniformObject
266   Ветка ECbFieldType::Array
267   Ветка ECbFieldType::UniformArray
268   Ветка ECbFieldType::Binary
269   Ветка ECbFieldType::String
270   Ветка ECbFieldType::CustomById
271   Ветка ECbFieldType::CustomByName
272     Если (View.GetSize() == 0)
274       Записывает в OutSize значение Size + 1
275       Возвращает false
277     Иначе
279       Объявляет — uint32 ValueSizeByteCount = MeasureVarUInt(View.GetData());
280       Если (View.GetSize() < ValueSizeByteCount)
282         Записывает в OutSize значение Size + ValueSizeByteCount
283         Возвращает false
285       Объявляет — const uint64 ValueSize = ReadVarUInt(View.GetData(), ValueSizeByteCount);
286       Записывает в OutSize значение Size + ValueSize + ValueSizeByteCount
287       Возвращает true
289   Ветка ECbFieldType::IntegerPositive
290   Ветка ECbFieldType::IntegerNegative
291     Если (View.GetSize() == 0)
293       Записывает в OutSize значение Size + 1
294       Возвращает false
296     Записывает в OutSize значение Size + MeasureVarUInt(View.GetData())
297     Возвращает true
298   Ветка default
299     Записывает в OutSize значение Size + FixedSize
300     Возвращает true
```

<a id="sym-1202586"></a>

## LoadCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 306 · function

```
FCbField LoadCompactBinary(FArchive & Ar,FCbBufferAllocator Allocator)
```

Возвращает результат LoadAndValidateCompactBinary с аргументами Ar, Allocator, ECbValidateMode::Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает LoadAndValidateCompactBinary(Ar, Allocator, ECbValidateMode::Default)
```

<a id="sym-1202587"></a>

## LoadAndValidateCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 311 · function

```
FCbField LoadAndValidateCompactBinary(FArchive & Ar,FCbBufferAllocator Allocator,ECbValidateMode ValidateMode)
```

AST с фрагментами · строки 311–350

```
313 Объявляет — TArray<uint8, TInlineAllocator<64>> HeaderBytes;
314 Объявляет — ECbFieldType FieldType;
315 Объявляет — uint64 FieldSize = 1;
317 Цикл — for (const int64 StartPos = Ar.Tell(); !Ar.IsError() && FieldSize > 0;)
320   Объявляет — const int32 ReadSize = int32(FieldSize - HeaderBytes.Num());
321   Объявляет — const int32 ReadOffset = HeaderBytes.AddUninitialized(ReadSize);
322   Вызывает Ar.Serialize(HeaderBytes.GetData() + ReadOffset, ReadSize)
324   Если (!Ar.IsError() && TryMeasureCompactBinary(MakeMemoryView(HeaderBytes), FieldType, FieldSize))
326     Если (FieldSize <= uint64(Ar.TotalSize() - StartPos))
328       Объявляет — FUniqueBuffer Buffer = Allocator(FieldSize);
329       Вызывает checkf(Buffer.GetSize() == FieldSize, TEXT("Allocator returned a buffer of size %" UINT64_FMT " bytes " "when %" UINT64_FMT " bytes were requested."), Buffer.GetSize(), FieldSize)
332       Объявляет — FMutableMemoryView TailView = Buffer.GetView().CopyFrom(MakeMemoryView(HeaderBytes));
333       Если (!TailView.IsEmpty())
336         Вызывает Ar.Serialize(TailView.GetData(), static_cast<int64>(TailView.GetSize()))
339       Если (!Ar.IsError() && (ValidateMode == ECbValidateMode::None || ValidateCompactBinary(Buffer, ValidateMode) == ECbValidateError::None))
341         Возвращает FCbField(Buffer.MoveToShared())
344     Выходит из ближайшего цикла или switch — break;
348 Вызывает Ar.SetError()
349 Возвращает FCbField()
```

<a id="sym-1202588"></a>

## LoadCompactBinaryView

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 352 · function

```
FCbFieldView LoadCompactBinaryView(FArchive & Ar,FCbMemoryAllocator Allocator)
```

Возвращает результат LoadAndValidateCompactBinaryView с аргументами Ar, Allocator, ECbValidateMode::Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает LoadAndValidateCompactBinaryView(Ar, Allocator, ECbValidateMode::Default)
```

<a id="sym-1202589"></a>

## LoadAndValidateCompactBinaryView

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 357 · function

```
FCbFieldView LoadAndValidateCompactBinaryView(FArchive & Ar,FCbMemoryAllocator Allocator,ECbValidateMode ValidateMode)
```

AST с фрагментами · строки 357–396

```
359 Объявляет — TArray<uint8, TInlineAllocator<64>> HeaderBytes;
360 Объявляет — ECbFieldType FieldType;
361 Объявляет — uint64 FieldSize = 1;
363 Цикл — for (const int64 StartPos = Ar.Tell(); !Ar.IsError() && FieldSize > 0;)
366   Объявляет — const int32 ReadSize = int32(FieldSize - HeaderBytes.Num());
367   Объявляет — const int32 ReadOffset = HeaderBytes.AddUninitialized(ReadSize);
368   Вызывает Ar.Serialize(HeaderBytes.GetData() + ReadOffset, ReadSize)
370   Если (!Ar.IsError() && TryMeasureCompactBinary(MakeMemoryView(HeaderBytes), FieldType, FieldSize))
372     Если (FieldSize <= uint64(Ar.TotalSize() - StartPos))
374       Объявляет — FMutableMemoryView View = Allocator(FieldSize);
375       Вызывает checkf(View.GetSize() == FieldSize, TEXT("Allocator returned a buffer of size %" UINT64_FMT " bytes " "when %" UINT64_FMT " bytes were requested."), View.GetSize(), FieldSize)
378       Объявляет — FMutableMemoryView TailView = View.CopyFrom(MakeMemoryView(HeaderBytes));
379       Если (!TailView.IsEmpty())
382         Вызывает Ar.Serialize(TailView.GetData(), static_cast<int64>(TailView.GetSize()))
385       Если (!Ar.IsError() && (ValidateMode == ECbValidateMode::None || ValidateCompactBinary(View, ValidateMode) == ECbValidateError::None))
387         Возвращает FCbFieldView(View.GetData())
390     Выходит из ближайшего цикла или switch — break;
394 Вызывает Ar.SetError()
395 Возвращает FCbFieldView()
```

<a id="sym-1202590"></a>

## SaveCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 400 · function

```
void SaveCompactBinary(FArchive & Ar,const FCbFieldView & Field)
```

AST · строки 400–404

```
402 Вызывает check(Ar.IsSaving())
403 Вызывает Field.CopyTo(Ar)
```

<a id="sym-1202591"></a>

## SaveCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 406 · function

```
void SaveCompactBinary(FArchive & Ar,const FCbArrayView & Array)
```

AST · строки 406–410

```
408 Вызывает check(Ar.IsSaving())
409 Вызывает Array.CopyTo(Ar)
```

<a id="sym-1202592"></a>

## SaveCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 412 · function

```
void SaveCompactBinary(FArchive & Ar,const FCbObjectView & Object)
```

AST · строки 412–416

```
414 Вызывает check(Ar.IsSaving())
415 Вызывает Object.CopyTo(Ar)
```

<a id="sym-1202593"></a>

## SerializeCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 421 · function

```
FArchive & SerializeCompactBinary(FArchive & Ar,T & Value,ConvertType && Convert)
```

Границы Ctags · строки 421–436

```
423 Если (Ar.IsLoading())
425   Записывает в Value значение Invoke(Forward<ConvertType>(Convert), LoadCompactBinary(Ar))
427 Иначе
427   Если (Ar.IsSaving())
429     Вызывает Value.CopyTo(Ar)
431   Иначе
433     Вызывает checkNoEntry()
435 Возвращает Ar
```

<a id="sym-1202594"></a>

## operator <<

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 438 · function

```
FArchive & operator <<(FArchive & Ar,FCbField & Field)
```

Границы Ctags · строки 438–441

```
440 Возвращает SerializeCompactBinary(Ar, Field, FIdentityFunctor())
```

<a id="sym-1202595"></a>

## operator <<

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 443 · function

```
FArchive & operator <<(FArchive & Ar,FCbArray & Array)
```

Границы Ctags · строки 443–446

```
445 Возвращает SerializeCompactBinary(Ar, Array, [](FCbField&& Field) { return MoveTemp(Field).AsArray(); })
```

<a id="sym-1202596"></a>

## operator <<::__anon9169f0420102

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 445 · function

```
operator <<::__anon9169f0420102(FCbField&& Field)
```

Лямбда AST · строки 445–445

```
445 Захват лямбды — []
445 Возвращает MoveTemp(Field).AsArray()
```

<a id="sym-1202597"></a>

## operator <<

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 448 · function

```
FArchive & operator <<(FArchive & Ar,FCbObject & Object)
```

Границы Ctags · строки 448–451

```
450 Возвращает SerializeCompactBinary(Ar, Object, [](FCbField&& Field) { return MoveTemp(Field).AsObject(); })
```

<a id="sym-1202598"></a>

## operator <<::__anon9169f0420202

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 450 · function

```
operator <<::__anon9169f0420202(FCbField&& Field)
```

Лямбда AST · строки 450–450

```
450 Захват лямбды — []
450 Возвращает MoveTemp(Field).AsObject()
```

<a id="sym-1202599"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 455 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FUtf8StringBuilderBase & OutValue)
```

AST · строки 455–459

```
457 Операция — OutValue << Field.AsString()
458 Возвращает !Field.HasError()
```

<a id="sym-1202600"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 461 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FWideStringBuilderBase & OutValue)
```

AST · строки 461–465

```
463 Операция — OutValue << Field.AsString()
464 Возвращает !Field.HasError()
```

<a id="sym-1202601"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 467 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::FUtf8SharedString & OutString)
```

AST · строки 467–471

```
469 Записывает в OutString значение Field.AsString()
470 Возвращает !Field.HasError()
```

<a id="sym-1202602"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 473 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::FWideSharedString & OutString)
```

AST · строки 473–483

```
475 Объявляет — TWideStringBuilder<512> String;
476 Если (LoadFromCompactBinary(Field, String))
478   Записывает в OutString значение String
479   Возвращает true
481 Вызывает OutString.Reset()
482 Возвращает false
```

<a id="sym-1202603"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 485 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FUtf8String & OutValue)
```

AST · строки 485–489

```
487 Записывает в OutValue значение Field.AsString()
488 Возвращает !Field.HasError()
```

<a id="sym-1202604"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 491 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FWideString & OutValue)
```

AST · строки 491–495

```
493 Записывает в OutValue значение FWideString(Field.AsString())
494 Возвращает !Field.HasError()
```

<a id="sym-1202605"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 497 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FName & OutValue)
```

AST · строки 497–501

```
499 Записывает в OutValue значение FName(Field.AsString())
500 Возвращает !Field.HasError()
```

<a id="sym-1202606"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 503 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FGuid & OutValue)
```

AST · строки 503–507

```
505 Записывает в OutValue значение Field.AsUuid()
506 Возвращает !Field.HasError()
```

<a id="sym-1202607"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 509 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FGuid & OutValue,const FGuid & Default)
```

AST · строки 509–513

```
511 Записывает в OutValue значение Field.AsUuid(Default)
512 Возвращает !Field.HasError()
```

<a id="sym-1202608"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 515 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FDateTime & OutValue)
```

AST · строки 515–519

```
517 Записывает в OutValue значение Field.AsDateTime()
518 Возвращает !Field.HasError()
```

<a id="sym-1202609"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 521 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FDateTime & OutValue,FDateTime Default)
```

AST · строки 521–525

```
523 Записывает в OutValue значение Field.AsDateTime(Default)
524 Возвращает !Field.HasError()
```

<a id="sym-1202610"></a>

## TCbJsonWriter::TCbJsonWriter

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 535 · function

```
TCbJsonWriter::TCbJsonWriter(TStringBuilderBase<CharType> & InBuilder,TStringView<CharType> InLineTerminator=FConstants::LineTerminator,TStringView<CharType> InIndent=FConstants::Tab,TStringView<CharType> InSpace=FConstants::Space)
```

AST · строки 535–545

```
540 Инициализирует — : Builder(InBuilder) , Indent(InIndent) , Space(InSpace)
544 Операция — NewLineAndIndent << InLineTerminator
```

<a id="sym-1202611"></a>

## TCbJsonWriter::WriteField

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 547 · function

```
void TCbJsonWriter::WriteField(FCbFieldView Field)
```

AST · строки 547–675

```
549 Вызывает WriteOptionalComma()
550 Вызывает WriteOptionalNewLine()
552 Если (FUtf8StringView Name = Field.GetName(); !Name.IsEmpty())
554   Вызывает AppendQuotedString(Name)
555   Операция — Builder << ':' << Space
558 Выбор ветви — switch (FCbValue Accessor = Field.GetValue(); Accessor.GetType())
560   Ветка ECbFieldType::Null
561     Операция — Builder << FConstants::Null
562     Выходит из ближайшего цикла или switch — break;
563   Ветка ECbFieldType::Object
564   Ветка ECbFieldType::UniformObject
565     Операция — Builder << '{'
566     Операция — NewLineAndIndent << Indent
567     Записывает в bNeedsNewLine значение true
568     Перебор — for (FCbFieldView It : Field)
570       Вызывает WriteField(It)
572     Вызывает NewLineAndIndent.RemoveSuffix(Indent.Len())
573     Если (bNeedsComma)
575       Вызывает WriteOptionalNewLine()
577     Операция — Builder << '}'
578     Выходит из ближайшего цикла или switch — break;
579   Ветка ECbFieldType::Array
580   Ветка ECbFieldType::UniformArray
581     Операция — Builder << '['
582     Операция — NewLineAndIndent << Indent
583     Записывает в bNeedsNewLine значение true
584     Перебор — for (FCbFieldView It : Field)
586       Вызывает WriteField(It)
588     Вызывает NewLineAndIndent.RemoveSuffix(Indent.Len())
589     Если (bNeedsComma)
591       Вызывает WriteOptionalNewLine()
593     Операция — Builder << ']'
594     Выходит из ближайшего цикла или switch — break;
595   Ветка ECbFieldType::Binary
596     Вызывает AppendBase64String(Accessor.AsBinary())
597     Выходит из ближайшего цикла или switch — break;
598   Ветка ECbFieldType::String
599     Вызывает AppendQuotedString(Accessor.AsString())
600     Выходит из ближайшего цикла или switch — break;
601   Ветка ECbFieldType::IntegerPositive
602     Операция — Builder << Accessor.AsIntegerPositive()
603     Выходит из ближайшего цикла или switch — break;
604   Ветка ECbFieldType::IntegerNegative
605     Операция — Builder << Accessor.AsIntegerNegative()
606     Выходит из ближайшего цикла или switch — break;
607   Ветка ECbFieldType::Float32
608     Вызывает Builder.Appendf(FConstants::FormatFloat32, Accessor.AsFloat32())
609     Выходит из ближайшего цикла или switch — break;
610   Ветка ECbFieldType::Float64
611     Вызывает Builder.Appendf(FConstants::FormatFloat64, Accessor.AsFloat64())
612     Выходит из ближайшего цикла или switch — break;
613   Ветка ECbFieldType::BoolFalse
614     Операция — Builder << FConstants::False
615     Выходит из ближайшего цикла или switch — break;
616   Ветка ECbFieldType::BoolTrue
617     Операция — Builder << FConstants::True
618     Выходит из ближайшего цикла или switch — break;
619   Ветка ECbFieldType::ObjectAttachment
620   Ветка ECbFieldType::BinaryAttachment
621     Операция — Builder << '"' << Accessor.AsAttachment() << '"'
622     Выходит из ближайшего цикла или switch — break;
623   Ветка ECbFieldType::Hash
624     Операция — Builder << '"' << Accessor.AsHash() << '"'
625     Выходит из ближайшего цикла или switch — break;
626   Ветка ECbFieldType::Uuid
627     Операция — Builder << '"' << Accessor.AsUuid() << '"'
628     Выходит из ближайшего цикла или switch — break;
629   Ветка ECbFieldType::DateTime
630     Операция — Builder << '"' << FDateTime(Accessor.AsDateTimeTicks()).ToIso8601() << '"'
631     Выходит из ближайшего цикла или switch — break;
632   Ветка ECbFieldType::TimeSpan
634     Объявляет — const FTimespan Span(Accessor.AsTimeSpanTicks());
635     Если (Span.GetDays() == 0)
637       Операция — Builder << '"' << Span.ToString(TEXT("%h:%m:%s.%n")) << '"'
639     Иначе
641       Операция — Builder << '"' << Span.ToString(TEXT("%d.%h:%m:%s.%n")) << '"'
643     Выходит из ближайшего цикла или switch — break;
645   Ветка ECbFieldType::ObjectId
646     Операция — Builder << '"' << Accessor.AsObjectId() << '"'
647     Выходит из ближайшего цикла или switch — break;
648   Ветка ECbFieldType::CustomById
650     Объявляет — FCbCustomById Custom = Accessor.AsCustomById();
651     Операция — Builder << '{' << Space << FConstants::FieldId << Space
652     Операция — Builder << Custom.Id
653     Операция — Builder << ',' << Space << FConstants::FieldData << Space
654     Вызывает AppendBase64String(Custom.Data)
655     Операция — Builder << Space << '}'
656     Выходит из ближайшего цикла или switch — break;
658   Ветка ECbFieldType::CustomByName
660     Объявляет — FCbCustomByName Custom = Accessor.AsCustomByName();
661     Операция — Builder << '{' << Space << FConstants::FieldName << Space
662     Вызывает AppendQuotedString(Custom.Name)
663     Операция — Builder << ',' << Space << FConstants::FieldData << Space
664     Вызывает AppendBase64String(Custom.Data)
665     Операция — Builder << Space << '}'
666     Выходит из ближайшего цикла или switch — break;
668   Ветка default
669     Вызывает checkNoEntry()
670     Выходит из ближайшего цикла или switch — break;
673 Записывает в bNeedsComma значение true
674 Записывает в bNeedsNewLine значение true
```

<a id="sym-1202612"></a>

## TCbJsonWriter::WriteOptionalComma

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 678 · function

```
void TCbJsonWriter::WriteOptionalComma()
```

AST · строки 678–685

```
680 Если (bNeedsComma)
682   Записывает в bNeedsComma значение false
683   Операция — Builder << ','
```

<a id="sym-1202613"></a>

## TCbJsonWriter::WriteOptionalNewLine

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 687 · function

```
void TCbJsonWriter::WriteOptionalNewLine()
```

AST · строки 687–694

```
689 Если (bNeedsNewLine)
691   Записывает в bNeedsNewLine значение false
692   Операция — Builder << NewLineAndIndent
```

<a id="sym-1202614"></a>

## TCbJsonWriter::AppendQuotedString

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 696 · function

```
void TCbJsonWriter::AppendQuotedString(FUtf8StringView Value)
```

Передаёт управление UE::Serialization::Private::AppendQuotedJsonString с аргументами Builder, Value. Сам вызов записан как отдельная инструкция.

AST · строки 696–699

```
698 Вызывает UE::Serialization::Private::AppendQuotedJsonString(Builder, Value)
```

<a id="sym-1202615"></a>

## TCbJsonWriter::AppendBase64String

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 701 · function

```
void TCbJsonWriter::AppendBase64String(FMemoryView Value)
```

AST с фрагментами · строки 701–715

```
703 Вызывает checkf(Value.GetSize() <= 512 * 1024 * 1024, TEXT("Encoding 512 MiB or larger is not supported. Size: %" UINT64_FMT), Value.GetSize())
705 Объявляет — const uint32 EncodedSize = FBase64::GetEncodedDataSize(uint32(Value.GetSize()));
709 Вызывает Builder.Reserve(Builder.Len() + 2 + EncodedSize)
710 Операция — Builder << '"'
711 Объявляет — const int32 EncodedIndex = Builder.AddUninitialized(int32(EncodedSize));
712 Вызывает FBase64::Encode(static_cast<const uint8*>(Value.GetData()), uint32(Value.GetSize()), reinterpret_cast<CharType*>(Builder.GetData() + EncodedIndex))
714 Операция — Builder << '"'
```

<a id="sym-1202616"></a>

## CompactBinaryToJson

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 726 · function

```
void CompactBinaryToJson(const FCbFieldView & Field,FUtf8StringBuilderBase & Builder)
```

AST · строки 726–730

```
728 Объявляет — TCbJsonWriter<UTF8CHAR> Writer(Builder);
729 Вызывает Writer.WriteField(Field)
```

<a id="sym-1202617"></a>

## CompactBinaryToJson

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 732 · function

```
void CompactBinaryToJson(const FCbFieldView & Field,FWideStringBuilderBase & Builder)
```

AST · строки 732–736

```
734 Объявляет — TCbJsonWriter<WIDECHAR> Writer(Builder);
735 Вызывает Writer.WriteField(Field)
```

<a id="sym-1202618"></a>

## CompactBinaryToJson

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 738 · function

```
void CompactBinaryToJson(const FCbArrayView & Array,FUtf8StringBuilderBase & Builder)
```

AST · строки 738–741

```
740 Вызывает CompactBinaryToJson(Array.AsFieldView(), Builder)
```

<a id="sym-1202619"></a>

## CompactBinaryToJson

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 743 · function

```
void CompactBinaryToJson(const FCbArrayView & Array,FWideStringBuilderBase & Builder)
```

AST · строки 743–746

```
745 Вызывает CompactBinaryToJson(Array.AsFieldView(), Builder)
```

<a id="sym-1202620"></a>

## CompactBinaryToJson

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 748 · function

```
void CompactBinaryToJson(const FCbObjectView & Object,FUtf8StringBuilderBase & Builder)
```

AST · строки 748–751

```
750 Вызывает CompactBinaryToJson(Object.AsFieldView(), Builder)
```

<a id="sym-1202621"></a>

## CompactBinaryToJson

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 753 · function

```
void CompactBinaryToJson(const FCbObjectView & Object,FWideStringBuilderBase & Builder)
```

AST · строки 753–756

```
755 Вызывает CompactBinaryToJson(Object.AsFieldView(), Builder)
```

<a id="sym-1202622"></a>

## CompactBinaryToCompactJson

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 758 · function

```
void CompactBinaryToCompactJson(const FCbFieldView & Field,FUtf8StringBuilderBase & Builder)
```

AST · строки 758–762

```
760 Объявляет — TCbJsonWriter<UTF8CHAR> Writer(Builder, ANSITEXTVIEW(""), ANSITEXTVIEW(""), ANSITEXTVIEW(""));
761 Вызывает Writer.WriteField(Field)
```

<a id="sym-1202623"></a>

## CompactBinaryToCompactJson

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 764 · function

```
void CompactBinaryToCompactJson(const FCbFieldView & Field,FWideStringBuilderBase & Builder)
```

AST · строки 764–768

```
766 Объявляет — TCbJsonWriter<WIDECHAR> Writer(Builder, WIDETEXTVIEW(""), WIDETEXTVIEW(""), WIDETEXTVIEW(""));
767 Вызывает Writer.WriteField(Field)
```

<a id="sym-1202624"></a>

## CompactBinaryToCompactJson

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 770 · function

```
void CompactBinaryToCompactJson(const FCbArrayView & Array,FUtf8StringBuilderBase & Builder)
```

AST · строки 770–773

```
772 Вызывает CompactBinaryToCompactJson(Array.AsFieldView(), Builder)
```

<a id="sym-1202625"></a>

## CompactBinaryToCompactJson

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 775 · function

```
void CompactBinaryToCompactJson(const FCbArrayView & Array,FWideStringBuilderBase & Builder)
```

AST · строки 775–778

```
777 Вызывает CompactBinaryToCompactJson(Array.AsFieldView(), Builder)
```

<a id="sym-1202626"></a>

## CompactBinaryToCompactJson

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 780 · function

```
void CompactBinaryToCompactJson(const FCbObjectView & Object,FUtf8StringBuilderBase & Builder)
```

AST · строки 780–783

```
782 Вызывает CompactBinaryToCompactJson(Object.AsFieldView(), Builder)
```

<a id="sym-1202627"></a>

## CompactBinaryToCompactJson

Source/Runtime/Core/Private/Serialization/CompactBinarySerialization.cpp, строка 785 · function

```
void CompactBinaryToCompactJson(const FCbObjectView & Object,FWideStringBuilderBase & Builder)
```

AST · строки 785–788

```
787 Вызывает CompactBinaryToCompactJson(Object.AsFieldView(), Builder)
```

<a id="sym-1202628"></a>

## AddError

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 29 · function

```
FORCENOINLINE void AddError(ECbValidateError & OutError,const ECbValidateError InError)
```

AST · строки 29–32

```
31 Обновляет OutError операцией |= с InError
```

<a id="sym-1202629"></a>

## ValidateCbFieldType

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 39 · function

```
ECbFieldType ValidateCbFieldType(FMemoryView & View,ECbValidateMode Mode,ECbValidateError & Error,ECbFieldType Type=ECbFieldType::HasFieldType)
```

AST · строки 39–67

```
41 Если (FCbFieldType::HasFieldType(Type))
43   Если (View.GetSize() >= sizeof(ECbFieldType))
45     Записывает в Type значение *static_cast<const ECbFieldType*>(View.GetData())
46     Обновляет View операцией += с sizeof(ECbFieldType)
47     Если (FCbFieldType::HasFieldType(Type))
49       Вызывает AddError(Error, ECbValidateError::InvalidType)
52   Иначе
54     Вызывает AddError(Error, ECbValidateError::OutOfBounds)
55     Вызывает View.Reset()
56     Возвращает ECbFieldType::None
60 Если (FCbFieldType::GetSerializedType(Type) != Type)
62   Вызывает AddError(Error, ECbValidateError::InvalidType)
63   Вызывает View.Reset()
66 Возвращает Type
```

<a id="sym-1202630"></a>

## ValidateCbUInt

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 74 · function

```
uint64 ValidateCbUInt(FMemoryView & View,ECbValidateMode Mode,ECbValidateError & Error)
```

AST · строки 74–93

```
76 Если (View.GetSize() > 0 && View.GetSize() >= MeasureVarUInt(View.GetData()))
78   Объявляет — uint32 ValueByteCount;
79   Объявляет — const uint64 Value = ReadVarUInt(View.GetData(), ValueByteCount);
80   Если (EnumHasAnyFlags(Mode, ECbValidateMode::Format) && ValueByteCount > MeasureVarUInt(Value))
82     Вызывает AddError(Error, ECbValidateError::InvalidInteger)
84   Обновляет View операцией += с ValueByteCount
85   Возвращает Value
87 Иначе
89   Вызывает AddError(Error, ECbValidateError::OutOfBounds)
90   Вызывает View.Reset()
91   Возвращает 0
```

<a id="sym-1202631"></a>

## ValidateCbFloat64

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 100 · function

```
void ValidateCbFloat64(FMemoryView & View,ECbValidateMode Mode,ECbValidateError & Error)
```

AST · строки 100–120

```
102 Если (View.GetSize() >= sizeof(double))
104   Если (EnumHasAnyFlags(Mode, ECbValidateMode::Format))
106     Объявляет — const uint64 RawValue = NETWORK_ORDER64(FPlatformMemory::ReadUnaligned<uint64>(View.GetData()));
107     Объявляет — const double Value = reinterpret_cast<const double&>(RawValue);
108     Если (Value == double(float(Value)))
110       Вызывает AddError(Error, ECbValidateError::InvalidFloat)
113   Обновляет View операцией += с sizeof(double)
115 Иначе
117   Вызывает AddError(Error, ECbValidateError::OutOfBounds)
118   Вызывает View.Reset()
```

<a id="sym-1202632"></a>

## ValidateCbFixedValue

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 127 · function

```
FMemoryView ValidateCbFixedValue(FMemoryView & View,ECbValidateMode Mode,ECbValidateError & Error,uint64 Size)
```

AST · строки 127–136

```
129 Объявляет — const FMemoryView Value = View.Left(Size);
130 Обновляет View операцией += с Size
131 Если (Value.GetSize() < Size)
133   Вызывает AddError(Error, ECbValidateError::OutOfBounds)
135 Возвращает Value
```

<a id="sym-1202633"></a>

## ValidateCbDynamicValue

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 143 · function

```
FMemoryView ValidateCbDynamicValue(FMemoryView & View,ECbValidateMode Mode,ECbValidateError & Error)
```

AST · строки 143–147

```
145 Объявляет — const uint64 ValueSize = ValidateCbUInt(View, Mode, Error);
146 Возвращает ValidateCbFixedValue(View, Mode, Error, ValueSize)
```

<a id="sym-1202634"></a>

## ValidateCbString

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 154 · function

```
FUtf8StringView ValidateCbString(FMemoryView & View,ECbValidateMode Mode,ECbValidateError & Error)
```

AST · строки 154–158

```
156 Объявляет — const FMemoryView Value = ValidateCbDynamicValue(View, Mode, Error);
157 Возвращает FUtf8StringView(static_cast<const UTF8CHAR*>(Value.GetData()), static_cast<int32>(Value.GetSize()))
```

<a id="sym-1202635"></a>

## ValidateCbField

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 160 · prototype

```
FCbFieldView ValidateCbField(FMemoryView & View,ECbValidateMode Mode,ECbValidateError & Error,ECbFieldType ExternalType)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 540](symbols-1203.md#sym-1202647) · [строка 556](symbols-1203.md#sym-1202648)

<a id="sym-1202636"></a>

## FCbUniformFieldsValidator::FCbUniformFieldsValidator

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 166 · function

```
FCbUniformFieldsValidator::FCbUniformFieldsValidator(ECbFieldType InExternalType)
```

AST · строки 166–169

```
167 Инициализирует — : ExternalType(InExternalType)
168 Пустое тело функции.
```

<a id="sym-1202637"></a>

## FCbUniformFieldsValidator::ValidateField

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 171 · function

```
FCbFieldView FCbUniformFieldsValidator::ValidateField(FMemoryView & View,ECbValidateMode Mode,ECbValidateError & Error)
```

AST · строки 171–195

```
173 Объявляет — const void* const FieldData = View.GetData();
174 Если (FCbFieldView Field = ValidateCbField(View, Mode, Error, ExternalType))
176   Операция — ++FieldCount
177   Если (FCbFieldType::HasFieldType(ExternalType))
179     Объявляет — const ECbFieldType FieldType = *static_cast<const ECbFieldType*>(FieldData);
180     Если (FieldCount == 1)
182       Записывает в FirstType значение FieldType
184     Иначе
184       Если (FieldType != FirstType)
186         Записывает в bUniform значение false
189   Возвращает Field
193 Записывает в bUniform значение false
194 Возвращает FCbFieldView()
```

<a id="sym-1202638"></a>

## FCbUniformFieldsValidator::IsUniform

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 197 · function

```
bool FCbUniformFieldsValidator::IsUniform() const
```

AST · строки 197–197

```
197 Возвращает FieldCount > 0 && bUniform
```

<a id="sym-1202639"></a>

## ValidateCbObject

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 206 · function

```
void ValidateCbObject(FMemoryView & View,ECbValidateMode Mode,ECbValidateError & Error,ECbFieldType ObjectType)
```

AST · строки 206–256

```
208 Объявляет — const uint64 Size = ValidateCbUInt(View, Mode, Error);
209 Объявляет — FMemoryView ObjectView = View.Left(Size);
210 Обновляет View операцией += с Size
212 Если (Size > 0)
214   Объявляет — TArray<FUtf8StringView, TInlineAllocator<16>> Names;
216   Объявляет — const bool bUniformObject = FCbFieldType::GetType(ObjectType) == ECbFieldType::UniformObject;
217   Объявляет — const ECbFieldType ExternalType = bUniformObject ? ValidateCbFieldType(ObjectView, Mode, Error) : ECbFieldType::HasFieldType;
218   Объявляет — FCbUniformFieldsValidator UniformValidator(ExternalType);
219   Тело цикла — do
221     Если (FCbFieldView Field = UniformValidator.ValidateField(ObjectView, Mode, Error))
223       Если (EnumHasAnyFlags(Mode, ECbValidateMode::Names))
225         Если (Field.HasName())
227           Вызывает Names.Add(Field.GetName())
229         Иначе
231           Вызывает AddError(Error, ECbValidateError::MissingName)
219   Условие продолжения — (!ObjectView.IsEmpty())
238   Если (EnumHasAnyFlags(Mode, ECbValidateMode::Names) && Names.Num() > 1)
240     Вызывает Algo::Sort(Names, [](FUtf8StringView L, FUtf8StringView R) { return L.Compare(R) < 0; })
241     Цикл — for (const FUtf8StringView* NamesIt = Names.GetData(), *NamesEnd = NamesIt + Names.Num() - 1; NamesIt != NamesEnd; ++NamesIt)
243       Если (NamesIt[0].Equals(NamesIt[1]))
245         Вызывает AddError(Error, ECbValidateError::DuplicateName)
246         Выходит из ближайшего цикла или switch — break;
251   Если (!bUniformObject && EnumHasAnyFlags(Mode, ECbValidateMode::Format) && UniformValidator.IsUniform())
253     Вызывает AddError(Error, ECbValidateError::NonUniformObject)
```

<a id="sym-1202640"></a>

## ValidateCbObject::__anon4b74f14f0102

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 240 · function

```
ValidateCbObject::__anon4b74f14f0102(FUtf8StringView L, FUtf8StringView R)
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — []
240 Возвращает L.Compare(R) < 0
```

<a id="sym-1202641"></a>

## ValidateCbArray

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 258 · function

```
void ValidateCbArray(FMemoryView & View,ECbValidateMode Mode,ECbValidateError & Error,ECbFieldType ArrayType)
```

AST · строки 258–285

```
260 Объявляет — const uint64 Size = ValidateCbUInt(View, Mode, Error);
261 Объявляет — FMemoryView ArrayView = View.Left(Size);
262 Обновляет View операцией += с Size
264 Объявляет — const uint64 Count = ValidateCbUInt(ArrayView, Mode, Error);
265 Объявляет — const uint64 FieldsSize = ArrayView.GetSize();
266 Объявляет — const bool bUniformArray = FCbFieldType::GetType(ArrayType) == ECbFieldType::UniformArray;
267 Объявляет — const ECbFieldType ExternalType = bUniformArray ? ValidateCbFieldType(ArrayView, Mode, Error) : ECbFieldType::HasFieldType;
268 Объявляет — FCbUniformFieldsValidator UniformValidator(ExternalType);
270 Цикл — for (uint64 Index = 0; Index < Count; ++Index)
272   Если (FCbFieldView Field = UniformValidator.ValidateField(ArrayView, Mode, Error))
274     Если (Field.HasName() && EnumHasAnyFlags(Mode, ECbValidateMode::Names))
276       Вызывает AddError(Error, ECbValidateError::ArrayName)
281 Если (!bUniformArray && EnumHasAnyFlags(Mode, ECbValidateMode::Format) && UniformValidator.IsUniform() && FieldsSize > Count)
283   Вызывает AddError(Error, ECbValidateError::NonUniformArray)
```

<a id="sym-1202642"></a>

## ValidateCbField

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 287 · function

```
FCbFieldView ValidateCbField(FMemoryView & View,ECbValidateMode Mode,ECbValidateError & Error,const ECbFieldType ExternalType=ECbFieldType::HasFieldType)
```

AST · строки 287–380

```
289 Объявляет — const FMemoryView FieldView = View;
290 Объявляет — const ECbFieldType Type = ValidateCbFieldType(View, Mode, Error, ExternalType);
291 Объявляет — const FUtf8StringView Name = FCbFieldType::HasFieldName(Type) ? ValidateCbString(View, Mode, Error) : FUtf8StringView();
293 Если (EnumHasAnyFlags(Error, ECbValidateError::OutOfBounds | ECbValidateError::InvalidType))
295   Возвращает FCbFieldView()
298 Выбор ветви — switch (FCbFieldType::GetType(Type))
300   Ветка default
301   Ветка ECbFieldType::None
302     Вызывает AddError(Error, ECbValidateError::InvalidType)
303     Вызывает View.Reset()
304     Выходит из ближайшего цикла или switch — break;
305   Ветка ECbFieldType::Null
306   Ветка ECbFieldType::BoolFalse
307   Ветка ECbFieldType::BoolTrue
308     Если (FieldView == View)
311       Вызывает AddError(Error, ECbValidateError::InvalidType)
312       Вызывает View.Reset()
314     Выходит из ближайшего цикла или switch — break;
315   Ветка ECbFieldType::Object
316   Ветка ECbFieldType::UniformObject
317     Вызывает ValidateCbObject(View, Mode, Error, FCbFieldType::GetType(Type))
318     Выходит из ближайшего цикла или switch — break;
319   Ветка ECbFieldType::Array
320   Ветка ECbFieldType::UniformArray
321     Вызывает ValidateCbArray(View, Mode, Error, FCbFieldType::GetType(Type))
322     Выходит из ближайшего цикла или switch — break;
323   Ветка ECbFieldType::Binary
324     Вызывает ValidateCbDynamicValue(View, Mode, Error)
325     Выходит из ближайшего цикла или switch — break;
326   Ветка ECbFieldType::String
327     Вызывает ValidateCbString(View, Mode, Error)
328     Выходит из ближайшего цикла или switch — break;
329   Ветка ECbFieldType::IntegerPositive
330     Вызывает ValidateCbUInt(View, Mode, Error)
331     Выходит из ближайшего цикла или switch — break;
332   Ветка ECbFieldType::IntegerNegative
333     Вызывает ValidateCbUInt(View, Mode, Error)
334     Выходит из ближайшего цикла или switch — break;
335   Ветка ECbFieldType::Float32
336     Вызывает ValidateCbFixedValue(View, Mode, Error, 4)
337     Выходит из ближайшего цикла или switch — break;
338   Ветка ECbFieldType::Float64
339     Вызывает ValidateCbFloat64(View, Mode, Error)
340     Выходит из ближайшего цикла или switch — break;
341   Ветка ECbFieldType::ObjectAttachment
342   Ветка ECbFieldType::BinaryAttachment
343   Ветка ECbFieldType::Hash
344     Вызывает ValidateCbFixedValue(View, Mode, Error, 20)
345     Выходит из ближайшего цикла или switch — break;
346   Ветка ECbFieldType::Uuid
347     Вызывает ValidateCbFixedValue(View, Mode, Error, 16)
348     Выходит из ближайшего цикла или switch — break;
349   Ветка ECbFieldType::DateTime
350   Ветка ECbFieldType::TimeSpan
351     Вызывает ValidateCbFixedValue(View, Mode, Error, 8)
352     Выходит из ближайшего цикла или switch — break;
353   Ветка ECbFieldType::ObjectId
354     Вызывает ValidateCbFixedValue(View, Mode, Error, 12)
355     Выходит из ближайшего цикла или switch — break;
356   Ветка ECbFieldType::CustomById
358     Объявляет — FMemoryView Value = ValidateCbDynamicValue(View, Mode, Error);
359     Вызывает ValidateCbUInt(Value, Mode, Error)
360     Выходит из ближайшего цикла или switch — break;
362   Ветка ECbFieldType::CustomByName
364     Объявляет — FMemoryView Value = ValidateCbDynamicValue(View, Mode, Error);
365     Объявляет — const FUtf8StringView TypeName = ValidateCbString(Value, Mode, Error);
366     Если (TypeName.IsEmpty() && !EnumHasAnyFlags(Error, ECbValidateError::OutOfBounds))
368       Вызывает AddError(Error, ECbValidateError::InvalidType)
370     Выходит из ближайшего цикла или switch — break;
374 Если (EnumHasAnyFlags(Error, ECbValidateError::OutOfBounds | ECbValidateError::InvalidType))
376   Возвращает FCbFieldView()
379 Возвращает FCbFieldView(FieldView.GetData(), ExternalType)
```

<a id="sym-1202643"></a>

## ValidateCbPackageField

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 382 · function

```
FCbFieldView ValidateCbPackageField(FMemoryView & View,ECbValidateMode Mode,ECbValidateError & Error)
```

AST · строки 382–401

```
384 Если (View.IsEmpty())
386   Если (EnumHasAnyFlags(Mode, ECbValidateMode::Package))
388     Вызывает AddError(Error, ECbValidateError::InvalidPackageFormat)
390   Возвращает FCbFieldView()
392 Если (FCbFieldView Field = ValidateCbField(View, Mode, Error))
394   Если (Field.HasName() && EnumHasAnyFlags(Mode, ECbValidateMode::Package))
396     Вызывает AddError(Error, ECbValidateError::InvalidPackageFormat)
398   Возвращает Field
400 Возвращает FCbFieldView()
```

<a id="sym-1202644"></a>

## ValidateCbPackageAttachment

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 403 · function

```
FIoHash ValidateCbPackageAttachment(FCbFieldView & Value,FMemoryView & View,ECbValidateMode Mode,ECbValidateError & Error)
```

AST · строки 403–481

```
405 Если (const FCbObjectView ObjectView = Value.AsObjectView(); !Value.HasError())
407   Возвращает FCbObject().GetHash()
409 Иначе
409   Если (const FIoHash ObjectAttachmentHash = Value.AsObjectAttachment(); !Value.HasError())
411     Если (FCbFieldView ObjectField = ValidateCbPackageField(View, Mode, Error))
413       Объявляет — const FCbObjectView InnerObjectView = ObjectField.AsObjectView();
414       Если (EnumHasAnyFlags(Mode, ECbValidateMode::Package) && ObjectField.HasError())
416         Вызывает AddError(Error, ECbValidateError::InvalidPackageFormat)
418       Иначе
418         Если (EnumHasAnyFlags(Mode, ECbValidateMode::PackageHash) && (ObjectAttachmentHash != InnerObjectView.GetHash()))
420           Вызывает AddError(Error, ECbValidateError::InvalidPackageHash)
422       Возвращает ObjectAttachmentHash
425   Иначе
425     Если (const FIoHash BinaryAttachmentHash = Value.AsBinaryAttachment(); !Value.HasError())
427       Если (FCbFieldView BinaryField = ValidateCbPackageField(View, Mode, Error))
429         Объявляет — const FMemoryView BinaryView = BinaryField.AsBinaryView();
430         Если (EnumHasAnyFlags(Mode, ECbValidateMode::Package) && BinaryField.HasError())
432           Вызывает AddError(Error, ECbValidateError::InvalidPackageFormat)
434         Иначе
436           Если (EnumHasAnyFlags(Mode, ECbValidateMode::Package) && BinaryView.IsEmpty())
438             Вызывает AddError(Error, ECbValidateError::NullPackageAttachment)
440           Если (EnumHasAnyFlags(Mode, ECbValidateMode::PackageHash) && (BinaryAttachmentHash != FIoHash::HashBuffer(BinaryView)))
442             Вызывает AddError(Error, ECbValidateError::InvalidPackageHash)
445         Возвращает BinaryAttachmentHash
448     Иначе
448       Если (const FMemoryView BinaryView = Value.AsBinaryView(); !Value.HasError())
450         Если (BinaryView.GetSize() > 0)
452           Объявляет — FCompressedBuffer Buffer = FCompressedBuffer::FromCompressed(FSharedBuffer::MakeView(BinaryView));
453           Если (EnumHasAnyFlags(Mode, ECbValidateMode::Package) && Buffer.IsNull())
455             Вызывает AddError(Error, ECbValidateError::NullPackageAttachment)
457           Если (EnumHasAnyFlags(Mode, ECbValidateMode::PackageHash) && (Buffer.GetRawHash() != FIoHash::HashBuffer(Buffer.DecompressToComposite())))
459             Вызывает AddError(Error, ECbValidateError::InvalidPackageHash)
461           Возвращает Buffer.GetRawHash()
463         Иначе
465           Если (EnumHasAnyFlags(Mode, ECbValidateMode::Package))
467             Вызывает AddError(Error, ECbValidateError::NullPackageAttachment)
469           Возвращает FIoHash::HashBuffer(FMemoryView())
472       Иначе
474         Если (EnumHasAnyFlags(Mode, ECbValidateMode::Package))
476           Вызывает AddError(Error, ECbValidateError::InvalidPackageFormat)
480 Возвращает FIoHash()
```

<a id="sym-1202645"></a>

## ValidateCbPackageObject

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 483 · function

```
FIoHash ValidateCbPackageObject(FCbFieldView & Value,FMemoryView & View,ECbValidateMode Mode,ECbValidateError & Error)
```

AST · строки 483–522

```
485 Если (FIoHash RootObjectHash = Value.AsHash(); !Value.HasError() && !Value.IsAttachment())
487   Объявляет — FCbFieldView RootObjectField = ValidateCbPackageField(View, Mode, Error);
489   Если (EnumHasAnyFlags(Mode, ECbValidateMode::Package))
491     Если (RootObjectField.HasError())
493       Вызывает AddError(Error, ECbValidateError::InvalidPackageFormat)
497   Объявляет — const FCbObjectView RootObjectView = RootObjectField.AsObjectView();
498   Если (EnumHasAnyFlags(Mode, ECbValidateMode::Package))
500     Если (!RootObjectView)
502       Вызывает AddError(Error, ECbValidateError::NullPackageObject)
506   Если (EnumHasAnyFlags(Mode, ECbValidateMode::PackageHash) && (RootObjectHash != RootObjectView.GetHash()))
508     Вызывает AddError(Error, ECbValidateError::InvalidPackageHash)
511   Возвращает RootObjectHash
513 Иначе
515   Если (EnumHasAnyFlags(Mode, ECbValidateMode::Package))
517     Вызывает AddError(Error, ECbValidateError::InvalidPackageFormat)
521 Возвращает FIoHash()
```

<a id="sym-1202646"></a>

## ValidateCbFieldView

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 524 · function

```
ECbValidateError ValidateCbFieldView(FCbFieldView Value,ECbValidateMode Mode)
```

AST · строки 524–533

```
526 Операция — struct FCopy : public FCbFieldView { using FCbFieldView::GetType; using FCbFieldView::GetViewNoType; }
531 Объявляет — const FCopy& Copy = static_cast<const FCopy&>(Value);
532 Возвращает ValidateCompactBinary(Copy.GetViewNoType(), Mode, Copy.GetType())
```

<a id="sym-1202647"></a>

## ValidateCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 535 · function

```
ECbValidateError ValidateCompactBinary(FMemoryView View,ECbValidateMode Mode,ECbFieldType Type)
```

AST · строки 535–547

```
537 Объявляет — ECbValidateError Error = ECbValidateError::None;
538 Если (EnumHasAnyFlags(Mode, ECbValidateMode::All))
540   Вызывает ValidateCbField(View, Mode, Error, Type)
541   Если (!View.IsEmpty() && EnumHasAnyFlags(Mode, ECbValidateMode::Padding))
543     Вызывает AddError(Error, ECbValidateError::Padding)
546 Возвращает Error
```

<a id="sym-1202648"></a>

## ValidateCompactBinaryRange

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 549 · function

```
ECbValidateError ValidateCompactBinaryRange(FMemoryView View,ECbValidateMode Mode)
```

AST · строки 549–560

```
551 Объявляет — ECbValidateError Error = ECbValidateError::None;
552 Если (EnumHasAnyFlags(Mode, ECbValidateMode::All))
554   Цикл с условием — while (!View.IsEmpty())
556     Вызывает ValidateCbField(View, Mode, Error)
559 Возвращает Error
```

<a id="sym-1202649"></a>

## ValidateCompactBinaryAttachment

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 562 · function

```
ECbValidateError ValidateCompactBinaryAttachment(FMemoryView View,ECbValidateMode Mode)
```

AST · строки 562–577

```
564 Объявляет — ECbValidateError Error = ECbValidateError::None;
565 Если (EnumHasAnyFlags(Mode, ECbValidateMode::All))
567   Если (FCbFieldView Value = ValidateCbPackageField(View, Mode, Error))
569     Вызывает ValidateCbPackageAttachment(Value, View, Mode, Error)
571   Если (!View.IsEmpty() && EnumHasAnyFlags(Mode, ECbValidateMode::Padding))
573     Вызывает AddError(Error, ECbValidateError::Padding)
576 Возвращает Error
```

<a id="sym-1202650"></a>

## ValidateCompactBinaryPackage

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 579 · function

```
ECbValidateError ValidateCompactBinaryPackage(FMemoryView View,ECbValidateMode Mode)
```

AST · строки 579–638

```
581 Объявляет — TArray<FIoHash, TInlineAllocator<16>> Attachments;
582 Объявляет — ECbValidateError Error = ECbValidateError::None;
583 Если (EnumHasAnyFlags(Mode, ECbValidateMode::All))
585   Объявляет — uint32 ObjectCount = 0;
586   Цикл с условием — while (FCbFieldView Value = ValidateCbPackageField(View, Mode, Error))
588     Если (Value.IsHash() && !Value.IsAttachment())
590       Вызывает ValidateCbPackageObject(Value, View, Mode, Error)
591       Если (++ObjectCount > 1 && EnumHasAnyFlags(Mode, ECbValidateMode::Package))
593         Вызывает AddError(Error, ECbValidateError::MultiplePackageObjects)
596     Иначе
596       Если (Value.IsBinary() || Value.IsAttachment() || Value.IsObject())
598         Объявляет — const FIoHash Hash = ValidateCbPackageAttachment(Value, View, Mode, Error);
599         Если (EnumHasAnyFlags(Mode, ECbValidateMode::Package))
601           Вызывает Attachments.Add(Hash)
604       Иначе
604         Если (Value.IsNull())
606           Выходит из ближайшего цикла или switch — break;
608         Иначе
608           Если (EnumHasAnyFlags(Mode, ECbValidateMode::Package))
610             Вызывает AddError(Error, ECbValidateError::InvalidPackageFormat)
613     Если (EnumHasAnyFlags(Error, ECbValidateError::OutOfBounds))
615       Выходит из ближайшего цикла или switch — break;
619   Если (!View.IsEmpty() && EnumHasAnyFlags(Mode, ECbValidateMode::Padding))
621     Вызывает AddError(Error, ECbValidateError::Padding)
624   Если (Attachments.Num() && EnumHasAnyFlags(Mode, ECbValidateMode::Package))
626     Вызывает Algo::Sort(Attachments)
627     Цикл — for (const FIoHash* It = Attachments.GetData(), *End = It + Attachments.Num() - 1; It != End; ++It)
629       Если (It[0] == It[1])
631         Вызывает AddError(Error, ECbValidateError::DuplicateAttachments)
632         Выходит из ближайшего цикла или switch — break;
637 Возвращает Error
```

<a id="sym-1202651"></a>

## ValidateCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 640 · function

```
ECbValidateError ValidateCompactBinary(const FCbField & Value,ECbValidateMode Mode)
```

Возвращает результат ValidateCbFieldView с аргументами Value, Mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 640–643

```
642 Возвращает ValidateCbFieldView(Value, Mode)
```

<a id="sym-1202652"></a>

## ValidateCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 645 · function

```
ECbValidateError ValidateCompactBinary(const FCbArray & Value,ECbValidateMode Mode)
```

AST · строки 645–648

```
647 Возвращает ValidateCbFieldView(Value.AsFieldView(), Mode)
```

<a id="sym-1202653"></a>

## ValidateCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 650 · function

```
ECbValidateError ValidateCompactBinary(const FCbObject & Value,ECbValidateMode Mode)
```

AST · строки 650–653

```
652 Возвращает ValidateCbFieldView(Value.AsFieldView(), Mode)
```

<a id="sym-1202654"></a>

## ValidateCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 655 · function

```
ECbValidateError ValidateCompactBinary(const FCbPackage & Value,ECbValidateMode Mode)
```

AST · строки 655–670

```
657 Объявляет — ECbValidateError Error = ValidateCompactBinary(Value.GetObject(), Mode);
659 Перебор — for (const FCbAttachment& Attachment : Value.GetAttachments())
661   Обновляет Error операцией |= с ValidateCompactBinary(Attachment, Mode)
664 Если (EnumHasAnyFlags(Mode, ECbValidateMode::PackageHash) && (Value.GetObjectHash() != Value.GetObject().GetHash()))
666   Вызывает AddError(Error, ECbValidateError::InvalidPackageHash)
669 Возвращает Error
```

<a id="sym-1202655"></a>

## ValidateCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinaryValidation.cpp, строка 672 · function

```
ECbValidateError ValidateCompactBinary(const FCbAttachment & Value,ECbValidateMode Mode)
```

AST · строки 672–708

```
674 Объявляет — ECbValidateError Error = ECbValidateError::None;
676 Если (Value.IsObject())
678   Обновляет Error операцией |= с ValidateCompactBinary(Value.AsObject(), Mode)
681 Если (EnumHasAnyFlags(Mode, ECbValidateMode::PackageHash))
683   Если (Value.IsObject())
685     Если (Value.GetHash() != Value.AsObject().GetHash())
687       Вызывает AddError(Error, ECbValidateError::InvalidPackageHash)
690   Иначе
690     Если (Value.IsBinary())
692       Если (Value.GetHash() != FIoHash::HashBuffer(Value.AsCompositeBinary()))
694         Вызывает AddError(Error, ECbValidateError::InvalidPackageHash)
697     Иначе
697       Если (Value.IsCompressedBinary())
699         Объявляет — const FCompressedBuffer& Buffer = Value.AsCompressedBinary();
700         Если (Buffer.GetRawHash() != FIoHash::HashBuffer(Buffer.DecompressToComposite()))
702           Вызывает AddError(Error, ECbValidateError::InvalidPackageHash)
707 Возвращает Error
```

<a id="sym-1202656"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 39 · prototype

```
ENUM_CLASS_FLAGS(FCbWriter::EStateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1202657"></a>

## IsUniformType

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 42 · function

```
bool IsUniformType(const ECbFieldType Type)
```

AST · строки 42–59

```
44 Если (FCbFieldType::HasFieldName(Type))
46   Возвращает true
49 Выбор ветви — switch (Type)
51   Ветка ECbFieldType::None
52   Ветка ECbFieldType::Null
53   Ветка ECbFieldType::BoolFalse
54   Ветка ECbFieldType::BoolTrue
55     Возвращает false
56   Ветка default
57     Возвращает true
```

<a id="sym-1202658"></a>

## AppendCompactBinary

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 62 · function

```
ECbFieldType AppendCompactBinary(const FCbFieldView & Value,TArray64<uint8> & OutData)
```

AST · строки 62–74

```
64 Операция — struct FCopy : public FCbFieldView { using FCbFieldView::GetType; using FCbFieldView::GetValueView; }
69 Объявляет — const FCopy& ValueCopy = static_cast<const FCopy&>(Value);
70 Объявляет — const FMemoryView SourceView = ValueCopy.GetValueView();
71 Объявляет — const int64 TargetOffset = OutData.AddUninitialized(SourceView.GetSize());
72 Вызывает MakeMemoryView(OutData).RightChop(TargetOffset).CopyFrom(SourceView)
73 Возвращает ValueCopy.GetType()
```

<a id="sym-1202659"></a>

## FCbWriter::FCbWriter

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 76 · function

```
FCbWriter::FCbWriter()
```

Передаёт управление States.Emplace без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает States.Emplace()
```

<a id="sym-1202660"></a>

## FCbWriter::FCbWriter

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 81 · function

```
FCbWriter::FCbWriter(const int64 InitialSize)
```

AST · строки 81–85

```
82 Инициализирует — : FCbWriter()
84 Вызывает Data.Reserve(InitialSize)
```

<a id="sym-1202661"></a>

## FCbWriter::~FCbWriter

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 87 · function

```
FCbWriter::~FCbWriter()
```

AST · строки 87–89

```
88 Пустое тело функции.
```

<a id="sym-1202662"></a>

## FCbWriter::Reset

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 91 · function

```
void FCbWriter::Reset()
```

AST · строки 91–96

```
93 Вызывает Data.Reset()
94 Вызывает States.Reset()
95 Вызывает States.Emplace()
```

<a id="sym-1202663"></a>

## FCbWriter::Save

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 98 · function

```
FCbFieldIterator FCbWriter::Save() const
```

AST · строки 98–106

```
100 Вызывает AutoRTFM::UnreachableIfClosed("FUniqueBuffer is not yet transactionally safe. Call FCbWriter::Save(const FMutableMemoryView Buffer) instead.")
102 Объявляет — const uint64 Size = GetSaveSize();
103 Объявляет — FUniqueBuffer Buffer = FUniqueBuffer::Alloc(Size);
104 Объявляет — const FCbFieldViewIterator Output = Save(Buffer);
105 Возвращает FCbFieldIterator::MakeRangeView(Output, Buffer.MoveToShared())
```

<a id="sym-1202664"></a>

## FCbWriter::Save

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 108 · function

```
FCbFieldViewIterator FCbWriter::Save(const FMutableMemoryView Buffer) const
```

AST с фрагментами · строки 108–117

```
110 Вызывает checkf(States.Num() == 1 && States.Last().Flags == EStateFlags::None, TEXT("It is invalid to save while there are incomplete write operations."))
112 Вызывает checkf(Data.Num() > 0, TEXT("It is invalid to save when nothing has been written."))
113 Вызывает checkf(Buffer.GetSize() == Data.Num(), TEXT("Buffer is %" UINT64_FMT " bytes but %" INT64_FMT " is required."), Buffer.GetSize(), Data.Num())
115 Вызывает Buffer.CopyFrom(MakeMemoryView(Data))
116 Возвращает FCbFieldViewIterator::MakeRange(Buffer)
```

<a id="sym-1202665"></a>

## FCbWriter::Save

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 119 · function

```
void FCbWriter::Save(FArchive & Ar) const
```

AST · строки 119–126

```
121 Вызывает check(Ar.IsSaving())
122 Вызывает checkf(States.Num() == 1 && States.Last().Flags == EStateFlags::None, TEXT("It is invalid to save while there are incomplete write operations."))
124 Вызывает checkf(Data.Num() > 0, TEXT("It is invalid to save when nothing has been written."))
125 Вызывает Ar.Serialize(const_cast<uint8*>(Data.GetData()), Data.Num())
```

<a id="sym-1202666"></a>

## FCbWriter::GetSaveSize

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 128 · function

```
uint64 FCbWriter::GetSaveSize() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает Data.Num()
```

<a id="sym-1202667"></a>

## FCbWriter::BeginField

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 133 · function

```
void FCbWriter::BeginField()
```

AST · строки 133–146

```
135 Объявляет — FState& State = States.Last();
136 Если ((State.Flags & EStateFlags::Field) == EStateFlags::None)
138   Обновляет State.Flags операцией |= с EStateFlags::Field
139   Записывает в State.Offset значение Data.AddZeroed(sizeof(ECbFieldType))
141 Иначе
143   Вызывает checkf((State.Flags & EStateFlags::Name) == EStateFlags::Name, TEXT("A new field cannot be written until the previous field '%s' is finished."), *WriteToString<64>(GetActiveName()))
```

<a id="sym-1202668"></a>

## FCbWriter::EndField

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 148 · function

```
void FCbWriter::EndField(ECbFieldType Type)
```

AST · строки 148–174

```
150 Объявляет — FState& State = States.Last();
152 Если ((State.Flags & EStateFlags::Name) == EStateFlags::Name)
154   Обновляет Type операцией |= с ECbFieldType::HasFieldName
156 Иначе
158   Вызывает checkf((State.Flags & EStateFlags::Object) == EStateFlags::None, TEXT("It is invalid to write an object field without a unique non-empty name."))
162 Если (State.Count == 0)
164   Записывает в State.UniformType значение Type
166 Иначе
166   Если (State.UniformType != Type)
168     Записывает в State.UniformType значение ECbFieldType::None
171 Обновляет State.Flags операцией &= с ~(EStateFlags::Name | EStateFlags::Field)
172 Операция — ++State.Count
173 Записывает в Data[State.Offset] значение uint8(Type)
```

<a id="sym-1202669"></a>

## FCbWriter::SetName

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 176 · function

```
FCbWriter & FCbWriter::SetName(const FUtf8StringView Name)
```

Границы Ctags · строки 176–194

```
178 Объявляет — FState& State = States.Last();
179 Вызывает checkf((State.Flags & EStateFlags::Array) != EStateFlags::Array, TEXT("It is invalid to write a name for an array field. Name '%s'"), *WriteToString<64>(Name))
181 Вызывает checkf(!Name.IsEmpty(), TEXT("%s"), (State.Flags & EStateFlags::Object) == EStateFlags::Object ? TEXT("It is invalid to write an empty name for an object field. Specify a unique non-empty name.") : TEXT("It is invalid to write an empty name for a top-level field. Specify a name or avoid this call."))
184 Вызывает checkf((State.Flags & (EStateFlags::Name | EStateFlags::Field)) == EStateFlags::None, TEXT("A new field '%s' cannot be written until the previous field '%s' is finished."), *WriteToString<64>(Name), *WriteToString<64>(GetActiveName()))
187 Вызывает BeginField()
188 Обновляет State.Flags операцией |= с EStateFlags::Name
189 Объявляет — const uint32 NameLenByteCount = MeasureVarUInt(uint32(Name.Len()));
190 Объявляет — const int64 NameLenOffset = Data.AddUninitialized(NameLenByteCount);
191 Вызывает WriteVarUInt(uint64(Name.Len()), Data.GetData() + NameLenOffset)
192 Вызывает Data.Append(reinterpret_cast<const uint8*>(Name.GetData()), Name.Len())
193 Возвращает *this
```

<a id="sym-1202670"></a>

## FCbWriter::SetNameOrAddString

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 196 · function

```
void FCbWriter::SetNameOrAddString(const FUtf8StringView NameOrValue)
```

AST · строки 196–207

```
199 Если ((States.Last().Flags & (EStateFlags::Name | EStateFlags::Field | EStateFlags::Object)) == EStateFlags::Object)
201   Вызывает SetName(NameOrValue)
203 Иначе
205   Вызывает AddString(NameOrValue)
```

<a id="sym-1202671"></a>

## FCbWriter::GetActiveName

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 209 · function

```
FUtf8StringView FCbWriter::GetActiveName() const
```

AST · строки 209–221

```
211 Объявляет — const FState& State = States.Last();
212 Если ((State.Flags & EStateFlags::Name) == EStateFlags::Name)
214   Объявляет — const uint8* const EncodedName = Data.GetData() + State.Offset + sizeof(ECbFieldType);
215   Объявляет — uint32 NameLenByteCount;
216   Объявляет — const uint64 NameLen = ReadVarUInt(EncodedName, NameLenByteCount);
217   Объявляет — const int32 ClampedNameLen = int32(FMath::Clamp<uint64>(NameLen, 0, MAX_int32));
218   Возвращает FUtf8StringView(reinterpret_cast<const UTF8CHAR*>(EncodedName + NameLenByteCount), ClampedNameLen)
220 Возвращает FUtf8StringView()
```

<a id="sym-1202672"></a>

## FCbWriter::MakeFieldsUniform

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 223 · function

```
void FCbWriter::MakeFieldsUniform(const int64 FieldBeginOffset,const int64 FieldEndOffset)
```

AST · строки 223–242

```
225 Объявляет — FMutableMemoryView SourceView(Data.GetData() + FieldBeginOffset, uint64(FieldEndOffset - FieldBeginOffset));
226 Объявляет — FMutableMemoryView TargetView = SourceView + sizeof(ECbFieldType);
227 Цикл с условием — while (!SourceView.IsEmpty())
229   Объявляет — const uint64 FieldSize = MeasureCompactBinary(SourceView) - sizeof(ECbFieldType);
230   Обновляет SourceView операцией += с sizeof(ECbFieldType)
231   Если (TargetView.GetData() != SourceView.GetData())
233     Вызывает FMemory::Memmove(TargetView.GetData(), SourceView.GetData(), FieldSize)
235   Обновляет SourceView операцией += с FieldSize
236   Обновляет TargetView операцией += с FieldSize
238 Если (!TargetView.IsEmpty())
240   Вызывает Data.RemoveAt(FieldEndOffset - TargetView.GetSize(), TargetView.GetSize(), EAllowShrinking::No)
```

<a id="sym-1202673"></a>

## FCbWriter::AddField

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 244 · function

```
void FCbWriter::AddField(const FCbFieldView & Value)
```

AST · строки 244–249

```
246 Вызывает checkf(Value.HasValue(), TEXT("It is invalid to write a field with no value."))
247 Вызывает BeginField()
248 Вызывает EndField(AppendCompactBinary(Value, Data))
```

<a id="sym-1202674"></a>

## FCbWriter::AddField

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 251 · function

```
void FCbWriter::AddField(const FCbField & Value)
```

AST · строки 251–254

```
253 Вызывает AddField(FCbFieldView(Value))
```

<a id="sym-1202675"></a>

## FCbWriter::BeginObject

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 256 · function

```
void FCbWriter::BeginObject()
```

AST · строки 256–261

```
258 Вызывает BeginField()
259 Вызывает States.Push(FState())
260 Обновляет States.Last().Flags операцией |= с EStateFlags::Object
```

<a id="sym-1202676"></a>

## FCbWriter::EndObject

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 263 · function

```
void FCbWriter::EndObject()
```

AST · строки 263–296

```
265 Вызывает checkf(States.Num() > 1 && (States.Last().Flags & EStateFlags::Object) == EStateFlags::Object, TEXT("It is invalid to end an object when an object is not at the top of the stack."))
267 Вызывает checkf((States.Last().Flags & EStateFlags::Field) == EStateFlags::None, TEXT("It is invalid to end an object until the previous field is finished."))
269 Объявляет — const bool bUniform = IsUniformType(States.Last().UniformType);
270 Объявляет — const uint64 Count = States.Last().Count;
271 Вызывает States.Pop()
274 Объявляет — const FState& State = States.Last();
275 Объявляет — int64 ValueOffset = State.Offset + 1;
276 Если ((State.Flags & EStateFlags::Name) == EStateFlags::Name)
278   Объявляет — uint32 NameLenByteCount;
279   Объявляет — const uint64 NameLen = ReadVarUInt(Data.GetData() + ValueOffset, NameLenByteCount);
280   Обновляет ValueOffset операцией += с NameLen + NameLenByteCount
284 Если (bUniform && Count > 1)
286   Вызывает MakeFieldsUniform(ValueOffset, Data.Num())
290 Объявляет — const uint64 Size = uint64(Data.Num() - ValueOffset);
291 Объявляет — const uint32 SizeByteCount = MeasureVarUInt(Size);
292 Вызывает Data.InsertUninitialized(ValueOffset, SizeByteCount)
293 Вызывает WriteVarUInt(Size, Data.GetData() + ValueOffset)
295 Вызывает EndField(bUniform ? ECbFieldType::UniformObject : ECbFieldType::Object)
```

<a id="sym-1202677"></a>

## FCbWriter::AddObject

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 298 · function

```
void FCbWriter::AddObject(const FCbObjectView & Value)
```

AST · строки 298–302

```
300 Вызывает BeginField()
301 Вызывает EndField(AppendCompactBinary(Value.AsFieldView(), Data))
```

<a id="sym-1202678"></a>

## FCbWriter::AddObject

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 304 · function

```
void FCbWriter::AddObject(const FCbObject & Value)
```

AST · строки 304–307

```
306 Вызывает AddObject(FCbObjectView(Value))
```

<a id="sym-1202679"></a>

## FCbWriter::BeginArray

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 309 · function

```
void FCbWriter::BeginArray()
```

AST · строки 309–314

```
311 Вызывает BeginField()
312 Вызывает States.Push(FState())
313 Обновляет States.Last().Flags операцией |= с EStateFlags::Array
```

<a id="sym-1202680"></a>

## FCbWriter::EndArray

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 316 · function

```
void FCbWriter::EndArray()
```

AST · строки 316–351

```
318 Вызывает checkf(States.Num() > 1 && (States.Last().Flags & EStateFlags::Array) == EStateFlags::Array, TEXT("Invalid attempt to end an array when an array is not at the top of the stack."))
320 Вызывает checkf((States.Last().Flags & EStateFlags::Field) == EStateFlags::None, TEXT("It is invalid to end an array until the previous field is finished."))
322 Объявляет — const bool bUniform = IsUniformType(States.Last().UniformType);
323 Объявляет — const uint64 Count = States.Last().Count;
324 Вызывает States.Pop()
327 Объявляет — const FState& State = States.Last();
328 Объявляет — int64 ValueOffset = State.Offset + 1;
329 Если ((State.Flags & EStateFlags::Name) == EStateFlags::Name)
331   Объявляет — uint32 NameLenByteCount;
332   Объявляет — const uint64 NameLen = ReadVarUInt(Data.GetData() + ValueOffset, NameLenByteCount);
333   Обновляет ValueOffset операцией += с NameLen + NameLenByteCount
337 Если (bUniform && Count > 1)
339   Вызывает MakeFieldsUniform(ValueOffset, Data.Num())
343 Объявляет — const uint32 CountByteCount = MeasureVarUInt(Count);
344 Объявляет — const uint64 Size = uint64(Data.Num() - ValueOffset) + CountByteCount;
345 Объявляет — const uint32 SizeByteCount = MeasureVarUInt(Size);
346 Вызывает Data.InsertUninitialized(ValueOffset, SizeByteCount + CountByteCount)
347 Вызывает WriteVarUInt(Size, Data.GetData() + ValueOffset)
348 Вызывает WriteVarUInt(Count, Data.GetData() + ValueOffset + SizeByteCount)
350 Вызывает EndField(bUniform ? ECbFieldType::UniformArray : ECbFieldType::Array)
```

<a id="sym-1202681"></a>

## FCbWriter::AddArray

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 353 · function

```
void FCbWriter::AddArray(const FCbArrayView & Value)
```

AST · строки 353–357

```
355 Вызывает BeginField()
356 Вызывает EndField(AppendCompactBinary(Value.AsFieldView(), Data))
```

<a id="sym-1202682"></a>

## FCbWriter::AddArray

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 359 · function

```
void FCbWriter::AddArray(const FCbArray & Value)
```

AST · строки 359–362

```
361 Вызывает AddArray(FCbArrayView(Value))
```

<a id="sym-1202683"></a>

## FCbWriter::AddNull

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 364 · function

```
void FCbWriter::AddNull()
```

AST · строки 364–368

```
366 Вызывает BeginField()
367 Вызывает EndField(ECbFieldType::Null)
```

<a id="sym-1202684"></a>

## FCbWriter::AddBinary

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 370 · function

```
void FCbWriter::AddBinary(const void * const Value,const uint64 Size)
```

AST · строки 370–378

```
372 Вызывает BeginField()
373 Объявляет — const uint32 SizeByteCount = MeasureVarUInt(Size);
374 Объявляет — const int64 SizeOffset = Data.AddUninitialized(SizeByteCount);
375 Вызывает WriteVarUInt(Size, Data.GetData() + SizeOffset)
376 Вызывает Data.Append(static_cast<const uint8*>(Value), Size)
377 Вызывает EndField(ECbFieldType::Binary)
```

<a id="sym-1202685"></a>

## FCbWriter::AddBinary

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 380 · function

```
void FCbWriter::AddBinary(FUtf8StringView Name,const FSharedBuffer & Value)
```

AST · строки 380–384

```
382 Вызывает SetName(Name)
383 Вызывает AddBinary(Value)
```

<a id="sym-1202686"></a>

## FCbWriter::AddBinary

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 386 · function

```
void FCbWriter::AddBinary(const FSharedBuffer & Buffer)
```

AST · строки 386–389

```
388 Вызывает AddBinary(Buffer.GetData(), Buffer.GetSize())
```

<a id="sym-1202687"></a>

## FCbWriter::AddBinary

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 391 · function

```
void FCbWriter::AddBinary(FUtf8StringView Name,const FCompositeBuffer & Value)
```

AST · строки 391–395

```
393 Вызывает SetName(Name)
394 Вызывает AddBinary(Value)
```

<a id="sym-1202688"></a>

## FCbWriter::AddBinary

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 397 · function

```
void FCbWriter::AddBinary(const FCompositeBuffer & Buffer)
```

AST · строки 397–400

```
399 Вызывает AddBinary(Buffer.ToShared())
```

<a id="sym-1202689"></a>

## FCbWriter::AddString

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 402 · function

```
void FCbWriter::AddString(const FUtf8StringView Value)
```

AST · строки 402–416

```
404 Вызывает BeginField()
405 Объявляет — const uint64 Size = uint64(Value.Len());
406 Объявляет — const uint32 SizeByteCount = MeasureVarUInt(Size);
407 Объявляет — const int64 Offset = Data.AddUninitialized(SizeByteCount + Size);
408 Объявляет — uint8* StringData = Data.GetData() + Offset;
409 Вызывает WriteVarUInt(Size, StringData)
410 Обновляет StringData операцией += с SizeByteCount
411 Если (Size > 0)
413   Вызывает FMemory::Memcpy(StringData, Value.GetData(), Value.Len() * sizeof(UTF8CHAR))
415 Вызывает EndField(ECbFieldType::String)
```

<a id="sym-1202690"></a>

## FCbWriter::AddString

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 418 · function

```
void FCbWriter::AddString(const FWideStringView Value)
```

AST · строки 418–432

```
420 Вызывает BeginField()
421 Объявляет — const uint32 Size = uint32(FPlatformString::ConvertedLength<UTF8CHAR>(Value.GetData(), Value.Len()));
422 Объявляет — const uint32 SizeByteCount = MeasureVarUInt(Size);
423 Объявляет — const int64 Offset = Data.AddUninitialized(SizeByteCount + Size);
424 Объявляет — uint8* StringData = Data.GetData() + Offset;
425 Вызывает WriteVarUInt(Size, StringData)
426 Обновляет StringData операцией += с SizeByteCount
427 Если (Size > 0)
429   Вызывает FPlatformString::Convert(reinterpret_cast<UTF8CHAR*>(StringData), Size, Value.GetData(), Value.Len())
431 Вызывает EndField(ECbFieldType::String)
```

<a id="sym-1202691"></a>

## FCbWriter::AddInteger

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 434 · function

```
void FCbWriter::AddInteger(const int32 Value)
```

AST · строки 434–446

```
436 Если (Value >= 0)
438   Возвращает AddInteger(uint32(Value))
440 Вызывает BeginField()
441 Объявляет — const uint32 Magnitude = ~uint32(Value);
442 Объявляет — const uint32 MagnitudeByteCount = MeasureVarUInt(Magnitude);
443 Объявляет — const int64 Offset = Data.AddUninitialized(MagnitudeByteCount);
444 Вызывает WriteVarUInt(Magnitude, Data.GetData() + Offset)
445 Вызывает EndField(ECbFieldType::IntegerNegative)
```

<a id="sym-1202692"></a>

## FCbWriter::AddInteger

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 448 · function

```
void FCbWriter::AddInteger(const int64 Value)
```

AST · строки 448–460

```
450 Если (Value >= 0)
452   Возвращает AddInteger(uint64(Value))
454 Вызывает BeginField()
455 Объявляет — const uint64 Magnitude = ~uint64(Value);
456 Объявляет — const uint32 MagnitudeByteCount = MeasureVarUInt(Magnitude);
457 Объявляет — const int64 Offset = Data.AddUninitialized(MagnitudeByteCount);
458 Вызывает WriteVarUInt(Magnitude, Data.GetData() + Offset)
459 Вызывает EndField(ECbFieldType::IntegerNegative)
```

<a id="sym-1202693"></a>

## FCbWriter::AddInteger

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 462 · function

```
void FCbWriter::AddInteger(const uint32 Value)
```

AST · строки 462–469

```
464 Вызывает BeginField()
465 Объявляет — const uint32 ValueByteCount = MeasureVarUInt(Value);
466 Объявляет — const int64 Offset = Data.AddUninitialized(ValueByteCount);
467 Вызывает WriteVarUInt(Value, Data.GetData() + Offset)
468 Вызывает EndField(ECbFieldType::IntegerPositive)
```

<a id="sym-1202694"></a>

## FCbWriter::AddInteger

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 471 · function

```
void FCbWriter::AddInteger(const uint64 Value)
```

AST · строки 471–478

```
473 Вызывает BeginField()
474 Объявляет — const uint32 ValueByteCount = MeasureVarUInt(Value);
475 Объявляет — const int64 Offset = Data.AddUninitialized(ValueByteCount);
476 Вызывает WriteVarUInt(Value, Data.GetData() + Offset)
477 Вызывает EndField(ECbFieldType::IntegerPositive)
```

<a id="sym-1202695"></a>

## FCbWriter::AddFloat

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 480 · function

```
void FCbWriter::AddFloat(const float Value)
```

AST · строки 480–486

```
482 Вызывает BeginField()
483 Объявляет — const uint32 RawValue = NETWORK_ORDER32(reinterpret_cast<const uint32&>(Value));
484 Вызывает Data.Append(reinterpret_cast<const uint8*>(&RawValue), sizeof(uint32))
485 Вызывает EndField(ECbFieldType::Float32)
```

<a id="sym-1202696"></a>

## FCbWriter::AddFloat

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 488 · function

```
void FCbWriter::AddFloat(const double Value)
```

AST · строки 488–499

```
490 Объявляет — const float Value32 = float(Value);
491 Если (Value == double(Value32))
493   Возвращает AddFloat(Value32)
495 Вызывает BeginField()
496 Объявляет — const uint64 RawValue = NETWORK_ORDER64(reinterpret_cast<const uint64&>(Value));
497 Вызывает Data.Append(reinterpret_cast<const uint8*>(&RawValue), sizeof(uint64))
498 Вызывает EndField(ECbFieldType::Float64)
```

<a id="sym-1202697"></a>

## FCbWriter::AddBool

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 501 · function

```
void FCbWriter::AddBool(const bool bValue)
```

AST · строки 501–505

```
503 Вызывает BeginField()
504 Вызывает EndField(bValue ? ECbFieldType::BoolTrue : ECbFieldType::BoolFalse)
```

<a id="sym-1202698"></a>

## FCbWriter::AddObjectAttachment

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 507 · function

```
void FCbWriter::AddObjectAttachment(const FIoHash & Value)
```

AST · строки 507–512

```
509 Вызывает BeginField()
510 Вызывает Data.Append(Value.GetBytes(), sizeof(decltype(Value.GetBytes())))
511 Вызывает EndField(ECbFieldType::ObjectAttachment)
```

<a id="sym-1202699"></a>

## FCbWriter::AddBinaryAttachment

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 514 · function

```
void FCbWriter::AddBinaryAttachment(const FIoHash & Value)
```

AST · строки 514–519

```
516 Вызывает BeginField()
517 Вызывает Data.Append(Value.GetBytes(), sizeof(decltype(Value.GetBytes())))
518 Вызывает EndField(ECbFieldType::BinaryAttachment)
```

<a id="sym-1202700"></a>

## FCbWriter::AddAttachment

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 521 · function

```
void FCbWriter::AddAttachment(const FCbAttachment & Attachment)
```

AST · строки 521–527

```
523 Вызывает BeginField()
524 Объявляет — const FIoHash& Value = Attachment.GetHash();
525 Вызывает Data.Append(Value.GetBytes(), sizeof(decltype(Value.GetBytes())))
526 Вызывает EndField(ECbFieldType::BinaryAttachment)
```

<a id="sym-1202701"></a>

## FCbWriter::AddHash

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 529 · function

```
void FCbWriter::AddHash(const FIoHash & Value)
```

AST · строки 529–534

```
531 Вызывает BeginField()
532 Вызывает Data.Append(Value.GetBytes(), sizeof(decltype(Value.GetBytes())))
533 Вызывает EndField(ECbFieldType::Hash)
```

<a id="sym-1202702"></a>

## FCbWriter::AddUuid

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 536 · function

```
void FCbWriter::AddUuid(const FGuid & Value)
```

AST · строки 536–549

```
538 Объявляет — const auto AppendSwappedBytes = [this](uint32 In) { In = NETWORK_ORDER32(In); Data.Append(reinterpret_cast<const uint8*>(&In), sizeof(In)); };
543 Вызывает BeginField()
544 Вызывает AppendSwappedBytes(Value.A)
545 Вызывает AppendSwappedBytes(Value.B)
546 Вызывает AppendSwappedBytes(Value.C)
547 Вызывает AppendSwappedBytes(Value.D)
548 Вызывает EndField(ECbFieldType::Uuid)
```

<a id="sym-1202703"></a>

## FCbWriter::AddUuid::__anon2b9242010102

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 539 · function

```
FCbWriter::AddUuid::__anon2b9242010102(uint32 In)
```

Лямбда AST · строки 539–542

```
538 Захват лямбды — [this]
540 Записывает в In значение NETWORK_ORDER32(In)
541 Вызывает Data.Append(reinterpret_cast<const uint8*>(&In), sizeof(In))
```

<a id="sym-1202704"></a>

## FCbWriter::AddDateTimeTicks

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 551 · function

```
void FCbWriter::AddDateTimeTicks(const int64 Ticks)
```

AST · строки 551–557

```
553 Вызывает BeginField()
554 Объявляет — const uint64 RawValue = NETWORK_ORDER64(uint64(Ticks));
555 Вызывает Data.Append(reinterpret_cast<const uint8*>(&RawValue), sizeof(uint64))
556 Вызывает EndField(ECbFieldType::DateTime)
```

<a id="sym-1202705"></a>

## FCbWriter::AddDateTime

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 559 · function

```
void FCbWriter::AddDateTime(FUtf8StringView Name,FDateTime Value)
```

AST · строки 559–563

```
561 Вызывает SetName(Name)
562 Вызывает AddDateTime(Value)
```

<a id="sym-1202706"></a>

## FCbWriter::AddDateTime

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 565 · function

```
void FCbWriter::AddDateTime(const FDateTime Value)
```

AST · строки 565–568

```
567 Вызывает AddDateTimeTicks(Value.GetTicks())
```

<a id="sym-1202707"></a>

## FCbWriter::AddTimeSpanTicks

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 570 · function

```
void FCbWriter::AddTimeSpanTicks(const int64 Ticks)
```

AST · строки 570–576

```
572 Вызывает BeginField()
573 Объявляет — const uint64 RawValue = NETWORK_ORDER64(uint64(Ticks));
574 Вызывает Data.Append(reinterpret_cast<const uint8*>(&RawValue), sizeof(uint64))
575 Вызывает EndField(ECbFieldType::TimeSpan)
```

<a id="sym-1202708"></a>

## FCbWriter::AddTimeSpan

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 578 · function

```
void FCbWriter::AddTimeSpan(FUtf8StringView Name,FTimespan Value)
```

AST · строки 578–582

```
580 Вызывает SetName(Name)
581 Вызывает AddTimeSpan(Value)
```

<a id="sym-1202709"></a>

## FCbWriter::AddTimeSpan

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 584 · function

```
void FCbWriter::AddTimeSpan(const FTimespan Value)
```

AST · строки 584–587

```
586 Вызывает AddTimeSpanTicks(Value.GetTicks())
```

<a id="sym-1202710"></a>

## FCbWriter::AddObjectId

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 589 · function

```
void FCbWriter::AddObjectId(const FCbObjectId & Value)
```

AST · строки 589–595

```
591 Операция — static_assert(sizeof(FCbObjectId) == 12, "FCbObjectId is expected to be 12 bytes.");
592 Вызывает BeginField()
593 Вызывает Data.Append(reinterpret_cast<const uint8*>(&Value), sizeof(FCbObjectId))
594 Вызывает EndField(ECbFieldType::ObjectId)
```

<a id="sym-1202711"></a>

## FCbWriter::AddCustom

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 597 · function

```
void FCbWriter::AddCustom(const uint64 TypeId,const FMemoryView Value)
```

AST · строки 597–608

```
599 Вызывает BeginField()
600 Объявляет — const uint32 TypeByteCount = MeasureVarUInt(TypeId);
601 Объявляет — const uint64 Size = TypeByteCount + Value.GetSize();
602 Объявляет — const uint32 SizeByteCount = MeasureVarUInt(Size);
603 Объявляет — const int64 ValueOffset = Data.AddUninitialized(SizeByteCount + TypeByteCount);
604 Вызывает WriteVarUInt(Size, Data.GetData() + ValueOffset)
605 Вызывает WriteVarUInt(TypeId, Data.GetData() + ValueOffset + SizeByteCount)
606 Вызывает Data.Append(static_cast<const uint8*>(Value.GetData()), Value.GetSize())
607 Вызывает EndField(ECbFieldType::CustomById)
```

<a id="sym-1202712"></a>

## FCbWriter::AddCustom

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 610 · function

```
void FCbWriter::AddCustom(const FUtf8StringView TypeName,const FMemoryView Value)
```

AST · строки 610–629

```
612 Вызывает checkf(!TypeName.IsEmpty(), TEXT("Field '%s' requires a non-empty type name for its custom type."), *WriteToString<64>(GetActiveName()))
614 Вызывает BeginField()
616 Объявляет — const uint64 TypeNameLen = TypeName.Len();
617 Объявляет — const uint32 TypeNameLenByteCount = MeasureVarUInt(TypeNameLen);
619 Объявляет — const uint64 Size = TypeNameLenByteCount + TypeNameLen + Value.GetSize();
620 Объявляет — const uint32 SizeByteCount = MeasureVarUInt(Size);
622 Объявляет — const int64 ValueOffset = Data.AddUninitialized(SizeByteCount + TypeNameLenByteCount);
623 Вызывает WriteVarUInt(Size, Data.GetData() + ValueOffset)
624 Вызывает WriteVarUInt(TypeNameLen, Data.GetData() + ValueOffset + SizeByteCount)
625 Вызывает Data.Append(reinterpret_cast<const uint8*>(TypeName.GetData()), TypeNameLen)
626 Вызывает Data.Append(static_cast<const uint8*>(Value.GetData()), Value.GetSize())
628 Вызывает EndField(ECbFieldType::CustomByName)
```

<a id="sym-1202713"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 633 · function

```
FCbWriter & FCbWriter::operator <<(const FDateTime Value)
```

Границы Ctags · строки 633–637

```
635 Вызывает AddDateTime(Value)
636 Возвращает *this
```

<a id="sym-1202714"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 639 · function

```
FCbWriter & FCbWriter::operator <<(const FTimespan Value)
```

Границы Ctags · строки 639–643

```
641 Вызывает AddTimeSpan(Value)
642 Возвращает *this
```

<a id="sym-1202715"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 645 · function

```
FCbWriter & FCbWriter::operator <<(const FString & Value)
```

Границы Ctags · строки 645–649

```
647 Операция — *this << FStringView(Value)
648 Возвращает *this
```

<a id="sym-1202716"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 651 · function

```
FCbWriter & FCbWriter::operator <<(const FAnsiString & Value)
```

Границы Ctags · строки 651–655

```
653 Операция — *this << FAnsiStringView(Value)
654 Возвращает *this
```

<a id="sym-1202717"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 657 · function

```
FCbWriter & FCbWriter::operator <<(const FUtf8String & Value)
```

Границы Ctags · строки 657–661

```
659 Операция — *this << FUtf8StringView(Value)
660 Возвращает *this
```

<a id="sym-1202718"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Private/Serialization/CompactBinaryWriter.cpp, строка 663 · function

```
FCbWriter & FCbWriter::operator <<(FName Value)
```

Границы Ctags · строки 663–667

```
665 Операция — *this << WriteToUtf8String<FName::StringBufferSize>(Value).ToView()
666 Возвращает *this
```

<a id="sym-1202719"></a>

## operator <<

Source/Runtime/Core/Private/Serialization/CompressedChunkInfo.cpp, строка 9 · function

```
FArchive & operator <<(FArchive & Ar,FCompressedChunkInfo & Chunk)
```

Границы Ctags · строки 9–16

```
13 Операция — Ar << Chunk.CompressedSize
14 Операция — Ar << Chunk.UncompressedSize
15 Возвращает Ar
```

<a id="sym-1202720"></a>

## FCsvParser::FCsvParser

Source/Runtime/Core/Private/Serialization/Csv/CsvParser.cpp, строка 7 · function

```
FCsvParser::FCsvParser(FString && InSourceString)
```

AST · строки 7–14

```
8 Инициализирует — : SourceString(MoveTemp(InSourceString))
10 Если (!SourceString.IsEmpty())
12   Вызывает ParseRows()
```

<a id="sym-1202721"></a>

## FCsvParser::FCsvParser

Source/Runtime/Core/Private/Serialization/Csv/CsvParser.cpp, строка 16 · function

```
FCsvParser::FCsvParser(const FString & InSourceString)
```

AST · строки 16–23

```
17 Инициализирует — : SourceString(InSourceString)
19 Если (!SourceString.IsEmpty())
21   Вызывает ParseRows()
```

<a id="sym-1202722"></a>

## FCsvParser::ParseRows

Source/Runtime/Core/Private/Serialization/Csv/CsvParser.cpp, строка 25 · function

```
void FCsvParser::ParseRows()
```

AST · строки 25–35

```
27 Записывает в BufferStart значение &SourceString[0]
28 Записывает в ReadAt значение BufferStart
30 Объявляет — EParseResult Result;
31 Тело цикла — do
33   Записывает в Result значение ParseRow()
31 Условие продолжения — (Result != EParseResult::EndOfString)
```

<a id="sym-1202723"></a>

## FCsvParser::ParseRow

Source/Runtime/Core/Private/Serialization/Csv/CsvParser.cpp, строка 37 · function

```
FCsvParser::EParseResult FCsvParser::ParseRow()
```

AST · строки 37–57

```
40 Объявляет — const int8 NewLineSize = MeasureNewLine(ReadAt);
41 Если (NewLineSize)
43   Обновляет ReadAt операцией += с NewLineSize
44   Возвращает *ReadAt ? EParseResult::EndOfRow : EParseResult::EndOfString
47 Объявляет — EParseResult Result;
49 Вызывает Rows.Emplace()
50 Тело цикла — do
52   Записывает в Result значение ParseCell()
50 Условие продолжения — (Result == EParseResult::EndOfCell)
56 Возвращает Result
```

<a id="sym-1202724"></a>

## FCsvParser::ParseCell

Source/Runtime/Core/Private/Serialization/Csv/CsvParser.cpp, строка 59 · function

```
FCsvParser::EParseResult FCsvParser::ParseCell()
```

AST · строки 59–136

```
61 Объявляет — TCHAR* WriteAt = const_cast<TCHAR*>(ReadAt);
64 Объявляет — bool bQuoted = *ReadAt == '"';
66 Если (bQuoted)
69   Записывает в ReadAt значение ++WriteAt
72 Вызывает Rows.Last().Add(ReadAt)
74 Цикл с условием — while( *ReadAt )
77   Если (bQuoted)
79     Если (*ReadAt == '"')
83       Цикл с условием — while (*ReadAt == '"')
85         Операция — ++ReadAt
86         Записывает в bQuoted значение !bQuoted
89         Если (bQuoted)
91           Записывает в *WriteAt++ значение TEXT('"')
97       Записывает в *WriteAt значение TEXT('\0')
99       Переходит к следующей итерации — continue;
102   Иначе
105     Объявляет — const int8 NewLineSize = MeasureNewLine(ReadAt);
106     Если (NewLineSize != 0)
109       Записывает в *WriteAt значение TEXT('\0')
110       Обновляет ReadAt операцией += с NewLineSize
112       Возвращает *ReadAt ? EParseResult::EndOfRow : EParseResult::EndOfString
114     Иначе
114       Если (*ReadAt == ',')
116         Записывает в *WriteAt значение TEXT('\0')
117         Операция — ++ReadAt
122         Возвращает EParseResult::EndOfCell
125   Если (WriteAt != ReadAt)
127     Записывает в (*WriteAt++) значение (*ReadAt++)
129   Иначе
131     Записывает в ReadAt значение ++WriteAt
135 Возвращает EParseResult::EndOfString
```

<a id="sym-1202725"></a>

## FCsvParser::MeasureNewLine

Source/Runtime/Core/Private/Serialization/Csv/CsvParser.cpp, строка 138 · function

```
int8 FCsvParser::MeasureNewLine(const TCHAR * At)
```

AST · строки 138–153

```
140 Выбор ветви — switch(*At)
142   Ветка '\r'
143     Если (*(At+1) == '\n')
145       Возвращает 2
147     Возвращает 1
148   Ветка '\n'
149     Возвращает 1
150   Ветка default
151     Возвращает 0
```

<a id="sym-1202726"></a>

## CsvParser_Tests::CheckRow

Source/Runtime/Core/Private/Serialization/Csv/CsvParserTests.cpp, строка 16 · function

```
bool CsvParser_Tests::CheckRow(const TArray<const TCHAR * > & Row,const FString (& Expected)[N],int32 RowIndex,FAutomationTestBase * Test)
```

AST · строки 16–34

```
18 Если (Row.Num() != N)
20   Вызывает Test->AddError(FString::Printf(TEXT("Row %d has the wrong number of cells. Expected %d, but parsed result has %d."), RowIndex, N, Row.Num()))
21   Возвращает false
24 Цикл — for (int32 Cell = 0; Cell < Row.Num(); ++Cell)
26   Если (FCString::Strcmp(Row[Cell], *Expected[Cell]) != 0)
28     Вызывает Test->AddError(FString::Printf(TEXT("Cell %d on row %d did not parse correctly. Expected:\n%s\nBut parsed result was:\n%s"), Cell, RowIndex, *Expected[Cell], Row[Cell]))
29     Возвращает false
33 Возвращает true
```

<a id="sym-1202727"></a>

## CsvParser_Tests::CheckRows

Source/Runtime/Core/Private/Serialization/Csv/CsvParserTests.cpp, строка 37 · function

```
bool CsvParser_Tests::CheckRows(const FCsvParser::FRows & Rows,const FString (& Expected)[RowCount][CellCount],FAutomationTestBase * Test)
```

AST · строки 37–54

```
39 Если (Rows.Num() != RowCount)
41   Вызывает Test->AddError(FString::Printf(TEXT("Parser generated wrong number of rows. Expected %d, but parsed result has %d."), RowCount, Rows.Num()))
42   Возвращает false
45 Цикл — for (int32 Row = 0; Row < RowCount; ++Row)
47   Если (!CheckRow(Rows[Row], Expected[Row], Row, Test))
49     Возвращает false
53 Возвращает true
```

<a id="sym-1202728"></a>

## FBasicTest::RunTest

Source/Runtime/Core/Private/Serialization/Csv/CsvParserTests.cpp, строка 59 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBasicTest,"System.Core.CSV Parser.Basic",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FBasicTest::RunTest(const FString & Parameters)
```

AST · строки 59–70

```
61 Объявляет — FString Str = "1,2,3,4\n5,6,7,8";
62 Объявляет — const FCsvParser Parser(MoveTemp(Str));
64 Объявляет — const FString Expected[][4] = { { "1", "2", "3", "4" }, { "5", "6", "7", "8" } };
69 Возвращает CsvParser_Tests::CheckRows(Parser.GetRows(), Expected, this)
```

<a id="sym-1202729"></a>

## FQuotedStringTest::RunTest

Source/Runtime/Core/Private/Serialization/Csv/CsvParserTests.cpp, строка 74 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FQuotedStringTest,"System.Core.CSV Parser.Quoted String",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FQuotedStringTest::RunTest(const FString & Parameters)
```

AST · строки 74–88

```
76 Объявляет — FString Str = "\"Quoted with nested \"\"quotes\"\", and \"\"commas\"\"\" \"unquoted due to \"whitespace\" , second \" unquoted\n" "\"Quoted\nString,With\nNewlines\",\"\"\n" "1,\"2\"\n";
79 Объявляет — const FCsvParser Parser(MoveTemp(Str));
81 Объявляет — const FString Expected[][2] = { { "Quoted with nested \"quotes\", and \"commas\" \"unquoted due to \"whitespace\" ", " second \" unquoted" }, { "Quoted\nString,With\nNewlines", "" }, { "1", "2" }, };
87 Возвращает CsvParser_Tests::CheckRows(Parser.GetRows(), Expected, this)
```

<a id="sym-1202730"></a>

## FEmptyCellsTest::RunTest

Source/Runtime/Core/Private/Serialization/Csv/CsvParserTests.cpp, строка 92 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEmptyCellsTest,"System.Core.CSV Parser.Empty Cells",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEmptyCellsTest::RunTest(const FString & Parameters)
```

AST · строки 92–106

```
94 Объявляет — FString Str = ",,,\n" ",,,\n" " , , , \n";
97 Объявляет — const FCsvParser Parser(MoveTemp(Str));
99 Объявляет — const FString Expected[][4] = { { "", "", "", "" }, { "", "", "", "" }, { " ", " ", " ", " " }, // Whitespace is significant in csv };
105 Возвращает CsvParser_Tests::CheckRows(Parser.GetRows(), Expected, this)
```

<a id="sym-1202731"></a>

## FMixedNewLinesTest::RunTest

Source/Runtime/Core/Private/Serialization/Csv/CsvParserTests.cpp, строка 110 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMixedNewLinesTest,"System.Core.CSV Parser.Mixed Newlines",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMixedNewLinesTest::RunTest(const FString & Parameters)
```

AST · строки 110–119

```
112 Объявляет — const FCsvParser Parser(FString("1\r2\n3\r\n4\n\n5\r\r6\r\n\r\n7\n\r8"));
114 Объявляет — const FString Expected[][1] = { { "1" }, { "2" }, { "3" }, { "4" }, { "5" }, { "6" }, { "7" }, { "8" }, };
118 Возвращает CsvParser_Tests::CheckRows(Parser.GetRows(), Expected, this)
```

<a id="sym-1202732"></a>

## FEmptyStringTest::RunTest

Source/Runtime/Core/Private/Serialization/Csv/CsvParserTests.cpp, строка 123 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEmptyStringTest,"System.Core.CSV Parser.Empty String",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEmptyStringTest::RunTest(const FString & Parameters)
```

AST · строки 123–127

```
125 Возвращает FCsvParser(FString()).GetRows().Num() == 0 && FCsvParser(FString("")).GetRows().Num() == 0
```

<a id="sym-1202733"></a>

## FOnlyNewLinesTest::RunTest

Source/Runtime/Core/Private/Serialization/Csv/CsvParserTests.cpp, строка 131 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOnlyNewLinesTest,"System.Core.CSV Parser.Only Newlines",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOnlyNewLinesTest::RunTest(const FString & Parameters)
```

AST · строки 131–134

```
133 Возвращает FCsvParser(FString("\r\n\r\r\n\n\r\n\n\r")).GetRows().Num() == 0
```

<a id="sym-1202734"></a>

## FEndOfStringTest::RunTest

Source/Runtime/Core/Private/Serialization/Csv/CsvParserTests.cpp, строка 138 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEndOfStringTest,"System.Core.CSV Parser.End of String",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FEndOfStringTest::RunTest(const FString & Parameters)
```

AST · строки 138–183

```
140 Объявляет — bool bSuccess = true;
143 Объявляет — const FCsvParser Parser(TEXT(",,,"));
145 Объявляет — const FString Expected[][4] = { { "", "", "", "" }, };
149 Обновляет bSuccess операцией &= с CsvParser_Tests::CheckRows(Parser.GetRows(), Expected, this)
153 Объявляет — const FCsvParser Parser(TEXT("\"\",\"\",\"\",\"\""));
155 Объявляет — const FString Expected[][4] = { { "", "", "", "" }, };
159 Обновляет bSuccess операцией &= с CsvParser_Tests::CheckRows(Parser.GetRows(), Expected, this)
163 Объявляет — const FCsvParser Parser(TEXT(",,,\n"));
165 Объявляет — const FString Expected[][4] = { { "", "", "", "" }, };
169 Обновляет bSuccess операцией &= с CsvParser_Tests::CheckRows(Parser.GetRows(), Expected, this)
173 Объявляет — const FCsvParser Parser(TEXT("\"\",\"\",\"\",\"\"\n"));
175 Объявляет — const FString Expected[][4] = { { "", "", "", "" }, };
179 Обновляет bSuccess операцией &= с CsvParser_Tests::CheckRows(Parser.GetRows(), Expected, this)
182 Возвращает bSuccess
```

<a id="sym-1202735"></a>

## __anon6de9cb790111::GetUnusedCustomVersion

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 28 · function

```
const FCustomVersion & __anon6de9cb790111::GetUnusedCustomVersion()
```

Границы Ctags · строки 28–32

```
30 Объявляет — static const FCustomVersion UnusedCustomVersion(UnusedCustomVersionKey, 0, TEXT("Unused custom version"));
31 Возвращает UnusedCustomVersion
```

<a id="sym-1202736"></a>

## __anon6de9cb790111::FEnumCustomVersion_DEPRECATED::ToCustomVersion

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 39 · function

```
FCustomVersion __anon6de9cb790111::FEnumCustomVersion_DEPRECATED::ToCustomVersion() const
```

AST · строки 39–43

```
42 Возвращает FCustomVersion(FGuid(0, 0, 0, Tag), Version, *FString::Printf(TEXT("EnumTag%u"), Tag))
```

<a id="sym-1202737"></a>

## __anon6de9cb790111::operator <<

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 46 · function

```
void __anon6de9cb790111::operator <<(FStructuredArchive::FSlot Slot,FEnumCustomVersion_DEPRECATED & Version)
```

AST · строки 46–52

```
49 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
50 Операция — Record << SA_VALUE(TEXT("Tag"), Version.Tag)
51 Операция — Record << SA_VALUE(TEXT("Version"), Version.Version)
```

<a id="sym-1202738"></a>

## __anon6de9cb790111::operator <<

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 54 · function

```
FArchive & __anon6de9cb790111::operator <<(FArchive & Ar,FEnumCustomVersion_DEPRECATED & Version)
```

Границы Ctags · строки 54–58

```
56 Операция — FStructuredArchiveFromArchive(Ar).GetSlot() << Version
57 Возвращает Ar
```

<a id="sym-1202739"></a>

## __anon6de9cb790111::FGuidCustomVersion_DEPRECATED::ToCustomVersion

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 66 · function

```
FCustomVersion __anon6de9cb790111::FGuidCustomVersion_DEPRECATED::ToCustomVersion() const
```

Возвращает результат FCustomVersion с аргументами Key, Version, *FriendlyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает FCustomVersion(Key, Version, *FriendlyName)
```

<a id="sym-1202740"></a>

## __anon6de9cb790111::operator <<

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 72 · function

```
void __anon6de9cb790111::operator <<(FStructuredArchive::FSlot Slot,FGuidCustomVersion_DEPRECATED & Version)
```

AST · строки 72–78

```
74 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
75 Операция — Record << SA_VALUE(TEXT("Key"), Version.Key)
76 Операция — Record << SA_VALUE(TEXT("Version"), Version.Version)
77 Операция — Record << SA_VALUE(TEXT("FriendlyName"), Version.FriendlyName)
```

<a id="sym-1202741"></a>

## __anon6de9cb790111::operator <<

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 80 · function

```
FArchive & __anon6de9cb790111::operator <<(FArchive & Ar,FGuidCustomVersion_DEPRECATED & Version)
```

Границы Ctags · строки 80–84

```
82 Операция — FStructuredArchiveFromArchive(Ar).GetSlot() << Version
83 Возвращает Ar
```

<a id="sym-1202742"></a>

## FStaticCustomVersionRegistry::Get

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 102 · function

```
FStaticCustomVersionRegistry & FStaticCustomVersionRegistry::Get()
```

Границы Ctags · строки 102–106

```
104 Объявляет — static FStaticCustomVersionRegistry Singleton;
105 Возвращает Singleton
```

<a id="sym-1202743"></a>

## FStaticCustomVersionRegistry::Find

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 108 · function

```
TOptional<FCustomVersion> FStaticCustomVersionRegistry::Find(const FGuid & Guid) const
```

AST · строки 108–121

```
110 Если (const FCustomVersion* RegisteredVersion = Registered.GetVersion(Guid))
112   Возвращает *RegisteredVersion
115 Если (const FPendingRegistration* Pending = Queue.Find(Guid))
117   Возвращает FCustomVersion(Guid, Pending->Version, Pending->FriendlyName, Pending->ValidatorFunc)
120 Возвращает TOptional<FCustomVersion>()
```

<a id="sym-1202744"></a>

## FStaticCustomVersionRegistry::RegisterQueue

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 123 · function

```
void FStaticCustomVersionRegistry::RegisterQueue()
```

AST · строки 123–156

```
125 Если (Queue.Num())
127   Перебор — for (const TPair<FGuid, FPendingRegistration>& Queued : Queue)
130     Если (FCustomVersion* ExistingRegistration = Registered.Versions.FindByKey(Queued.Key))
137       Вызывает ensureMsgf( ExistingRegistration->Version == Queued.Value.Version && ExistingRegistration->GetFriendlyName() == Queued.Value.FriendlyName, TEXT("Custom version registrations cannot change between hotreloads - \"%s\" version %d is being reregistered as \"%s\" version %d"), *ExistingRegistration->GetFriendlyName().ToString(), ExistingRegistration->Version, Queued.Value.FriendlyName, Queued.Value.Version )
146       Операция — ++ExistingRegistration->ReferenceCount
148     Иначе
150       Вызывает Registered.Versions.Add(FCustomVersion(Queued.Key, Queued.Value.Version, Queued.Value.FriendlyName, Queued.Value.ValidatorFunc))
154   Вызывает Queue.Empty()
```

<a id="sym-1202745"></a>

## FStaticCustomVersionRegistry::Unregister

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 158 · function

```
void FStaticCustomVersionRegistry::Unregister(FGuid Key)
```

AST · строки 158–175

```
160 Если (Queue.Remove(Key) == 0)
162   Объявляет — const int32 KeyIndex = Registered.Versions.IndexOfByKey(Key);
165   Вызывает check(KeyIndex != INDEX_NONE)
167   Объявляет — FCustomVersion* FoundKey = &Registered.Versions[KeyIndex];
169   Операция — --FoundKey->ReferenceCount
170   Если (FoundKey->ReferenceCount == 0)
172     Вызывает Registered.Versions.RemoveAtSwap(KeyIndex)
```

<a id="sym-1202746"></a>

## FCurrentCustomVersions::GetAll

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 178 · function

```
FCustomVersionContainer FCurrentCustomVersions::GetAll()
```

AST · строки 178–194

```
180 Объявляет — FStaticCustomVersionRegistry& Registry = FStaticCustomVersionRegistry::Get();
183 Объявляет — UE::TReadScopeLock Scope(Registry.Lock);
185 Если (Registry.Queue.Num() == 0)
187   Возвращает Registry.Registered
191 Объявляет — UE::TWriteScopeLock Scope(Registry.Lock);
192 Вызывает Registry.RegisterQueue()
193 Возвращает Registry.Registered
```

<a id="sym-1202747"></a>

## FCurrentCustomVersions::Get

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 196 · function

```
TOptional<FCustomVersion> FCurrentCustomVersions::Get(const FGuid & Guid)
```

AST · строки 196–202

```
198 Объявляет — FStaticCustomVersionRegistry& Registry = FStaticCustomVersionRegistry::Get();
200 Объявляет — UE::TReadScopeLock Scope(Registry.Lock);
201 Возвращает Registry.Find(Guid)
```

<a id="sym-1202748"></a>

## FCurrentCustomVersions::Compare

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 204 · function

```
TArray<FCustomVersionDifference> FCurrentCustomVersions::Compare(const FCustomVersionArray & CompareVersions,const TCHAR * DebugContext)
```

AST · строки 204–236

```
206 Объявляет — TArray<FCustomVersionDifference> Result;
208 Если (CompareVersions.Num())
210   Объявляет — FStaticCustomVersionRegistry& Registry = FStaticCustomVersionRegistry::Get();
212   Объявляет — UE::TReadScopeLock Scope(Registry.Lock);
214   Перебор — for (const FCustomVersion& CompareVersion : CompareVersions)
216     Если (TOptional<FCustomVersion> CurrentVersion = Registry.Find(CompareVersion.Key))
218       Если (CurrentVersion.GetValue().Validator && !CurrentVersion.GetValue().Validator(CompareVersion, CompareVersions, DebugContext))
220         Вызывает Result.Add({ ECustomVersionDifference::Invalid, &CompareVersion })
222       Иначе
222         Если (int Delta = CurrentVersion.GetValue().Version - CompareVersion.Version)
224           Вызывает Result.Add({ Delta < 0 ? ECustomVersionDifference::Newer : ECustomVersionDifference::Older, &CompareVersion })
228     Иначе
230       Вызывает Result.Add({ ECustomVersionDifference::Missing, &CompareVersion })
235 Возвращает Result
```

<a id="sym-1202749"></a>

## FCurrentCustomVersions::Register

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 238 · function

```
void FCurrentCustomVersions::Register(const FGuid & Key,int32 Version,const TCHAR * Name,CustomVersionValidatorFunc ValidatorFunc)
```

AST · строки 238–245

```
240 Объявляет — FStaticCustomVersionRegistry& Registry = FStaticCustomVersionRegistry::Get();
242 Объявляет — UE::TWriteScopeLock Scope(Registry.Lock);
243 Вызывает check(Registry.Queue.Find(Key) == nullptr)
244 Вызывает Registry.Queue.Add(Key, { Version, Name, ValidatorFunc })
```

<a id="sym-1202750"></a>

## FCurrentCustomVersions::Unregister

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 247 · function

```
void FCurrentCustomVersions::Unregister(const FGuid & Key)
```

AST · строки 247–253

```
249 Объявляет — FStaticCustomVersionRegistry& Registry = FStaticCustomVersionRegistry::Get();
251 Объявляет — UE::TWriteScopeLock Scope(Registry.Lock);
252 Вызывает Registry.Unregister(Key)
```

<a id="sym-1202751"></a>

## FCustomVersion::GetFriendlyName

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 255 · function

```
const FName FCustomVersion::GetFriendlyName() const
```

AST · строки 255–265

```
257 Если (FriendlyName == NAME_None)
259   Если (TOptional<FCustomVersion> CurrentVersion = FCurrentCustomVersions::Get(Key))
261     Записывает в FriendlyName значение CurrentVersion.GetValue().GetFriendlyName()
264 Возвращает FriendlyName
```

<a id="sym-1202752"></a>

## FCustomVersionContainer::Empty

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 267 · function

```
void FCustomVersionContainer::Empty()
```

Передаёт управление Versions.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает Versions.Empty()
```

<a id="sym-1202753"></a>

## FCustomVersionContainer::SortByKey

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 272 · function

```
void FCustomVersionContainer::SortByKey()
```

Передаёт управление Algo::SortBy с аргументами Versions, &FCustomVersion::Key. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает Algo::SortBy(Versions, &FCustomVersion::Key)
```

<a id="sym-1202754"></a>

## FCustomVersionContainer::ToString

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 277 · function

```
FString FCustomVersionContainer::ToString(const FString & Indent) const
```

AST · строки 277–290

```
279 Объявляет — TStringBuilder<2048> VersionsAsString;
280 Перебор — for (const FCustomVersion& SomeVersion : Versions)
282   Операция — VersionsAsString << Indent << TEXTVIEW("Key=") << SomeVersion.Key << TEXTVIEW(" Version = ") << SomeVersion.Version << TEXTVIEW(" Friendly Name = ") << SomeVersion.GetFriendlyName() << TEXTVIEW("\n")
289 Возвращает FString(VersionsAsString)
```

<a id="sym-1202755"></a>

## operator <<

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 292 · function

```
FArchive & operator <<(FArchive & Ar,FCustomVersion & Version)
```

Границы Ctags · строки 292–296

```
294 Операция — FStructuredArchiveFromArchive(Ar).GetSlot() << Version
295 Возвращает Ar
```

<a id="sym-1202756"></a>

## operator <<

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 298 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FCustomVersion & Version)
```

AST · строки 298–303

```
300 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
301 Операция — Record << SA_VALUE(TEXT("Key"), Version.Key)
302 Операция — Record << SA_VALUE(TEXT("Version"), Version.Version)
```

<a id="sym-1202757"></a>

## FCustomVersionContainer::Serialize

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 305 · function

```
void FCustomVersionContainer::Serialize(FArchive & Ar,ECustomVersionSerializationFormat Format)
```

AST · строки 305–308

```
307 Вызывает Serialize(FStructuredArchiveFromArchive(Ar).GetSlot(), Format)
```

<a id="sym-1202758"></a>

## FCustomVersionContainer::Serialize

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 310 · function

```
void FCustomVersionContainer::Serialize(FStructuredArchive::FSlot Slot,ECustomVersionSerializationFormat Format)
```

AST · строки 310–353

```
312 Выбор ветви — switch (Format)
314   Ветка default
314     Вызывает check(false)
316   Ветка ECustomVersionSerializationFormat::Enums
319     Вызывает check(Slot.GetUnderlyingArchive().IsLoading())
321     Объявляет — TArray<FEnumCustomVersion_DEPRECATED> OldTags;
322     Операция — Slot << OldTags
324     Вызывает Versions.Empty(OldTags.Num())
325     Цикл — for (auto It = OldTags.CreateConstIterator(); It; ++It)
327       Вызывает Versions.Add(It->ToCustomVersion())
330     Выходит из ближайшего цикла или switch — break;
332   Ветка ECustomVersionSerializationFormat::Guids
335     Вызывает check(Slot.GetUnderlyingArchive().IsLoading())
337     Объявляет — TArray<FGuidCustomVersion_DEPRECATED> VersionArray;
338     Операция — Slot << VersionArray
339     Вызывает Versions.Empty(VersionArray.Num())
340     Перебор — for (FGuidCustomVersion_DEPRECATED& OldVer : VersionArray)
342       Вызывает Versions.Add(OldVer.ToCustomVersion())
345     Выходит из ближайшего цикла или switch — break;
347   Ветка ECustomVersionSerializationFormat::Optimized
349     Операция — Slot << Versions
351     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1202759"></a>

## FCustomVersionContainer::GetVersion

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 355 · function

```
const FCustomVersion * FCustomVersionContainer::GetVersion(FGuid Key) const
```

AST · строки 355–365

```
359 Если (Key == UnusedCustomVersionKey)
361   Возвращает &GetUnusedCustomVersion()
364 Возвращает Versions.FindByKey(Key)
```

<a id="sym-1202760"></a>

## FCustomVersionContainer::GetFriendlyName

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 367 · function

```
const FName FCustomVersionContainer::GetFriendlyName(FGuid Key) const
```

AST · строки 367–376

```
369 Объявляет — FName FriendlyName = NAME_None;
370 Объявляет — const FCustomVersion* CustomVersion = GetVersion(Key);
371 Если (CustomVersion)
373   Записывает в FriendlyName значение CustomVersion->FriendlyName
375 Возвращает FriendlyName
```

<a id="sym-1202761"></a>

## FCustomVersionContainer::SetVersion

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 378 · function

```
void FCustomVersionContainer::SetVersion(FGuid CustomKey,int32 Version,FName FriendlyName)
```

AST · строки 378–394

```
380 Если (CustomKey == UnusedCustomVersionKey)
382   Завершает вызов без значения
385 Если (FCustomVersion* Found = Versions.FindByKey(CustomKey))
387   Записывает в Found->Version значение Version
388   Записывает в Found->FriendlyName значение FriendlyName
390 Иначе
392   Вызывает Versions.Add(FCustomVersion(CustomKey, Version, FriendlyName))
```

<a id="sym-1202762"></a>

## FCustomVersionContainer::SetVersionUsingRegistry

Source/Runtime/Core/Private/Serialization/CustomVersion.cpp, строка 396 · function

```
void FCustomVersionContainer::SetVersionUsingRegistry(FGuid CustomKey,ESetCustomVersionFlags Options)
```

AST с фрагментами · строки 396–430

```
398 Если (CustomKey == UnusedCustomVersionKey)
400   Завершает вызов без значения
403 Если (FCustomVersion* Found = Versions.FindByKey(CustomKey))
405   Если (EnumHasAnyFlags(Options, ESetCustomVersionFlags::SkipUpdateExistingVersion))
407     Завершает вызов без значения
410   Объявляет — TOptional<FCustomVersion> RegisteredVersion;
411   Операция — UE_AUTORTFM_OPEN{ RegisteredVersion = FCurrentCustomVersions::Get(CustomKey); }
414   Вызывает checkf(RegisteredVersion, TEXT("Attempted to set a version that is not registered"))
416   Записывает в Found->Version значение RegisteredVersion->Version
417   Записывает в Found->FriendlyName значение RegisteredVersion->FriendlyName
419 Иначе
421   Объявляет — TOptional<FCustomVersion> RegisteredVersion;
422   Операция — UE_AUTORTFM_OPEN{ RegisteredVersion = FCurrentCustomVersions::Get(CustomKey); }
426   Вызывает checkf(RegisteredVersion, TEXT("Attempted to set a version that is not registered"))
428   Вызывает Versions.Emplace(FCustomVersion(CustomKey, RegisteredVersion->Version, RegisteredVersion->FriendlyName))
```

<a id="sym-1202763"></a>

## operator <<

Source/Runtime/Core/Private/Serialization/FileRegions.cpp, строка 13 · function

```
FArchive & operator <<(FArchive & Ar,FFileRegion & Region)
```

Границы Ctags · строки 13–19

```
15 Операция — Ar << Region.Offset
16 Операция — Ar << Region.Length
17 Операция — Ar << Region.Type
18 Возвращает Ar
```

<a id="sym-1202764"></a>

## operator <<

Source/Runtime/Core/Private/Serialization/FileRegions.cpp, строка 21 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FFileRegion & Region)
```

Границы Ctags · строки 21–32

```
23 Вызывает Writer.BeginObject()
25 Операция — Writer << "offset" << Region.Offset
26 Операция — Writer << "length" << Region.Length
27 Операция — Writer << "type" << static_cast<uint8>(Region.Type)
29 Вызывает Writer.EndObject()
31 Возвращает Writer
```

<a id="sym-1202765"></a>

## FFileRegion::LoadFromCompactBinary

Source/Runtime/Core/Private/Serialization/FileRegions.cpp, строка 34 · function

```
bool FFileRegion::LoadFromCompactBinary(FCbFieldView Obj,FFileRegion & OutRegion)
```

AST · строки 34–41

```
36 Записывает в OutRegion.Offset значение Obj["offset"].AsUInt64()
37 Записывает в OutRegion.Length значение Obj["length"].AsUInt64()
38 Записывает в OutRegion.Type значение static_cast<EFileRegionType>(Obj["type"].AsUInt8())
40 Возвращает true
```

<a id="sym-1202766"></a>

## FFileRegion::SerializeFileRegions

Source/Runtime/Core/Private/Serialization/FileRegions.cpp, строка 44 · function

```
void FFileRegion::SerializeFileRegions(class FArchive & Ar,TArray<FFileRegion> & Regions)
```

AST · строки 44–47

```
46 Операция — Ar << Regions
```

<a id="sym-1202767"></a>

## FFileRegion::AccumulateFileRegions

Source/Runtime/Core/Private/Serialization/FileRegions.cpp, строка 49 · function

```
void FFileRegion::AccumulateFileRegions(TArray<FFileRegion> & InOutRegions,int64 EntryOffset,int64 PayloadOffset,int64 EndOffset,TArrayView<const FFileRegion> InInnerFileRegions)
```

AST · строки 49–98

```
52 Объявляет — TArray<FFileRegion> InnerFileRegions(InInnerFileRegions);
53 Перебор — for (FFileRegion& Region : InnerFileRegions)
55   Обновляет Region.Offset операцией += с PayloadOffset
58 Объявляет — int32 LastRegionIndex = -1;
59 Объявляет — auto AppendRegion = [&](FFileRegion NewRegion) { if (LastRegionIndex == -1 || InOutRegions[LastRegionIndex].Type != NewRegion.Type) { // First region in this file, or the type changed. LastRegionIndex = InOutRegions.Add(NewRegion); } else { // Merge contiguous regions with the same type into a single region. FFileRegion& PrevRegion = InOutRegions[LastRegionIndex]; check(NewRegion.Offset == PrevRegion.Offset + PrevRegion.Length); // Regions must be contiguous PrevRegion.Length += NewRegion.Length; } };
75 Объявляет — int64 CurrentOffset = EntryOffset;
76 Цикл — for (int32 Index = 0; Index < InnerFileRegions.Num(); ++Index)
78   Объявляет — FFileRegion& CurrentRegion = InnerFileRegions[Index];
79   Если (CurrentRegion.Length == 0)
80     Переходит к следующей итерации — continue;
82   Если (CurrentOffset < int64(CurrentRegion.Offset))
85     Вызывает AppendRegion(FFileRegion(CurrentOffset, CurrentRegion.Offset - CurrentOffset, EFileRegionType::None))
88   Вызывает AppendRegion(CurrentRegion)
90   Записывает в CurrentOffset значение CurrentRegion.Offset + CurrentRegion.Length
93 Если (CurrentOffset < EndOffset)
96   Вызывает AppendRegion(FFileRegion(CurrentOffset, EndOffset - CurrentOffset, EFileRegionType::None))
```

<a id="sym-1202768"></a>

## FFileRegion::AccumulateFileRegions::__anon4b5608cf0102

Source/Runtime/Core/Private/Serialization/FileRegions.cpp, строка 60 · function

```
FFileRegion::AccumulateFileRegions::__anon4b5608cf0102(FFileRegion NewRegion)
```

Лямбда AST · строки 60–73

```
59 Захват лямбды — [&]
61 Если (LastRegionIndex == -1 || InOutRegions[LastRegionIndex].Type != NewRegion.Type)
64   Записывает в LastRegionIndex значение InOutRegions.Add(NewRegion)
66 Иначе
69   Объявляет — FFileRegion& PrevRegion = InOutRegions[LastRegionIndex];
70   Вызывает check(NewRegion.Offset == PrevRegion.Offset + PrevRegion.Length)
71   Обновляет PrevRegion.Length операцией += с NewRegion.Length
```

<a id="sym-1202769"></a>

## FBinaryArchiveFormatter::FBinaryArchiveFormatter

Source/Runtime/Core/Private/Serialization/Formatters/BinaryArchiveFormatter.cpp, строка 5 · function

```
FBinaryArchiveFormatter::FBinaryArchiveFormatter(FArchive & InInner)
```

AST · строки 5–8

```
6 Инициализирует — : Inner(InInner)
7 Пустое тело функции.
```

<a id="sym-1202770"></a>

## FBinaryArchiveFormatter::~FBinaryArchiveFormatter

Source/Runtime/Core/Private/Serialization/Formatters/BinaryArchiveFormatter.cpp, строка 10 · function

```
FBinaryArchiveFormatter::~FBinaryArchiveFormatter()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1202771"></a>

## FBinaryArchiveFormatter::HasDocumentTree

Source/Runtime/Core/Private/Serialization/Formatters/BinaryArchiveFormatter.cpp, строка 14 · function

```
bool FBinaryArchiveFormatter::HasDocumentTree() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 14–17

```
16 Возвращает false
```

<a id="sym-1202772"></a>

## FLargeMemoryData::FLargeMemoryData

Source/Runtime/Core/Private/Serialization/LargeMemoryData.cpp, строка 26 · function

```
FLargeMemoryData::FLargeMemoryData(const int64 PreAllocateBytes)
```

AST · строки 26–32

```
27 Инициализирует — : Data(nullptr) , NumBytes(FMath::Max<int64>(0, PreAllocateBytes)) , MaxBytes(0)
31 Вызывает GrowBuffer()
```

<a id="sym-1202773"></a>

## FLargeMemoryData::~FLargeMemoryData

Source/Runtime/Core/Private/Serialization/LargeMemoryData.cpp, строка 34 · function

```
FLargeMemoryData::~FLargeMemoryData()
```

AST · строки 34–40

```
36 Если (Data)
38   Вызывает FMemory::Free(Data)
```

<a id="sym-1202774"></a>

## FLargeMemoryData::Write

Source/Runtime/Core/Private/Serialization/LargeMemoryData.cpp, строка 42 · function

```
bool FLargeMemoryData::Write(void * InData,int64 InOffset,int64 InNum)
```

AST · строки 42–65

```
45 Если (InOffset >= 0 && (InData ? InNum >= 0 : InNum == 0))
48   Записывает в NumBytes значение FMath::Max<int64>(NumBytes, InOffset + InNum)
49   Если (NumBytes > MaxBytes)
51     Вызывает GrowBuffer()
54   Если (InNum)
56     Вызывает FMemory::Memcpy(&Data[InOffset], InData, InNum)
59   Возвращает true
61 Иначе
63   Возвращает false
```

<a id="sym-1202775"></a>

## FLargeMemoryData::Read

Source/Runtime/Core/Private/Serialization/LargeMemoryData.cpp, строка 67 · function

```
bool FLargeMemoryData::Read(void * OutData,int64 InOffset,int64 InNum) const
```

AST · строки 67–83

```
70 Если (InOffset >= 0 && (OutData ? InNum >= 0 : InNum == 0) && (InOffset + InNum <= NumBytes))
72   Если (InNum)
74     Вызывает FMemory::Memcpy(OutData, &Data[InOffset], InNum)
77   Возвращает true
79 Иначе
81   Возвращает false
```

<a id="sym-1202776"></a>

## FLargeMemoryData::ReleaseOwnership

Source/Runtime/Core/Private/Serialization/LargeMemoryData.cpp, строка 85 · function

```
uint8 * FLargeMemoryData::ReleaseOwnership()
```

AST · строки 85–94

```
87 Объявляет — uint8* ReturnData = Data;
89 Записывает в Data значение nullptr
90 Записывает в NumBytes значение 0
91 Записывает в MaxBytes значение 0
93 Возвращает ReturnData
```

<a id="sym-1202777"></a>

## FLargeMemoryData::Reserve

Source/Runtime/Core/Private/Serialization/LargeMemoryData.cpp, строка 96 · function

```
void FLargeMemoryData::Reserve(int64 NewMax)
```

AST · строки 96–105

```
98 Если (MaxBytes < NewMax)
101   Записывает в MaxBytes значение NewMax
103   Записывает в Data значение (uint8*)FMemory::Realloc(Data, MaxBytes)
```

<a id="sym-1202778"></a>

## FLargeMemoryData::GrowBuffer

Source/Runtime/Core/Private/Serialization/LargeMemoryData.cpp, строка 107 · function

```
void FLargeMemoryData::GrowBuffer()
```

AST · строки 107–120

```
110 Записывает в MaxBytes значение FMath::Max<int64>(64 * 1024, FMemory::QuantizeSize(NumBytes + 3 * NumBytes / 8 + 16))
112 Если (Data)
114   Записывает в Data значение (uint8*)FMemory::Realloc(Data, MaxBytes)
116 Иначе
118   Записывает в Data значение (uint8*)FMemory::Malloc(MaxBytes)
```

<a id="sym-1202779"></a>

## FPooledLargeMemoryData::FPooledLargeMemoryData

Source/Runtime/Core/Private/Serialization/LargeMemoryData.cpp, строка 129 · function

```
FPooledLargeMemoryData::FPooledLargeMemoryData()
```

AST · строки 129–144

```
131 Вызывает AutoRTFM::Open([&] { Data = FreeList.Pop(); if (Data != nullptr) { --FreeListLength; } else { Data = new FLargeMemoryData(); } })
143 Вызывает AutoRTFM::OnAbort([Data = this->Data] { Free(Data); })
```

<a id="sym-1202780"></a>

## FPooledLargeMemoryData::FPooledLargeMemoryData::__anon202ec2160102

Source/Runtime/Core/Private/Serialization/LargeMemoryData.cpp, строка 132 · function

```
FPooledLargeMemoryData::FPooledLargeMemoryData::__anon202ec2160102
```

Лямбда AST · строки 132–142

```
131 Захват лямбды — [&]
133 Записывает в Data значение FreeList.Pop()
134 Если (Data != nullptr)
136   Операция — --FreeListLength
138 Иначе
140   Записывает в Data значение new FLargeMemoryData()
```

<a id="sym-1202781"></a>

## FPooledLargeMemoryData::FPooledLargeMemoryData::__anon202ec2160202

Source/Runtime/Core/Private/Serialization/LargeMemoryData.cpp, строка 143 · function

```
FPooledLargeMemoryData::FPooledLargeMemoryData::__anon202ec2160202
```

Лямбда AST · строки 143–143

```
143 Захват лямбды — [Data = this->Data]
143 Вызывает Free(Data)
```

<a id="sym-1202782"></a>

## FPooledLargeMemoryData::~FPooledLargeMemoryData

Source/Runtime/Core/Private/Serialization/LargeMemoryData.cpp, строка 146 · function

```
FPooledLargeMemoryData::~FPooledLargeMemoryData()
```

AST · строки 146–152

```
151 Вызывает AutoRTFM::OnCommit([Data = this->Data] { Free(Data); })
```

<a id="sym-1202783"></a>

## FPooledLargeMemoryData::~FPooledLargeMemoryData::__anon202ec2160302

Source/Runtime/Core/Private/Serialization/LargeMemoryData.cpp, строка 151 · function

```
FPooledLargeMemoryData::~FPooledLargeMemoryData::__anon202ec2160302
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — [Data = this->Data]
151 Вызывает Free(Data)
```

<a id="sym-1202784"></a>

## FPooledLargeMemoryData::Free

Source/Runtime/Core/Private/Serialization/LargeMemoryData.cpp, строка 154 · function

```
void FPooledLargeMemoryData::Free(FLargeMemoryData * Data)
```

AST · строки 154–175

```
156 Если (Data->GetSize() > GPooledLargeMemoryData_MaxElementSize)
158   Операция — delete Data
160 Иначе
162   Если (FreeListLength.fetch_add(1) >= GPooledLargeMemoryData_MaxPoolLength)
167     Операция — --FreeListLength
168     Операция — delete Data
170   Иначе
172     Вызывает FreeList.Push(Data)
```

<a id="sym-1202785"></a>

## FLargeMemoryReader::FLargeMemoryReader

Source/Runtime/Core/Private/Serialization/LargeMemoryReader.cpp, строка 15 · function

```
FLargeMemoryReader::FLargeMemoryReader(const uint8 * InData,const int64 Num,ELargeMemoryReaderFlags InFlags,const FName InArchiveName)
```

AST · строки 15–25

```
16 Инициализирует — : FMemoryArchive() , bFreeOnClose((InFlags & ELargeMemoryReaderFlags::TakeOwnership) != ELargeMemoryReaderFlags::None) , Data(InData) , NumBytes(Num) , ArchiveName(InArchiveName)
22 Вызывает UE_CLOGF(!(InData && Num > 0), LogSerialization, Fatal, "Tried to initialize an FLargeMemoryReader with a null or empty buffer. Archive name: %ls.", *ArchiveName.ToString())
23 Вызывает this->SetIsLoading(true)
24 Вызывает this->SetIsPersistent((InFlags & ELargeMemoryReaderFlags::Persistent) != ELargeMemoryReaderFlags::None)
```

<a id="sym-1202786"></a>

## FLargeMemoryReader::Serialize

Source/Runtime/Core/Private/Serialization/LargeMemoryReader.cpp, строка 27 · function

```
void FLargeMemoryReader::Serialize(void * OutData,int64 Num)
```

AST · строки 27–42

```
29 Если (Num && !IsError())
32   Если (Offset + Num <= NumBytes)
34     Вызывает FMemory::Memcpy(OutData, &Data[Offset], Num)
35     Обновляет Offset операцией += с Num
37   Иначе
39     Вызывает SetError()
```

<a id="sym-1202787"></a>

## FLargeMemoryReader::TotalSize

Source/Runtime/Core/Private/Serialization/LargeMemoryReader.cpp, строка 44 · function

```
int64 FLargeMemoryReader::TotalSize()
```

AST · строки 44–47

```
46 Возвращает NumBytes
```

<a id="sym-1202788"></a>

## FLargeMemoryReader::GetArchiveName

Source/Runtime/Core/Private/Serialization/LargeMemoryReader.cpp, строка 49 · function

```
FString FLargeMemoryReader::GetArchiveName() const
```

Возвращает результат ArchiveName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает ArchiveName.ToString()
```

<a id="sym-1202789"></a>

## FLargeMemoryReader::~FLargeMemoryReader

Source/Runtime/Core/Private/Serialization/LargeMemoryReader.cpp, строка 54 · function

```
FLargeMemoryReader::~FLargeMemoryReader()
```

AST · строки 54–60

```
56 Если (bFreeOnClose)
58   Вызывает FMemory::Free((void*)Data)
```

<a id="sym-1202790"></a>

## FLargeMemoryWriter::FLargeMemoryWriter

Source/Runtime/Core/Private/Serialization/LargeMemoryWriter.cpp, строка 14 · function

```
FLargeMemoryWriter::FLargeMemoryWriter(const int64 PreAllocateBytes,bool bIsPersistent,const TCHAR * InFilename)
```

AST · строки 14–21

```
15 Инициализирует — : FMemoryArchive() , Data(PreAllocateBytes) , ArchiveName(InFilename ? InFilename : TEXT("FLargeMemoryWriter"))
19 Вызывает this->SetIsSaving(true)
20 Вызывает this->SetIsPersistent(bIsPersistent)
```

<a id="sym-1202791"></a>

## FLargeMemoryWriter::~FLargeMemoryWriter

Source/Runtime/Core/Private/Serialization/LargeMemoryWriter.cpp, строка 23 · prototype

```
FLargeMemoryWriter::~FLargeMemoryWriter()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1202792"></a>

## FLargeMemoryWriter::Serialize

Source/Runtime/Core/Private/Serialization/LargeMemoryWriter.cpp, строка 25 · function

```
void FLargeMemoryWriter::Serialize(void * InData,int64 Num)
```

AST · строки 25–33

```
27 Вызывает UE_CLOGF(!Data.HasData(), LogSerialization, Fatal, "Tried to serialize data to an FLargeMemoryWriter that was already released. Archive name: %ls.", *ArchiveName)
29 Если (Data.Write(InData, Offset, Num))
31   Обновляет Offset операцией += с Num
```

<a id="sym-1202793"></a>

## FLargeMemoryWriter::GetArchiveName

Source/Runtime/Core/Private/Serialization/LargeMemoryWriter.cpp, строка 35 · function

```
FString FLargeMemoryWriter::GetArchiveName() const
```

AST · строки 35–38

```
37 Возвращает ArchiveName
```

<a id="sym-1202794"></a>

## FLargeMemoryWriter::GetData

Source/Runtime/Core/Private/Serialization/LargeMemoryWriter.cpp, строка 40 · function

```
uint8 * FLargeMemoryWriter::GetData() const
```

AST · строки 40–44

```
42 Вызывает UE_CLOGF(!Data.HasData(), LogSerialization, Warning, "Tried to get written data from an FLargeMemoryWriter that was already released. Archive name: %ls.", *ArchiveName)
43 Возвращает const_cast<uint8*>(Data.GetData())
```

<a id="sym-1202795"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/Serialization/LoadTimeTrace.cpp, строка 14 · function

```
UE_TRACE_EVENT_BEGIN(LoadTime,BeginRequestGroup)
```

Передаёт управление UE_TRACE_LOG с аргументами LoadTime, EndRequestGroup, LoadTimeChannel. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 14–25

```
24 Вызывает UE_TRACE_LOG(LoadTime, EndRequestGroup, LoadTimeChannel)
```

<a id="sym-1202796"></a>

## FLoadTimeProfilerTrace::FRequestGroupScope::OutputBegin

Source/Runtime/Core/Private/Serialization/LoadTimeTrace.cpp, строка 27 · function

```
void FLoadTimeProfilerTrace::FRequestGroupScope::OutputBegin()
```

Границы Ctags · строки 27–32

```
29 Операция — UE_TRACE_LOG(LoadTime, BeginRequestGroup, LoadTimeChannel) << BeginRequestGroup.Format(FormatString) << BeginRequestGroup.FormatArgs(FormatArgsBuffer, FormatArgsSize)
```

<a id="sym-1202797"></a>

## operator <<

Source/Runtime/Core/Private/Serialization/MappedName.cpp, строка 8 · function

```
FArchive & operator <<(FArchive & Ar,FMappedName & MappedName)
```

Границы Ctags · строки 8–13

```
10 Операция — Ar << MappedName.Index << MappedName.Number
12 Возвращает Ar
```

<a id="sym-1202798"></a>

## FNameMap::Load

Source/Runtime/Core/Private/Serialization/MappedName.cpp, строка 15 · function

```
void FNameMap::Load(FArchive & Ar,FMappedName::EType InNameMapType)
```

AST · строки 15–19

```
17 Записывает в NameEntries значение LoadNameBatch(Ar)
18 Записывает в NameMapType значение InNameMapType
```

<a id="sym-1202799"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMemoryImage,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1202800"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 26 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FMemoryImageString)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1202801"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 27 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FPlatformTypeLayoutParameters)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1202802"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 28 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FHashedName)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1202803"></a>

## FPlatformTypeLayoutParameters::IsCurrentPlatform

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 37 · function

```
bool FPlatformTypeLayoutParameters::IsCurrentPlatform() const
```

AST · строки 37–42

```
39 Объявляет — FPlatformTypeLayoutParameters CurrentPlatform;
40 Вызывает CurrentPlatform.InitializeForCurrent()
41 Возвращает *this == CurrentPlatform
```

<a id="sym-1202804"></a>

## FPlatformTypeLayoutParameters::InitializeForArchive

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 44 · function

```
void FPlatformTypeLayoutParameters::InitializeForArchive(FArchive & Ar)
```

AST · строки 44–55

```
46 Вызывает check(Ar.IsSaving())
47 Если (Ar.IsCooking())
49   Вызывает InitializeForPlatform(Ar.CookingTarget())
51 Иначе
53   Вызывает InitializeForCurrent()
```

<a id="sym-1202805"></a>

## FPlatformTypeLayoutParameters::InitializeForPlatform

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 57 · function

```
void FPlatformTypeLayoutParameters::InitializeForPlatform(const ITargetPlatform * TargetPlatform)
```

AST · строки 57–67

```
59 Если (TargetPlatform)
61   Вызывает InitializeForPlatform(TargetPlatform->IniPlatformName(), TargetPlatform->HasEditorOnlyData())
63 Иначе
65   Вызывает InitializeForCurrent()
```

<a id="sym-1202806"></a>

## FPlatformTypeLayoutParameters::InitializeForPlatform

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 69 · function

```
void FPlatformTypeLayoutParameters::InitializeForPlatform(const FString & PlatformName,bool bHasEditorOnlyData)
```

AST · строки 69–79

```
71 Объявляет — const FDataDrivenPlatformInfo& PlatformInfo = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(PlatformName);
73 Записывает в Flags значение Flag_Initialized
74 Если (bHasEditorOnlyData)
74   Обновляет Flags операцией |= с Flag_WithEditorOnly
75 Если (PlatformInfo.Freezing_b32Bit)
75   Обновляет Flags операцией |= с Flag_Is32Bit
76 Если (PlatformInfo.Freezing_bAlignBases)
76   Обновляет Flags операцией |= с Flag_AlignBases
78 Записывает в MaxFieldAlignment значение PlatformInfo.Freezing_MaxFieldAlignment
```

<a id="sym-1202807"></a>

## FPlatformTypeLayoutParameters::InitializeForCurrent

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 81 · function

```
void FPlatformTypeLayoutParameters::InitializeForCurrent()
```

AST · строки 81–94

```
83 Записывает в Flags значение Flag_Initialized
84 Если (WITH_EDITORONLY_DATA)
84   Обновляет Flags операцией |= с Flag_WithEditorOnly
86 Вызывает check(GetRawPointerSize() == sizeof(void*))
89 Ветка препроцессора — #if defined(__clang__) && !PLATFORM_MICROSOFT
90   Вызывает InitializeForClang()
91   Ветка препроцессора — #else
92     Вызывает InitializeForMSVC()
```

<a id="sym-1202808"></a>

## FPlatformTypeLayoutParameters::InitializeForMSVC

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 96 · function

```
void FPlatformTypeLayoutParameters::InitializeForMSVC()
```

AST · строки 96–102

```
98 Обновляет Flags операцией |= с Flag_AlignBases
101 Записывает в MaxFieldAlignment значение Is32Bit() ? 4u : 8u
```

<a id="sym-1202809"></a>

## FPlatformTypeLayoutParameters::InitializeForClang

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 104 · function

```
void FPlatformTypeLayoutParameters::InitializeForClang()
```

AST · строки 104–107

```
105 Пустое тело функции.
```

<a id="sym-1202810"></a>

## FPlatformTypeLayoutParameters::Serialize

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 109 · function

```
FArchive & FPlatformTypeLayoutParameters::Serialize(FArchive & Ar)
```

Границы Ctags · строки 109–114

```
113 Возвращает Ar << MaxFieldAlignment << Flags
```

<a id="sym-1202811"></a>

## FPlatformTypeLayoutParameters::AppendKeyString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 116 · function

```
void FPlatformTypeLayoutParameters::AppendKeyString(FString & KeyString) const
```

AST · строки 116–120

```
118 Объявляет — FShaderKeyGenerator KeyGen(KeyString);
119 Вызывает Append(KeyGen)
```

<a id="sym-1202812"></a>

## FPlatformTypeLayoutParameters::Append

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 122 · function

```
void FPlatformTypeLayoutParameters::Append(FShaderKeyGenerator & KeyGen) const
```

AST с фрагментами · строки 122–136

```
124 Если (KeyGen.IsBinary())
126   Вызывает KeyGen.BinaryAppend(&Flags, sizeof(Flags))
127   Вызывает KeyGen.BinaryAppend(&MaxFieldAlignment, sizeof(MaxFieldAlignment))
128   Объявляет — FAnsiStringView VersionText(MEMORYIMAGE_DERIVEDDATA_VER_ANSI);
129   Вызывает KeyGen.BinaryAppend(VersionText.GetData(), VersionText.Len() * sizeof(VersionText[0]))
131 Иначе
133   Обновляет KeyGen.TextGetResultString() операцией += с FString::Printf(TEXT("FL_%08x_MFA_%08x_V_" MEMORYIMAGE_DERIVEDDATA_VER_ANSI), Flags, MaxFieldAlignment)
```

<a id="sym-1202813"></a>

## FPlatformTypeLayoutParameters::Save

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 139 · function

```
void FPlatformTypeLayoutParameters::Save(FCbWriter & Writer) const
```

AST · строки 139–145

```
141 Вызывает Writer.BeginArray()
142 Операция — Writer << MaxFieldAlignment
143 Операция — Writer << Flags
144 Вызывает Writer.EndArray()
```

<a id="sym-1202814"></a>

## FPlatformTypeLayoutParameters::TryLoad

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 147 · function

```
bool FPlatformTypeLayoutParameters::TryLoad(FCbFieldView Field)
```

AST · строки 147–157

```
149 Записывает в *this значение FPlatformTypeLayoutParameters()
151 Объявляет — FCbFieldViewIterator ElementField(Field.CreateViewIterator());
152 Записывает в MaxFieldAlignment значение ElementField.AsUInt32()
153 Если ((ElementField++).HasError())
153   Возвращает false
154 Записывает в Flags значение ElementField.AsUInt32()
155 Если ((ElementField++).HasError())
155   Возвращает false
156 Возвращает true
```

<a id="sym-1202815"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 159 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FPlatformTypeLayoutParameters & OutValue)
```

Возвращает результат OutValue.TryLoad с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает OutValue.TryLoad(Field)
```

<a id="sym-1202816"></a>

## InitializeSizeFromFields

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 167 · function

```
void InitializeSizeFromFields(FTypeLayoutDesc & TypeLayout,const FPlatformTypeLayoutParameters & PlatformLayoutParams)
```

AST · строки 167–285

```
169 Вызывает check(!TypeLayout.IsIntrinsic)
170 Вызывает check(TypeLayout.SizeFromFields == ~0u)
172 Объявляет — const FFieldLayoutDesc* Field = TypeLayout.Fields;
173 Если (!Field && !ETypeLayoutInterface::HasVTable(TypeLayout.Interface))
176   Вызывает check(TypeLayout.Size == 1u)
177   Записывает в TypeLayout.SizeFromFields значение 0u
178   Завершает вызов без значения
181 Объявляет — const FTypeLayoutDesc* CurrentBitFieldType = nullptr;
182 Объявляет — uint32 CurrentNumBits = 0u;
183 Объявляет — uint32 Offset = 0u;
184 Объявляет — uint32 FieldIndex = 0u;
185 Объявляет — uint32 NumEmptyBases = 0u;
187 Если (ETypeLayoutInterface::HasVTable(TypeLayout.Interface) && TypeLayout.NumVirtualBases == 0u)
189   Обновляет Offset операцией += с sizeof(void*)
192 Цикл с условием — while (Field)
194   Объявляет — const FTypeLayoutDesc& FieldType = *Field->Type;
195   Если (Field->BitFieldSize == 0u)
197     Объявляет — const bool bIsBase = (FieldIndex < TypeLayout.NumBases);
198     Если (CurrentBitFieldType)
200       Записывает в Offset значение Align(Offset, FMath::Min(CurrentBitFieldType->Alignment, PlatformLayoutParams.MaxFieldAlignment))
201       Обновляет Offset операцией += с CurrentBitFieldType->Size
202       Записывает в CurrentBitFieldType значение nullptr
203       Записывает в CurrentNumBits значение 0u
206     Объявляет — const uint32 FieldTypeAlignment = Freeze::GetTargetAlignment(FieldType, PlatformLayoutParams);
207     Объявляет — const uint32 FieldAlignment = FMath::Min(FieldTypeAlignment, PlatformLayoutParams.MaxFieldAlignment);
208     Объявляет — uint32 PaddedFieldSize = FieldType.SizeFromFields;
210     Записывает в Offset значение Align(Offset, FieldAlignment)
211     Если (PaddedFieldSize == 0u && bIsBase)
213       Если (NumEmptyBases > 0u)
215         Вызывает checkf(Offset == Field->Offset, TEXT("[%s::%s] Calculated Offset = %d, Real Offset = %d"), TypeLayout.Name, Field->Name, Offset, Field->Offset)
216         Записывает в PaddedFieldSize значение 1u
218       Иначе
221         Вызывает checkf(Offset == Field->Offset || Field->Offset == 0u, TEXT("[%s::%s] Calculated Offset = %d, Real Offset = %d"), TypeLayout.Name, Field->Name, Offset, Field->Offset)
222         Операция — ++NumEmptyBases
225     Иначе
227       Вызывает checkf(Offset == Field->Offset || Field->Offset == 0u, TEXT("[%s::%s] Calculated Offset = %d, Real Offset = %d"), TypeLayout.Name, Field->Name, Offset, Field->Offset)
228       Если (PaddedFieldSize == 0u)
230         Записывает в PaddedFieldSize значение 1u
234     Если (PaddedFieldSize > 0u)
236       Если (!bIsBase || PlatformLayoutParams.HasAlignBases())
238         Объявляет — const uint32 FieldSize = Align(PaddedFieldSize, FieldTypeAlignment);
239         Вызывает check(FieldSize == FieldType.Size)
240         Обновляет Offset операцией += с FieldSize * Field->NumArray
242       Иначе
244         Вызывает check(Field->NumArray == 1u)
245         Обновляет Offset операцией += с PaddedFieldSize
249   Иначе
251     Если (CurrentBitFieldType == &FieldType && CurrentNumBits + Field->BitFieldSize <= FieldType.Size * 8u)
253       Обновляет CurrentNumBits операцией += с Field->BitFieldSize
255       Записывает в const_cast<FFieldLayoutDesc*>(Field)->Offset значение Offset
257     Иначе
259       Если (CurrentBitFieldType)
261         Записывает в Offset значение Align(Offset, FMath::Min(CurrentBitFieldType->Alignment, PlatformLayoutParams.MaxFieldAlignment))
262         Обновляет Offset операцией += с CurrentBitFieldType->Size
264       Вызывает check(FieldType.Size <= sizeof(uint64))
265       Записывает в const_cast<FFieldLayoutDesc*>(Field)->Offset значение Offset
266       Записывает в CurrentBitFieldType значение &FieldType
267       Записывает в CurrentNumBits значение Field->BitFieldSize
271   Записывает в Field значение Field->Next
272   Операция — ++FieldIndex
275 Если (CurrentBitFieldType)
277   Записывает в Offset значение Align(Offset, FMath::Min(CurrentBitFieldType->Alignment, PlatformLayoutParams.MaxFieldAlignment))
278   Обновляет Offset операцией += с CurrentBitFieldType->Size
281 Объявляет — const uint32 AlignedOffset = Align(Offset, FMath::Min(TypeLayout.Alignment, PlatformLayoutParams.MaxFieldAlignment));
282 Вызывает checkf(AlignedOffset == TypeLayout.Size, TEXT("[%s] Calculated Size: %d, Real Size: %d"), TypeLayout.Name, AlignedOffset, TypeLayout.Size)
284 Записывает в TypeLayout.SizeFromFields значение Offset
```

<a id="sym-1202817"></a>

## FTypeLayoutDesc::GetInvalidTypeLayout

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 287 · function

```
const FTypeLayoutDesc & FTypeLayoutDesc::GetInvalidTypeLayout()
```

Границы Ctags · строки 287–292

```
289 Объявляет — static const FTypeLayoutDesc InvalidTypeDesc = { 0 };
290 Вызывает checkf(false, TEXT("Access to Abstract/Invalid type layout desc"))
291 Возвращает InvalidTypeDesc
```

<a id="sym-1202818"></a>

## FTypeLayoutDesc::Initialize

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 294 · function

```
void FTypeLayoutDesc::Initialize(FTypeLayoutDesc & TypeDesc)
```

AST · строки 294–299

```
296 Объявляет — FPlatformTypeLayoutParameters PlatformLayoutParams;
297 Вызывает PlatformLayoutParams.InitializeForCurrent()
298 Вызывает InitializeSizeFromFields(TypeDesc, PlatformLayoutParams)
```

<a id="sym-1202819"></a>

## FTypeLayoutDesc::Register

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 301 · function

```
void FTypeLayoutDesc::Register(FTypeLayoutDesc & TypeDesc)
```

AST · строки 301–310

```
303 Объявляет — const FHashedName HashedName(TypeDesc.Name);
304 Записывает в TypeDesc.NameHash значение HashedName.GetHash()
306 Объявляет — const uint32 BucketIndex = (uint32)(TypeDesc.NameHash % NumTypeLayoutDescHashBuckets);
307 Записывает в TypeDesc.HashNext значение GTypeLayoutHashBuckets[BucketIndex]
308 Записывает в GTypeLayoutHashBuckets[BucketIndex] значение &TypeDesc
309 Операция — ++GNumTypeLayoutsRegistered
```

<a id="sym-1202820"></a>

## FTypeLayoutDesc::Find

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 312 · function

```
const FTypeLayoutDesc * FTypeLayoutDesc::Find(uint64 NameHash)
```

AST · строки 312–327

```
314 Вызывает SCOPED_LOADTIMER(FTypeLayoutDesc_Find)
316 Объявляет — const uint32 BucketIndex = NameHash % NumTypeLayoutDescHashBuckets;
317 Объявляет — const FTypeLayoutDesc* TypeDesc = GTypeLayoutHashBuckets[BucketIndex];
318 Цикл с условием — while (TypeDesc)
320   Если (TypeDesc->NameHash == NameHash)
322     Возвращает TypeDesc
324   Записывает в TypeDesc значение TypeDesc->HashNext
326 Возвращает nullptr
```

<a id="sym-1202821"></a>

## InternalDeleteObjectFromLayout

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 329 · function

```
void InternalDeleteObjectFromLayout(void * Object,const FTypeLayoutDesc & TypeDesc,const FPointerTableBase * PtrTable,bool bIsFrozen)
```

AST · строки 329–341

```
331 Вызывает check(Object)
333 Если (TypeDesc.DestroyFunc)
335   Вызывает TypeDesc.DestroyFunc(Object, TypeDesc, PtrTable, bIsFrozen)
337 Если (!bIsFrozen)
339   Вызывает ::operator delete(Object)
```

<a id="sym-1202822"></a>

## TryGetOffsetToBase

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 343 · function

```
bool TryGetOffsetToBase(const FTypeLayoutDesc & TypeDesc,const FTypeLayoutDesc & BaseTypeDesc,uint32 & OutOffset)
```

AST · строки 343–366

```
345 Если (TypeDesc == BaseTypeDesc)
347   Записывает в OutOffset значение 0u
348   Возвращает true
351 Объявляет — const FFieldLayoutDesc* Field = TypeDesc.Fields;
352 Цикл — for (uint32 BaseIndex = 0u; BaseIndex < TypeDesc.NumBases; ++BaseIndex)
354   Вызывает check(Field)
356   Объявляет — uint32 FieldOffsetToBase = 0u;
357   Если (TryGetOffsetToBase(*Field->Type, BaseTypeDesc, FieldOffsetToBase))
359     Записывает в OutOffset значение Field->Offset + FieldOffsetToBase
360     Возвращает true
362   Записывает в Field значение Field->Next
365 Возвращает false
```

<a id="sym-1202823"></a>

## FTypeLayoutDesc::GetOffsetToBase

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 368 · function

```
uint32 FTypeLayoutDesc::GetOffsetToBase(const FTypeLayoutDesc & BaseTypeDesc) const
```

AST · строки 368–374

```
370 Объявляет — uint32 Offset = 0u;
371 Объявляет — const bool bFound = TryGetOffsetToBase(*this, BaseTypeDesc, Offset);
372 Вызывает check(bFound)
373 Возвращает Offset
```

<a id="sym-1202824"></a>

## FTypeLayoutDesc::IsDerivedFrom

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 376 · function

```
bool FTypeLayoutDesc::IsDerivedFrom(const FTypeLayoutDesc & BaseTypeDesc) const
```

AST · строки 376–380

```
378 Объявляет — uint32 UnusedOffset = 0u;
379 Возвращает TryGetOffsetToBase(*this, BaseTypeDesc, UnusedOffset)
```

<a id="sym-1202825"></a>

## Freeze::ExtractBitFieldValue

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 382 · function

```
void Freeze::ExtractBitFieldValue(const void * Value,uint32 SrcBitOffset,uint32 DestBitOffset,uint32 NumBits,uint64 & InOutValue)
```

AST · строки 382–393

```
384 Цикл — for (uint32 SrcBitIndex = SrcBitOffset,DestBitIndex = DestBitOffset; SrcBitIndex < SrcBitOffset + NumBits; ++SrcBitIndex,++DestBitIndex)
386   Объявляет — const uint32 SrcByteOffset = SrcBitIndex / 8u;
387   Объявляет — const uint32 SrcBitOffsetInByte = SrcBitIndex & 7u;
388   Объявляет — const uint8* SrcByte = (uint8*)Value + SrcByteOffset;
389   Объявляет — const uint64 SrcBitValue = (*SrcByte >> SrcBitOffsetInByte) & 1u;
391   Обновляет InOutValue операцией |= с (SrcBitValue << DestBitIndex)
```

<a id="sym-1202826"></a>

## Freeze::IncludeField

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 395 · function

```
bool Freeze::IncludeField(const FFieldLayoutDesc * FieldDesc,const FPlatformTypeLayoutParameters & LayoutParams)
```

AST · строки 395–405

```
397 Объявляет — const bool bIsEditorOnly = (FieldDesc->Flags & EFieldLayoutFlags::WithEditorOnly) != 0u;
399 Если (bIsEditorOnly && !LayoutParams.WithEditorOnly())
401   Возвращает false
404 Возвращает true
```

<a id="sym-1202827"></a>

## Freeze::GetTargetAlignment

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 407 · function

```
uint32 Freeze::GetTargetAlignment(const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams)
```

Возвращает результат TypeDesc.GetTargetAlignmentFunc с аргументами TypeDesc, LayoutParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает TypeDesc.GetTargetAlignmentFunc(TypeDesc, LayoutParams)
```

<a id="sym-1202828"></a>

## Freeze::DefaultWriteMemoryImageField

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 412 · function

```
void Freeze::DefaultWriteMemoryImageField(FMemoryImageWriter & Writer,const void * Object,const void * FieldObject,const FTypeLayoutDesc & TypeDesc,const FTypeLayoutDesc & DerivedTypeDesc)
```

Передаёт управление TypeDesc.WriteFrozenMemoryImageFunc с аргументами Writer, FieldObject, TypeDesc, DerivedTypeDesc. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает TypeDesc.WriteFrozenMemoryImageFunc(Writer, FieldObject, TypeDesc, DerivedTypeDesc)
```

<a id="sym-1202829"></a>

## Freeze::DefaultWriteMemoryImage

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 417 · function

```
void Freeze::DefaultWriteMemoryImage(FMemoryImageWriter & Writer,const void * Object,const FTypeLayoutDesc & TypeDesc,const FTypeLayoutDesc & DerivedTypeDesc)
```

AST · строки 417–549

```
419 Объявляет — const FPlatformTypeLayoutParameters& TargetLayoutParams = Writer.GetTargetLayoutParams();
421 Если (ETypeLayoutInterface::HasVTable(TypeDesc.Interface) && TypeDesc.NumVirtualBases == 0u)
423   Вызывает Writer.WriteVTable(TypeDesc, DerivedTypeDesc)
426 Объявляет — const FTypeLayoutDesc* CurrentSrcBitFieldType = nullptr;
427 Объявляет — const FTypeLayoutDesc* CurrentDestBitFieldType = nullptr;
428 Объявляет — uint64 CurrentBitFieldValue = 0u;
429 Объявляет — uint32 CurrentBitFieldOffset = 0u;
430 Объявляет — uint32 CurrentSrcNumBits = 0u;
431 Объявляет — uint32 CurrentDestNumBits = 0u;
433 Объявляет — const FFieldLayoutDesc* FieldDesc = TypeDesc.Fields;
434 Объявляет — const uint32 NumBases = TypeDesc.NumBases;
435 Объявляет — uint32 FieldIndex = 0u;
436 Объявляет — uint32 NumEmptyBases = 0u;
438 Цикл с условием — while (FieldDesc)
440   Объявляет — const bool bIsBase = (FieldIndex < NumBases);
441   Объявляет — const FTypeLayoutDesc& FieldType = *FieldDesc->Type;
443   Объявляет — bool bIncludeField = IncludeField(FieldDesc, TargetLayoutParams);
445   Если (FieldDesc->BitFieldSize > 0)
448     Если (CurrentSrcBitFieldType != &FieldType || CurrentSrcNumBits + FieldDesc->BitFieldSize > FieldType.Size * 8u)
450       Записывает в CurrentSrcBitFieldType значение &FieldType
451       Записывает в CurrentSrcNumBits значение 0u
455   Если (bIncludeField)
457     Объявляет — const uint8* FieldObject = (uint8*)Object + FieldDesc->Offset;
459     Если (FieldDesc->BitFieldSize == 0u)
461       Если (CurrentDestBitFieldType)
463         Если (CurrentDestNumBits > 0)
465           Вызывает Writer.WriteAlignment(FMath::Min(CurrentDestBitFieldType->Alignment, TargetLayoutParams.MaxFieldAlignment))
466           Вызывает Writer.WriteBytes(&CurrentBitFieldValue, CurrentDestBitFieldType->Size)
468         Записывает в CurrentDestBitFieldType значение nullptr
469         Записывает в CurrentDestNumBits значение 0u
470         Записывает в CurrentBitFieldValue значение 0u
473       Объявляет — uint32 PaddedFieldSize = FieldType.SizeFromFields;
474       Если (PaddedFieldSize == 0u && bIsBase)
476         Если (NumEmptyBases > 0u)
478           Записывает в PaddedFieldSize значение 1u
480         Иначе
482           Операция — ++NumEmptyBases
485       Иначе
487         Если (PaddedFieldSize == 0u)
489           Записывает в PaddedFieldSize значение 1u
493       Если (PaddedFieldSize > 0u)
495         Объявляет — const uint32 FieldTypeAlignment = GetTargetAlignment(FieldType, TargetLayoutParams);
496         Объявляет — const uint32 FieldAlignment = FMath::Min(FieldTypeAlignment, TargetLayoutParams.MaxFieldAlignment);
497         Вызывает Writer.WriteAlignment(FieldAlignment)
499         Объявляет — FFieldLayoutDesc::FWriteFrozenMemoryImageFunc* WriteFieldFunc = FieldDesc->WriteFrozenMemoryImageFunc;
500         Цикл — for (uint32 ArrayIndex = 0u; ArrayIndex < FieldDesc->NumArray; ++ArrayIndex)
502           Объявляет — const uint32 FieldOffset = Writer.GetOffset();
503           Вызывает WriteFieldFunc(Writer, Object, FieldObject + ArrayIndex * FieldType.Size, FieldType, bIsBase ? DerivedTypeDesc : FieldType)
507           Если (!bIsBase || TargetLayoutParams.HasAlignBases())
510             Объявляет — const uint32 FieldSize = Writer.GetOffset() - FieldOffset;
511             Вызывает Writer.WritePaddingToSize(FieldOffset + Align(FieldSize, FieldTypeAlignment))
517     Иначе
520       Если (CurrentDestBitFieldType != &FieldType || CurrentDestNumBits + FieldDesc->BitFieldSize > FieldType.Size * 8u)
522         Если (CurrentDestBitFieldType)
524           Вызывает Writer.WriteAlignment(FMath::Min(CurrentDestBitFieldType->Alignment, TargetLayoutParams.MaxFieldAlignment))
525           Вызывает Writer.WriteBytes(&CurrentBitFieldValue, CurrentDestBitFieldType->Size)
528         Записывает в CurrentBitFieldValue значение 0u
529         Записывает в CurrentDestNumBits значение 0
530         Записывает в CurrentDestBitFieldType значение &FieldType
533       Вызывает ExtractBitFieldValue(FieldObject, CurrentSrcNumBits, CurrentDestNumBits, FieldDesc->BitFieldSize, CurrentBitFieldValue)
534       Обновляет CurrentDestNumBits операцией += с FieldDesc->BitFieldSize
538   Обновляет CurrentSrcNumBits операцией += с FieldDesc->BitFieldSize
540   Записывает в FieldDesc значение FieldDesc->Next
541   Операция — ++FieldIndex
544 Если (CurrentDestBitFieldType)
546   Вызывает Writer.WriteAlignment(FMath::Min(CurrentDestBitFieldType->Alignment, TargetLayoutParams.MaxFieldAlignment))
547   Вызывает Writer.WriteBytes(&CurrentBitFieldValue, CurrentDestBitFieldType->Size)
```

<a id="sym-1202830"></a>

## CheckOffsetMatch

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 551 · function

```
bool CheckOffsetMatch(const uint32 CheckOffset,uint32 FieldOffset,const FTypeLayoutDesc & FieldType,bool bIsBase)
```

AST · строки 551–565

```
553 Если (CheckOffset == FieldOffset)
555   Возвращает true
557 Если (bIsBase && FieldType.SizeFromFields == 0u && FieldOffset == 0u)
562   Возвращает true
564 Возвращает false
```

<a id="sym-1202831"></a>

## Freeze::AppendHashForNameAndSize

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 567 · function

```
uint32 Freeze::AppendHashForNameAndSize(const TCHAR * Name,uint32 Size,FSHA1 & Hasher)
```

AST · строки 567–572

```
569 Вызывает Hasher.UpdateWithString(Name, FCString::Strlen(Name))
570 Вызывает Hasher.Update((uint8*)&Size, sizeof(Size))
571 Возвращает Size
```

<a id="sym-1202832"></a>

## Freeze::DefaultAppendHash

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 574 · function

```
uint32 Freeze::DefaultAppendHash(const FTypeLayoutDesc & TypeLayout,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 574–684

```
576 Вызывает Hasher.UpdateWithString(TypeLayout.Name, FCString::Strlen(TypeLayout.Name))
578 Объявляет — const FFieldLayoutDesc* Field = TypeLayout.Fields;
579 Если (!Field)
582   Вызывает Hasher.Update((uint8*)&TypeLayout.SizeFromFields, sizeof(TypeLayout.SizeFromFields))
583   Возвращает TypeLayout.SizeFromFields
586 Объявляет — const FTypeLayoutDesc* CurrentBitFieldType = nullptr;
587 Объявляет — uint32 CurrentNumBits = 0u;
588 Объявляет — uint32 Offset = 0u;
589 Объявляет — uint32 FieldIndex = 0u;
590 Объявляет — uint32 NumEmptyBases = 0u;
592 Если (ETypeLayoutInterface::HasVTable(TypeLayout.Interface) && TypeLayout.NumVirtualBases == 0u)
594   Обновляет Offset операцией += с LayoutParams.GetRawPointerSize()
597 Цикл с условием — while (Field)
599   Если (IncludeField(Field, LayoutParams))
601     Объявляет — const FTypeLayoutDesc& FieldType = *Field->Type;
602     Если (Field->BitFieldSize == 0u)
604       Записывает в CurrentBitFieldType значение nullptr
605       Записывает в CurrentNumBits значение 0u
607       Объявляет — const bool bIsBase = (FieldIndex < TypeLayout.NumBases);
608       Объявляет — const uint32 FieldTypeAlignment = GetTargetAlignment(FieldType, LayoutParams);
609       Объявляет — const uint32 FieldAlignment = FMath::Min(FieldTypeAlignment, LayoutParams.MaxFieldAlignment);
610       Вызывает check(!LayoutParams.IsCurrentPlatform() || FieldTypeAlignment == FieldType.Alignment)
612       Записывает в Offset значение Align(Offset, FieldAlignment)
613       Вызывает check(!LayoutParams.IsCurrentPlatform() || CheckOffsetMatch(Offset, Field->Offset, FieldType, bIsBase))
615       Вызывает Hasher.Update((uint8*)&Offset, sizeof(Offset))
616       Вызывает Hasher.Update((uint8*)&Field->NumArray, sizeof(Field->NumArray))
618       Объявляет — uint32 PaddedFieldSize = FieldType.AppendHashFunc(FieldType, LayoutParams, Hasher);
620       Если (PaddedFieldSize == 0u && bIsBase)
622         Если (NumEmptyBases > 0u)
624           Записывает в PaddedFieldSize значение 1u
626         Иначе
629           Операция — ++NumEmptyBases
632       Иначе
634         Если (PaddedFieldSize == 0u)
636           Записывает в PaddedFieldSize значение 1u
640       Если (PaddedFieldSize > 0u)
642         Если (!bIsBase || LayoutParams.HasAlignBases())
644           Объявляет — const uint32 FieldSize = Align(PaddedFieldSize, FieldTypeAlignment);
645           Обновляет Offset операцией += с FieldSize * Field->NumArray
647         Иначе
649           Вызывает check(Field->NumArray == 1u)
650           Обновляет Offset операцией += с PaddedFieldSize
654     Иначе
656       Если (CurrentBitFieldType == &FieldType && CurrentNumBits + Field->BitFieldSize <= FieldType.Size * 8u)
658         Обновляет CurrentNumBits операцией += с Field->BitFieldSize
660       Иначе
662         Объявляет — const uint32 FieldTypeAlignment = GetTargetAlignment(FieldType, LayoutParams);
663         Объявляет — const uint32 ClampedFieldAlignment = FMath::Min(FieldTypeAlignment, LayoutParams.MaxFieldAlignment);
664         Записывает в Offset значение Align(Offset, ClampedFieldAlignment)
665         Вызывает Hasher.Update((uint8*)&Offset, sizeof(Offset))
666         Объявляет — const uint32 FieldSize = FieldType.AppendHashFunc(FieldType, LayoutParams, Hasher);
668         Вызывает check(FieldType.Size <= sizeof(uint64))
669         Записывает в CurrentBitFieldType значение &FieldType
670         Записывает в CurrentNumBits значение Field->BitFieldSize
671         Обновляет Offset операцией += с FieldSize
674       Вызывает Hasher.Update((uint8*)&Field->BitFieldSize, sizeof(Field->BitFieldSize))
678   Операция — ++FieldIndex
679   Записывает в Field значение Field->Next
682 Вызывает check(!LayoutParams.IsCurrentPlatform() || Offset == TypeLayout.SizeFromFields)
683 Возвращает Offset
```

<a id="sym-1202833"></a>

## Freeze::DefaultGetTargetAlignment

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 686 · function

```
uint32 Freeze::DefaultGetTargetAlignment(const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams)
```

AST · строки 686–715

```
688 Объявляет — uint32 Alignment = 1u;
689 Если (ETypeLayoutInterface::HasVTable(TypeDesc.Interface))
691   Записывает в Alignment значение FMath::Min(LayoutParams.GetRawPointerSize(), LayoutParams.MaxFieldAlignment)
694 Если (Alignment < LayoutParams.MaxFieldAlignment)
696   Цикл — for (const FFieldLayoutDesc* Field = TypeDesc.Fields; Field != nullptr; Field = Field->Next)
698     Если (IncludeField(Field, LayoutParams))
700       Объявляет — const uint32 FieldTypeAlignment = GetTargetAlignment(*Field->Type, LayoutParams);
701       Если (FieldTypeAlignment >= LayoutParams.MaxFieldAlignment)
703         Записывает в Alignment значение LayoutParams.MaxFieldAlignment
704         Выходит из ближайшего цикла или switch — break;
706       Иначе
708         Записывает в Alignment значение FMath::Max(Alignment, FieldTypeAlignment)
714 Возвращает Alignment
```

<a id="sym-1202834"></a>

## FMemoryToStringContext::AppendNullptr

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 717 · function

```
void FMemoryToStringContext::AppendNullptr()
```

AST · строки 717–720

```
719 Вызывает String->Append(TEXT("nullptr\n"))
```

<a id="sym-1202835"></a>

## FMemoryToStringContext::AppendUnfrozenPointer

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 722 · function

```
void FMemoryToStringContext::AppendUnfrozenPointer(const FTypeLayoutDesc & StaticTypeDesc)
```

AST · строки 722–725

```
724 Вызывает String->Appendf(TEXT("TMemoryImagePtr<%s> (Unfrozen), Target: "), StaticTypeDesc.Name)
```

<a id="sym-1202836"></a>

## FMemoryToStringContext::AppendFrozenPointer

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 727 · function

```
void FMemoryToStringContext::AppendFrozenPointer(const FTypeLayoutDesc & StaticTypeDesc,int32 FrozenTypeIndex)
```

AST · строки 727–730

```
729 Вызывает String->Appendf(TEXT("TMemoryImagePtr<%s>, FrozenTypeIndex: %d, Target: "), StaticTypeDesc.Name, FrozenTypeIndex)
```

<a id="sym-1202837"></a>

## FMemoryToStringContext::AppendIndent

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 732 · function

```
void FMemoryToStringContext::AppendIndent()
```

AST · строки 732–738

```
734 Цикл — for (int32 i = 0; i < Indent; ++i)
736   Вызывает String->Append(TEXT("    "))
```

<a id="sym-1202838"></a>

## Freeze::DefaultToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 740 · function

```
void Freeze::DefaultToString(const void * Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 740–770

```
742 Вызывает OutContext.String->Appendf(TEXT("%s\n"), TypeDesc.Name)
743 Операция — ++OutContext.Indent
745 Объявляет — const FFieldLayoutDesc* FieldDesc = TypeDesc.Fields;
746 Цикл с условием — while (FieldDesc)
748   Если (Freeze::IncludeField(FieldDesc, LayoutParams))
750     Объявляет — const FTypeLayoutDesc& FieldType = *FieldDesc->Type;
751     Объявляет — const uint8* FieldObject = (uint8*)Object + FieldDesc->Offset;
753     Вызывает OutContext.AppendIndent()
754     Вызывает OutContext.String->Appendf(TEXT("%s: "), FieldDesc->Name)
756     Если (FieldDesc->BitFieldSize == 0u)
758       Вызывает FieldType.ToStringFunc(FieldObject, FieldType, LayoutParams, OutContext)
760     Иначе
762       Вызывает OutContext.String->Append(TEXT("(BITFIELD)\n"))
766   Записывает в FieldDesc значение FieldDesc->Next
769 Операция — --OutContext.Indent
```

<a id="sym-1202839"></a>

## Freeze::IntrinsicAppendHash

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 772 · function

```
uint32 Freeze::IntrinsicAppendHash(void * const * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 772–775

```
774 Возвращает AppendHashForNameAndSize(TypeDesc.Name, LayoutParams.GetRawPointerSize(), Hasher)
```

<a id="sym-1202840"></a>

## Freeze::IntrinsicGetTargetAlignment

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 777 · function

```
uint32 Freeze::IntrinsicGetTargetAlignment(void * const * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams)
```

Возвращает результат LayoutParams.GetRawPointerSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 777–780

```
779 Возвращает LayoutParams.GetRawPointerSize()
```

<a id="sym-1202841"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 782 · function

```
void Freeze::IntrinsicToString(char Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 782–785

```
784 Вызывает OutContext.String->Appendf(TEXT("%d\n"), Object)
```

<a id="sym-1202842"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 786 · function

```
void Freeze::IntrinsicToString(short Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 786–789

```
788 Вызывает OutContext.String->Appendf(TEXT("%d\n"), Object)
```

<a id="sym-1202843"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 790 · function

```
void Freeze::IntrinsicToString(int Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 790–793

```
792 Вызывает OutContext.String->Appendf(TEXT("%d\n"), Object)
```

<a id="sym-1202844"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 794 · function

```
void Freeze::IntrinsicToString(int8 Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 794–797

```
796 Вызывает OutContext.String->Appendf(TEXT("%d\n"), Object)
```

<a id="sym-1202845"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 798 · function

```
void Freeze::IntrinsicToString(long Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 798–801

```
800 Вызывает OutContext.String->Appendf(TEXT("%d\n"), Object)
```

<a id="sym-1202846"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 802 · function

```
void Freeze::IntrinsicToString(long long Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 802–805

```
804 Вызывает OutContext.String->Appendf(TEXT("%d\n"), Object)
```

<a id="sym-1202847"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 806 · function

```
void Freeze::IntrinsicToString(unsigned char Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 806–809

```
808 Вызывает OutContext.String->Appendf(TEXT("%d\n"), Object)
```

<a id="sym-1202848"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 810 · function

```
void Freeze::IntrinsicToString(unsigned short Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 810–813

```
812 Вызывает OutContext.String->Appendf(TEXT("%d\n"), Object)
```

<a id="sym-1202849"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 814 · function

```
void Freeze::IntrinsicToString(unsigned int Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 814–817

```
816 Вызывает OutContext.String->Appendf(TEXT("%d\n"), Object)
```

<a id="sym-1202850"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 818 · function

```
void Freeze::IntrinsicToString(unsigned long Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 818–821

```
820 Вызывает OutContext.String->Appendf(TEXT("%d\n"), Object)
```

<a id="sym-1202851"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 822 · function

```
void Freeze::IntrinsicToString(unsigned long long Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 822–825

```
824 Вызывает OutContext.String->Appendf(TEXT("%d\n"), Object)
```

<a id="sym-1202852"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 826 · function

```
void Freeze::IntrinsicToString(float Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 826–829

```
828 Вызывает OutContext.String->Appendf(TEXT("%g\n"), Object)
```

<a id="sym-1202853"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 830 · function

```
void Freeze::IntrinsicToString(double Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 830–833

```
832 Вызывает OutContext.String->Appendf(TEXT("%g\n"), Object)
```

<a id="sym-1202854"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 834 · function

```
void Freeze::IntrinsicToString(wchar_t Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 834–837

```
836 Вызывает OutContext.String->Appendf(TEXT("%d\n"), Object)
```

<a id="sym-1202855"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 838 · function

```
void Freeze::IntrinsicToString(char16_t Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 838–841

```
840 Вызывает OutContext.String->Appendf(TEXT("%d\n"), Object)
```

<a id="sym-1202856"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 842 · function

```
void Freeze::IntrinsicToString(void * Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 842–845

```
844 Вызывает OutContext.String->Appendf(TEXT("%p\n"), Object)
```

<a id="sym-1202857"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 846 · function

```
void Freeze::IntrinsicToString(const FHashedName & Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 846–849

```
848 Вызывает OutContext.String->Appendf(TEXT("%016llX\n"), Object.GetHash())
```

<a id="sym-1202858"></a>

## FMemoryImageString::ToString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 851 · function

```
void FMemoryImageString::ToString(FMemoryToStringContext & OutContext) const
```

AST · строки 851–861

```
853 Если (Data.Num() > 0)
855   Вызывает OutContext.String->Appendf(TEXT("\"%s\"\n"), Data.GetData())
857 Иначе
859   Вызывает OutContext.String->Append(TEXT("\"\"\n"))
```

<a id="sym-1202859"></a>

## Freeze::AppendHash

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 863 · function

```
uint32 Freeze::AppendHash(const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

Возвращает результат TypeDesc.AppendHashFunc с аргументами TypeDesc, LayoutParams, Hasher. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–866

```
865 Возвращает TypeDesc.AppendHashFunc(TypeDesc, LayoutParams, Hasher)
```

<a id="sym-1202860"></a>

## Freeze::AppendHashPair

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 868 · function

```
uint32 Freeze::AppendHashPair(const FTypeLayoutDesc & KeyTypeDesc,const FTypeLayoutDesc & ValueTypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 868–875

```
870 Объявляет — const uint32 ValueAlignment = GetTargetAlignment(ValueTypeDesc, LayoutParams);
871 Объявляет — uint32 Offset = AppendHash(KeyTypeDesc, LayoutParams, Hasher);
872 Записывает в Offset значение Align(Offset, FMath::Min(ValueAlignment, LayoutParams.MaxFieldAlignment))
873 Обновляет Offset операцией += с AppendHash(ValueTypeDesc, LayoutParams, Hasher)
874 Возвращает Offset
```

<a id="sym-1202861"></a>

## Freeze::HashLayout

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 877 · function

```
uint32 Freeze::HashLayout(const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHAHash & OutHash)
```

AST · строки 877–885

```
879 Объявляет — FSHA1 Hasher;
880 Объявляет — const uint32 Size = TypeDesc.AppendHashFunc(TypeDesc, LayoutParams, Hasher);
881 Вызывает Hasher.Final()
882 Объявляет — FSHAHash Hash;
883 Вызывает Hasher.GetHash(OutHash.Hash)
884 Возвращает Size
```

<a id="sym-1202862"></a>

## Freeze::HashLayout

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 887 · function

```
FSHAHash Freeze::HashLayout(const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams)
```

AST · строки 887–892

```
889 Объявляет — FSHAHash Result;
890 Вызывает HashLayout(TypeDesc, LayoutParams, Result)
891 Возвращает Result
```

<a id="sym-1202863"></a>

## Freeze::HashLayouts

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 894 · function

```
uint32 Freeze::HashLayouts(const TArray<const FTypeLayoutDesc * > & TypeLayouts,const FPlatformTypeLayoutParameters & LayoutParams,FSHAHash & OutHash)
```

AST · строки 894–906

```
896 Объявляет — FSHA1 Hasher;
897 Объявляет — uint32 Size = 0u;
898 Перебор — for (const FTypeLayoutDesc* TypeDesc : TypeLayouts)
900   Обновляет Size операцией += с TypeDesc->AppendHashFunc(*TypeDesc, LayoutParams, Hasher)
902 Вызывает Hasher.Final()
903 Объявляет — FSHAHash Hash;
904 Вызывает Hasher.GetHash(OutHash.Hash)
905 Возвращает Size
```

<a id="sym-1202864"></a>

## Freeze::DefaultUnfrozenCopy

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 908 · function

```
uint32 Freeze::DefaultUnfrozenCopy(const FMemoryUnfreezeContent & Context,const void * FrozenObject,const FTypeLayoutDesc & TypeDesc,void * OutDst)
```

AST · строки 908–1004

```
910 Объявляет — uint32 FrozenOffset = 0u;
911 Объявляет — uint32 FieldIndex = 0u;
912 Объявляет — uint32 NumEmptyBases = 0u;
913 Объявляет — uint32 PrevOffset = ~0u;
915 Если (ETypeLayoutInterface::HasVTable(TypeDesc.Interface) && TypeDesc.NumVirtualBases == 0u)
918   Вызывает FMemory::Memcpy(OutDst, FrozenObject, sizeof(void*))
919   Обновляет FrozenOffset операцией += с Context.FrozenLayoutParameters.GetRawPointerSize()
922 Объявляет — const FFieldLayoutDesc* FieldDesc = TypeDesc.Fields;
923 Цикл с условием — while (FieldDesc)
925   Объявляет — const FTypeLayoutDesc& FieldType = *FieldDesc->Type;
926   Объявляет — const uint32 FieldTypeSize = FieldType.Size;
927   Объявляет — uint8* FieldDst = (uint8*)OutDst + FieldDesc->Offset;
929   Если (IncludeField(FieldDesc, Context.FrozenLayoutParameters))
931     Если (FieldDesc->BitFieldSize == 0u || FieldDesc->Offset != PrevOffset)
933       Объявляет — const bool bIsBase = (FieldIndex < TypeDesc.NumBases);
934       Объявляет — const uint32 FieldTypeAlignment = GetTargetAlignment(FieldType, Context.FrozenLayoutParameters);
935       Объявляет — const uint32 FieldAlignment = FMath::Min(FieldTypeAlignment, Context.FrozenLayoutParameters.MaxFieldAlignment);
937       Записывает в FrozenOffset значение Align(FrozenOffset, FieldAlignment)
939       Объявляет — FTypeLayoutDesc::FUnfrozenCopyFunc* Func = FieldType.UnfrozenCopyFunc;
940       Объявляет — const uint8* FrozenFieldObject = (uint8*)FrozenObject + FrozenOffset;
942       Объявляет — uint32 PaddedFrozenFieldSize = Func(Context, FrozenFieldObject, FieldType, FieldDst);
943       Если (PaddedFrozenFieldSize == 0u && bIsBase)
945         Если (NumEmptyBases > 0u)
947           Записывает в PaddedFrozenFieldSize значение 1u
949         Иначе
952           Операция — ++NumEmptyBases
955       Иначе
957         Если (PaddedFrozenFieldSize == 0u)
959           Записывает в PaddedFrozenFieldSize значение 1u
963       Если (PaddedFrozenFieldSize > 0u)
965         Если (!bIsBase || Context.FrozenLayoutParameters.HasAlignBases())
967           Записывает в PaddedFrozenFieldSize значение Align(PaddedFrozenFieldSize, FieldTypeAlignment)
971       Обновляет FieldDst операцией += с FieldTypeSize
972       Обновляет FrozenFieldObject операцией += с PaddedFrozenFieldSize
973       Обновляет FrozenOffset операцией += с PaddedFrozenFieldSize
975       Цикл — for (uint32 i = 1u; i < FieldDesc->NumArray; ++i)
977         Вызывает Func(Context, FrozenFieldObject, FieldType, FieldDst)
978         Обновляет FieldDst операцией += с FieldTypeSize
979         Обновляет FrozenFieldObject операцией += с PaddedFrozenFieldSize
980         Обновляет FrozenOffset операцией += с PaddedFrozenFieldSize
984   Иначе
986     Объявляет — const void* DefaultObject = FieldType.GetDefaultObjectFunc ? FieldType.GetDefaultObjectFunc() : nullptr;
987     Если (DefaultObject)
989       Вызывает FMemory::Memcpy(FieldDst, DefaultObject, FieldTypeSize)
991     Иначе
994       Вызывает FMemory::Memzero(FieldDst, FieldTypeSize)
998   Операция — ++FieldIndex
999   Записывает в PrevOffset значение FieldDesc->Offset
1000   Записывает в FieldDesc значение FieldDesc->Next
1003 Возвращает FrozenOffset
```

<a id="sym-1202865"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1006 · function

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const void * Object,uint32 Size)
```

Передаёт управление Writer.WriteBytes с аргументами Object, Size. Сам вызов записан как отдельная инструкция.

AST · строки 1006–1009

```
1008 Вызывает Writer.WriteBytes(Object, Size)
```

<a id="sym-1202866"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1011 · function

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,void *,const FTypeLayoutDesc &)
```

Передаёт управление Writer.WriteRawPointerSizedBytes с аргументами 0u. Сам вызов записан как отдельная инструкция.

AST · строки 1011–1014

```
1013 Вызывает Writer.WriteRawPointerSizedBytes(0u)
```

<a id="sym-1202867"></a>

## AppendNumber

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1017 · function

```
void AppendNumber(ANSICHAR * Dst,int32 Num)
```

AST · строки 1017–1042

```
1019 Объявляет — const ANSICHAR* DigitToChar = "9876543210123456789";
1020 Объявляет — constexpr int32 ZeroDigitIndex = 9;
1021 Объявляет — bool bIsNumberNegative = Num < 0;
1022 Объявляет — const int32 TempBufferSize = 16;
1023 Объявляет — ANSICHAR TempNum[TempBufferSize];
1024 Объявляет — int32 TempAt = TempBufferSize;
1027 Тело цикла — do
1029   Записывает в TempNum[--TempAt] значение DigitToChar[ZeroDigitIndex + (Num % 10)]
1030   Обновляет Num операцией /= с 10
1027 Условие продолжения — (Num)
1033 Если (bIsNumberNegative)
1035   Записывает в TempNum[--TempAt] значение TEXT('-')
1038 Объявляет — const ANSICHAR* CharPtr = TempNum + TempAt;
1039 Объявляет — const int32 NumChars = TempBufferSize - TempAt;
1040 Вызывает FMemory::Memcpy(Dst, CharPtr, NumChars)
1041 Записывает в Dst[NumChars] значение 0
```

<a id="sym-1202868"></a>

## FHashedNameRegistry::Get

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1047 · function

```
FHashedNameRegistry & FHashedNameRegistry::Get()
```

Границы Ctags · строки 1047–1051

```
1049 Объявляет — static FHashedNameRegistry Instance;
1050 Возвращает Instance
```

<a id="sym-1202869"></a>

## FHashedNameRegistry::FHashedNameRegistry

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1053 · function

```
FHashedNameRegistry::FHashedNameRegistry()
```

AST · строки 1053–1057

```
1055 Объявляет — const char NoneString[] = "None";
1056 Записывает в EmptyString значение RegisterString(FName(), NoneString, sizeof(NoneString), "", 0u)
```

<a id="sym-1202870"></a>

## FHashedNameRegistry::FindString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1059 · function

```
const char * FHashedNameRegistry::FindString(uint64 InHash)
```

AST · строки 1059–1068

```
1061 Объявляет — FReadScopeLock ReadLock(Lock);
1062 Объявляет — const FStringEntry* Entry = Entries.Find(InHash);
1063 Если (Entry)
1065   Возвращает Entry->String
1067 Возвращает EmptyString
```

<a id="sym-1202871"></a>

## FHashedNameRegistry::RegisterString

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1070 · function

```
const char * FHashedNameRegistry::RegisterString(const FName & InName,const char * InString,int32 InLength,const char * InHashedString,uint64 InHash)
```

AST · строки 1070–1123

```
1072 Объявляет — FStringEntry Result;
1074 Объявляет — FReadScopeLock ReadLock(Lock);
1075 Объявляет — const FStringEntry* Entry = Entries.Find(InHash);
1076 Если (Entry)
1078   Записывает в Result значение *Entry
1082 Если (!Result.String)
1084   Объявляет — FWriteScopeLock WriteLock(Lock);
1085   Объявляет — FStringEntry* Entry = Entries.Find(InHash);
1086   Если (Entry)
1088     Записывает в Result значение *Entry
1090   Иначе
1092     Объявляет — char* InternedString = nullptr;
1093     Объявляет — const int32 Number = InName.GetNumber();
1094     Если (Number == NAME_NO_NUMBER_INTERNAL)
1096       Записывает в InternedString значение (char*)MemStack.Alloc(InLength + 1, 4)
1097       Вызывает FMemory::Memcpy(InternedString, InString, InLength)
1098       Записывает в InternedString[InLength] значение 0
1100     Иначе
1102       Записывает в InternedString значение (char*)MemStack.Alloc(InLength + 17, 4)
1103       Вызывает FMemory::Memcpy(InternedString, InString, InLength)
1104       Записывает в InternedString[InLength] значение '_'
1105       Вызывает AppendNumber(&InternedString[InLength + 1], NAME_INTERNAL_TO_EXTERNAL(Number))
1108     Объявляет — TCHAR NameString[NAME_SIZE + 32];
1109     Вызывает InName.ToString(NameString)
1110     Вызывает checkSlow(FCString::Stricmp(NameString, UTF8_TO_TCHAR(InternedString)) == 0)
1112     Вызывает UE_LOGF(LogMemoryImage, Verbose, "FHashedName: \"%ls\", \"%ls\", %016llX", NameString, UTF8_TO_TCHAR(InHashedString), InHash)
1114     Записывает в Entry значение &Entries.Add(InHash)
1115     Записывает в Entry->String значение InternedString
1116     Записывает в Entry->Name значение InName
1117     Записывает в Result значение *Entry
1121 Вызывает ensure(InName == Result.Name)
1122 Возвращает Result.String
```

<a id="sym-1202872"></a>

## FHashedNameRegistry::RegisterStringUTF8

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1125 · function

```
const char * FHashedNameRegistry::RegisterStringUTF8(const char * InStringUTF8,int32 InLength,uint64 InHash)
```

AST · строки 1125–1161

```
1127 Объявляет — const char* Result = nullptr;
1129 Объявляет — FReadScopeLock ReadLock(Lock);
1130 Объявляет — const FStringEntry* Entry = Entries.Find(InHash);
1131 Если (Entry)
1133   Записывает в Result значение Entry->String
1137 Если (!Result)
1139   Объявляет — FWriteScopeLock WriteLock(Lock);
1140   Объявляет — FStringEntry* Entry = Entries.Find(InHash);
1141   Если (Entry)
1143     Записывает в Result значение Entry->String
1145   Иначе
1147     Объявляет — char* InternedString = (char*)MemStack.Alloc(InLength + 1, 4);
1148     Вызывает FMemory::Memcpy(InternedString, InStringUTF8, InLength)
1149     Записывает в InternedString[InLength] значение 0
1151     Объявляет — const FUTF8ToTCHAR NameTCHAR(InStringUTF8);
1153     Записывает в Entry значение &Entries.Add(InHash)
1154     Записывает в Entry->String значение InternedString
1155     Записывает в Entry->Name значение NameTCHAR.Get()
1156     Записывает в Result значение InternedString
1160 Возвращает Result
```

<a id="sym-1202873"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1175 · function

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const FHashedNameDebugString & Object,const FTypeLayoutDesc &)
```

AST · строки 1175–1188

```
1177 Объявляет — const char* Data = Object.String.Get();
1178 Объявляет — FMemoryImageWriter StringWriter = Writer.WritePointer(StaticGetTypeLayoutDesc<char>());
1179 Если (Data)
1181   Объявляет — const int32 Length = FCStringAnsi::Strlen(Data);
1182   Вызывает StringWriter.WriteBytes(Data, Length + 1)
1184 Иначе
1186   Вызывает StringWriter.WriteBytes((uint8)0u)
```

<a id="sym-1202874"></a>

## Freeze::IntrinsicUnfrozenCopy

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1190 · function

```
uint32 Freeze::IntrinsicUnfrozenCopy(const FMemoryUnfreezeContent & Context,const FHashedNameDebugString & Object,void * OutDst)
```

AST · строки 1190–1196

```
1192 Объявляет — const FName Name(Object.String.Get());
1193 Объявляет — const FHashedName HashedName(Name);
1194 Объявляет — FHashedNameDebugString* Result = new(OutDst) FHashedNameDebugString(HashedName.GetDebugString());
1195 Возвращает sizeof(Object)
```

<a id="sym-1202875"></a>

## FHashedName::FHashedName

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1200 · function

```
FHashedName::FHashedName(const TCHAR * InString)
```

AST · строки 1200–1200

```
1200 Инициализирует — : FHashedName(FName(InString))
1200 Пустое тело функции.
```

<a id="sym-1202876"></a>

## FHashedName::FHashedName

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1201 · function

```
FHashedName::FHashedName(const FString & InString)
```

AST · строки 1201–1201

```
1201 Инициализирует — : FHashedName(FName(InString.Len(), *InString))
1201 Пустое тело функции.
```

<a id="sym-1202877"></a>

## FHashedName::FHashedName

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1203 · function

```
FHashedName::FHashedName(uint64 InHash)
```

AST · строки 1203–1208

```
1203 Инициализирует — : Hash(InHash)
1205 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1206   Записывает в DebugString.String значение FHashedNameRegistry::Get().FindString(Hash)
```

<a id="sym-1202878"></a>

## FHashedName::FHashedName

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1210 · function

```
FHashedName::FHashedName(const FName & InName)
```

AST · строки 1210–1265

```
1212 Операция — union FNameBuffer { TCHAR Wide[NAME_SIZE]; ANSICHAR Ansi[NAME_SIZE]; }
1218 Если (!InName.IsNone())
1220   Объявляет — const FNameEntry* Entry = InName.GetComparisonNameEntry();
1221   Объявляет — const int32 NameLength = Entry->GetNameLength();
1222   Объявляет — const int32 InternalNumber = InName.GetNumber();
1223   Объявляет — FNameBuffer NameBuffer;
1224   Объявляет — FNameBuffer UpperNameBuffer;
1225   Если (Entry->IsWide())
1228     Вызывает Entry->GetName(NameBuffer.Wide)
1229     Цикл — for (int32 i = 0; i < NameLength; ++i)
1231       Записывает в UpperNameBuffer.Wide[i] значение FChar::ToUpper(NameBuffer.Wide[i])
1233     Записывает в UpperNameBuffer.Wide[NameLength] значение TEXT('\0')
1234     Объявляет — const FTCHARToUTF8 UpperNameUTF8(UpperNameBuffer.Wide);
1235     Записывает в Hash значение CityHash64WithSeed((const char*)UpperNameUTF8.Get(), UpperNameUTF8.Length(), InternalNumber)
1236     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1238       Объявляет — const FTCHARToUTF8 NameUTF8(NameBuffer.Wide);
1239       Записывает в DebugString.String значение FHashedNameRegistry::Get().RegisterString(InName, (char*)NameUTF8.Get(), NameUTF8.Length(), (char*)UpperNameUTF8.Get(), Hash)
1243   Иначе
1246     Вызывает Entry->GetAnsiName(NameBuffer.Ansi)
1247     Цикл — for (int32 i = 0; i < NameLength; ++i)
1249       Записывает в UpperNameBuffer.Ansi[i] значение FCharAnsi::ToUpper(NameBuffer.Ansi[i])
1251     Записывает в UpperNameBuffer.Ansi[NameLength] значение 0
1252     Записывает в Hash значение CityHash64WithSeed(UpperNameBuffer.Ansi, NameLength, InternalNumber)
1253     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1254       Записывает в DebugString.String значение FHashedNameRegistry::Get().RegisterString(InName, (char*)NameBuffer.Ansi, NameLength, (char*)UpperNameBuffer.Ansi, Hash)
1258 Иначе
1260   Записывает в Hash значение 0u
1261   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1262     Записывает в DebugString.String значение FHashedNameRegistry::Get().EmptyString
```

<a id="sym-1202879"></a>

## FHashedName::FHashedName

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1267 · function

```
FHashedName::FHashedName(const FHashedName & InName)
```

AST · строки 1267–1283

```
1267 Инициализирует — : Hash(InName.Hash)
1269 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1270   Если (InName.DebugString.String.IsFrozen())
1274     Объявляет — const char* StringUTF8 = InName.DebugString.String.Get();
1275     Записывает в DebugString.String значение FHashedNameRegistry::Get().RegisterStringUTF8(StringUTF8, FCStringAnsi::Strlen(StringUTF8), InName.Hash)
1277   Иначе
1280     Записывает в DebugString.String значение InName.DebugString.String
```

<a id="sym-1202880"></a>

## FHashedName::operator =

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1285 · function

```
FHashedName & FHashedName::operator =(const FHashedName & InName)
```

Границы Ctags · строки 1285–1290

```
1287 Объявляет — FHashedName Temp = InName;
1288 Вызывает Swap(Temp, *this)
1289 Возвращает *this
```

<a id="sym-1202881"></a>

## FHashedName::Save

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1293 · function

```
void FHashedName::Save(FCbWriter & Writer) const
```

AST · строки 1293–1301

```
1295 Вызывает Writer.BeginArray()
1296 Операция — Writer << GetHash()
1297 Объявляет — FUtf8StringView DebugName;
1298 Записывает в DebugName значение GetDebugString().String.Get()
1299 Операция — Writer << DebugName
1300 Вызывает Writer.EndArray()
```

<a id="sym-1202882"></a>

## FHashedName::TryLoad

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1303 · function

```
bool FHashedName::TryLoad(FCbFieldView Field)
```

AST · строки 1303–1328

```
1305 Записывает в *this значение FHashedName()
1306 Объявляет — FCbFieldViewIterator ElementField(Field.CreateViewIterator());
1307 Объявляет — uint64 LocalHash = ElementField.AsUInt64();
1308 Если ((ElementField++).HasError())
1310   Возвращает false
1312 Объявляет — FUtf8StringView DebugName = ElementField.AsString();
1313 Если ((ElementField++).HasError())
1315   Возвращает false
1318 Если (!DebugName.IsEmpty())
1320   Записывает в *this значение FHashedName(*WriteToString<256>(DebugName))
1321   Если (GetHash() == LocalHash)
1323     Возвращает true
1326 Записывает в *this значение FHashedName(LocalHash)
1327 Возвращает true
```

<a id="sym-1202883"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1330 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FHashedName & OutValue)
```

Возвращает результат OutValue.TryLoad с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1330–1333

```
1332 Возвращает OutValue.TryLoad(Field)
```

<a id="sym-1202884"></a>

## FPointerTableBase::SaveToArchive

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1336 · function

```
void FPointerTableBase::SaveToArchive(FArchive & Ar,const FPlatformTypeLayoutParameters & LayoutParams,const void * FrozenObject) const
```

AST · строки 1336–1355

```
1338 Объявляет — int32 NumDependencies = 0;
1339 Ветка препроцессора — #if UE_MEMORYIMAGE_TRACK_TYPE_DEPENDENCIES
1340   Записывает в NumDependencies значение TypeDependencies.Num()
1341   Операция — Ar << NumDependencies
1342   Цикл — for (int32 i = 0; i < TypeDependencies.Num(); ++i)
1344     Объявляет — const FTypeLayoutDesc* DependencyTypeDesc = TypeDependencies[i];
1345     Объявляет — FName Name = DependencyTypeDesc->Name;
1346     Объявляет — FSHAHash LayoutHash;
1347     Объявляет — uint32 LayoutSize = Freeze::HashLayout(*DependencyTypeDesc, LayoutParams, LayoutHash);
1348     Операция — Ar << Name
1349     Операция — Ar << LayoutSize
1350     Операция — Ar << LayoutHash
1352   Ветка препроцессора — #else
1353     Операция — Ar << NumDependencies
```

<a id="sym-1202885"></a>

## FPointerTableBase::LoadFromArchive

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1357 · function

```
bool FPointerTableBase::LoadFromArchive(FArchive & Ar,const FPlatformTypeLayoutParameters & LayoutParams,void * FrozenObject)
```

AST · строки 1357–1405

```
1359 Объявляет — int32 NumDependencies = 0;
1360 Операция — Ar << NumDependencies
1361 Ветка препроцессора — #if UE_MEMORYIMAGE_TRACK_TYPE_DEPENDENCIES
1362   Вызывает TypeDependencies.Empty(NumDependencies)
1367 Объявляет — bool bValid = true;
1368 Цикл — for (int32 i = 0u; i < NumDependencies; ++i)
1370   Объявляет — FName Name;
1371   Объявляет — uint32 SavedLayoutSize = 0u;
1372   Объявляет — FSHAHash SavedLayoutHash;
1373   Операция — Ar << Name
1374   Операция — Ar << SavedLayoutSize
1375   Операция — Ar << SavedLayoutHash
1377   Ветка препроцессора — #if UE_MEMORYIMAGE_TRACK_TYPE_DEPENDENCIES
1378     Объявляет — const FTypeLayoutDesc* DependencyType = FTypeLayoutDesc::Find(FHashedName(Name).GetHash());
1379     Вызывает TypeDependencies.Add(DependencyType)
1380     Если (DependencyType)
1382       Объявляет — FSHAHash CheckLayoutHash;
1383       Объявляет — const uint32 CheckLayoutSize = Freeze::HashLayout(*DependencyType, LayoutParams, CheckLayoutHash);
1384       Если (CheckLayoutSize != SavedLayoutSize)
1386         Вызывает UE_LOGF(LogMemoryImage, Error, "Mismatch size for type %ls, compiled size is %d, loaded size is %d", *Name.ToString(), CheckLayoutSize, SavedLayoutSize)
1387         Записывает в bValid значение false
1389       Иначе
1389         Если (CheckLayoutHash != SavedLayoutHash)
1391           Вызывает UE_LOGF(LogMemoryImage, Error, "Mismatch hash for type %ls", *Name.ToString())
1392           Записывает в bValid значение false
1395     Иначе
1399       Вызывает UE_LOGF(LogMemoryImage, Verbose, "Unknown TypeLayout %ls", *Name.ToString())
1404 Возвращает bValid
```

<a id="sym-1202886"></a>

## FPointerTableBase::AddTypeDependency

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1408 · function

```
int32 FPointerTableBase::AddTypeDependency(const FTypeLayoutDesc & TypeDesc)
```

AST · строки 1408–1423

```
1410 Если (TypeDesc.NameHash != 0u)
1412   Цикл — for (int32 Index = 0; Index < TypeDependencies.Num(); ++Index)
1414     Если (TypeDependencies[Index] != nullptr && TypeDependencies[Index]->NameHash == TypeDesc.NameHash)
1416       Возвращает Index
1420   Возвращает TypeDependencies.Add(&TypeDesc)
1422 Возвращает INDEX_NONE
```

<a id="sym-1202887"></a>

## FreezeMemoryImageObject

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1426 · function

```
FMemoryImageObject FreezeMemoryImageObject(const void * Object,const FTypeLayoutDesc & TypeDesc,FPointerTableBase * PointerTable)
```

AST · строки 1426–1448

```
1428 Объявляет — FMemoryImage MemoryImage;
1429 Вызывает MemoryImage.TargetLayoutParameters.InitializeForCurrent()
1430 Записывает в MemoryImage.PointerTable значение PointerTable
1431 Объявляет — FMemoryImageWriter Writer(MemoryImage);
1433 Вызывает Writer.WriteRootObject(Object, TypeDesc)
1435 Объявляет — FMemoryImageResult MemoryImageResult;
1436 Вызывает MemoryImage.Flatten(MemoryImageResult, true)
1438 Объявляет — const uint32 FrozenSize = MemoryImageResult.Bytes.Num();
1439 Вызывает check(FrozenSize > 0u)
1440 Объявляет — void* FrozenObject = FMemory::Malloc(FrozenSize);
1441 Вызывает FMemory::Memcpy(FrozenObject, MemoryImageResult.Bytes.GetData(), FrozenSize)
1442 Если (UNLIKELY(!MemoryImageResult.ApplyPatches(FrozenObject, FrozenSize)))
1444   Возвращает FMemoryImageObject()
1447 Возвращает FMemoryImageObject(TypeDesc, FrozenObject, FrozenSize)
```

<a id="sym-1202888"></a>

## UnfreezeMemoryImageObject

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1450 · function

```
void * UnfreezeMemoryImageObject(const void * FrozenObject,const FTypeLayoutDesc & TypeDesc,const FPointerTableBase * PointerTable)
```

AST · строки 1450–1456

```
1452 Объявляет — void* UnfrozenMemory = ::operator new(TypeDesc.Size);
1453 Объявляет — FMemoryUnfreezeContent Context(PointerTable);
1454 Вызывает Context.UnfreezeObject(FrozenObject, TypeDesc, UnfrozenMemory)
1455 Возвращает UnfrozenMemory
```

<a id="sym-1202889"></a>

## CountNumNames

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1458 · function

```
void CountNumNames(const TArray<FMemoryImageNamePointer> & Names,TArray<uint32> & OutNameCounts)
```

AST · строки 1458–1479

```
1460 Объявляет — FName CurrentName;
1461 Объявляет — uint32 CurrentNumPatches = 0u;
1462 Перебор — for (const FMemoryImageNamePointer& Patch : Names)
1464   Если (Patch.Name.Compare(CurrentName) != 0)
1466     Если (CurrentNumPatches > 0u)
1468       Вызывает OutNameCounts.Add(CurrentNumPatches)
1470     Записывает в CurrentName значение Patch.Name
1471     Записывает в CurrentNumPatches значение 0u
1473   Операция — ++CurrentNumPatches
1475 Если (CurrentNumPatches > 0u)
1477   Вызывает OutNameCounts.Add(CurrentNumPatches)
```

<a id="sym-1202890"></a>

## SerializeNames

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1481 · function

```
void SerializeNames(const TArray<FMemoryImageNamePointer> & Names,const TArray<uint32> & NameCounts,FArchive & Ar)
```

AST · строки 1481–1500

```
1483 Объявляет — int32 NameIndex = 0;
1484 Перебор — for (uint32 Num : NameCounts)
1486   Объявляет — FName Name = Names[NameIndex].Name;
1487   Операция — Ar << Name
1488   Операция — Ar << Num
1490   Цикл — for (uint32 i = 0; i < Num; ++i)
1492     Объявляет — const FMemoryImageNamePointer& Patch = Names[NameIndex++];
1493     Вызывает check(Patch.Name.Compare(Name) == 0)
1495     Объявляет — uint32 Offset = Patch.Offset;
1496     Операция — Ar << Offset
1499 Вызывает check(NameIndex == Names.Num())
```

<a id="sym-1202891"></a>

## FMemoryImageResult::SaveToArchive

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1502 · function

```
void FMemoryImageResult::SaveToArchive(FArchive & Ar) const
```

AST · строки 1502–1617

```
1504 Объявляет — uint32 FrozenSize = Bytes.Num();
1505 Объявляет — uint8* FrozenObject = const_cast<uint8*>(Bytes.GetData());
1507 Операция — Ar << const_cast<FMemoryImageResult*>(this)->TargetLayoutParameters
1509 Операция — Ar << FrozenSize
1510 Объявляет — int64 FrozenObjectOffset = Ar.Tell();
1511 Вызывает Ar.Serialize(FrozenObject, FrozenSize)
1513 Вызывает PointerTable->SaveToArchive(Ar, TargetLayoutParameters, FrozenObject)
1515 Объявляет — TArray<uint32> VTableCounts;
1517 Объявляет — uint64 CurrentTypeNameHash = 0u;
1518 Объявляет — uint32 CurrentNumPatches = 0u;
1519 Перебор — for (const FMemoryImageVTablePointer& Patch : VTables)
1521   Если (Patch.TypeNameHash != CurrentTypeNameHash)
1523     Если (CurrentNumPatches > 0u)
1525       Вызывает VTableCounts.Add(CurrentNumPatches)
1527     Записывает в CurrentTypeNameHash значение Patch.TypeNameHash
1528     Записывает в CurrentNumPatches значение 0u
1530   Операция — ++CurrentNumPatches
1532 Если (CurrentNumPatches > 0u)
1534   Вызывает VTableCounts.Add(CurrentNumPatches)
1539 Объявляет — TArray<uint32> ScriptNameCounts;
1540 Объявляет — TArray<uint32> MemoryImageNameCounts;
1541 Вызывает CountNumNames(ScriptNames, ScriptNameCounts)
1542 Вызывает CountNumNames(MemoryImageNames, MemoryImageNameCounts)
1544 Объявляет — uint32 NumVTables = VTableCounts.Num();
1545 Объявляет — uint32 NumScriptNames = ScriptNameCounts.Num();
1546 Объявляет — uint32 NumMemoryImageNames = MemoryImageNameCounts.Num();
1547 Операция — Ar << NumVTables
1548 Операция — Ar << NumScriptNames
1549 Операция — Ar << NumMemoryImageNames
1552 Объявляет — int32 VTableIndex = 0;
1553 Перебор — for (uint32 Num : VTableCounts)
1555   Объявляет — uint64 TypeNameHash = VTables[VTableIndex].TypeNameHash;
1556   Операция — Ar << TypeNameHash
1557   Операция — Ar << Num
1559   Цикл — for (uint32 i = 0; i < Num; ++i)
1561     Объявляет — const FMemoryImageVTablePointer& Patch = VTables[VTableIndex++];
1562     Вызывает check(Patch.TypeNameHash == TypeNameHash)
1564     Объявляет — uint32 VTableOffset = Patch.VTableOffset;
1565     Объявляет — uint32 Offset = Patch.Offset;
1566     Операция — Ar << VTableOffset
1567     Операция — Ar << Offset
1570 Вызывает check(VTableIndex == VTables.Num())
1573 Вызывает SerializeNames(ScriptNames, ScriptNameCounts, Ar)
1574 Вызывает SerializeNames(MemoryImageNames, MemoryImageNameCounts, Ar)
1576 Объявляет — int64 EndOffset = Ar.Tell();
1580 Перебор — for (const FMemoryImageVTablePointer& Patch : VTables)
1582   Вызывает Ar.Seek(FrozenObjectOffset + Patch.Offset)
1583   Если (TargetLayoutParameters.Is32Bit())
1585     Объявляет — int32 Zero = 0;
1586     Вызывает Ar.Serialize(&Zero, sizeof(Zero))
1588   Иначе
1590     Объявляет — int64 Zero = 0;
1591     Вызывает Ar.Serialize(&Zero, sizeof(Zero))
1595 Перебор — for (const FMemoryImageNamePointer& Patch : ScriptNames)
1597   Вызывает Ar.Seek(FrozenObjectOffset + Patch.Offset)
1598   Объявляет — FScriptName NullName;
1599   Вызывает Ar.Serialize(&NullName, sizeof(FScriptName))
1602 Перебор — for (const FMemoryImageNamePointer& Patch : MemoryImageNames)
1604   Вызывает Ar.Seek(FrozenObjectOffset + Patch.Offset)
1605   Объявляет — int32 Zeroes[3] = {0, 0, 0};
1606   Если (TargetLayoutParameters.WithCasePreservingFName())
1608     Вызывает Ar.Serialize(Zeroes, sizeof(int32) * 3)
1610   Иначе
1612     Вызывает Ar.Serialize(Zeroes, sizeof(int32) * 2)
1616 Вызывает Ar.Seek(EndOffset)
```

<a id="sym-1202892"></a>

## ApplyVTablePatch

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1619 · function

```
bool ApplyVTablePatch(void * FrozenObject,uint64 FrozenObjectSize,const FTypeLayoutDesc & DerivedType,uint32 VTableOffset,uint32 Offset)
```

AST · строки 1619–1630

```
1621 Если (UNLIKELY(Offset > (FrozenObjectSize - sizeof(void*)) || VTableOffset > (DerivedType.Size - sizeof(void*))))
1623   Возвращает false
1626 Объявляет — const void** VTableSrc = (void const**)((uint8*)DerivedType.GetDefaultObjectFunc() + VTableOffset);
1627 Объявляет — void const** VTableDst = (void const**)((uint8*)FrozenObject + Offset);
1628 Записывает в *VTableDst значение *VTableSrc
1629 Возвращает true
```

<a id="sym-1202893"></a>

## ApplyScriptNamePatch

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1632 · function

```
bool ApplyScriptNamePatch(void * FrozenObject,uint64 FrozenObjectSize,const FScriptName & Name,uint32 Offset)
```

AST · строки 1632–1642

```
1634 Если (UNLIKELY(Offset > FrozenObjectSize - sizeof(FScriptName)))
1636   Возвращает false
1639 Объявляет — void* NameDst = (uint8*)FrozenObject + Offset;
1640 Операция — new(NameDst) FScriptName(Name)
1641 Возвращает true
```

<a id="sym-1202894"></a>

## ApplyMemoryImageNamePatch

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1644 · function

```
bool ApplyMemoryImageNamePatch(void * FrozenObject,uint64 FrozenObjectSize,const FMemoryImageName & Name,uint32 Offset,const FPlatformTypeLayoutParameters & LayoutParameters)
```

AST · строки 1644–1662

```
1646 Если (UNLIKELY(Offset > FrozenObjectSize - sizeof(FMemoryImageName)))
1648   Возвращает false
1651 Объявляет — void* NameDst = (uint8*)FrozenObject + Offset;
1652 Если (LayoutParameters.IsCurrentPlatform())
1654   Операция — new(NameDst) FMemoryImageName(Name)
1656 Иначе
1658   Вызывает Freeze::ApplyMemoryImageNamePatch(NameDst, Name, LayoutParameters)
1661 Возвращает true
```

<a id="sym-1202895"></a>

## FMemoryImageResult::ApplyPatches

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1664 · function

```
bool FMemoryImageResult::ApplyPatches(void * FrozenObject,uint64 FrozenObjectSize) const
```

AST · строки 1664–1693

```
1666 Перебор — for (const FMemoryImageVTablePointer& Patch : VTables)
1668   Объявляет — const FTypeLayoutDesc* DerivedType = FTypeLayoutDesc::Find(Patch.TypeNameHash);
1669   Вызывает check(DerivedType)
1670   Если (!ApplyVTablePatch(FrozenObject, FrozenObjectSize, *DerivedType, Patch.VTableOffset, Patch.Offset))
1672     Возвращает false
1676 Перебор — for (const FMemoryImageNamePointer& Patch : ScriptNames)
1678   Если (!ApplyScriptNamePatch(FrozenObject, FrozenObjectSize, NameToScriptName(Patch.Name), Patch.Offset))
1680     Возвращает false
1684 Перебор — for (const FMemoryImageNamePointer& Patch : MemoryImageNames)
1686   Если (!ApplyMemoryImageNamePatch(FrozenObject, FrozenObjectSize, FMemoryImageName(Patch.Name), Patch.Offset, TargetLayoutParameters))
1688     Возвращает false
1692 Возвращает true
```

<a id="sym-1202896"></a>

## FMemoryImageResult::LoadFromArchive

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1695 · function

```
FMemoryImageObject FMemoryImageResult::LoadFromArchive(FArchive & Ar,const FTypeLayoutDesc & TypeDesc,FPointerTableBase * PointerTable,FPlatformTypeLayoutParameters & LayoutParameters)
```

AST · строки 1695–1829

```
1697 Вызывает SCOPED_LOADTIMER(FMemoryImageResult_LoadFromArchive)
1699 Операция — Ar << LayoutParameters
1701 Объявляет — uint32 FrozenSize = 0u;
1702 Операция — Ar << FrozenSize
1703 Объявляет — void* FrozenObject = FMemory::Malloc(FrozenSize);
1704 Вызывает Ar.Serialize(FrozenObject, FrozenSize)
1706 Объявляет — bool bFrozenObjectValid = PointerTable->LoadFromArchive(Ar, LayoutParameters, FrozenObject);
1708 Объявляет — uint32 NumVTables = 0u;
1709 Объявляет — uint32 NumScriptNames = 0u;
1710 Объявляет — uint32 NumMemoryImageNames = 0u;
1711 Операция — Ar << NumVTables
1712 Операция — Ar << NumScriptNames
1713 Операция — Ar << NumMemoryImageNames
1719 Объявляет — const uint32 kReasonableMemoryImageElementCount = 16u * 1024u * 1024u;
1721 Вызывает ensure(NumVTables < kReasonableMemoryImageElementCount)
1722 Записывает в NumVTables значение FMath::Min(NumVTables, kReasonableMemoryImageElementCount)
1724 Цикл — for (uint32 i = 0u; i < NumVTables; ++i)
1726   Объявляет — uint64 TypeNameHash = 0u;
1727   Объявляет — uint32 NumPatches = 0u;
1728   Операция — Ar << TypeNameHash
1729   Операция — Ar << NumPatches
1731   Объявляет — const FTypeLayoutDesc* DerivedType = bFrozenObjectValid ? FTypeLayoutDesc::Find(TypeNameHash) : nullptr;
1732   Вызывает check(DerivedType || !bFrozenObjectValid)
1734   Вызывает ensure(NumPatches < kReasonableMemoryImageElementCount)
1735   Записывает в NumPatches значение FMath::Min(NumPatches, kReasonableMemoryImageElementCount)
1737   Цикл — for(uint32 PatchIndex = 0u; PatchIndex < NumPatches; ++PatchIndex)
1739     Объявляет — uint32 VTableOffset = 0u;
1740     Объявляет — uint32 Offset = 0u;
1741     Операция — Ar << VTableOffset
1742     Операция — Ar << Offset
1743     Если (bFrozenObjectValid && !ApplyVTablePatch(FrozenObject, FrozenSize, *DerivedType, VTableOffset, Offset))
1745       Записывает в bFrozenObjectValid значение false
1750 Вызывает ensure(NumScriptNames < kReasonableMemoryImageElementCount)
1751 Записывает в NumScriptNames значение FMath::Min(NumScriptNames, kReasonableMemoryImageElementCount)
1753 Цикл — for (uint32 i = 0u; i < NumScriptNames; ++i)
1755   Объявляет — FName Name;
1756   Объявляет — uint32 NumPatches = 0u;
1757   Операция — Ar << Name
1758   Операция — Ar << NumPatches
1760   Вызывает ensure(NumPatches < kReasonableMemoryImageElementCount)
1761   Записывает в NumPatches значение FMath::Min(NumPatches, kReasonableMemoryImageElementCount)
1763   Цикл — for (uint32 PatchIndex = 0u; PatchIndex < NumPatches; ++PatchIndex)
1765     Объявляет — uint32 Offset = 0u;
1766     Операция — Ar << Offset
1767     Если (bFrozenObjectValid && !ApplyScriptNamePatch(FrozenObject, FrozenSize, NameToScriptName(Name), Offset))
1769       Записывает в bFrozenObjectValid значение false
1774 Вызывает ensure(NumMemoryImageNames < kReasonableMemoryImageElementCount)
1775 Записывает в NumMemoryImageNames значение FMath::Min(NumMemoryImageNames, kReasonableMemoryImageElementCount)
1777 Цикл — for (uint32 i = 0u; i < NumMemoryImageNames; ++i)
1779   Объявляет — FName Name;
1780   Объявляет — uint32 NumPatches = 0u;
1781   Операция — Ar << Name
1782   Операция — Ar << NumPatches
1784   Вызывает ensure(NumPatches < kReasonableMemoryImageElementCount)
1785   Записывает в NumPatches значение FMath::Min(NumPatches, kReasonableMemoryImageElementCount)
1787   Цикл — for (uint32 PatchIndex = 0u; PatchIndex < NumPatches; ++PatchIndex)
1789     Объявляет — uint32 Offset = 0u;
1790     Операция — Ar << Offset
1791     Если (bFrozenObjectValid && !ApplyMemoryImageNamePatch(FrozenObject, FrozenSize, FMemoryImageName(Name), Offset, LayoutParameters))
1793       Записывает в bFrozenObjectValid значение false
1798 Если (!bFrozenObjectValid)
1800   Вызывает FMemory::Free(FrozenObject)
1801   Возвращает FMemoryImageObject()
1803 Иначе
1803   Если (LayoutParameters.IsCurrentPlatform())
1806     Возвращает FMemoryImageObject(TypeDesc, FrozenObject, FrozenSize)
1808   Иначе
1812     Объявляет — void* UnfrozenObject = nullptr;
1813     Ветка препроцессора — #if UE_MEMORYIMAGE_TRACK_TYPE_DEPENDENCIES
1814       Записывает в UnfrozenObject значение ::operator new(TypeDesc.Size)
1816       Объявляет — FMemoryUnfreezeContent UnfreezeContext(PointerTable, LayoutParameters);
1817       Вызывает UnfreezeContext.UnfreezeObject(FrozenObject, TypeDesc, UnfrozenObject)
1818       Ветка препроцессора — #else
1819         Объявляет — FPlatformTypeLayoutParameters CurrentPlatform;
1820         Вызывает CurrentPlatform.InitializeForCurrent()
1822         Вызывает UE_LOGF(LogMemoryImage, Error, "Attempting to load an incompatible memory image and conversion isn't supported. Image layout: MaxFieldAlignment=%u, Flags=0x%x, CurrentPlatform: MaxFieldAlignment=%u, Flags=0x%x", LayoutParameters.MaxFieldAlignment, LayoutParameters.Flags, CurrentPlatform.MaxFieldAlignment, CurrentPlatform.Flags )
1826     Вызывает FMemory::Free(FrozenObject)
1827     Возвращает FMemoryImageObject(TypeDesc, UnfrozenObject, 0u)
```

<a id="sym-1202897"></a>

## FPtrTableBase::SavePatchesToArchive

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1831 · function

```
void FPtrTableBase::SavePatchesToArchive(FArchive & Ar,uint32 PtrIndex) const
```

AST · строки 1831–1852

```
1833 Если (PtrIndex < (uint32)PatchLists.Num())
1835   Объявляет — const FPatchOffsetList& List = PatchLists[PtrIndex];
1836   Объявляет — int32 NumOffsets = List.NumOffsets;
1837   Операция — Ar << NumOffsets
1838   Объявляет — uint32 OffsetIndex = List.FirstIndex;
1839   Цикл с условием — while (OffsetIndex != ~0u)
1841     Объявляет — const FPatchOffset& Patch = PatchOffsets[OffsetIndex];
1842     Объявляет — uint32 Offset = Patch.Offset;
1843     Операция — Ar << Offset
1844     Записывает в OffsetIndex значение Patch.NextIndex
1847 Иначе
1849   Объявляет — int32 NumOffsets = 0;
1850   Операция — Ar << NumOffsets
```

<a id="sym-1202898"></a>

## FPtrTableBase::AddPatchedPointerBase

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1854 · function

```
void FPtrTableBase::AddPatchedPointerBase(uint32 PtrIndex,uint64 Offset)
```

AST · строки 1854–1867

```
1856 Если (PtrIndex >= (uint32)PatchLists.Num())
1858   Вызывает PatchLists.SetNum(PtrIndex + 1, EAllowShrinking::No)
1860 Объявляет — FPatchOffsetList& List = PatchLists[PtrIndex];
1862 Объявляет — const uint32 OffsetIndex = PatchOffsets.AddUninitialized();
1863 Записывает в PatchOffsets[OffsetIndex].Offset значение (int32)Offset
1864 Записывает в PatchOffsets[OffsetIndex].NextIndex значение List.FirstIndex
1865 Записывает в List.FirstIndex значение OffsetIndex
1866 Операция — ++List.NumOffsets
```

<a id="sym-1202899"></a>

## FMemoryImageSection::WritePointer

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1869 · function

```
FMemoryImageSection * FMemoryImageSection::WritePointer(const FTypeLayoutDesc & StaticTypeDesc,const FTypeLayoutDesc & DerivedTypeDesc,uint32 * OutOffsetToBase)
```

AST · строки 1869–1898

```
1871 Объявляет — FSectionPointer& SectionPointer = Pointers.AddDefaulted_GetRef();
1873 Объявляет — const uint32 OffsetToBase = DerivedTypeDesc.GetOffsetToBase(StaticTypeDesc);
1874 Объявляет — const int32 TypeDependencyIndex = ParentImage->PointerTable->AddTypeDependency(DerivedTypeDesc);
1875 Объявляет — const bool bStaticTypeMatchesDerived = (StaticTypeDesc == DerivedTypeDesc);
1877 Если (OutOffsetToBase)
1879   Записывает в *OutOffsetToBase значение OffsetToBase
1882 Вызывает checkf(OutOffsetToBase || bStaticTypeMatchesDerived, TEXT("Must consider OffsetToBase if static/derived types are different, %s/%s"), DerivedTypeDesc.Name, StaticTypeDesc.Name)
1883 Вызывает checkf(TypeDependencyIndex != INDEX_NONE || bStaticTypeMatchesDerived, TEXT("Unable to store pointer to derived type %s, different from static type %s\n" "Ensure UE_MEMORYIMAGE_TRACK_TYPE_DEPENDENCIES is set\n" "Make sure derived type is not declared using DECLARE_INLINE_TYPE_LAYOUT()"), DerivedTypeDesc.Name, StaticTypeDesc.Name)
1889 Объявляет — FFrozenMemoryImagePtr FrozenPtr;
1890 Записывает в FrozenPtr.Packed значение 0
1892 Вызывает FrozenPtr.SetTypeIndex(bStaticTypeMatchesDerived ? INDEX_NONE : TypeDependencyIndex)
1894 Записывает в SectionPointer.Offset значение WriteBytes(FrozenPtr)
1895 Записывает в SectionPointer.PointerOffset значение OffsetToBase
1896 Записывает в SectionPointer.SectionIndex значение ParentImage->Sections.Num()
1897 Возвращает ParentImage->AllocateSection()
```

<a id="sym-1202900"></a>

## FMemoryImageSection::WriteRawPointerSizedBytes

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1900 · function

```
uint32 FMemoryImageSection::WriteRawPointerSizedBytes(uint64 PointerValue)
```

AST · строки 1900–1910

```
1902 Если (ParentImage->TargetLayoutParameters.Is32Bit())
1904   Возвращает WriteBytes((uint32)PointerValue)
1906 Иначе
1908   Возвращает WriteBytes(PointerValue)
```

<a id="sym-1202901"></a>

## FMemoryImageSection::WriteVTable

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1912 · function

```
uint32 FMemoryImageSection::WriteVTable(const FTypeLayoutDesc & TypeDesc,const FTypeLayoutDesc & DerivedTypeDesc)
```

AST · строки 1912–1922

```
1914 Вызывает checkf(DerivedTypeDesc.NameHash != 0u, TEXT("Type %s is not registered"), DerivedTypeDesc.Name)
1915 Вызывает checkf(DerivedTypeDesc.Interface == ETypeLayoutInterface::Virtual, TEXT("Type %s is not virtual"), DerivedTypeDesc.Name)
1917 Объявляет — FMemoryImageVTablePointer& VTablePointer = VTables.AddDefaulted_GetRef();
1918 Записывает в VTablePointer.Offset значение WriteRawPointerSizedBytes((uint64)-1)
1919 Записывает в VTablePointer.TypeNameHash значение DerivedTypeDesc.NameHash
1920 Записывает в VTablePointer.VTableOffset значение DerivedTypeDesc.GetOffsetToBase(TypeDesc)
1921 Возвращает VTablePointer.Offset
```

<a id="sym-1202902"></a>

## FMemoryImageSection::WriteFMemoryImageName

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1924 · function

```
uint32 FMemoryImageSection::WriteFMemoryImageName(int32 NumBytes,const FName & Name)
```

AST · строки 1924–1934

```
1926 Объявляет — const uint32 Offset = WriteZeroBytes(NumBytes);
1927 Если (!Name.IsNone())
1929   Объявляет — FMemoryImageNamePointer& NamePointer = MemoryImageNames.AddDefaulted_GetRef();
1930   Записывает в NamePointer.Name значение Name
1931   Записывает в NamePointer.Offset значение Offset
1933 Возвращает Offset
```

<a id="sym-1202903"></a>

## FMemoryImageSection::WriteFScriptName

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1936 · function

```
uint32 FMemoryImageSection::WriteFScriptName(const FScriptName & Name)
```

AST · строки 1936–1946

```
1938 Объявляет — const uint32 Offset = WriteZeroBytes(sizeof(Name));
1939 Если (!Name.IsNone())
1941   Объявляет — FMemoryImageNamePointer& NamePointer = ScriptNames.AddDefaulted_GetRef();
1942   Записывает в NamePointer.Name значение ScriptNameToName(Name)
1943   Записывает в NamePointer.Offset значение Offset
1945 Возвращает Offset
```

<a id="sym-1202904"></a>

## FMemoryImageSection::Flatten

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1948 · function

```
uint32 FMemoryImageSection::Flatten(FMemoryImageResult & OutResult) const
```

AST · строки 1948–1977

```
1950 Объявляет — const uint32 AlignedOffset = (OutResult.Bytes.Num() + MaxAlignment - 1) & ~(MaxAlignment - 1u);
1952 Вызывает OutResult.Bytes.SetNumZeroed(AlignedOffset + Bytes.Num())
1953 Вызывает FMemory::Memcpy(&OutResult.Bytes[AlignedOffset], Bytes.GetData(), Bytes.Num())
1955 Вызывает OutResult.VTables.Reserve(OutResult.VTables.Num() + VTables.Num())
1956 Перебор — for (const FMemoryImageVTablePointer& VTable : VTables)
1958   Объявляет — FMemoryImageVTablePointer& ResultVTable = OutResult.VTables.Add_GetRef(VTable);
1959   Обновляет ResultVTable.Offset операцией += с AlignedOffset
1962 Вызывает OutResult.ScriptNames.Reserve(OutResult.ScriptNames.Num() + ScriptNames.Num())
1963 Перебор — for (const FMemoryImageNamePointer& Name : ScriptNames)
1965   Объявляет — FMemoryImageNamePointer& ResultName = OutResult.ScriptNames.Add_GetRef(Name);
1966   Обновляет ResultName.Offset операцией += с AlignedOffset
1969 Вызывает OutResult.MemoryImageNames.Reserve(OutResult.MemoryImageNames.Num() + MemoryImageNames.Num())
1970 Перебор — for (const FMemoryImageNamePointer& Name : MemoryImageNames)
1972   Объявляет — FMemoryImageNamePointer& ResultName = OutResult.MemoryImageNames.Add_GetRef(Name);
1973   Обновляет ResultName.Offset операцией += с AlignedOffset
1976 Возвращает AlignedOffset
```

<a id="sym-1202905"></a>

## UpdateHashNamePatches

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1979 · function

```
void UpdateHashNamePatches(const TArray<FMemoryImageNamePointer> & Names,FSHA1 & HashState)
```

AST · строки 1979–1991

```
1981 Перебор — for (const FMemoryImageNamePointer& NamePatch : Names)
1983   Объявляет — const FNameEntry* NameEntry = NamePatch.Name.GetDisplayNameEntry();
1984   Объявляет — TCHAR NameBuffer[NAME_SIZE];
1985   Вызывает NameEntry->GetName(NameBuffer)
1986   Объявляет — const int32 Number = NamePatch.Name.GetNumber();
1987   Вызывает HashState.UpdateWithString(NameBuffer, NameEntry->GetNameLength())
1988   Вызывает HashState.Update((uint8*)&Number, sizeof(Number))
1989   Вызывает HashState.Update((uint8*)&NamePatch.Offset, sizeof(NamePatch.Offset))
```

<a id="sym-1202906"></a>

## FMemoryImageSection::ComputeHash

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 1993 · function

```
void FMemoryImageSection::ComputeHash()
```

AST · строки 1993–2003

```
1995 Объявляет — FSHA1 HashState;
1996 Вызывает HashState.Update(Bytes.GetData(), Bytes.Num())
1997 Вызывает HashState.Update((uint8*)Pointers.GetData(), Pointers.Num() * Pointers.GetTypeSize())
1998 Вызывает HashState.Update((uint8*)VTables.GetData(), VTables.Num() * VTables.GetTypeSize())
1999 Вызывает UpdateHashNamePatches(ScriptNames, HashState)
2000 Вызывает UpdateHashNamePatches(MemoryImageNames, HashState)
2001 Вызывает HashState.Final()
2002 Вызывает HashState.GetHash(Hash.Hash)
```

<a id="sym-1202907"></a>

## FMemoryImage::Flatten

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2005 · function

```
void FMemoryImage::Flatten(FMemoryImageResult & OutResult,bool bMergeDuplicateSections)
```

AST · строки 2005–2078

```
2007 Объявляет — TArray<FMemoryImageSection*> UniqueSections;
2008 Вызывает UniqueSections.Reserve(Sections.Num())
2010 Объявляет — TArray<int32> SectionIndexRemap;
2011 Вызывает SectionIndexRemap.Init(INDEX_NONE, Sections.Num())
2013 Если (bMergeDuplicateSections)
2017   Вызывает ParallelFor(Sections.Num(), [this](int32 Index) { Sections[Index]->ComputeHash(); }, EParallelForFlags::Unbalanced)
2019   Объявляет — TMap<FSHAHash, int32> HashToSectionIndex;
2020   Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
2022     Объявляет — FMemoryImageSection* Section = Sections[SectionIndex];
2023     Объявляет — int32* FoundIndex = HashToSectionIndex.Find(Section->Hash);
2024     Объявляет — int32 NewIndex = INDEX_NONE;
2025     Если (!FoundIndex)
2027       Записывает в NewIndex значение UniqueSections.Add(Section)
2028       Вызывает HashToSectionIndex.Add(Section->Hash, NewIndex)
2030     Иначе
2032       Записывает в NewIndex значение *FoundIndex
2034     Записывает в SectionIndexRemap[SectionIndex] значение NewIndex
2037 Иначе
2039   Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
2041     Вызывает UniqueSections.Add(Sections[SectionIndex])
2042     Записывает в SectionIndexRemap[SectionIndex] значение SectionIndex
2046 Объявляет — TArray<uint32> SectionOffset;
2047 Вызывает SectionOffset.SetNum(UniqueSections.Num())
2049 Цикл — for (int32 SectionIndex = 0; SectionIndex < UniqueSections.Num(); ++SectionIndex)
2051   Объявляет — const FMemoryImageSection* Section = UniqueSections[SectionIndex];
2052   Записывает в SectionOffset[SectionIndex] значение Section->Flatten(OutResult)
2055 Цикл — for (int32 SectionIndex = 0; SectionIndex < UniqueSections.Num(); ++SectionIndex)
2057   Объявляет — const FMemoryImageSection* Section = UniqueSections[SectionIndex];
2058   Перебор — for (const FMemoryImageSection::FSectionPointer& Pointer : Section->Pointers)
2060     Объявляет — const int64 OffsetToPointer = SectionOffset[SectionIndex] + Pointer.Offset;
2061     Объявляет — const int32 RemapSectionIndex = SectionIndexRemap[Pointer.SectionIndex];
2062     Объявляет — FFrozenMemoryImagePtr* FrozenPtr = (FFrozenMemoryImagePtr*)(OutResult.Bytes.GetData() + OffsetToPointer);
2063     Вызывает check(FrozenPtr->GetOffsetFromThis() == 0 && !FrozenPtr->IsFrozen())
2064     Объявляет — const int64 OffsetFromPointer = static_cast<int64>(SectionOffset[RemapSectionIndex]) + static_cast<int64>(Pointer.PointerOffset) - OffsetToPointer;
2065     Вызывает FrozenPtr->SetOffsetFromThis(OffsetFromPointer)
2066     Вызывает FrozenPtr->SetIsFrozen(true)
2067     Вызывает check(FrozenPtr->GetOffsetFromThis() == OffsetFromPointer)
2071 Записывает в OutResult.PointerTable значение PointerTable
2072 Записывает в OutResult.TargetLayoutParameters значение TargetLayoutParameters
2075 Вызывает OutResult.VTables.Sort()
2076 Вызывает OutResult.ScriptNames.Sort()
2077 Вызывает OutResult.MemoryImageNames.Sort()
```

<a id="sym-1202908"></a>

## FMemoryImage::Flatten::__anonce051ff40102

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2017 · function

```
FMemoryImage::Flatten::__anonce051ff40102(int32 Index)
```

Лямбда AST · строки 2017–2017

```
2017 Захват лямбды — [this]
2017 Вызывает Sections[Index]->ComputeHash()
```

<a id="sym-1202909"></a>

## FMemoryImageWriter::FMemoryImageWriter

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2080 · function

```
FMemoryImageWriter::FMemoryImageWriter(FMemoryImage & InImage)
```

AST · строки 2080–2080

```
2080 Инициализирует — : Section(InImage.AllocateSection())
2080 Пустое тело функции.
```

<a id="sym-1202910"></a>

## FMemoryImageWriter::FMemoryImageWriter

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2081 · function

```
FMemoryImageWriter::FMemoryImageWriter(FMemoryImageSection * InSection)
```

AST · строки 2081–2081

```
2081 Инициализирует — : Section(InSection)
2081 Пустое тело функции.
```

<a id="sym-1202911"></a>

## FMemoryImageWriter::~FMemoryImageWriter

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2083 · function

```
FMemoryImageWriter::~FMemoryImageWriter()
```

AST · строки 2083–2085

```
2084 Пустое тело функции.
```

<a id="sym-1202912"></a>

## FMemoryImageWriter::GetImage

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2087 · function

```
FMemoryImage & FMemoryImageWriter::GetImage() const
```

Границы Ctags · строки 2087–2087

```
2087 Возвращает *Section->ParentImage
```

<a id="sym-1202913"></a>

## FMemoryImageWriter::GetHostLayoutParams

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2088 · function

```
const FPlatformTypeLayoutParameters & FMemoryImageWriter::GetHostLayoutParams() const
```

Границы Ctags · строки 2088–2088

```
2088 Возвращает GetImage().HostLayoutParameters
```

<a id="sym-1202914"></a>

## FMemoryImageWriter::GetTargetLayoutParams

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2089 · function

```
const FPlatformTypeLayoutParameters & FMemoryImageWriter::GetTargetLayoutParams() const
```

Границы Ctags · строки 2089–2089

```
2089 Возвращает GetImage().TargetLayoutParameters
```

<a id="sym-1202915"></a>

## FMemoryImageWriter::GetPointerTable

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2090 · function

```
FPointerTableBase & FMemoryImageWriter::GetPointerTable() const
```

Границы Ctags · строки 2090–2090

```
2090 Возвращает GetImage().GetPointerTable()
```

<a id="sym-1202916"></a>

## FMemoryImageWriter::TryGetPrevPointerTable

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2091 · function

```
const FPointerTableBase * FMemoryImageWriter::TryGetPrevPointerTable() const
```

AST · строки 2091–2091

```
2091 Возвращает GetImage().PrevPointerTable
```

<a id="sym-1202917"></a>

## FMemoryImageWriter::AddTypeDependency

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2093 · function

```
int32 FMemoryImageWriter::AddTypeDependency(const FTypeLayoutDesc & TypeDesc)
```

AST · строки 2093–2096

```
2095 Возвращает GetPointerTable().AddTypeDependency(TypeDesc)
```

<a id="sym-1202918"></a>

## FMemoryImageWriter::WriteObject

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2098 · function

```
void FMemoryImageWriter::WriteObject(const void * Object,const FTypeLayoutDesc & TypeDesc)
```

Передаёт управление TypeDesc.WriteFrozenMemoryImageFunc с аргументами *this, Object, TypeDesc, TypeDesc. Сам вызов записан как отдельная инструкция.

AST · строки 2098–2101

```
2100 Вызывает TypeDesc.WriteFrozenMemoryImageFunc(*this, Object, TypeDesc, TypeDesc)
```

<a id="sym-1202919"></a>

## FMemoryImageWriter::WriteRootObject

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2103 · function

```
void FMemoryImageWriter::WriteRootObject(const void * Object,const FTypeLayoutDesc & TypeDesc)
```

AST · строки 2103–2110

```
2105 Объявляет — const int32 RootTypeIndex = AddTypeDependency(TypeDesc);
2106 Ветка препроцессора — #if UE_MEMORYIMAGE_TRACK_TYPE_DEPENDENCIES
2107   Вызывает checkf(RootTypeIndex == 0, TEXT("Can't add root object of type %s, already have a root object"), TypeDesc.Name)
2109 Вызывает TypeDesc.WriteFrozenMemoryImageFunc(*this, Object, TypeDesc, TypeDesc)
```

<a id="sym-1202920"></a>

## FMemoryImageWriter::WriteObjectArray

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2112 · function

```
void FMemoryImageWriter::WriteObjectArray(const void * Object,const FTypeLayoutDesc & TypeDesc,uint32 NumArray)
```

AST · строки 2112–2125

```
2114 Объявляет — FTypeLayoutDesc::FWriteFrozenMemoryImageFunc* Func = TypeDesc.WriteFrozenMemoryImageFunc;
2115 Объявляет — const uint8* CurrentElement = (uint8*)Object;
2117 Объявляет — const uint32 TargetAlignment = Freeze::GetTargetAlignment(TypeDesc, GetTargetLayoutParams());
2118 Вызывает WriteAlignment(TargetAlignment)
2119 Цикл — for (uint32_t i = 0u; i < NumArray; ++i)
2121   Вызывает Func(*this, CurrentElement, TypeDesc, TypeDesc)
2122   Вызывает WriteAlignment(TargetAlignment)
2123   Обновляет CurrentElement операцией += с TypeDesc.Size
```

<a id="sym-1202921"></a>

## FMemoryImageWriter::GetOffset

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2127 · function

```
uint32 FMemoryImageWriter::GetOffset() const
```

Возвращает результат Section->GetOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2127–2130

```
2129 Возвращает Section->GetOffset()
```

<a id="sym-1202922"></a>

## FMemoryImageWriter::WriteAlignment

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2132 · function

```
uint32 FMemoryImageWriter::WriteAlignment(uint32 Alignment)
```

Возвращает результат Section->WriteAlignment с аргументами Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2132–2135

```
2134 Возвращает Section->WriteAlignment(Alignment)
```

<a id="sym-1202923"></a>

## FMemoryImageWriter::WritePaddingToSize

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2137 · function

```
void FMemoryImageWriter::WritePaddingToSize(uint32 Offset)
```

Передаёт управление Section->WritePaddingToSize с аргументами Offset. Сам вызов записан как отдельная инструкция.

AST · строки 2137–2140

```
2139 Вызывает Section->WritePaddingToSize(Offset)
```

<a id="sym-1202924"></a>

## FMemoryImageWriter::WriteBytes

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2142 · function

```
uint32 FMemoryImageWriter::WriteBytes(const void * Data,uint32 Size)
```

Возвращает результат Section->WriteBytes с аргументами Data, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2142–2145

```
2144 Возвращает Section->WriteBytes(Data, Size)
```

<a id="sym-1202925"></a>

## FMemoryImageWriter::WriteNullPointer

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2147 · function

```
uint32 FMemoryImageWriter::WriteNullPointer()
```

Возвращает результат WriteBytes с аргументами FFrozenMemoryImagePtr{ 0ull }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2147–2150

```
2149 Возвращает WriteBytes(FFrozenMemoryImagePtr{ 0ull })
```

<a id="sym-1202926"></a>

## FMemoryImageWriter::WritePointer

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2152 · function

```
FMemoryImageWriter FMemoryImageWriter::WritePointer(const FTypeLayoutDesc & StaticTypeDesc,const FTypeLayoutDesc & DerivedTypeDesc,uint32 * OutOffsetToBase)
```

AST · строки 2152–2155

```
2154 Возвращает FMemoryImageWriter(Section->WritePointer(StaticTypeDesc, DerivedTypeDesc, OutOffsetToBase))
```

<a id="sym-1202927"></a>

## FMemoryImageWriter::WritePointer

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2157 · function

```
FMemoryImageWriter FMemoryImageWriter::WritePointer(const FTypeLayoutDesc & TypeDesc)
```

AST · строки 2157–2160

```
2159 Возвращает FMemoryImageWriter(Section->WritePointer(TypeDesc, TypeDesc, nullptr))
```

<a id="sym-1202928"></a>

## FMemoryImageWriter::WriteRawPointerSizedBytes

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2162 · function

```
uint32 FMemoryImageWriter::WriteRawPointerSizedBytes(uint64 PointerValue)
```

Возвращает результат Section->WriteRawPointerSizedBytes с аргументами PointerValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2162–2165

```
2164 Возвращает Section->WriteRawPointerSizedBytes(PointerValue)
```

<a id="sym-1202929"></a>

## FMemoryImageWriter::WriteVTable

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2167 · function

```
uint32 FMemoryImageWriter::WriteVTable(const FTypeLayoutDesc & TypeDesc,const FTypeLayoutDesc & DerivedTypeDesc)
```

Возвращает результат Section->WriteVTable с аргументами TypeDesc, DerivedTypeDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2167–2170

```
2169 Возвращает Section->WriteVTable(TypeDesc, DerivedTypeDesc)
```

<a id="sym-1202930"></a>

## FMemoryImageWriter::WriteFMemoryImageName

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2172 · function

```
uint32 FMemoryImageWriter::WriteFMemoryImageName(int32 NumBytes,const FName & Name)
```

Возвращает результат Section->WriteFMemoryImageName с аргументами NumBytes, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2172–2175

```
2174 Возвращает Section->WriteFMemoryImageName(NumBytes, Name)
```

<a id="sym-1202931"></a>

## FMemoryImageWriter::WriteFScriptName

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2177 · function

```
uint32 FMemoryImageWriter::WriteFScriptName(const FScriptName & Name)
```

Возвращает результат Section->WriteFScriptName с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2177–2180

```
2179 Возвращает Section->WriteFScriptName(Name)
```

<a id="sym-1202932"></a>

## FMemoryUnfreezeContent::GetDerivedTypeDesc

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2182 · function

```
const FTypeLayoutDesc * FMemoryUnfreezeContent::GetDerivedTypeDesc(const FTypeLayoutDesc & StaticTypeDesc,int32 TypeIndex) const
```

AST · строки 2182–2194

```
2184 Если (TypeIndex == INDEX_NONE)
2187   Возвращает &StaticTypeDesc
2189 Если (PrevPointerTable)
2191   Возвращает PrevPointerTable->GetTypeDependency(TypeIndex)
2193 Возвращает nullptr
```

<a id="sym-1202933"></a>

## Freeze::FindFieldNameLength

Source/Runtime/Core/Private/Serialization/MemoryImage.cpp, строка 2197 · function

```
uint8 Freeze::FindFieldNameLength(const TCHAR * Name)
```

AST · строки 2197–2238

```
2199 Объявляет — uint8 Result = 0;
2201 Объявляет — const TCHAR* NameIter = Name;
2202 Цикл — for (;;)
2204   Объявляет — TCHAR Ch = *NameIter++;
2206   Если (!Ch)
2208     Возвращает Result
2211   Если (Ch == TEXT('_'))
2213     Объявляет — static const TCHAR* DeprecatedName = TEXT("DEPRECATED");
2215     Объявляет — const TCHAR* DepIter = DeprecatedName;
2216     Цикл — for (;;)
2218       Записывает в Ch значение *NameIter
2219       Если (Ch != *DepIter)
2221         Выходит из ближайшего цикла или switch — break;
2224       Если (!Ch)
2226         Возвращает Result
2229       Операция — ++NameIter
2230       Операция — ++DepIter
2233     Обновляет Result операцией += с (uint8)(DepIter - DeprecatedName)
2236   Операция — ++Result
```

<a id="sym-1202934"></a>

## FNameAsStringIndexProxyArchive::operator <<

Source/Runtime/Core/Private/Serialization/NameAsStringIndexProxyArchive.cpp, строка 13 · function

```
FArchive & FNameAsStringIndexProxyArchive::operator <<(class FName & N)
```

Границы Ctags · строки 13–60

```
15 Если (IsLoading())
17   Объявляет — uint64 Index64 = ReadVarUIntFromArchive(InnerArchive);
20   Если (Index64 == 0)
22     Объявляет — FString LoadedString;
23     Операция — InnerArchive << LoadedString
24     Записывает в N значение FName(LoadedString)
26     Вызывает NamesLoaded.Add(N)
28   Иначе
30     Объявляет — int32 Index = static_cast<int32>(Index64 - 1);
31     Если (Index >= 0 && Index < NamesLoaded.Num())
33       Записывает в N значение NamesLoaded[Index]
35     Иначе
37       Вызывает SetError()
41 Иначе
44   Объявляет — FSetElementId Id = NamesSeenOnSave.FindId(N);
45   Если (Id.IsValidId())
47     Объявляет — int32 Index = Id.AsInteger();
48     Вызывает WriteVarUIntToArchive(InnerArchive, uint64(Index) + 1)
50   Иначе
52     Объявляет — FString SavedString(N.ToString());
53     Вызывает WriteVarUIntToArchive(InnerArchive, 0ULL)
54     Операция — InnerArchive << SavedString
56     Вызывает NamesSeenOnSave.Add(N)
59 Возвращает *this
```

<a id="sym-1202935"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Private/Serialization/ShaderKeyGenerator.cpp, строка 10 · function

```
void FShaderKeyGenerator::Append(const FBlake3Hash & Value)
```

AST с фрагментами · строки 10–27

```
12 Выбор ветви — switch (OutputType)
14   Ветка EOutputType::Text
16     Вызывает CA_SUPPRESS(6260)
17     Объявляет — constexpr int32 StringSize = sizeof(TCHAR) * sizeof(FBlake3Hash::ByteArray) * 2;
18     Вызывает ResultString->Append(WriteToString<StringSize>(Value))
19     Завершает вызов без значения
21   Ветка EOutputType::Binary
22     Вызывает ResultFunc(&Value, sizeof(Value))
23     Завершает вызов без значения
24   Ветка default
25     Вызывает checkNoEntry()
```

<a id="sym-1202936"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Private/Serialization/ShaderKeyGenerator.cpp, строка 29 · function

```
void FShaderKeyGenerator::Append(const FGuid & Value)
```

AST · строки 29–42

```
31 Выбор ветви — switch (OutputType)
33   Ветка EOutputType::Text
34     Вызывает Value.AppendString(*ResultString)
35     Завершает вызов без значения
36   Ветка EOutputType::Binary
37     Вызывает ResultFunc(&Value, sizeof(Value))
38     Завершает вызов без значения
39   Ветка default
40     Вызывает checkNoEntry()
```

<a id="sym-1202937"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Private/Serialization/ShaderKeyGenerator.cpp, строка 44 · function

```
void FShaderKeyGenerator::Append(const FSHAHash & Value)
```

AST · строки 44–57

```
46 Выбор ветви — switch (OutputType)
48   Ветка EOutputType::Text
49     Вызывает Value.AppendString(*ResultString)
50     Завершает вызов без значения
51   Ветка EOutputType::Binary
52     Вызывает ResultFunc(&Value.Hash, sizeof(Value.Hash))
53     Завершает вызов без значения
54   Ветка default
55     Вызывает checkNoEntry()
```

<a id="sym-1202938"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Private/Serialization/ShaderKeyGenerator.cpp, строка 59 · function

```
void FShaderKeyGenerator::Append(const FShaderHash & Value)
```

AST · строки 59–72

```
61 Выбор ветви — switch (OutputType)
63   Ветка EOutputType::Text
64     Вызывает Value.AppendString(*ResultString)
65     Завершает вызов без значения
66   Ветка EOutputType::Binary
67     Вызывает ResultFunc(&Value.Hash, sizeof(Value.Hash))
68     Завершает вызов без значения
69   Ветка default
70     Вызывает checkNoEntry()
```

<a id="sym-1202939"></a>

## FStructuredArchive::FStructuredArchive

Source/Runtime/Core/Private/Serialization/StructuredArchive.cpp, строка 12 · function

```
FStructuredArchive::FStructuredArchive(FArchiveFormatterType & InFormatter)
```

AST · строки 12–24

```
13 Инициализирует — : Formatter(InFormatter) #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS , bRequiresStructuralMetadata(true) #else , bRequiresStructuralMetadata(InFormatter.HasDocumentTree())
20 Вызывает CurrentScope.Reserve(32)
21 Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
22   Вызывает CurrentContainer.Reserve(32)
```

<a id="sym-1202940"></a>

## FStructuredArchive::~FStructuredArchive

Source/Runtime/Core/Private/Serialization/StructuredArchive.cpp, строка 26 · function

```
FStructuredArchive::~FStructuredArchive()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Close()
```

<a id="sym-1202941"></a>

## FStructuredArchive::Open

Source/Runtime/Core/Private/Serialization/StructuredArchive.cpp, строка 31 · function

```
FStructuredArchiveSlot FStructuredArchive::Open()
```

AST · строки 31–43

```
33 Вызывает check(CurrentScope.Num() == 0)
34 Вызывает check(!RootElementId.IsValid())
35 Вызывает check(!CurrentSlotElementId.IsValid())
37 Записывает в RootElementId значение ElementIdGenerator.Generate()
38 Вызывает CurrentScope.Emplace(RootElementId, UE::StructuredArchive::Private::EElementType::Root)
40 Записывает в CurrentSlotElementId значение ElementIdGenerator.Generate()
42 Возвращает FStructuredArchiveSlot(FStructuredArchiveSlot::EPrivateToken{}, *this, 0, CurrentSlotElementId)
```

<a id="sym-1202942"></a>

## FStructuredArchive::Close

Source/Runtime/Core/Private/Serialization/StructuredArchive.cpp, строка 45 · function

```
void FStructuredArchive::Close()
```

AST · строки 45–48

```
47 Вызывает SetScope(UE::StructuredArchive::Private::FSlotPosition(0, RootElementId))
```

<a id="sym-1202943"></a>

## FStructuredArchive::EnterSlot

Source/Runtime/Core/Private/Serialization/StructuredArchive.cpp, строка 50 · function

```
void FStructuredArchive::EnterSlot(UE::StructuredArchive::Private::FSlotPosition Slot,bool bEnteringAttributedValue)
```

AST · строки 50–85

```
52 Объявляет — int32 ParentDepth = Slot.Depth;
53 Объявляет — UE::StructuredArchive::Private::FElementId ElementId = Slot.ElementId;
56 Если (ParentDepth + 1 < CurrentScope.Num() && CurrentScope[ParentDepth + 1].Id == ElementId && CurrentScope[ParentDepth + 1].Type == UE::StructuredArchive::Private::EElementType::AttributedValue)
58   Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
59     Вызывает checkf(!CurrentSlotElementId.IsValid() && !CurrentContainer.Top()->bAttributedValueWritten, TEXT("Attempt to serialize data into an invalid slot"))
60     Записывает в CurrentContainer.Top()->bAttributedValueWritten значение true
61     Ветка препроцессора — #else
62       Вызывает checkf(!CurrentSlotElementId.IsValid(), TEXT("Attempt to serialize data into an invalid slot"))
65   Вызывает SetScope(UE::StructuredArchive::Private::FSlotPosition(ParentDepth + 1, ElementId))
66   Вызывает Formatter.EnterAttributedValueValue()
68 Иначе
68   Если (!bEnteringAttributedValue && Formatter.TryEnterAttributedValueValue())
70     Объявляет — int32 NewDepth = EnterSlotAsType(UE::StructuredArchive::Private::FSlotPosition(ParentDepth, ElementId), UE::StructuredArchive::Private::EElementType::AttributedValue);
71     Вызывает check(NewDepth == ParentDepth + 1)
72     Объявляет — UE::StructuredArchive::Private::FElementId AttributedValueId = CurrentScope[NewDepth].Id;
73     Вызывает SetScope(UE::StructuredArchive::Private::FSlotPosition(NewDepth, AttributedValueId))
74     Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
75       Вызывает CurrentContainer.Emplace(0)
78   Иначе
80     Вызывает checkf(ElementId == CurrentSlotElementId, TEXT("Attempt to serialize data into an invalid slot"))
81     Вызывает CurrentSlotElementId.Reset()
84 Записывает в CurrentEnteringAttributeState значение UE::StructuredArchive::Private::EEnteringAttributeState::NotEnteringAttribute
```

<a id="sym-1202944"></a>

## FStructuredArchive::EnterSlotAsType

Source/Runtime/Core/Private/Serialization/StructuredArchive.cpp, строка 87 · function

```
int32 FStructuredArchive::EnterSlotAsType(UE::StructuredArchive::Private::FSlotPosition Slot,UE::StructuredArchive::Private::EElementType ElementType)
```

AST · строки 87–106

```
89 Вызывает EnterSlot(Slot, ElementType == UE::StructuredArchive::Private::EElementType::AttributedValue)
91 Объявляет — int32 NewSlotDepth = Slot.Depth + 1;
97 Если (NewSlotDepth < CurrentScope.Num() && CurrentScope[NewSlotDepth].Type == UE::StructuredArchive::Private::EElementType::AttributedValue && CurrentEnteringAttributeState == UE::StructuredArchive::Private::EEnteringAttributeState::NotEnteringAttribute)
101   Операция — ++NewSlotDepth
104 Вызывает CurrentScope.Emplace(Slot.ElementId, ElementType)
105 Возвращает NewSlotDepth
```

<a id="sym-1202945"></a>

## FStructuredArchive::LeaveSlot

Source/Runtime/Core/Private/Serialization/StructuredArchive.cpp, строка 108 · function

```
void FStructuredArchive::LeaveSlot()
```

AST · строки 108–137

```
110 Если (bRequiresStructuralMetadata)
112   Выбор ветви — switch (CurrentScope.Top().Type)
114     Ветка UE::StructuredArchive::Private::EElementType::Record
115       Вызывает Formatter.LeaveField()
116       Выходит из ближайшего цикла или switch — break;
117     Ветка UE::StructuredArchive::Private::EElementType::Array
118       Вызывает Formatter.LeaveArrayElement()
119     Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
120       Операция — CurrentContainer.Top()->Index++
122     Выходит из ближайшего цикла или switch — break;
123     Ветка UE::StructuredArchive::Private::EElementType::Stream
124       Вызывает Formatter.LeaveStreamElement()
125       Выходит из ближайшего цикла или switch — break;
126     Ветка UE::StructuredArchive::Private::EElementType::Map
127       Вызывает Formatter.LeaveMapElement()
128     Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
129       Операция — CurrentContainer.Top()->Index++
131     Выходит из ближайшего цикла или switch — break;
132     Ветка UE::StructuredArchive::Private::EElementType::AttributedValue
133       Вызывает Formatter.LeaveAttribute()
134       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1202946"></a>

## FStructuredArchive::SetScope

Source/Runtime/Core/Private/Serialization/StructuredArchive.cpp, строка 139 · function

```
void FStructuredArchive::SetScope(UE::StructuredArchive::Private::FSlotPosition Slot)
```

AST · строки 139–201

```
142 Вызывает checkf(Slot.Depth < CurrentScope.Num() && CurrentScope[Slot.Depth].Id == Slot.ElementId, TEXT("Invalid scope for writing to archive"))
143 Вызывает checkf(!CurrentSlotElementId.IsValid() || GetUnderlyingArchive().IsLoading(), TEXT("Cannot change scope until having written a value to the current slot"))
146 Если (bRequiresStructuralMetadata)
148   Цикл — for (int32 CurrentDepth = CurrentScope.Num() - 1; CurrentDepth > Slot.Depth; CurrentDepth--)
151     Объявляет — const FElement& Element = CurrentScope[CurrentDepth];
152     Выбор ветви — switch (Element.Type)
154       Ветка UE::StructuredArchive::Private::EElementType::Record
155         Вызывает Formatter.LeaveRecord()
156       Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
157         Вызывает CurrentContainer.Pop(EAllowShrinking::No)
159       Выходит из ближайшего цикла или switch — break;
160       Ветка UE::StructuredArchive::Private::EElementType::Array
161       Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
162         Вызывает checkf(GetUnderlyingArchive().IsLoading() || CurrentContainer.Top()->Index <= CurrentContainer.Top()->Count || CurrentContainer.Top()->Count == INDEX_NONE, TEXT("Incorrect number of elements serialized in array"))
164       Вызывает Formatter.LeaveArray()
165       Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
166         Вызывает CurrentContainer.Pop(EAllowShrinking::No)
168       Выходит из ближайшего цикла или switch — break;
169       Ветка UE::StructuredArchive::Private::EElementType::Stream
170         Вызывает Formatter.LeaveStream()
171         Выходит из ближайшего цикла или switch — break;
172       Ветка UE::StructuredArchive::Private::EElementType::Map
173       Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
174         Вызывает checkf(CurrentContainer.Top()->Index == CurrentContainer.Top()->Count, TEXT("Incorrect number of elements serialized in map"))
176       Вызывает Formatter.LeaveMap()
177       Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
178         Вызывает CurrentContainer.Pop(EAllowShrinking::No)
180       Выходит из ближайшего цикла или switch — break;
181       Ветка UE::StructuredArchive::Private::EElementType::AttributedValue
182         Вызывает Formatter.LeaveAttributedValue()
183       Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
184         Вызывает CurrentContainer.Pop(EAllowShrinking::No)
186       Выходит из ближайшего цикла или switch — break;
190     Вызывает CurrentScope.RemoveAt(CurrentDepth, EAllowShrinking::No)
193     Вызывает LeaveSlot()
196 Иначе
199   Вызывает CurrentScope.RemoveAt(Slot.Depth + 1, CurrentScope.Num() - (Slot.Depth + 1))
```

<a id="sym-1202947"></a>

## FStructuredArchiveChildReader::FStructuredArchiveChildReader

Source/Runtime/Core/Private/Serialization/StructuredArchiveChildReader.cpp, строка 7 · function

```
FStructuredArchiveChildReader::FStructuredArchiveChildReader(FStructuredArchiveSlot InSlot)
```

AST · строки 7–20

```
8 Инициализирует — : OwnedFormatter(nullptr) , StructuredArchive(nullptr)
11 Объявляет — FStructuredArchiveFormatter* Formatter = &InSlot.StructuredArchive.Formatter;
12 Если (InSlot.GetUnderlyingArchive().IsTextFormat())
14   Записывает в Formatter значение OwnedFormatter = InSlot.StructuredArchive.Formatter.CreateSubtreeReader()
17 Записывает в StructuredArchive значение new FStructuredArchive(*Formatter)
18 Вызывает Root.Emplace(StructuredArchive->Open())
19 Вызывает InSlot.EnterRecord()
```

<a id="sym-1202948"></a>

## FStructuredArchiveChildReader::~FStructuredArchiveChildReader

Source/Runtime/Core/Private/Serialization/StructuredArchiveChildReader.cpp, строка 22 · function

```
FStructuredArchiveChildReader::~FStructuredArchiveChildReader()
```

AST · строки 22–36

```
24 Вызывает Root.Reset()
25 Вызывает StructuredArchive->Close()
26 Операция — delete StructuredArchive
27 Записывает в StructuredArchive значение nullptr
31 Если (OwnedFormatter)
33   Операция — delete OwnedFormatter
34   Записывает в OwnedFormatter значение nullptr
```

<a id="sym-1202949"></a>

## FStructuredArchive::FContainer::FContainer

Source/Runtime/Core/Private/Serialization/StructuredArchiveContainer.h, строка 28 · function

```
FStructuredArchive::FContainer::FContainer(int InCount)
```

AST · строки 28–31

```
29 Инициализирует — : Count(InCount)
30 Пустое тело функции.
```

<a id="sym-1202950"></a>

## FStructuredArchiveFormatter::~FStructuredArchiveFormatter

Source/Runtime/Core/Private/Serialization/StructuredArchiveFormatter.cpp, строка 7 · function

```
FStructuredArchiveFormatter::~FStructuredArchiveFormatter()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-1202951"></a>

## FStructuredArchiveFromArchive::FImpl::FImpl

Source/Runtime/Core/Private/Serialization/StructuredArchiveFromArchive.cpp, строка 12 · function

```
FStructuredArchiveFromArchive::FImpl::FImpl(FArchive & Ar)
```

AST · строки 12–17

```
13 Инициализирует — : Formatter(Ar) , StructuredArchive(Formatter) , Slot(StructuredArchive.Open())
16 Пустое тело функции.
```

<a id="sym-1202952"></a>

## FStructuredArchiveFromArchive::FStructuredArchiveFromArchive

Source/Runtime/Core/Private/Serialization/StructuredArchiveFromArchive.cpp, строка 24 · function

```
FStructuredArchiveFromArchive::FStructuredArchiveFromArchive(FArchive & Ar)
```

AST · строки 24–30

```
26 Операция — static_assert(FStructuredArchiveFromArchive::ImplSize >= sizeof(FStructuredArchiveFromArchive::FImpl), "FStructuredArchiveFromArchive::ImplSize must fit in the size of FStructuredArchiveFromArchive::Impl");
27 Операция — static_assert(FStructuredArchiveFromArchive::ImplAlignment >= alignof(FStructuredArchiveFromArchive::FImpl), "FStructuredArchiveFromArchive::ImplAlignment must be compatible with the alignment of FStructuredArchiveFromArchive::Impl");
29 Операция — new (ImplStorage) FImpl(Ar)
```

<a id="sym-1202953"></a>

## FStructuredArchiveFromArchive::~FStructuredArchiveFromArchive

Source/Runtime/Core/Private/Serialization/StructuredArchiveFromArchive.cpp, строка 32 · function

```
FStructuredArchiveFromArchive::~FStructuredArchiveFromArchive()
```

AST · строки 32–35

```
34 Вызывает DestructItem((FImpl*)ImplStorage)
```

<a id="sym-1202954"></a>

## FStructuredArchiveFromArchive::GetSlot

Source/Runtime/Core/Private/Serialization/StructuredArchiveFromArchive.cpp, строка 37 · function

```
FStructuredArchive::FSlot FStructuredArchiveFromArchive::GetSlot()
```

AST · строки 37–40

```
39 Возвращает ((FImpl*)ImplStorage)->Slot
```

<a id="sym-1202955"></a>

## UE::StructuredArchive::Private::FSlotBase::GetUnderlyingArchive

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 7 · function

```
FArchive & UE::StructuredArchive::Private::FSlotBase::GetUnderlyingArchive() const
```

Возвращает результат GetUnderlyingArchiveImpl с аргументами StructuredArchive. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7–10

```
9 Возвращает GetUnderlyingArchiveImpl(StructuredArchive)
```

<a id="sym-1202956"></a>

## UE::StructuredArchive::Private::FSlotBase::GetArchiveState

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 12 · function

```
const FArchiveState & UE::StructuredArchive::Private::FSlotBase::GetArchiveState() const
```

Возвращает результат GetUnderlyingArchiveStateImpl с аргументами StructuredArchive. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12–15

```
14 Возвращает GetUnderlyingArchiveStateImpl(StructuredArchive)
```

<a id="sym-1202957"></a>

## FStructuredArchiveSlot::IsFilled

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 17 · function

```
bool FStructuredArchiveSlot::IsFilled() const
```

AST · строки 17–24

```
19 Ветка препроцессора — #if WITH_TEXT_ARCHIVE_SUPPORT
20   Возвращает UE::StructuredArchive::Private::GetCurrentSlotElementIdImpl(StructuredArchive) != ElementId
21   Ветка препроцессора — #else
22     Возвращает true
```

<a id="sym-1202958"></a>

## FStructuredArchiveSlot::EnterRecord

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 30 · function

```
FStructuredArchiveRecord FStructuredArchiveSlot::EnterRecord()
```

AST · строки 30–41

```
32 Объявляет — int32 NewDepth = StructuredArchive.EnterSlotAsType(*this, UE::StructuredArchive::Private::EElementType::Record);
34 Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
35   Вызывает StructuredArchive.CurrentContainer.Emplace(0)
38 Вызывает StructuredArchive.Formatter.EnterRecord()
40 Возвращает FStructuredArchiveRecord(FStructuredArchiveRecord::EPrivateToken{}, StructuredArchive, NewDepth, ElementId)
```

<a id="sym-1202959"></a>

## FStructuredArchiveSlot::EnterArray

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 43 · function

```
FStructuredArchiveArray FStructuredArchiveSlot::EnterArray(int32 & Num)
```

AST · строки 43–54

```
45 Объявляет — int32 NewDepth = StructuredArchive.EnterSlotAsType(*this, UE::StructuredArchive::Private::EElementType::Array);
47 Вызывает StructuredArchive.Formatter.EnterArray(Num)
49 Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
50   Вызывает StructuredArchive.CurrentContainer.Emplace(Num)
53 Возвращает FStructuredArchiveArray(FStructuredArchiveArray::EPrivateToken{}, StructuredArchive, NewDepth, ElementId)
```

<a id="sym-1202960"></a>

## FStructuredArchiveSlot::EnterStream

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 56 · function

```
FStructuredArchiveStream FStructuredArchiveSlot::EnterStream()
```

AST · строки 56–63

```
58 Объявляет — int32 NewDepth = StructuredArchive.EnterSlotAsType(*this, UE::StructuredArchive::Private::EElementType::Stream);
60 Вызывает StructuredArchive.Formatter.EnterStream()
62 Возвращает FStructuredArchiveStream(FStructuredArchiveStream::EPrivateToken{}, StructuredArchive, NewDepth, ElementId)
```

<a id="sym-1202961"></a>

## FStructuredArchiveSlot::EnterMap

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 65 · function

```
FStructuredArchiveMap FStructuredArchiveSlot::EnterMap(int32 & Num)
```

AST · строки 65–76

```
67 Объявляет — int32 NewDepth = StructuredArchive.EnterSlotAsType(*this, UE::StructuredArchive::Private::EElementType::Map);
69 Вызывает StructuredArchive.Formatter.EnterMap(Num)
71 Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
72   Вызывает StructuredArchive.CurrentContainer.Emplace(Num)
75 Возвращает FStructuredArchiveMap(FStructuredArchiveMap::EPrivateToken{}, StructuredArchive, NewDepth, ElementId)
```

<a id="sym-1202962"></a>

## FStructuredArchiveSlot::EnterAttribute

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 78 · function

```
FStructuredArchiveSlot FStructuredArchiveSlot::EnterAttribute(FArchiveFieldName AttributeName)
```

AST · строки 78–117

```
80 Вызывает check(StructuredArchive.CurrentScope.Num() > 0)
82 Объявляет — int32 NewDepth = Depth + 1;
83 Если (NewDepth >= StructuredArchive.CurrentScope.Num() || StructuredArchive.CurrentScope[NewDepth].Id != ElementId || StructuredArchive.CurrentScope[NewDepth].Type != UE::StructuredArchive::Private::EElementType::AttributedValue)
85   Объявляет — int32 NewDepthCheck = StructuredArchive.EnterSlotAsType(*this, UE::StructuredArchive::Private::EElementType::AttributedValue);
86   Вызывает checkSlow(NewDepth == NewDepthCheck)
88   Вызывает StructuredArchive.Formatter.EnterAttributedValue()
90   Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
91     Вызывает StructuredArchive.CurrentContainer.Emplace(0)
95 Записывает в StructuredArchive.CurrentEnteringAttributeState значение UE::StructuredArchive::Private::EEnteringAttributeState::NotEnteringAttribute
97 Объявляет — UE::StructuredArchive::Private::FElementId AttributedValueId = StructuredArchive.CurrentScope[NewDepth].Id;
99 Вызывает StructuredArchive.SetScope(UE::StructuredArchive::Private::FSlotPosition(NewDepth, AttributedValueId))
101 Записывает в StructuredArchive.CurrentSlotElementId значение StructuredArchive.ElementIdGenerator.Generate()
103 Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
104   Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_UNIQUE_FIELD_NAME_CHECKS
105     Если (!StructuredArchive.GetUnderlyingArchive().IsLoading())
107       Объявляет — FContainer& Container = *StructuredArchive.CurrentContainer.Top();
108       Вызывает checkf(!Container.KeyNames.Contains(Name.Name), TEXT("Multiple attributes called '%s' serialized into attributed value"), AttributeName.Name)
109       Вызывает Container.KeyNames.Add(Name.Name)
114 Вызывает StructuredArchive.Formatter.EnterAttribute(AttributeName)
116 Возвращает FStructuredArchiveSlot(FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive, NewDepth, StructuredArchive.CurrentSlotElementId)
```

<a id="sym-1202963"></a>

## FStructuredArchiveSlot::TryEnterAttribute

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 119 · function

```
TOptional<FStructuredArchiveSlot> FStructuredArchiveSlot::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenWriting)
```

AST · строки 119–163

```
121 Вызывает check(StructuredArchive.CurrentScope.Num() > 0)
123 Объявляет — int32 NewDepth = Depth + 1;
124 Если (NewDepth >= StructuredArchive.CurrentScope.Num() || StructuredArchive.CurrentScope[NewDepth].Id != ElementId || StructuredArchive.CurrentScope[NewDepth].Type != UE::StructuredArchive::Private::EElementType::AttributedValue)
126   Объявляет — int32 NewDepthCheck = StructuredArchive.EnterSlotAsType(*this, UE::StructuredArchive::Private::EElementType::AttributedValue);
127   Вызывает checkSlow(NewDepth == NewDepthCheck)
129   Вызывает StructuredArchive.Formatter.EnterAttributedValue()
131   Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
132     Вызывает StructuredArchive.CurrentContainer.Emplace(0)
136 Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
137   Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_UNIQUE_FIELD_NAME_CHECKS
138     Если (!StructuredArchive.GetUnderlyingArchive().IsLoading())
140       Объявляет — FContainer& Container = *StructuredArchive.CurrentContainer.Top();
141       Вызывает checkf(!Container.KeyNames.Contains(Name.Name), TEXT("Multiple attributes called '%s' serialized into attributed value"), AttributeName.Name)
142       Вызывает Container.KeyNames.Add(Name.Name)
147 Объявляет — UE::StructuredArchive::Private::FElementId AttributedValueId = StructuredArchive.CurrentScope[NewDepth].Id;
149 Вызывает StructuredArchive.SetScope(UE::StructuredArchive::Private::FSlotPosition(NewDepth, AttributedValueId))
151 Если (StructuredArchive.Formatter.TryEnterAttribute(AttributeName, bEnterWhenWriting))
153   Записывает в StructuredArchive.CurrentEnteringAttributeState значение UE::StructuredArchive::Private::EEnteringAttributeState::NotEnteringAttribute
155   Записывает в StructuredArchive.CurrentSlotElementId значение StructuredArchive.ElementIdGenerator.Generate()
157   Возвращает FStructuredArchiveSlot(FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive, NewDepth, StructuredArchive.CurrentSlotElementId)
159 Иначе
161   Возвращает {}
```

<a id="sym-1202964"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 165 · function

```
void FStructuredArchiveSlot::operator <<(uint8 & Value)
```

AST · строки 165–170

```
167 Вызывает StructuredArchive.EnterSlot(*this)
168 Вызывает StructuredArchive.Formatter.Serialize(Value)
169 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202965"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 172 · function

```
void FStructuredArchiveSlot::operator <<(uint16 & Value)
```

AST · строки 172–177

```
174 Вызывает StructuredArchive.EnterSlot(*this)
175 Вызывает StructuredArchive.Formatter.Serialize(Value)
176 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202966"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 179 · function

```
void FStructuredArchiveSlot::operator <<(uint32 & Value)
```

AST · строки 179–184

```
181 Вызывает StructuredArchive.EnterSlot(*this)
182 Вызывает StructuredArchive.Formatter.Serialize(Value)
183 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202967"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 186 · function

```
void FStructuredArchiveSlot::operator <<(uint64 & Value)
```

AST · строки 186–191

```
188 Вызывает StructuredArchive.EnterSlot(*this)
189 Вызывает StructuredArchive.Formatter.Serialize(Value)
190 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202968"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 193 · function

```
void FStructuredArchiveSlot::operator <<(int8 & Value)
```

AST · строки 193–198

```
195 Вызывает StructuredArchive.EnterSlot(*this)
196 Вызывает StructuredArchive.Formatter.Serialize(Value)
197 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202969"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 200 · function

```
void FStructuredArchiveSlot::operator <<(int16 & Value)
```

AST · строки 200–205

```
202 Вызывает StructuredArchive.EnterSlot(*this)
203 Вызывает StructuredArchive.Formatter.Serialize(Value)
204 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202970"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 207 · function

```
void FStructuredArchiveSlot::operator <<(int32 & Value)
```

AST · строки 207–212

```
209 Вызывает StructuredArchive.EnterSlot(*this)
210 Вызывает StructuredArchive.Formatter.Serialize(Value)
211 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202971"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 214 · function

```
void FStructuredArchiveSlot::operator <<(int64 & Value)
```

AST · строки 214–219

```
216 Вызывает StructuredArchive.EnterSlot(*this)
217 Вызывает StructuredArchive.Formatter.Serialize(Value)
218 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202972"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 221 · function

```
void FStructuredArchiveSlot::operator <<(float & Value)
```

AST · строки 221–226

```
223 Вызывает StructuredArchive.EnterSlot(*this)
224 Вызывает StructuredArchive.Formatter.Serialize(Value)
225 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202973"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 228 · function

```
void FStructuredArchiveSlot::operator <<(double & Value)
```

AST · строки 228–233

```
230 Вызывает StructuredArchive.EnterSlot(*this)
231 Вызывает StructuredArchive.Formatter.Serialize(Value)
232 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202974"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 235 · function

```
void FStructuredArchiveSlot::operator <<(bool & Value)
```

AST · строки 235–240

```
237 Вызывает StructuredArchive.EnterSlot(*this)
238 Вызывает StructuredArchive.Formatter.Serialize(Value)
239 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202975"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 242 · function

```
void FStructuredArchiveSlot::operator <<(UTF32CHAR & Value)
```

AST · строки 242–247

```
244 Вызывает StructuredArchive.EnterSlot(*this)
245 Вызывает StructuredArchive.Formatter.Serialize(Value)
246 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202976"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 249 · function

```
void FStructuredArchiveSlot::operator <<(FString & Value)
```

AST · строки 249–254

```
251 Вызывает StructuredArchive.EnterSlot(*this)
252 Вызывает StructuredArchive.Formatter.Serialize(Value)
253 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202977"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 256 · function

```
void FStructuredArchiveSlot::operator <<(FName & Value)
```

AST · строки 256–261

```
258 Вызывает StructuredArchive.EnterSlot(*this)
259 Вызывает StructuredArchive.Formatter.Serialize(Value)
260 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202978"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 263 · function

```
void FStructuredArchiveSlot::operator <<(UObject * & Value)
```

AST · строки 263–268

```
265 Вызывает StructuredArchive.EnterSlot(*this)
266 Вызывает StructuredArchive.Formatter.Serialize(Value)
267 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202979"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 271 · function

```
void FStructuredArchiveSlot::operator <<(Verse::VCell * & Value)
```

AST · строки 271–276

```
273 Вызывает StructuredArchive.EnterSlot(*this)
274 Вызывает StructuredArchive.Formatter.Serialize(Value)
275 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202980"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 279 · function

```
void FStructuredArchiveSlot::operator <<(FText & Value)
```

AST · строки 279–284

```
281 Вызывает StructuredArchive.EnterSlot(*this)
282 Вызывает StructuredArchive.Formatter.Serialize(Value)
283 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202981"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 286 · function

```
void FStructuredArchiveSlot::operator <<(FWeakObjectPtr & Value)
```

AST · строки 286–291

```
288 Вызывает StructuredArchive.EnterSlot(*this)
289 Вызывает StructuredArchive.Formatter.Serialize(Value)
290 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202982"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 293 · function

```
void FStructuredArchiveSlot::operator <<(FLazyObjectPtr & Value)
```

AST · строки 293–298

```
295 Вызывает StructuredArchive.EnterSlot(*this)
296 Вызывает StructuredArchive.Formatter.Serialize(Value)
297 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202983"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 300 · function

```
void FStructuredArchiveSlot::operator <<(FObjectPtr & Value)
```

AST · строки 300–305

```
302 Вызывает StructuredArchive.EnterSlot(*this)
303 Вызывает StructuredArchive.Formatter.Serialize(Value)
304 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202984"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 307 · function

```
void FStructuredArchiveSlot::operator <<(FSoftObjectPtr & Value)
```

AST · строки 307–312

```
309 Вызывает StructuredArchive.EnterSlot(*this)
310 Вызывает StructuredArchive.Formatter.Serialize(Value)
311 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202985"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 314 · function

```
void FStructuredArchiveSlot::operator <<(FSoftObjectPath & Value)
```

AST · строки 314–319

```
316 Вызывает StructuredArchive.EnterSlot(*this)
317 Вызывает StructuredArchive.Formatter.Serialize(Value)
318 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202986"></a>

## FStructuredArchiveSlot::Serialize

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 321 · function

```
void FStructuredArchiveSlot::Serialize(TArray<uint8> & Data)
```

AST · строки 321–326

```
323 Вызывает StructuredArchive.EnterSlot(*this)
324 Вызывает StructuredArchive.Formatter.Serialize(Data)
325 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202987"></a>

## FStructuredArchiveSlot::Serialize

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 328 · function

```
void FStructuredArchiveSlot::Serialize(void * Data,uint64 DataSize)
```

AST · строки 328–333

```
330 Вызывает StructuredArchive.EnterSlot(*this)
331 Вызывает StructuredArchive.Formatter.Serialize(Data, DataSize)
332 Вызывает StructuredArchive.LeaveSlot()
```

<a id="sym-1202988"></a>

## FStructuredArchiveRecord::EnterField

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 337 · function

```
FStructuredArchiveSlot FStructuredArchiveRecord::EnterField(FArchiveFieldName Name)
```

AST · строки 337–357

```
339 Вызывает StructuredArchive.SetScope(*this)
341 Записывает в StructuredArchive.CurrentSlotElementId значение StructuredArchive.ElementIdGenerator.Generate()
343 Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
344   Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_UNIQUE_FIELD_NAME_CHECKS
345     Если (!StructuredArchive.GetUnderlyingArchive().IsLoading())
347       Объявляет — FContainer& Container = *Ar.CurrentContainer.Top();
348       Вызывает checkf(!Container.KeyNames.Contains(Name.Name), TEXT("Multiple keys called '%s' serialized into record"), Name.Name)
349       Вызывает Container.KeyNames.Add(Name.Name)
354 Вызывает StructuredArchive.Formatter.EnterField(Name)
356 Возвращает FStructuredArchiveSlot(FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive, Depth, StructuredArchive.CurrentSlotElementId)
```

<a id="sym-1202989"></a>

## FStructuredArchiveRecord::EnterRecord

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 359 · function

```
FStructuredArchiveRecord FStructuredArchiveRecord::EnterRecord(FArchiveFieldName Name)
```

AST · строки 359–362

```
361 Возвращает EnterField(Name).EnterRecord()
```

<a id="sym-1202990"></a>

## FStructuredArchiveRecord::EnterArray

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 364 · function

```
FStructuredArchiveArray FStructuredArchiveRecord::EnterArray(FArchiveFieldName Name,int32 & Num)
```

AST · строки 364–367

```
366 Возвращает EnterField(Name).EnterArray(Num)
```

<a id="sym-1202991"></a>

## FStructuredArchiveRecord::EnterStream

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 369 · function

```
FStructuredArchiveStream FStructuredArchiveRecord::EnterStream(FArchiveFieldName Name)
```

AST · строки 369–372

```
371 Возвращает EnterField(Name).EnterStream()
```

<a id="sym-1202992"></a>

## FStructuredArchiveRecord::EnterMap

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 374 · function

```
FStructuredArchiveMap FStructuredArchiveRecord::EnterMap(FArchiveFieldName Name,int32 & Num)
```

AST · строки 374–377

```
376 Возвращает EnterField(Name).EnterMap(Num)
```

<a id="sym-1202993"></a>

## FStructuredArchiveRecord::TryEnterField

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 379 · function

```
TOptional<FStructuredArchiveSlot> FStructuredArchiveRecord::TryEnterField(FArchiveFieldName Name,bool bEnterWhenWriting)
```

AST · строки 379–403

```
381 Вызывает StructuredArchive.SetScope(*this)
383 Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
384   Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_UNIQUE_FIELD_NAME_CHECKS
385     Если (!GetUnderlyingArchive().IsLoading())
387       Объявляет — FContainer& Container = *Ar.CurrentContainer.Top();
388       Вызывает checkf(!Container.KeyNames.Contains(Name.Name), TEXT("Multiple keys called '%s' serialized into record"), Name.Name)
389       Вызывает Container.KeyNames.Add(Name.Name)
394 Если (StructuredArchive.Formatter.TryEnterField(Name, bEnterWhenWriting))
396   Записывает в StructuredArchive.CurrentSlotElementId значение StructuredArchive.ElementIdGenerator.Generate()
397   Возвращает FStructuredArchiveSlot(FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive, Depth, StructuredArchive.CurrentSlotElementId)
399 Иначе
401   Возвращает {}
```

<a id="sym-1202994"></a>

## FStructuredArchiveArray::EnterElement

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 407 · function

```
FStructuredArchiveSlot FStructuredArchiveArray::EnterElement()
```

AST · строки 407–420

```
409 Вызывает StructuredArchive.SetScope(*this)
411 Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
412   Вызывает checkf(StructuredArchive.CurrentContainer.Top()->Index < StructuredArchive.CurrentContainer.Top()->Count, TEXT("Serialized too many array elements"))
415 Записывает в StructuredArchive.CurrentSlotElementId значение StructuredArchive.ElementIdGenerator.Generate()
417 Вызывает StructuredArchive.Formatter.EnterArrayElement()
419 Возвращает FStructuredArchiveSlot(FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive, Depth, StructuredArchive.CurrentSlotElementId)
```

<a id="sym-1202995"></a>

## FStructuredArchiveStream::EnterElement

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 424 · function

```
FStructuredArchiveSlot FStructuredArchiveStream::EnterElement()
```

AST · строки 424–433

```
426 Вызывает StructuredArchive.SetScope(*this)
428 Записывает в StructuredArchive.CurrentSlotElementId значение StructuredArchive.ElementIdGenerator.Generate()
430 Вызывает StructuredArchive.Formatter.EnterStreamElement()
432 Возвращает FStructuredArchiveSlot(FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive, Depth, StructuredArchive.CurrentSlotElementId)
```

<a id="sym-1202996"></a>

## FStructuredArchiveMap::EnterElement

Source/Runtime/Core/Private/Serialization/StructuredArchiveSlots.cpp, строка 437 · function

```
FStructuredArchiveSlot FStructuredArchiveMap::EnterElement(FString & Name)
```

AST · строки 437–472

```
439 Вызывает StructuredArchive.SetScope(*this)
441 Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
442   Вызывает checkf(StructuredArchive.CurrentContainer.Top()->Index < StructuredArchive.CurrentContainer.Top()->Count, TEXT("Serialized too many map elements"))
445 Записывает в StructuredArchive.CurrentSlotElementId значение StructuredArchive.ElementIdGenerator.Generate()
447 Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
448   Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_UNIQUE_FIELD_NAME_CHECKS
449     Если (StructuredArchive.GetUnderlyingArchive().IsSaving())
451       Объявляет — FContainer& Container = *StructuredArchive.CurrentContainer.Top();
452       Вызывает checkf(!Container.KeyNames.Contains(Name), TEXT("Multiple keys called '%s' serialized into record"), *Name)
453       Вызывает Container.KeyNames.Add(Name)
458 Вызывает StructuredArchive.Formatter.EnterMapElement(Name)
460 Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_CONTAINER_CHECKS
461   Ветка препроцессора — #if DO_STRUCTURED_ARCHIVE_UNIQUE_FIELD_NAME_CHECKS
462     Если (StructuredArchive.GetUnderlyingArchive().IsLoading())
464       Объявляет — FContainer& Container = *StructuredArchive.CurrentContainer.Top();
465       Вызывает checkf(!Container.KeyNames.Contains(Name), TEXT("Multiple keys called '%s' serialized into record"), *Name)
466       Вызывает Container.KeyNames.Add(Name)
471 Возвращает FStructuredArchiveSlot(FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive, Depth, StructuredArchive.CurrentSlotElementId)
```

<a id="sym-1202997"></a>

## ReadVarIntFromArchive

Source/Runtime/Core/Private/Serialization/VarInt.cpp, строка 8 · function

```
int64 ReadVarIntFromArchive(FArchive & Ar)
```

AST · строки 8–12

```
10 Объявляет — const uint64 Value = ReadVarUIntFromArchive(Ar);
11 Возвращает -int64(Value & 1) ^ int64(Value >> 1)
```

<a id="sym-1202998"></a>

## WriteVarIntToArchive

Source/Runtime/Core/Private/Serialization/VarInt.cpp, строка 14 · function

```
void WriteVarIntToArchive(FArchive & Ar,int64 Value)
```

AST · строки 14–17

```
16 Вызывает WriteVarUIntToArchive(Ar, uint64((Value >> 63) ^ (Value << 1)))
```

<a id="sym-1202999"></a>

## SerializeVarInt

Source/Runtime/Core/Private/Serialization/VarInt.cpp, строка 19 · function

```
void SerializeVarInt(FArchive & Ar,int64 & Value)
```

AST · строки 19–29

```
21 Если (Ar.IsLoading())
23   Записывает в Value значение ReadVarIntFromArchive(Ar)
25 Иначе
27   Вызывает WriteVarIntToArchive(Ar, Value)
```

<a id="sym-1203000"></a>

## ReadVarUIntFromArchive

Source/Runtime/Core/Private/Serialization/VarInt.cpp, строка 31 · function

```
uint64 ReadVarUIntFromArchive(FArchive & Ar)
```

AST · строки 31–41

```
33 Объявляет — uint8 Buffer[9];
34 Вызывает Ar.Serialize(Buffer, 1)
35 Объявляет — uint32 Size = MeasureVarUInt(Buffer);
36 Если (Size > 1)
38   Вызывает Ar.Serialize(Buffer + 1, Size - 1)
40 Возвращает ReadVarUInt(Buffer, Size)
```

