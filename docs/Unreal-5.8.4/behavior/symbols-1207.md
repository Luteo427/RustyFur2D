# Записи 1206001–1207000

[По модулям](README.md) · [Предыдущий том](symbols-1206.md) · [Следующий том](symbols-1208.md)

<a id="sym-1206001"></a>

## FAndroidMisc::BeginNamedEvent

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 277 · prototype

```
void FAndroidMisc::BeginNamedEvent(const struct FColor & Color,const ANSICHAR * Text)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187815)

<a id="sym-1206002"></a>

## FAndroidMisc::EndNamedEvent

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 278 · prototype

```
void FAndroidMisc::EndNamedEvent()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187816)

<a id="sym-1206003"></a>

## FAndroidMisc::GetCoreFrequency

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 312 · prototype

```
uint32 FAndroidMisc::GetCoreFrequency(int32 CoreIndex,ECoreFrequencyProperty CoreFrequencyProperty)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187849)

<a id="sym-1206004"></a>

## FAndroidMisc::GetCPUTemperature

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 316 · prototype

```
float FAndroidMisc::GetCPUTemperature()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187850)

Комментарий исходника

```
Returns CPU temperature read from one of the configurable CPU sensors via android.CPUThermalSensorFilePath CVar or AndroidEngine.ini, [ThermalSensors] section.
Doesn't guarantee to work on all devices. Some devices require root access rights to read sensors information, in that case 0.0 will be returned
```

<a id="sym-1206005"></a>

## FAndroidMisc::UpdateDeviceOrientation

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 318 · prototype

```
void FAndroidMisc::UpdateDeviceOrientation()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187699)

<a id="sym-1206006"></a>

## FAndroidMisc::SaveDeviceOrientation

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 320 · function

```
void FAndroidMisc::SaveDeviceOrientation(EDeviceScreenOrientation NewDeviceOrentation)
```

Выполняет присваивание DeviceOrientation из NewDeviceOrentation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 320–320

```
320 Записывает в DeviceOrientation значение NewDeviceOrentation
```

<a id="sym-1206007"></a>

## FAndroidMisc::UnlockAndroidWindow

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 323 · prototype

```
void FAndroidMisc::UnlockAndroidWindow()
```

Комментарий исходника

```
Window access is locked by the game thread before preinit and unlocked here after RHIInit
```

<a id="sym-1206008"></a>

## FAndroidMisc::GetSupportedNativeDisplayRefreshRates

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 325 · prototype

```
TArray<int32> FAndroidMisc::GetSupportedNativeDisplayRefreshRates()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187853)

<a id="sym-1206009"></a>

## FAndroidMisc::SetNativeDisplayRefreshRate

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 327 · prototype

```
bool FAndroidMisc::SetNativeDisplayRefreshRate(int32 RefreshRate)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187854)

<a id="sym-1206010"></a>

## FAndroidMisc::GetNativeDisplayRefreshRate

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 329 · prototype

```
int32 FAndroidMisc::GetNativeDisplayRefreshRate()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187855)

<a id="sym-1206011"></a>

## FAndroidMisc::Expand16BitIndicesTo32BitOnLoad

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 334 · prototype

```
bool FAndroidMisc::Expand16BitIndicesTo32BitOnLoad()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187851)

Комментарий исходника

```
Returns whether or not a 16 bit index buffer should be promoted to 32 bit on load, needed for some Android devices
```

<a id="sym-1206012"></a>

## FAndroidMisc::GetMobilePropagateAlphaSetting

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 339 · prototype

```
int FAndroidMisc::GetMobilePropagateAlphaSetting()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187852)

Комментарий исходника

```
Will return true if we wish to propagate the alpha to the backbuffer
```

<a id="sym-1206013"></a>

## FAndroidMisc::SupportsBackbufferSampling

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 341 · prototype

```
bool FAndroidMisc::SupportsBackbufferSampling()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187859)

<a id="sym-1206014"></a>

## FAndroidMisc::SetMemoryWarningHandler

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 343 · prototype

```
void FAndroidMisc::SetMemoryWarningHandler(void (* Handler)(const FGenericMemoryWarningContext & Context))
```

Реализация для этой записи пока не установлена.

<a id="sym-1206015"></a>

## FAndroidMisc::HasMemoryWarningHandler

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 344 · prototype

```
bool FAndroidMisc::HasMemoryWarningHandler()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187858)

<a id="sym-1206016"></a>

## FAndroidMisc::NonReentrantRequestExit

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 347 · prototype

```
void FAndroidMisc::NonReentrantRequestExit()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187860)

Комментарий исходника

```
Android specific requesting of exit, *ONLY* use this function in signal handling code. Otherwise normal RequestExit functions
```

<a id="sym-1206017"></a>

## FAndroidMisc::RegisterThreadName

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 350 · prototype

```
void FAndroidMisc::RegisterThreadName(const char * Name,uint32 ThreadId)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187861)

Комментарий исходника

```
Register/Get thread names for Android specific threads
```

<a id="sym-1206018"></a>

## FAndroidMisc::GetThreadName

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 351 · prototype

```
const char * FAndroidMisc::GetThreadName(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187862)

<a id="sym-1206019"></a>

## FAndroidMisc::ShowConsoleWindow

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 353 · prototype

```
void FAndroidMisc::ShowConsoleWindow()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187868)

<a id="sym-1206020"></a>

## FAndroidMisc::AddNetworkListener

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 355 · prototype

```
FDelegateHandle FAndroidMisc::AddNetworkListener(FOnNetworkConnectionChangedDelegate && InNewDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1206021"></a>

## FAndroidMisc::RemoveNetworkListener

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 356 · prototype

```
bool FAndroidMisc::RemoveNetworkListener(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187870)

<a id="sym-1206022"></a>

## FAndroidMisc::GetVirtualKeyboardInputHeight

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 358 · prototype

```
float FAndroidMisc::GetVirtualKeyboardInputHeight()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187871)

<a id="sym-1206023"></a>

## FAndroidMisc::IsConsoleOpen

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 361 · prototype

```
bool FAndroidMisc::IsConsoleOpen()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187872)

<a id="sym-1206024"></a>

## FAndroidMisc::CodeToString

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 365 · prototype

```
const ANSICHAR * FAndroidMisc::CodeToString(int Signal,int si_code)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187728)

<a id="sym-1206025"></a>

## FAndroidMisc::GetAndroidScreenOrientation

Source/Runtime/Core/Public/Android/AndroidPlatformMisc.h, строка 387 · prototype

```
int32 FAndroidMisc::GetAndroidScreenOrientation(EDeviceScreenOrientation ScreenOrientation)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187866)

<a id="sym-1206026"></a>

## FProcHandle::FProcHandle

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 16 · function

```
UE_FORCEINLINE_HINT  FProcHandle::FProcHandle()
```

Границы Ctags · строки 16–18

```
18 Пустое тело функции.
```

<a id="sym-1206027"></a>

## FProcHandle::FProcHandle

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 21 · function

```
UE_FORCEINLINE_HINT FProcHandle::FProcHandle(HandleType Other)
```

Границы Ctags · строки 21–23

```
23 Пустое тело функции.
```

<a id="sym-1206028"></a>

## FAndroidPlatformProcess::GetDllHandle

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 31 · prototype

```
void * FAndroidPlatformProcess::GetDllHandle(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187880)

<a id="sym-1206029"></a>

## FAndroidPlatformProcess::FreeDllHandle

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 32 · prototype

```
void FAndroidPlatformProcess::FreeDllHandle(void * DllHandle)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187881)

<a id="sym-1206030"></a>

## FAndroidPlatformProcess::GetDllExport

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 33 · prototype

```
void * FAndroidPlatformProcess::GetDllExport(void * DllHandle,const TCHAR * ProcName)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187882)

<a id="sym-1206031"></a>

## FAndroidPlatformProcess::ComputerName

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 34 · prototype

```
const TCHAR * FAndroidPlatformProcess::ComputerName()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187883)

<a id="sym-1206032"></a>

## FAndroidPlatformProcess::SetThreadAffinityMask

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 35 · prototype

```
void FAndroidPlatformProcess::SetThreadAffinityMask(uint64 AffinityMask)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187884)

<a id="sym-1206033"></a>

## FAndroidPlatformProcess::GetCurrentProcessId

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 36 · prototype

```
uint32 FAndroidPlatformProcess::GetCurrentProcessId()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187885)

<a id="sym-1206034"></a>

## FAndroidPlatformProcess::GetCurrentCoreNumber

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 37 · prototype

```
uint32 FAndroidPlatformProcess::GetCurrentCoreNumber()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187886)

<a id="sym-1206035"></a>

## FAndroidPlatformProcess::BaseDir

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 38 · prototype

```
const TCHAR * FAndroidPlatformProcess::BaseDir()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187887)

<a id="sym-1206036"></a>

## FAndroidPlatformProcess::ExecutableName

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 39 · prototype

```
const TCHAR * FAndroidPlatformProcess::ExecutableName(bool bRemoveExtension=true)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187888)

<a id="sym-1206037"></a>

## FAndroidPlatformProcess::CreateRunnableThread

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 40 · prototype

```
class:FRunnableThread * FAndroidPlatformProcess::CreateRunnableThread()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187889)

<a id="sym-1206038"></a>

## FAndroidPlatformProcess::CanLaunchURL

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 41 · prototype

```
bool FAndroidPlatformProcess::CanLaunchURL(const TCHAR * URL)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187890)

<a id="sym-1206039"></a>

## FAndroidPlatformProcess::LaunchURL

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 42 · prototype

```
void FAndroidPlatformProcess::LaunchURL(const TCHAR * URL,const TCHAR * Parms,FString * Error)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187892)

<a id="sym-1206040"></a>

## FAndroidPlatformProcess::GetGameBundleId

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 43 · prototype

```
FString FAndroidPlatformProcess::GetGameBundleId()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187893)

<a id="sym-1206041"></a>

## FAndroidPlatformProcess::SetThreadName

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 44 · prototype

```
void FAndroidPlatformProcess::SetThreadName(const TCHAR * ThreadName)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187894)

<a id="sym-1206042"></a>

## FAndroidPlatformProcess::GetPerFrameProcessorUsage

Source/Runtime/Core/Public/Android/AndroidPlatformProcess.h, строка 45 · prototype

```
bool FAndroidPlatformProcess::GetPerFrameProcessorUsage(uint32 ProcessId,float & ProcessUsageFraction,float & IdleUsageFraction)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187895)

<a id="sym-1206043"></a>

## FAndroidPlatformProperties::HasEditorOnlyData

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 23 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::HasEditorOnlyData()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–26

```
25 Возвращает false
```

<a id="sym-1206044"></a>

## FAndroidPlatformProperties::PlatformName

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 28 · function

```
UE_FORCEINLINE_HINT const char * FAndroidPlatformProperties::PlatformName()
```

AST · строки 28–31

```
30 Возвращает "Android"
```

<a id="sym-1206045"></a>

## FAndroidPlatformProperties::IniPlatformName

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 33 · function

```
UE_FORCEINLINE_HINT const char * FAndroidPlatformProperties::IniPlatformName()
```

AST · строки 33–36

```
35 Возвращает "Android"
```

<a id="sym-1206046"></a>

## FAndroidPlatformProperties::GetRuntimeSettingsClassName

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 38 · function

```
UE_FORCEINLINE_HINT const TCHAR * FAndroidPlatformProperties::GetRuntimeSettingsClassName()
```

Возвращает результат TEXT с аргументами "/Script/AndroidRuntimeSettings.AndroidRuntimeSettings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings")
```

<a id="sym-1206047"></a>

## FAndroidPlatformProperties::IsGameOnly

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 43 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::IsGameOnly()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-1206048"></a>

## FAndroidPlatformProperties::RequiresCookedData

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 48 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::RequiresCookedData()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–51

```
50 Возвращает true
```

<a id="sym-1206049"></a>

## FAndroidPlatformProperties::SupportsBuildTarget

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 53 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::SupportsBuildTarget(EBuildTargetType TargetType)
```

AST · строки 53–56

```
55 Возвращает (TargetType == EBuildTargetType::Game)
```

<a id="sym-1206050"></a>

## FAndroidPlatformProperties::SupportsAutoSDK

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 58 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::SupportsAutoSDK()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–61

```
60 Возвращает true
```

<a id="sym-1206051"></a>

## FAndroidPlatformProperties::SupportsHighQualityLightmaps

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 63 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::SupportsHighQualityLightmaps()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–66

```
65 Возвращает true
```

<a id="sym-1206052"></a>

## FAndroidPlatformProperties::SupportsLowQualityLightmaps

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 68 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::SupportsLowQualityLightmaps()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–71

```
70 Возвращает true
```

<a id="sym-1206053"></a>

## FAndroidPlatformProperties::SupportsDistanceFieldShadows

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 73 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::SupportsDistanceFieldShadows()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–76

```
75 Возвращает true
```

<a id="sym-1206054"></a>

## FAndroidPlatformProperties::SupportsTextureStreaming

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 78 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::SupportsTextureStreaming()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–81

```
80 Возвращает true
```

<a id="sym-1206055"></a>

## FAndroidPlatformProperties::SupportsMinimize

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 83 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::SupportsMinimize()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–86

```
85 Возвращает true
```

<a id="sym-1206056"></a>

## FAndroidPlatformProperties::SupportsQuit

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 88 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::SupportsQuit()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–91

```
90 Возвращает true
```

<a id="sym-1206057"></a>

## FAndroidPlatformProperties::HasFixedResolution

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 93 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::HasFixedResolution()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–96

```
95 Возвращает true
```

<a id="sym-1206058"></a>

## FAndroidPlatformProperties::AllowsFramerateSmoothing

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 98 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::AllowsFramerateSmoothing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–101

```
100 Возвращает true
```

<a id="sym-1206059"></a>

## FAndroidPlatformProperties::AllowsCallStackDumpDuringAssert

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 103 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::AllowsCallStackDumpDuringAssert()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–106

```
105 Возвращает true
```

<a id="sym-1206060"></a>

## FAndroidPlatformProperties::SupportsAudioStreaming

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 108 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::SupportsAudioStreaming()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 108–111

```
110 Возвращает true
```

<a id="sym-1206061"></a>

## FAndroidPlatformProperties::SupportsMeshLODStreaming

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 113 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::SupportsMeshLODStreaming()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–116

```
115 Возвращает true
```

<a id="sym-1206062"></a>

## FAndroidPlatformProperties::SupportsMemoryMappedFiles

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 118 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::SupportsMemoryMappedFiles()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–121

```
120 Возвращает true
```

<a id="sym-1206063"></a>

## FAndroidPlatformProperties::SupportsMemoryMappedAudio

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 123 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::SupportsMemoryMappedAudio()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–126

```
125 Возвращает true
```

<a id="sym-1206064"></a>

## FAndroidPlatformProperties::SupportsMemoryMappedAnimation

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 128 · function

```
UE_FORCEINLINE_HINT bool FAndroidPlatformProperties::SupportsMemoryMappedAnimation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–131

```
130 Возвращает true
```

<a id="sym-1206065"></a>

## FAndroidPlatformProperties::GetMemoryMappingAlignment

Source/Runtime/Core/Public/Android/AndroidPlatformProperties.h, строка 133 · function

```
UE_FORCEINLINE_HINT int64 FAndroidPlatformProperties::GetMemoryMappingAlignment()
```

AST · строки 133–139

```
138 Возвращает 16384
```

<a id="sym-1206066"></a>

## FRunnableThreadAndroid::FRunnableThreadAndroid

Source/Runtime/Core/Public/Android/AndroidPlatformRunnableThread.h, строка 24 · function

```
FRunnableThreadAndroid::FRunnableThreadAndroid()
```

AST · строки 24–26

```
24 Инициализирует — : FRunnableThreadPThread()
25 Пустое тело функции.
```

<a id="sym-1206067"></a>

## FRunnableThreadAndroid::~FRunnableThreadAndroid

Source/Runtime/Core/Public/Android/AndroidPlatformRunnableThread.h, строка 28 · function

```
FRunnableThreadAndroid::~FRunnableThreadAndroid()
```

Передаёт управление FRunnableThreadPThread_DestructorBody без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–32

```
31 Вызывает FRunnableThreadPThread_DestructorBody()
```

<a id="sym-1206068"></a>

## FRunnableThreadAndroid::PreRun

Source/Runtime/Core/Public/Android/AndroidPlatformRunnableThread.h, строка 39 · function

```
void FRunnableThreadAndroid::PreRun()
```

AST · строки 39–68

```
41 Объявляет — FString SizeLimitedThreadName = ThreadName;
43 Если (SizeLimitedThreadName.Len() > AndroidThreadNameLimit)
46   Записывает в SizeLimitedThreadName значение SizeLimitedThreadName.Replace(TEXT("Thread"), TEXT(""))
47   Записывает в SizeLimitedThreadName значение SizeLimitedThreadName.Replace(TEXT("Runnable"), TEXT(""))
50   Если (SizeLimitedThreadName.Len() > AndroidThreadNameLimit)
52     Объявляет — FString Temp = SizeLimitedThreadName;
55     Объявляет — const TCHAR Dash[] = TEXT("-");
56     Объявляет — const int32 DashLen = UE_ARRAY_COUNT(Dash) - 1;
57     Объявляет — int NumToLeave = (AndroidThreadNameLimit - DashLen) / 2;
59     Записывает в SizeLimitedThreadName значение Temp.Left(AndroidThreadNameLimit - (NumToLeave + DashLen))
60     Обновляет SizeLimitedThreadName операцией += с Dash
61     Обновляет SizeLimitedThreadName операцией += с Temp.Right(NumToLeave)
63     Вызывает check(SizeLimitedThreadName.Len() <= AndroidThreadNameLimit)
67 Вызывает FPlatformProcess::SetThreadName(*SizeLimitedThreadName)
```

<a id="sym-1206069"></a>

## FRunnableThreadAndroid::AdjustStackSize

Source/Runtime/Core/Public/Android/AndroidPlatformRunnableThread.h, строка 73 · function

```
uint32 FRunnableThreadAndroid::AdjustStackSize(uint32 InStackSize)
```

AST · строки 73–84

```
75 Записывает в InStackSize значение FRunnableThreadPThread::AdjustStackSize(InStackSize)
78 Если (InStackSize && InStackSize < 128 * 1024)
80   Записывает в InStackSize значение 128 * 1024
83 Возвращает InStackSize
```

<a id="sym-1206070"></a>

## FRunnableThreadAndroid::SetThreadPriority

Source/Runtime/Core/Public/Android/AndroidPlatformRunnableThread.h, строка 88 · prototype

```
void FRunnableThreadAndroid::SetThreadPriority(pthread_t InThread,EThreadPriority NewPriority)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187902)

<a id="sym-1206071"></a>

## FAndroidPlatformStackWalk::ProgramCounterToSymbolInfo

Source/Runtime/Core/Public/Android/AndroidPlatformStackWalk.h, строка 29 · prototype

```
void FAndroidPlatformStackWalk::ProgramCounterToSymbolInfo(uint64 ProgramCounter,FProgramCounterSymbolInfo & out_SymbolInfo)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187905)

<a id="sym-1206072"></a>

## FAndroidPlatformStackWalk::CaptureStackBackTrace

Source/Runtime/Core/Public/Android/AndroidPlatformStackWalk.h, строка 30 · prototype

```
uint32 FAndroidPlatformStackWalk::CaptureStackBackTrace(uint64 * BackTrace,uint32 MaxDepth,void * Context=nullptr)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187909)

<a id="sym-1206073"></a>

## FAndroidPlatformStackWalk::CaptureStackBackTraceViaFramePointerWalking

Source/Runtime/Core/Public/Android/AndroidPlatformStackWalk.h, строка 33 · prototype

```
uint32 FAndroidPlatformStackWalk::CaptureStackBackTraceViaFramePointerWalking(uint64 * BackTrace,uint32 MaxDepth)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187911)

Комментарий исходника

```
Fast stack backtrace, only for tracing.
Will NOT work from signal handlers, is NOT suitable for crashreporting. Will not see inline functions.
```

<a id="sym-1206074"></a>

## FAndroidPlatformStackWalk::SymbolInfoToHumanReadableString

Source/Runtime/Core/Public/Android/AndroidPlatformStackWalk.h, строка 34 · prototype

```
bool FAndroidPlatformStackWalk::SymbolInfoToHumanReadableString(const FProgramCounterSymbolInfo & SymbolInfo,ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187913)

<a id="sym-1206075"></a>

## FAndroidPlatformStackWalk::CaptureThreadStackBackTrace

Source/Runtime/Core/Public/Android/AndroidPlatformStackWalk.h, строка 36 · prototype

```
uint32 FAndroidPlatformStackWalk::CaptureThreadStackBackTrace(uint64 ThreadId,uint64 * BackTrace,uint32 MaxDepth,void * Context=nullptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187916) · [вариант 2](symbols-1188.md#sym-1187919)

<a id="sym-1206076"></a>

## FAndroidPlatformStackWalk::CaptureThreadStackBackTraceAsync

Source/Runtime/Core/Public/Android/AndroidPlatformStackWalk.h, строка 37 · prototype

```
int FAndroidPlatformStackWalk::CaptureThreadStackBackTraceAsync(FAsyncThreadBackTrace * BackTrace)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187918)

<a id="sym-1206077"></a>

## FAndroidPlatformStackWalk::HandleBackTraceSignal

Source/Runtime/Core/Public/Android/AndroidPlatformStackWalk.h, строка 39 · prototype

```
void FAndroidPlatformStackWalk::HandleBackTraceSignal(siginfo * Info,void * Context)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187915)

<a id="sym-1206078"></a>

## FAndroidPlatformStackWalk::InitStackWalking

Source/Runtime/Core/Public/Android/AndroidPlatformStackWalk.h, строка 41 · prototype

```
bool FAndroidPlatformStackWalk::InitStackWalking()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187904)

<a id="sym-1206079"></a>

## FAndroidTLS::GetCurrentThreadId

Source/Runtime/Core/Public/Android/AndroidPlatformTLS.h, строка 20 · function

```
uint32 FAndroidTLS::GetCurrentThreadId(void)
```

AST · строки 20–25

```
22 Операция — static_assert(sizeof(pid_t) <= sizeof(uint32), "pid_t is larger than uint32, reconsider implementation of GetCurrentThreadId()");
23 Возвращает static_cast<uint32>(gettid())
```

<a id="sym-1206080"></a>

## FAndroidTLS::AllocTlsSlot

Source/Runtime/Core/Public/Android/AndroidPlatformTLS.h, строка 30 · function

```
uint32 FAndroidTLS::AllocTlsSlot(void)
```

AST · строки 30–39

```
33 Объявляет — pthread_key_t Key = 0;
34 Если (pthread_key_create(&Key, NULL) != 0)
36   Записывает в Key значение InvalidTlsSlot
38 Возвращает Key
```

<a id="sym-1206081"></a>

## FAndroidTLS::SetTlsValue

Source/Runtime/Core/Public/Android/AndroidPlatformTLS.h, строка 47 · function

```
UE_FORCEINLINE_HINT void FAndroidTLS::SetTlsValue(uint32 SlotIndex,void * Value)
```

AST · строки 47–50

```
49 Вызывает pthread_setspecific((pthread_key_t)SlotIndex, Value)
```

<a id="sym-1206082"></a>

## FAndroidTLS::GetTlsValue

Source/Runtime/Core/Public/Android/AndroidPlatformTLS.h, строка 57 · function

```
UE_FORCEINLINE_HINT void * FAndroidTLS::GetTlsValue(uint32 SlotIndex)
```

AST · строки 57–60

```
59 Возвращает pthread_getspecific((pthread_key_t)SlotIndex)
```

<a id="sym-1206083"></a>

## FAndroidTLS::FreeTlsSlot

Source/Runtime/Core/Public/Android/AndroidPlatformTLS.h, строка 67 · function

```
UE_FORCEINLINE_HINT void FAndroidTLS::FreeTlsSlot(uint32 SlotIndex)
```

AST · строки 67–70

```
69 Вызывает pthread_key_delete((pthread_key_t)SlotIndex)
```

<a id="sym-1206084"></a>

## FAndroidPlatformThermal::GetThermalStress

Source/Runtime/Core/Public/Android/AndroidPlatformThermal.h, строка 12 · prototype

```
float FAndroidPlatformThermal::GetThermalStress(EForecastPeriod ForecastPeriod)
```

Комментарий исходника

```
returns the 'thermal stress' value for the forecasted period.
This value is a hint for the extent of thermal throttling the device will experience during the time scale provided.
The implementation is provided by PowerManager.getThermalHeadroom().
Values of 1.0 or above indicate the current workload can not be sustained and thermal throttling will occur.
```

<a id="sym-1206085"></a>

## FAndroidTime::Seconds

Source/Runtime/Core/Public/Android/AndroidPlatformTime.h, строка 20 · function

```
double FAndroidTime::Seconds()
```

AST · строки 20–25

```
22 Объявляет — struct timespec ts;
23 Вызывает clock_gettime(CLOCK_MONOTONIC, &ts)
24 Возвращает ((double) ts.tv_sec) + (((double) ts.tv_nsec) / 1000000000.0)
```

<a id="sym-1206086"></a>

## FAndroidTime::Cycles

Source/Runtime/Core/Public/Android/AndroidPlatformTime.h, строка 27 · function

```
uint32 FAndroidTime::Cycles()
```

AST · строки 27–32

```
29 Объявляет — struct timespec ts;
30 Вызывает clock_gettime(CLOCK_MONOTONIC, &ts)
31 Возвращает (uint32) ((((uint64)ts.tv_sec) * 1000000ULL) + (((uint64)ts.tv_nsec) / 1000ULL))
```

<a id="sym-1206087"></a>

## FAndroidTime::Cycles64

Source/Runtime/Core/Public/Android/AndroidPlatformTime.h, строка 34 · function

```
uint64 FAndroidTime::Cycles64()
```

AST · строки 34–39

```
36 Объявляет — struct timespec ts;
37 Вызывает clock_gettime(CLOCK_MONOTONIC, &ts)
38 Возвращает ((((uint64)ts.tv_sec) * 1000000ULL) + (((uint64)ts.tv_nsec) / 1000ULL))
```

<a id="sym-1206088"></a>

## FAndroidProfiler::StartCapture

Source/Runtime/Core/Public/Android/AndroidProfiler.h, строка 57 · prototype

```
FString FAndroidProfiler::StartCapture(const FString & Args,TUniqueFunction<void (const FAndroidProfiler::FProfileResults & Results)> OnFinish)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187936) · [вариант 2](symbols-1188.md#sym-1187938)

Комментарий исходника

```
Returns an FString used to identify the profile session.
```

<a id="sym-1206089"></a>

## FAndroidProfiler::StopCapture

Source/Runtime/Core/Public/Android/AndroidProfiler.h, строка 60 · prototype

```
void FAndroidProfiler::StopCapture(const FString & ProfileName)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187937) · [вариант 2](symbols-1188.md#sym-1187939)

Комментарий исходника

```
stop an in-progress profile session.
```

<a id="sym-1206090"></a>

## FAndroidProfiler::OnProfileFinish

Source/Runtime/Core/Public/Android/AndroidProfiler.h, строка 66 · prototype

```
void FAndroidProfiler::OnProfileFinish(const FAndroidProfiler::FProfileResults & Results)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187935) · [вариант 2](symbols-1188.md#sym-1187940)

Комментарий исходника

```
Called when a profile session ends. (either on success or on error)
```

<a id="sym-1206091"></a>

## FAndroidStats::Init

Source/Runtime/Core/Public/Android/AndroidStats.h, строка 11 · prototype

```
void FAndroidStats::Init()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187980)

<a id="sym-1206092"></a>

## FAndroidStats::UpdateAndroidStats

Source/Runtime/Core/Public/Android/AndroidStats.h, строка 12 · prototype

```
void FAndroidStats::UpdateAndroidStats()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187983)

<a id="sym-1206093"></a>

## FAndroidStats::OnThermalStatusChanged

Source/Runtime/Core/Public/Android/AndroidStats.h, строка 13 · prototype

```
void FAndroidStats::OnThermalStatusChanged(int Status)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187978)

<a id="sym-1206094"></a>

## FAndroidStats::OnTrimMemory

Source/Runtime/Core/Public/Android/AndroidStats.h, строка 14 · prototype

```
void FAndroidStats::OnTrimMemory(int TrimLevel)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187979)

<a id="sym-1206095"></a>

## FAndroidStats::LogGPUStats

Source/Runtime/Core/Public/Android/AndroidStats.h, строка 15 · prototype

```
void FAndroidStats::LogGPUStats()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187981)

<a id="sym-1206096"></a>

## FAndroidStats::GetThermalStatus

Source/Runtime/Core/Public/Android/AndroidStats.h, строка 18 · prototype

```
EDeviceThermalState FAndroidStats::GetThermalStatus()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187982)

Комментарий исходника

```
Stat accessors
```

<a id="sym-1206097"></a>

## vswprintf

Source/Runtime/Core/Public/Android/AndroidSystemIncludes.h, строка 25 · prototype

```
int vswprintf(TCHAR * dst,int count,const TCHAR * fmt,va_list arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1206098"></a>

## FAppleContactManager::FAppleContactManager

Source/Runtime/Core/Public/Apple/AppleContactManager.h, строка 45 · prototype

```
FAppleContactManager::FAppleContactManager()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188068)

<a id="sym-1206099"></a>

## FAppleContactManager::HaveContactAccessAuthorization

Source/Runtime/Core/Public/Apple/AppleContactManager.h, строка 47 · prototype

```
bool FAppleContactManager::HaveContactAccessAuthorization()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188069)

<a id="sym-1206100"></a>

## FAppleContactManager::RequestContactAccess

Source/Runtime/Core/Public/Apple/AppleContactManager.h, строка 49 · prototype

```
void FAppleContactManager::RequestContactAccess()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188070)

<a id="sym-1206101"></a>

## FAppleContactManager::GetAllContacts

Source/Runtime/Core/Public/Apple/AppleContactManager.h, строка 51 · prototype

```
TArray<FAppleContact> FAppleContactManager::GetAllContacts()
```

Реализация для этой записи пока не установлена.

<a id="sym-1206102"></a>

## FAppleContactManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/Apple/AppleContactManager.h, строка 53 · prototype

```
FAppleContactManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnContactsPermissionChanged,bool)
```

Явное объявление · строки 53–53

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnContactsPermissionChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1206103"></a>

## FAppleContactManager::GetContactTypeForString

Source/Runtime/Core/Public/Apple/AppleContactManager.h, строка 56 · prototype

```
ELabeledContactType FAppleContactManager::GetContactTypeForString(NSString * Label,bool bPhoneNumber)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188071)

<a id="sym-1206104"></a>

## AppleLLM::Initialise

Source/Runtime/Core/Public/Apple/AppleLLM.h, строка 28 · prototype

```
void AppleLLM::Initialise()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188078)

<a id="sym-1206105"></a>

## FApplePlatformAffinity::GetRenderingThreadPriority

Source/Runtime/Core/Public/Apple/ApplePlatformAffinity.h, строка 10 · function

```
EThreadPriority FApplePlatformAffinity::GetRenderingThreadPriority()
```

AST · строки 10–13

```
12 Возвращает TPri_TimeCritical
```

<a id="sym-1206106"></a>

## FApplePlatformAffinity::GetRHIThreadPriority

Source/Runtime/Core/Public/Apple/ApplePlatformAffinity.h, строка 15 · function

```
EThreadPriority FApplePlatformAffinity::GetRHIThreadPriority()
```

AST · строки 15–18

```
17 Возвращает TPri_Highest
```

<a id="sym-1206107"></a>

## FApplePlatformAtomics::InterlockedCompareExchange128

Source/Runtime/Core/Public/Apple/ApplePlatformAtomics.h, строка 20 · function

```
bool FApplePlatformAtomics::InterlockedCompareExchange128(volatile FInt128 * Dest,const FInt128 & Exchange,FInt128 * Comparand)
```

AST · строки 20–25

```
22 Объявляет — __uint128_t* Expected = ((__uint128_t*)Comparand);
23 Объявляет — __uint128_t Desired = ((__uint128_t const&)Exchange);
24 Возвращает __atomic_compare_exchange_16((volatile __uint128_t*)Dest, Expected, Desired, false, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST)
```

<a id="sym-1206108"></a>

## FApplePlatformAtomics::CanUseCompareExchange128

Source/Runtime/Core/Public/Apple/ApplePlatformAtomics.h, строка 31 · function

```
bool FApplePlatformAtomics::CanUseCompareExchange128()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-1206109"></a>

## FApplePlatformCrashContext::FApplePlatformCrashContext

Source/Runtime/Core/Public/Apple/ApplePlatformCrashContext.h, строка 16 · prototype

```
FApplePlatformCrashContext::FApplePlatformCrashContext(ECrashContextType InType,const TCHAR * InErrorMessage)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188087)

<a id="sym-1206110"></a>

## FApplePlatformCrashContext::~FApplePlatformCrashContext

Source/Runtime/Core/Public/Apple/ApplePlatformCrashContext.h, строка 17 · prototype

```
FApplePlatformCrashContext::~FApplePlatformCrashContext()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188088)

<a id="sym-1206111"></a>

## FApplePlatformCrashContext::InitFromSignal

Source/Runtime/Core/Public/Apple/ApplePlatformCrashContext.h, строка 47 · prototype

```
void FApplePlatformCrashContext::InitFromSignal(int32 InSignal,siginfo_t * InInfo,void * InContext)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188089)

Комментарий исходника

```
Inits the crash context from data provided by a signal handler.
@param InSignal number (SIGSEGV, etc)
@param InInfo additional info (e.g. address we tried to read, etc)
@param InContext thread context
```

<a id="sym-1206112"></a>

## FApplePlatformCrashContext::ReportCrash

Source/Runtime/Core/Public/Apple/ApplePlatformCrashContext.h, строка 50 · prototype

```
int32 FApplePlatformCrashContext::ReportCrash(void) const
```

Комментарий исходника

```
Initialise context for reporting crash.
```

<a id="sym-1206113"></a>

## FApplePlatformCrashContext::CreateExceptionInfoString

Source/Runtime/Core/Public/Apple/ApplePlatformCrashContext.h, строка 53 · prototype

```
void FApplePlatformCrashContext::CreateExceptionInfoString(int32 Signal,siginfo_t * Info)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188091)

Комментарий исходника

```
Generates a string representation for the execption/signal Info.
```

<a id="sym-1206114"></a>

## FApplePlatformCrashContext::ConvertMinidump

Source/Runtime/Core/Public/Apple/ApplePlatformCrashContext.h, строка 56 · prototype

```
void FApplePlatformCrashContext::ConvertMinidump(char const * OutputPath,char const * InputPath)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188092)

Комментарий исходника

```
Converts the PLCrashReporter minidump
```

<a id="sym-1206115"></a>

## FApplePlatformCrashContext::WriteLine

Source/Runtime/Core/Public/Apple/ApplePlatformCrashContext.h, строка 59 · prototype

```
void FApplePlatformCrashContext::WriteLine(int ReportFile,const ANSICHAR * Line=NULL)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188093)

Комментарий исходника

```
Write a line of UTF-8 to a file
```

<a id="sym-1206116"></a>

## FApplePlatformCrashContext::WriteUTF16String

Source/Runtime/Core/Public/Apple/ApplePlatformCrashContext.h, строка 62 · prototype

```
void FApplePlatformCrashContext::WriteUTF16String(int ReportFile,const TCHAR * UTFString4BytesChar,uint32 NumChars)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188094)

Комментарий исходника

```
Serializes UTF string to UTF-16
```

<a id="sym-1206117"></a>

## FApplePlatformCrashContext::WriteUTF16String

Source/Runtime/Core/Public/Apple/ApplePlatformCrashContext.h, строка 65 · prototype

```
void FApplePlatformCrashContext::WriteUTF16String(int ReportFile,const TCHAR * UTFString4BytesChar)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188095)

Комментарий исходника

```
Serializes UTF string to UTF-16
```

<a id="sym-1206118"></a>

## FApplePlatformCrashContext::WriteLine

Source/Runtime/Core/Public/Apple/ApplePlatformCrashContext.h, строка 68 · prototype

```
void FApplePlatformCrashContext::WriteLine(int ReportFile,const TCHAR * Line)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188096)

Комментарий исходника

```
Writes UTF-16 line to a file
```

<a id="sym-1206119"></a>

## FApplePlatformCrashContext::ItoANSI

Source/Runtime/Core/Public/Apple/ApplePlatformCrashContext.h, строка 71 · prototype

```
ANSICHAR * FApplePlatformCrashContext::ItoANSI(uint64 Val,uint64 Base,uint32 Len=0)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188097)

Комментарий исходника

```
Async-safe ItoA
```

<a id="sym-1206120"></a>

## FApplePlatformCrashContext::ItoTCHAR

Source/Runtime/Core/Public/Apple/ApplePlatformCrashContext.h, строка 74 · prototype

```
TCHAR * FApplePlatformCrashContext::ItoTCHAR(uint64 Val,uint64 Base,uint32 Len=0)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188098)

Комментарий исходника

```
Async-safe ItoT
```

<a id="sym-1206121"></a>

## FApplePlatformCrashContext::GetCallstackProperty

Source/Runtime/Core/Public/Apple/ApplePlatformCrashContext.h, строка 79 · prototype

```
const TCHAR * FApplePlatformCrashContext::GetCallstackProperty() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188099)

Комментарий исходника

```
Allow platform implementations to provide a callstack property. Primarily used when non-native code triggers a crash.
```

<a id="sym-1206122"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/Apple/ApplePlatformDebugEvents.h, строка 29 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInstruments,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1206123"></a>

## FApplePlatformDebugEvents::DebugSignPost

Source/Runtime/Core/Public/Apple/ApplePlatformDebugEvents.h, строка 35 · prototype

```
void FApplePlatformDebugEvents::DebugSignPost(uint16 Code,uintptr_t Arg1,uintptr_t Arg2,uintptr_t Arg3,uintptr_t Arg4)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188103)

<a id="sym-1206124"></a>

## FApplePlatformDebugEvents::DebugSignPostStart

Source/Runtime/Core/Public/Apple/ApplePlatformDebugEvents.h, строка 37 · prototype

```
void FApplePlatformDebugEvents::DebugSignPostStart(uint16 Code,uintptr_t Arg1,uintptr_t Arg2,uintptr_t Arg3,uintptr_t Arg4)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188104)

<a id="sym-1206125"></a>

## FApplePlatformDebugEvents::DebugSignPostEnd

Source/Runtime/Core/Public/Apple/ApplePlatformDebugEvents.h, строка 39 · prototype

```
void FApplePlatformDebugEvents::DebugSignPostEnd(uint16 Code,uintptr_t Arg1,uintptr_t Arg2,uintptr_t Arg3,uintptr_t Arg4)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188105)

<a id="sym-1206126"></a>

## FApplePlatformDebugEvents::GetEventStack

Source/Runtime/Core/Public/Apple/ApplePlatformDebugEvents.h, строка 51 · prototype

```
TArray<FAppleDebugEvent> * FApplePlatformDebugEvents::GetEventStack()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188106)

<a id="sym-1206127"></a>

## FApplePlatformDebugEvents::GetEventCode

Source/Runtime/Core/Public/Apple/ApplePlatformDebugEvents.h, строка 53 · prototype

```
uint16 FApplePlatformDebugEvents::GetEventCode(FString String)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188107)

<a id="sym-1206128"></a>

## FApplePlatformDebugEvents::BeginNamedEvent

Source/Runtime/Core/Public/Apple/ApplePlatformDebugEvents.h, строка 55 · prototype

```
void FApplePlatformDebugEvents::BeginNamedEvent(const struct FColor & Color,const TCHAR * Text)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188109)

<a id="sym-1206129"></a>

## FApplePlatformDebugEvents::BeginNamedEvent

Source/Runtime/Core/Public/Apple/ApplePlatformDebugEvents.h, строка 57 · prototype

```
void FApplePlatformDebugEvents::BeginNamedEvent(const struct FColor & Color,const ANSICHAR * Text)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188110)

<a id="sym-1206130"></a>

## FApplePlatformDebugEvents::EndNamedEvent

Source/Runtime/Core/Public/Apple/ApplePlatformDebugEvents.h, строка 59 · prototype

```
void FApplePlatformDebugEvents::EndNamedEvent()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188111)

<a id="sym-1206131"></a>

## FApplePlatformFile::NormalizeFilename

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 18 · prototype

```
FString FApplePlatformFile::NormalizeFilename(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188141)

<a id="sym-1206132"></a>

## FApplePlatformFile::NormalizeDirectory

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 19 · prototype

```
FString FApplePlatformFile::NormalizeDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188142)

<a id="sym-1206133"></a>

## FApplePlatformFile::FileExists

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 25 · prototype

```
bool FApplePlatformFile::FileExists(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188143)

<a id="sym-1206134"></a>

## FApplePlatformFile::FileSize

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 26 · prototype

```
int64 FApplePlatformFile::FileSize(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188144)

<a id="sym-1206135"></a>

## FApplePlatformFile::DeleteFile

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 27 · prototype

```
bool FApplePlatformFile::DeleteFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188145)

<a id="sym-1206136"></a>

## FApplePlatformFile::IsReadOnly

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 28 · prototype

```
bool FApplePlatformFile::IsReadOnly(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188146)

<a id="sym-1206137"></a>

## FApplePlatformFile::MoveFile

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 29 · prototype

```
bool FApplePlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188147)

<a id="sym-1206138"></a>

## FApplePlatformFile::SetReadOnly

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 30 · prototype

```
bool FApplePlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188148)

<a id="sym-1206139"></a>

## FApplePlatformFile::GetTimeStamp

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 33 · prototype

```
FDateTime FApplePlatformFile::GetTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188149)

<a id="sym-1206140"></a>

## FApplePlatformFile::SetTimeStamp

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 35 · prototype

```
void FApplePlatformFile::SetTimeStamp(const TCHAR * Filename,const FDateTime DateTime)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188150)

<a id="sym-1206141"></a>

## FApplePlatformFile::GetAccessTimeStamp

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 37 · prototype

```
FDateTime FApplePlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188151)

<a id="sym-1206142"></a>

## FApplePlatformFile::GetFilenameOnDisk

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 38 · prototype

```
FString FApplePlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188152)

<a id="sym-1206143"></a>

## FApplePlatformFile::IsSymlink

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 40 · prototype

```
ESymlinkResult FApplePlatformFile::IsSymlink(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188153)

<a id="sym-1206144"></a>

## FApplePlatformFile::OpenRead

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 42 · prototype

```
IFileHandle * FApplePlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188154)

<a id="sym-1206145"></a>

## FApplePlatformFile::OpenWrite

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 43 · prototype

```
IFileHandle * FApplePlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188155)

<a id="sym-1206146"></a>

## FApplePlatformFile::OpenMappedEx

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 44 · prototype

```
FOpenMappedResult FApplePlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions=EOpenReadFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188156)

<a id="sym-1206147"></a>

## FApplePlatformFile::OpenMappedEx2

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 45 · prototype

```
FOpenMappedResult FApplePlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions=EOpenMappedFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188157)

<a id="sym-1206148"></a>

## FApplePlatformFile::DirectoryExists

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 46 · prototype

```
bool FApplePlatformFile::DirectoryExists(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188159)

<a id="sym-1206149"></a>

## FApplePlatformFile::CreateDirectory

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 47 · prototype

```
bool FApplePlatformFile::CreateDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188160)

<a id="sym-1206150"></a>

## FApplePlatformFile::DeleteDirectory

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 48 · prototype

```
bool FApplePlatformFile::DeleteDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188161)

<a id="sym-1206151"></a>

## FApplePlatformFile::GetStatData

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 50 · prototype

```
FFileStatData FApplePlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188162)

<a id="sym-1206152"></a>

## FApplePlatformFile::IterateDirectory

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 52 · prototype

```
bool FApplePlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188163)

<a id="sym-1206153"></a>

## FApplePlatformFile::IterateDirectoryStat

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 53 · prototype

```
bool FApplePlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188165)

<a id="sym-1206154"></a>

## FApplePlatformFile::CopyFile

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 55 · prototype

```
bool FApplePlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags=EPlatformFileRead::None,EPlatformFileWrite WriteFlags=EPlatformFileWrite::None)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188168)

<a id="sym-1206155"></a>

## FApplePlatformFile::ConvertToPlatformPath

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 57 · function

```
FString FApplePlatformFile::ConvertToPlatformPath(const FString & Filename,bool bForWrite,bool bIsPublicWrite)
```

AST · строки 57–57

```
57 Возвращает Filename
```

<a id="sym-1206156"></a>

## FApplePlatformFile::OpenFileForMemMap

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 58 · prototype

```
int32 FApplePlatformFile::OpenFileForMemMap(const FString & NormalizedFilename,EOpenMappedFlags OpenOptions,FString & OutFinalPath)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188158)

<a id="sym-1206157"></a>

## FApplePlatformFile::GetModeFlagsForOpenWrite

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 59 · prototype

```
int FApplePlatformFile::GetModeFlagsForOpenWrite() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188170)

<a id="sym-1206158"></a>

## FApplePlatformFile::IterateDirectoryCommon

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 61 · prototype

```
bool FApplePlatformFile::IterateDirectoryCommon(const TCHAR * Directory,const TFunctionRef<bool (struct dirent *)> & Visitor)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188167)

<a id="sym-1206159"></a>

## FApplePlatformFile::Stat

Source/Runtime/Core/Public/Apple/ApplePlatformFile.h, строка 63 · prototype

```
int32 FApplePlatformFile::Stat(const TCHAR * Filename,struct stat * OutFileInfo)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188169)

<a id="sym-1206160"></a>

## FPlatformMemoryStats::FPlatformMemoryStats

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 31 · function

```
FPlatformMemoryStats::FPlatformMemoryStats()
```

AST · строки 31–34

```
32 Инициализирует — : FGenericPlatformMemoryStats() , MemoryPressureStatus(EMemoryPressureStatus::Unknown)
34 Пустое тело функции.
```

<a id="sym-1206161"></a>

## FPlatformMemoryStats::GetMemoryPressureStatus

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 36 · function

```
EMemoryPressureStatus FPlatformMemoryStats::GetMemoryPressureStatus() const
```

AST · строки 36–47

```
38 Если (MemoryPressureStatus == EMemoryPressureStatus::Unknown)
41   Возвращает FGenericPlatformMemoryStats::GetMemoryPressureStatus()
43 Иначе
45   Возвращает MemoryPressureStatus
```

<a id="sym-1206162"></a>

## FApplePlatformMemory::Init

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 58 · prototype

```
void FApplePlatformMemory::Init()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188184)

Комментарий исходника

```
~ Begin FGenericPlatformMemory Interface
```

<a id="sym-1206163"></a>

## FApplePlatformMemory::GetStats

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 59 · prototype

```
FPlatformMemoryStats FApplePlatformMemory::GetStats()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188190)

<a id="sym-1206164"></a>

## FApplePlatformMemory::GetMemoryUsedFast

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 60 · prototype

```
uint64 FApplePlatformMemory::GetMemoryUsedFast()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188192)

<a id="sym-1206165"></a>

## FApplePlatformMemory::GetConstants

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 61 · prototype

```
const FPlatformMemoryConstants & FApplePlatformMemory::GetConstants()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188191)

<a id="sym-1206166"></a>

## FApplePlatformMemory::BaseAllocator

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 62 · prototype

```
FMalloc * FApplePlatformMemory::BaseAllocator()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188189)

<a id="sym-1206167"></a>

## FApplePlatformMemory::PageProtect

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 63 · prototype

```
bool FApplePlatformMemory::PageProtect(void * const Ptr,const SIZE_T Size,const bool bCanRead,const bool bCanWrite)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188193)

<a id="sym-1206168"></a>

## FApplePlatformMemory::BinnedAllocFromOS

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 64 · prototype

```
void * FApplePlatformMemory::BinnedAllocFromOS(SIZE_T Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1206169"></a>

## FApplePlatformMemory::BinnedFreeToOS

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 65 · prototype

```
void FApplePlatformMemory::BinnedFreeToOS(void * Ptr,SIZE_T Size)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188195)

<a id="sym-1206170"></a>

## FApplePlatformMemory::PtrIsOSMalloc

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 66 · prototype

```
bool FApplePlatformMemory::PtrIsOSMalloc(void * Ptr)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188196)

<a id="sym-1206171"></a>

## FApplePlatformMemory::PtrIsFromNanoMalloc

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 67 · prototype

```
bool FApplePlatformMemory::PtrIsFromNanoMalloc(void * Ptr)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188198)

<a id="sym-1206172"></a>

## FApplePlatformMemory::IsNanoMallocAvailable

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 68 · prototype

```
bool FApplePlatformMemory::IsNanoMallocAvailable()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188197)

<a id="sym-1206173"></a>

## FApplePlatformMemory::NanoMallocInit

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 69 · prototype

```
void FApplePlatformMemory::NanoMallocInit()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188183)

<a id="sym-1206174"></a>

## FApplePlatformMemory::SetAllocatorToUse

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 71 · function

```
void FApplePlatformMemory::SetAllocatorToUse()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1206175"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 77 · function

```
FApplePlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock()
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-1206176"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 81 · function

```
FApplePlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock(void * InPtr,uint32 InVMSizeDivVirtualSizeAlignment)
```

AST · строки 81–84

```
82 Инициализирует — : FBasicVirtualMemoryBlock(InPtr, InVMSizeDivVirtualSizeAlignment)
83 Пустое тело функции.
```

<a id="sym-1206177"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 85 · prototype

```
FApplePlatformMemory::FPlatformVirtualMemoryBlock::FPlatformVirtualMemoryBlock(const FPlatformVirtualMemoryBlock & Other)
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206178"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::operator =

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 86 · prototype

```
FPlatformVirtualMemoryBlock & FApplePlatformMemory::FPlatformVirtualMemoryBlock::operator =(const FPlatformVirtualMemoryBlock & Other)
```

Явное объявление · строки 86–86

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1206179"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::Commit

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 88 · prototype

```
void FApplePlatformMemory::FPlatformVirtualMemoryBlock::Commit(size_t InOffset,size_t InSize)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188203)

<a id="sym-1206180"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::Decommit

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 89 · prototype

```
void FApplePlatformMemory::FPlatformVirtualMemoryBlock::Decommit(size_t InOffset,size_t InSize)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188204)

<a id="sym-1206181"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::FreeVirtual

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 90 · prototype

```
void FApplePlatformMemory::FPlatformVirtualMemoryBlock::FreeVirtual()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188202)

<a id="sym-1206182"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::CommitByPtr

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 92 · function

```
UE_FORCEINLINE_HINT void FApplePlatformMemory::FPlatformVirtualMemoryBlock::CommitByPtr(void * InPtr,size_t InSize)
```

AST · строки 92–95

```
94 Вызывает Commit(size_t(((uint8*)InPtr) - ((uint8*)Ptr)), InSize)
```

<a id="sym-1206183"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::DecommitByPtr

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 97 · function

```
UE_FORCEINLINE_HINT void FApplePlatformMemory::FPlatformVirtualMemoryBlock::DecommitByPtr(void * InPtr,size_t InSize)
```

AST · строки 97–100

```
99 Вызывает Decommit(size_t(((uint8*)InPtr) - ((uint8*)Ptr)), InSize)
```

<a id="sym-1206184"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::Commit

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 102 · function

```
UE_FORCEINLINE_HINT void FApplePlatformMemory::FPlatformVirtualMemoryBlock::Commit()
```

AST · строки 102–105

```
104 Вызывает Commit(0, GetActualSize())
```

<a id="sym-1206185"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::Decommit

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 107 · function

```
UE_FORCEINLINE_HINT void FApplePlatformMemory::FPlatformVirtualMemoryBlock::Decommit()
```

AST · строки 107–110

```
109 Вызывает Decommit(0, GetActualSize())
```

<a id="sym-1206186"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::GetActualSize

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 112 · function

```
UE_FORCEINLINE_HINT size_t FApplePlatformMemory::FPlatformVirtualMemoryBlock::GetActualSize() const
```

AST · строки 112–115

```
114 Возвращает VMSizeDivVirtualSizeAlignment * GetVirtualSizeAlignment()
```

<a id="sym-1206187"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 117 · prototype

```
FPlatformVirtualMemoryBlock FApplePlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(size_t Size,size_t InAlignment=FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment ())
```

[Разбор связанной реализации](symbols-1189.md#sym-1188201)

<a id="sym-1206188"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 118 · prototype

```
size_t FApplePlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188200)

<a id="sym-1206189"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 119 · prototype

```
size_t FApplePlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188199)

<a id="sym-1206190"></a>

## FApplePlatformMemory::GetLLMAllocFunctions

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 122 · prototype

```
bool FApplePlatformMemory::GetLLMAllocFunctions(void * _Nonnull (* _Nonnull & OutAllocFunction)(size_t),void (* _Nonnull & OutFreeFunction)(void *,size_t),int32 & OutAlignment)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188207)

<a id="sym-1206191"></a>

## FApplePlatformMemory::OnLowLevelMemory_Alloc

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 124 · prototype

```
void FApplePlatformMemory::OnLowLevelMemory_Alloc(void const * Pointer,uint64 Size,uint64 Tag)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1189.md#sym-1188210) · [вариант 2](symbols-1189.md#sym-1188212)

<a id="sym-1206192"></a>

## FApplePlatformMemory::OnLowLevelMemory_Free

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 125 · prototype

```
void FApplePlatformMemory::OnLowLevelMemory_Free(void const * Pointer,uint64 Size,uint64 Tag)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1189.md#sym-1188211) · [вариант 2](symbols-1189.md#sym-1188213)

<a id="sym-1206193"></a>

## FApplePlatformMemory::ConfigureDefaultCFAllocator

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 130 · prototype

```
void FApplePlatformMemory::ConfigureDefaultCFAllocator(void)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188182)

Комментарий исходника

```
Setup the current default CFAllocator to use our malloc functions.
```

<a id="sym-1206194"></a>

## FApplePlatformMemory::CanOverallocateVirtualMemory

Source/Runtime/Core/Public/Apple/ApplePlatformMemory.h, строка 132 · prototype

```
bool FApplePlatformMemory::CanOverallocateVirtualMemory()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188214)

<a id="sym-1206195"></a>

## FApplePlatformMisc::PlatformInit

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 44 · prototype

```
void FApplePlatformMisc::PlatformInit()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188246)

<a id="sym-1206196"></a>

## FApplePlatformMisc::PlatformTearDown

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 45 · prototype

```
void FApplePlatformMisc::PlatformTearDown()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188249)

<a id="sym-1206197"></a>

## FApplePlatformMisc::GetEnvironmentVariable

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 47 · prototype

```
FString FApplePlatformMisc::GetEnvironmentVariable(const TCHAR * VariableName)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188218)

<a id="sym-1206198"></a>

## FApplePlatformMisc::IsDebuggerPresent

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 50 · prototype

```
bool FApplePlatformMisc::IsDebuggerPresent()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188216)

<a id="sym-1206199"></a>

## FApplePlatformMisc::MemoryBarrier

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 53 · prototype

```
void FApplePlatformMisc::MemoryBarrier()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188217)

<a id="sym-1206200"></a>

## FApplePlatformMisc::LocalPrint

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 55 · prototype

```
void FApplePlatformMisc::LocalPrint(const TCHAR * Message)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188219)

<a id="sym-1206201"></a>

## FApplePlatformMisc::IsLocalPrintThreadSafe

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 56 · function

```
bool FApplePlatformMisc::IsLocalPrintThreadSafe()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-1206202"></a>

## FApplePlatformMisc::GetSystemErrorMessage

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 57 · prototype

```
const TCHAR * FApplePlatformMisc::GetSystemErrorMessage(TCHAR * OutBuffer,int32 BufferCount,int32 Error)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188220)

<a id="sym-1206203"></a>

## FApplePlatformMisc::GetLastError

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 58 · prototype

```
uint32 FApplePlatformMisc::GetLastError()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188221)

<a id="sym-1206204"></a>

## FApplePlatformMisc::NumberOfCores

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 59 · prototype

```
int32 FApplePlatformMisc::NumberOfCores()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188224)

<a id="sym-1206205"></a>

## FApplePlatformMisc::SupportsMultithreadedFileHandles

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 62 · function

```
bool FApplePlatformMisc::SupportsMultithreadedFileHandles()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–66

```
65 Возвращает false
```

<a id="sym-1206206"></a>

## FApplePlatformMisc::CreateGuid

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 68 · prototype

```
void FApplePlatformMisc::CreateGuid(struct FGuid & Result)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188225)

<a id="sym-1206207"></a>

## FApplePlatformMisc::GetSystemFontBytes

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 69 · prototype

```
TArray<uint8> FApplePlatformMisc::GetSystemFontBytes()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188231)

<a id="sym-1206208"></a>

## FApplePlatformMisc::GetDefaultLocale

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 70 · prototype

```
FString FApplePlatformMisc::GetDefaultLocale()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188222)

<a id="sym-1206209"></a>

## FApplePlatformMisc::GetDefaultLanguage

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 71 · prototype

```
FString FApplePlatformMisc::GetDefaultLanguage()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188223)

<a id="sym-1206210"></a>

## FApplePlatformMisc::GetLocalCurrencyCode

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 72 · prototype

```
FString FApplePlatformMisc::GetLocalCurrencyCode()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188232)

<a id="sym-1206211"></a>

## FApplePlatformMisc::GetLocalCurrencySymbol

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 73 · prototype

```
FString FApplePlatformMisc::GetLocalCurrencySymbol()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188233)

<a id="sym-1206212"></a>

## FApplePlatformMisc::IsOSAtLeastVersion

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 75 · prototype

```
bool FApplePlatformMisc::IsOSAtLeastVersion(const uint32 MacOSVersion[3],const uint32 IOSVersion[3],const uint32 TVOSVersion[3])
```

[Разбор связанной реализации](symbols-1189.md#sym-1188234)

<a id="sym-1206213"></a>

## FApplePlatformMisc::BeginNamedEvent

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 79 · prototype

```
void FApplePlatformMisc::BeginNamedEvent(const struct FColor & Color,const TCHAR * Text)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188236)

Комментарий исходника

```
Override to add Apple features when AppleProfiling is on, otherwise use version on FGenericPlatformMisc.
```

<a id="sym-1206214"></a>

## FApplePlatformMisc::BeginNamedEvent

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 80 · prototype

```
void FApplePlatformMisc::BeginNamedEvent(const struct FColor & Color,const ANSICHAR * Text)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188237)

<a id="sym-1206215"></a>

## FApplePlatformMisc::EndNamedEvent

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 81 · prototype

```
void FApplePlatformMisc::EndNamedEvent()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188238)

<a id="sym-1206216"></a>

## FApplePlatformMisc::CreateAutoreleasePool

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 85 · prototype

```
void * FApplePlatformMisc::CreateAutoreleasePool()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188226)

Комментарий исходника

```
Platform specific
```

<a id="sym-1206217"></a>

## FApplePlatformMisc::ReleaseAutoreleasePool

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 86 · prototype

```
void FApplePlatformMisc::ReleaseAutoreleasePool(void * Pool)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188227)

<a id="sym-1206218"></a>

## FApplePlatformMisc::SetEnvironmentVar

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 88 · prototype

```
void FApplePlatformMisc::SetEnvironmentVar(const TCHAR * InVariableName,const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188235)

<a id="sym-1206219"></a>

## FApplePlatformMisc::GetNetworkConnectionType

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 90 · prototype

```
ENetworkConnectionType FApplePlatformMisc::GetNetworkConnectionType()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188241)

<a id="sym-1206220"></a>

## FApplePlatformMisc::IsDataSavingNetworkConnection

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 91 · prototype

```
bool FApplePlatformMisc::IsDataSavingNetworkConnection()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188242)

<a id="sym-1206221"></a>

## FApplePlatformMisc::HasActiveWiFiConnection

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 92 · prototype

```
bool FApplePlatformMisc::HasActiveWiFiConnection()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188244)

<a id="sym-1206222"></a>

## FApplePlatformMisc::OnNetworkConnectionCharacteristicsChanged

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 111 · prototype

```
TMulticastDelegateRegistration<void (FNetworkConnectionCharacteristics),FDefaultTSDelegateUserPolicy> & FApplePlatformMisc::OnNetworkConnectionCharacteristicsChanged()
```

Комментарий исходника

```
Thread-safe event that is fired from a task-thread.
```

<a id="sym-1206223"></a>

## FApplePlatformMisc::GetNetworkConnectionCharacteristics

Source/Runtime/Core/Public/Apple/ApplePlatformMisc.h, строка 112 · prototype

```
FNetworkConnectionCharacteristics FApplePlatformMisc::GetNetworkConnectionCharacteristics()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188243)

<a id="sym-1206224"></a>

## FApplePlatformProcess::UserDir

Source/Runtime/Core/Public/Apple/ApplePlatformProcess.h, строка 12 · prototype

```
const TCHAR * FApplePlatformProcess::UserDir()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188250)

<a id="sym-1206225"></a>

## FApplePlatformProcess::UserTempDir

Source/Runtime/Core/Public/Apple/ApplePlatformProcess.h, строка 13 · prototype

```
const TCHAR * FApplePlatformProcess::UserTempDir()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188251)

<a id="sym-1206226"></a>

## FApplePlatformProcess::UserSettingsDir

Source/Runtime/Core/Public/Apple/ApplePlatformProcess.h, строка 14 · prototype

```
const TCHAR * FApplePlatformProcess::UserSettingsDir()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188252)

<a id="sym-1206227"></a>

## FApplePlatformProcess::ApplicationSettingsDir

Source/Runtime/Core/Public/Apple/ApplePlatformProcess.h, строка 15 · prototype

```
const TCHAR * FApplePlatformProcess::ApplicationSettingsDir()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188254)

<a id="sym-1206228"></a>

## FApplePlatformProcess::GetApplicationSettingsDir

Source/Runtime/Core/Public/Apple/ApplePlatformProcess.h, строка 16 · prototype

```
FString FApplePlatformProcess::GetApplicationSettingsDir(const ApplicationSettingsContext & Settings)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188255)

<a id="sym-1206229"></a>

## FApplePlatformProcess::UserHomeDir

Source/Runtime/Core/Public/Apple/ApplePlatformProcess.h, строка 19 · prototype

```
const TCHAR * FApplePlatformProcess::UserHomeDir()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188253)

Комментарий исходника

```
Apple specific
```

<a id="sym-1206230"></a>

## FRunnableThreadApple::FRunnableThreadApple

Source/Runtime/Core/Public/Apple/ApplePlatformRunnableThread.h, строка 17 · function

```
FRunnableThreadApple::FRunnableThreadApple()
```

AST · строки 17–20

```
18 Инициализирует — : Pool(NULL)
19 Пустое тело функции.
```

<a id="sym-1206231"></a>

## FRunnableThreadApple::~FRunnableThreadApple

Source/Runtime/Core/Public/Apple/ApplePlatformRunnableThread.h, строка 22 · function

```
FRunnableThreadApple::~FRunnableThreadApple()
```

Передаёт управление FRunnableThreadPThread_DestructorBody без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–26

```
25 Вызывает FRunnableThreadPThread_DestructorBody()
```

<a id="sym-1206232"></a>

## FRunnableThreadApple::PreRun

Source/Runtime/Core/Public/Apple/ApplePlatformRunnableThread.h, строка 32 · function

```
void FRunnableThreadApple::PreRun()
```

AST · строки 32–37

```
35 Записывает в Pool значение FPlatformMisc::CreateAutoreleasePool()
36 Вызывает pthread_setname_np(TCHAR_TO_ANSI(*ThreadName))
```

<a id="sym-1206233"></a>

## FRunnableThreadApple::PostRun

Source/Runtime/Core/Public/Apple/ApplePlatformRunnableThread.h, строка 42 · function

```
void FRunnableThreadApple::PostRun()
```

Передаёт управление FPlatformMisc::ReleaseAutoreleasePool с аргументами Pool. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает FPlatformMisc::ReleaseAutoreleasePool(Pool)
```

<a id="sym-1206234"></a>

## FRunnableThreadApple::GetDefaultStackSize

Source/Runtime/Core/Public/Apple/ApplePlatformRunnableThread.h, строка 47 · function

```
int FRunnableThreadApple::GetDefaultStackSize()
```

Возвращает результат FPlatformMisc::GetDefaultStackSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–51

```
50 Возвращает FPlatformMisc::GetDefaultStackSize()
```

<a id="sym-1206235"></a>

## FRunnableThreadApple::AdjustStackSize

Source/Runtime/Core/Public/Apple/ApplePlatformRunnableThread.h, строка 56 · function

```
uint32 FRunnableThreadApple::AdjustStackSize(uint32 InStackSize)
```

AST · строки 56–67

```
58 Записывает в InStackSize значение FRunnableThreadPThread::AdjustStackSize(InStackSize)
61 Если (InStackSize < GetDefaultStackSize())
63   Записывает в InStackSize значение GetDefaultStackSize()
66 Возвращает InStackSize
```

<a id="sym-1206236"></a>

## FRunnableThreadApple::TranslateThreadPriority

Source/Runtime/Core/Public/Apple/ApplePlatformRunnableThread.h, строка 73 · function

```
int32 FRunnableThreadApple::TranslateThreadPriority(EThreadPriority Priority)
```

AST · строки 73–89

```
76 Выбор ветви — switch (Priority)
79   Ветка TPri_TimeCritical
79     Возвращает 47
80   Ветка TPri_Highest
80     Возвращает 45
81   Ветка TPri_AboveNormal
81     Возвращает 37
82   Ветка TPri_Normal
82     Возвращает 31
83   Ветка TPri_SlightlyBelowNormal
83     Возвращает 30
84   Ветка TPri_BelowNormal
84     Возвращает 25
85   Ветка TPri_Lowest
85     Возвращает 20
86   Ветка TPri_Num
87   Ветка default
87     Вызывает UE_LOGF(LogHAL, Fatal, "Unknown Priority passed to FRunnableThreadApple::TranslateThreadPriority()")
87     Возвращает 31
```

<a id="sym-1206237"></a>

## FApplePlatformStackWalk::ProgramCounterToHumanReadableString

Source/Runtime/Core/Public/Apple/ApplePlatformStackWalk.h, строка 15 · prototype

```
bool FApplePlatformStackWalk::ProgramCounterToHumanReadableString(int32 CurrentCallDepth,uint64 ProgramCounter,ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,FGenericCrashContext * Context=nullptr)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188261)

<a id="sym-1206238"></a>

## FApplePlatformStackWalk::ProgramCounterToSymbolInfo

Source/Runtime/Core/Public/Apple/ApplePlatformStackWalk.h, строка 16 · prototype

```
void FApplePlatformStackWalk::ProgramCounterToSymbolInfo(uint64 ProgramCounter,FProgramCounterSymbolInfo & out_SymbolInfo)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188262)

<a id="sym-1206239"></a>

## FApplePlatformStackWalk::CaptureStackBackTrace

Source/Runtime/Core/Public/Apple/ApplePlatformStackWalk.h, строка 17 · prototype

```
uint32 FApplePlatformStackWalk::CaptureStackBackTrace(uint64 * BackTrace,uint32 MaxDepth,void * Context=nullptr)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188260)

<a id="sym-1206240"></a>

## FApplePlatformStackWalk::CaptureThreadStackBackTrace

Source/Runtime/Core/Public/Apple/ApplePlatformStackWalk.h, строка 18 · prototype

```
uint32 FApplePlatformStackWalk::CaptureThreadStackBackTrace(uint64 ThreadId,uint64 * BackTrace,uint32 MaxDepth,void * Context=nullptr)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188268)

<a id="sym-1206241"></a>

## FApplePlatformStackWalk::ThreadStackWalkAndDump

Source/Runtime/Core/Public/Apple/ApplePlatformStackWalk.h, строка 19 · prototype

```
void FApplePlatformStackWalk::ThreadStackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,uint32 ThreadId)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188267)

<a id="sym-1206242"></a>

## FApplePlatformStackWalk::GetProcessModuleCount

Source/Runtime/Core/Public/Apple/ApplePlatformStackWalk.h, строка 20 · prototype

```
int32 FApplePlatformStackWalk::GetProcessModuleCount()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188263)

<a id="sym-1206243"></a>

## FApplePlatformStackWalk::GetProcessModuleSignatures

Source/Runtime/Core/Public/Apple/ApplePlatformStackWalk.h, строка 21 · prototype

```
int32 FApplePlatformStackWalk::GetProcessModuleSignatures(FStackWalkModuleInfo * ModuleSignatures,const int32 ModuleSignaturesSize)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188264)

<a id="sym-1206244"></a>

## FApplePlatformString::CFStringToTCHAR

Source/Runtime/Core/Public/Apple/ApplePlatformString.h, строка 38 · prototype

```
void FApplePlatformString::CFStringToTCHAR(CFStringRef CFStr,TCHAR * TChar)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188271)

<a id="sym-1206245"></a>

## FApplePlatformString::TCHARToCFString

Source/Runtime/Core/Public/Apple/ApplePlatformString.h, строка 39 · prototype

```
CFStringRef FApplePlatformString::TCHARToCFString(const TCHAR * TChar)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188272)

<a id="sym-1206246"></a>

## FApplePlatformSymbolDatabase::FApplePlatformSymbolDatabase

Source/Runtime/Core/Public/Apple/ApplePlatformSymbolication.h, строка 28 · prototype

```
FApplePlatformSymbolDatabase::FApplePlatformSymbolDatabase()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188273)

<a id="sym-1206247"></a>

## FApplePlatformSymbolDatabase::FApplePlatformSymbolDatabase

Source/Runtime/Core/Public/Apple/ApplePlatformSymbolication.h, строка 29 · prototype

```
FApplePlatformSymbolDatabase::FApplePlatformSymbolDatabase(FApplePlatformSymbolDatabase const & Other)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188274)

<a id="sym-1206248"></a>

## FApplePlatformSymbolDatabase::~FApplePlatformSymbolDatabase

Source/Runtime/Core/Public/Apple/ApplePlatformSymbolication.h, строка 30 · prototype

```
FApplePlatformSymbolDatabase::~FApplePlatformSymbolDatabase()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188275)

<a id="sym-1206249"></a>

## FApplePlatformSymbolDatabase::operator =

Source/Runtime/Core/Public/Apple/ApplePlatformSymbolication.h, строка 31 · prototype

```
FApplePlatformSymbolDatabase & FApplePlatformSymbolDatabase::operator =(FApplePlatformSymbolDatabase const & Other)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188276)

<a id="sym-1206250"></a>

## FApplePlatformSymbolDatabaseKeyFuncs::GetSetKey

Source/Runtime/Core/Public/Apple/ApplePlatformSymbolication.h, строка 49 · function

```
UE_FORCEINLINE_HINT KeyInitType FApplePlatformSymbolDatabaseKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 49–52

```
51 Возвращает Element.GenericDB->Signature
```

<a id="sym-1206251"></a>

## FApplePlatformSymbolDatabaseKeyFuncs::Matches

Source/Runtime/Core/Public/Apple/ApplePlatformSymbolication.h, строка 57 · function

```
UE_FORCEINLINE_HINT bool FApplePlatformSymbolDatabaseKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 57–60

```
59 Возвращает A == B
```

<a id="sym-1206252"></a>

## FApplePlatformSymbolDatabaseKeyFuncs::GetKeyHash

Source/Runtime/Core/Public/Apple/ApplePlatformSymbolication.h, строка 63 · function

```
UE_FORCEINLINE_HINT uint32 FApplePlatformSymbolDatabaseKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает GetTypeHash(Key)
```

<a id="sym-1206253"></a>

## FApplePlatformSymbolication::EnableCoreSymbolication

Source/Runtime/Core/Public/Apple/ApplePlatformSymbolication.h, строка 76 · prototype

```
void FApplePlatformSymbolication::EnableCoreSymbolication(bool const bEnable)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188277)

<a id="sym-1206254"></a>

## FApplePlatformSymbolication::LoadSymbolDatabaseForBinary

Source/Runtime/Core/Public/Apple/ApplePlatformSymbolication.h, строка 81 · prototype

```
bool FApplePlatformSymbolication::LoadSymbolDatabaseForBinary(FString SourceFolder,FString Binary,FString BinarySignature,TOptional<FString> Architecture,FApplePlatformSymbolDatabase & OutDatabase)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188278)

Комментарий исходника

```
@param Architecture Specify the architecture in case of universal binary, if no architecture is given, will try X86_64 then ARM-64
```

<a id="sym-1206255"></a>

## FApplePlatformSymbolication::SaveSymbolDatabaseForBinary

Source/Runtime/Core/Public/Apple/ApplePlatformSymbolication.h, строка 82 · prototype

```
bool FApplePlatformSymbolication::SaveSymbolDatabaseForBinary(FString TargetFolder,FString Name,FString BinarySignature,FApplePlatformSymbolDatabase & Database)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188279)

<a id="sym-1206256"></a>

## FApplePlatformSymbolication::SymbolInfoForStrippedSymbol

Source/Runtime/Core/Public/Apple/ApplePlatformSymbolication.h, строка 84 · prototype

```
bool FApplePlatformSymbolication::SymbolInfoForStrippedSymbol(FApplePlatformSymbolDatabase const & Database,uint64 ProgramCounter,uint64 ModuleOffset,FString ModuleSignature,FProgramCounterSymbolInfo & Info)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188280)

<a id="sym-1206257"></a>

## FApplePlatformSymbolication::SymbolInfoForAddress

Source/Runtime/Core/Public/Apple/ApplePlatformSymbolication.h, строка 86 · prototype

```
bool FApplePlatformSymbolication::SymbolInfoForAddress(uint64 ProgramCounter,FProgramCounterSymbolInfo & Info)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188281)

<a id="sym-1206258"></a>

## FApplePlatformTLS::GetCurrentThreadId

Source/Runtime/Core/Public/Apple/ApplePlatformTLS.h, строка 29 · prototype

```
uint32 FApplePlatformTLS::GetCurrentThreadId(void)
```

Комментарий исходника

```
Returns the currently executing thread's id
```

<a id="sym-1206259"></a>

## FApplePlatformTLS::AllocTlsSlot

Source/Runtime/Core/Public/Apple/ApplePlatformTLS.h, строка 34 · prototype

```
uint32 FApplePlatformTLS::AllocTlsSlot(void)
```

Комментарий исходника

```
Allocates a thread local store slot
```

<a id="sym-1206260"></a>

## FApplePlatformTLS::SetTlsValue

Source/Runtime/Core/Public/Apple/ApplePlatformTLS.h, строка 42 · prototype

```
void FApplePlatformTLS::SetTlsValue(uint32 SlotIndex,void * Value)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188284)

Комментарий исходника

```
Sets a value in the specified TLS slot

@param SlotIndex the TLS index to store it in
@param Value the value to store in the slot
```

<a id="sym-1206261"></a>

## FApplePlatformTLS::GetTlsValue

Source/Runtime/Core/Public/Apple/ApplePlatformTLS.h, строка 49 · prototype

```
void * FApplePlatformTLS::GetTlsValue(uint32 SlotIndex)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188285)

Комментарий исходника

```
Reads the value stored at the specified TLS slot

@return the value stored in the slot
```

<a id="sym-1206262"></a>

## FApplePlatformTLS::FreeTlsSlot

Source/Runtime/Core/Public/Apple/ApplePlatformTLS.h, строка 56 · prototype

```
void FApplePlatformTLS::FreeTlsSlot(uint32 SlotIndex)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188286)

Комментарий исходника

```
Frees a previously allocated TLS slot

@param SlotIndex the TLS index to store it in
```

<a id="sym-1206263"></a>

## FApplePlatformTime::InitTiming

Source/Runtime/Core/Public/Apple/ApplePlatformTime.h, строка 33 · prototype

```
double FApplePlatformTime::InitTiming()
```

Реализация для этой записи пока не установлена.

<a id="sym-1206264"></a>

## FApplePlatformTime::Seconds

Source/Runtime/Core/Public/Apple/ApplePlatformTime.h, строка 35 · prototype

```
double FApplePlatformTime::Seconds()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188289)

<a id="sym-1206265"></a>

## FApplePlatformTime::Cycles

Source/Runtime/Core/Public/Apple/ApplePlatformTime.h, строка 37 · prototype

```
uint32 FApplePlatformTime::Cycles()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188290)

<a id="sym-1206266"></a>

## FApplePlatformTime::Cycles64

Source/Runtime/Core/Public/Apple/ApplePlatformTime.h, строка 39 · prototype

```
uint64 FApplePlatformTime::Cycles64()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188291)

<a id="sym-1206267"></a>

## FApplePlatformTime::GetCPUTime

Source/Runtime/Core/Public/Apple/ApplePlatformTime.h, строка 41 · prototype

```
FCPUTime FApplePlatformTime::GetCPUTime()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188292)

<a id="sym-1206268"></a>

## FApplePlatformTime::GetSecondsTimeOffset

Source/Runtime/Core/Public/Apple/ApplePlatformTime.h, строка 43 · function

```
double FApplePlatformTime::GetSecondsTimeOffset()
```

AST · строки 43–46

```
45 Возвращает 16777216.0
```

<a id="sym-1206269"></a>

## UE::FAppleRecursiveMutex::FAppleRecursiveMutex

Source/Runtime/Core/Public/Apple/AppleRecursiveMutex.h, строка 35 · prototype

```
UE::FAppleRecursiveMutex::FAppleRecursiveMutex()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206270"></a>

## UE::FAppleRecursiveMutex::FAppleRecursiveMutex

Source/Runtime/Core/Public/Apple/AppleRecursiveMutex.h, строка 37 · prototype

```
UE::FAppleRecursiveMutex::FAppleRecursiveMutex(const FAppleRecursiveMutex &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206271"></a>

## UE::FAppleRecursiveMutex::operator =

Source/Runtime/Core/Public/Apple/AppleRecursiveMutex.h, строка 38 · prototype

```
FAppleRecursiveMutex & UE::FAppleRecursiveMutex::operator =(const FAppleRecursiveMutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1206272"></a>

## UE::FAppleRecursiveMutex::Lock

Source/Runtime/Core/Public/Apple/AppleRecursiveMutex.h, строка 40 · function

```
UE_FORCEINLINE_HINT void UE::FAppleRecursiveMutex::Lock()
```

AST · строки 40–50

```
42 Объявляет — const uint32 CurrentThreadId = (uint32)pthread_mach_thread_np(pthread_self());
44 Если (ThreadId.load(std::memory_order_relaxed) != CurrentThreadId)
46   Вызывает Private::LockWithFlags(&Mutex, OS_UNFAIR_LOCK_FLAG_ADAPTIVE_SPIN)
47   Вызывает ThreadId.store(CurrentThreadId, std::memory_order_relaxed)
49 Операция — ++LockCount
```

<a id="sym-1206273"></a>

## UE::FAppleRecursiveMutex::TryLock

Source/Runtime/Core/Public/Apple/AppleRecursiveMutex.h, строка 52 · function

```
UE_FORCEINLINE_HINT bool UE::FAppleRecursiveMutex::TryLock()
```

AST · строки 52–70

```
54 Объявляет — const uint32 CurrentThreadId = (uint32)pthread_mach_thread_np(pthread_self());
56 Если (ThreadId.load(std::memory_order_relaxed) == CurrentThreadId)
58   Операция — ++LockCount
59   Возвращает true
62 Если (os_unfair_lock_trylock(&Mutex))
64   Вызывает ThreadId.store(CurrentThreadId, std::memory_order_relaxed)
65   Операция — ++LockCount
66   Возвращает true
69 Возвращает false
```

<a id="sym-1206274"></a>

## UE::FAppleRecursiveMutex::Unlock

Source/Runtime/Core/Public/Apple/AppleRecursiveMutex.h, строка 72 · function

```
UE_FORCEINLINE_HINT void UE::FAppleRecursiveMutex::Unlock()
```

AST · строки 72–79

```
74 Если ((--LockCount) == 0)
76   Вызывает ThreadId.store(0, std::memory_order_relaxed)
77   Вызывает os_unfair_lock_unlock(&Mutex)
```

<a id="sym-1206275"></a>

## FAppleStringUtils::ConvertToNSString

Source/Runtime/Core/Public/Apple/AppleStringUtils.h, строка 38 · prototype

```
NSString * FAppleStringUtils::ConvertToNSString(const FString & InString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1206276"></a>

## FAppleStringUtils::ConvertToFString

Source/Runtime/Core/Public/Apple/AppleStringUtils.h, строка 39 · prototype

```
FString FAppleStringUtils::ConvertToFString(const NSString * InNSString)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188296)

<a id="sym-1206277"></a>

## TCFRef::TCFRef

Source/Runtime/Core/Public/Apple/CFRef.h, строка 48 · function

```
TCFRef::TCFRef()
```

AST · строки 48–51

```
49 Инициализирует — : Ref(nullptr)
50 Пустое тело функции.
```

<a id="sym-1206278"></a>

## TCFRef::TCFRef

Source/Runtime/Core/Public/Apple/CFRef.h, строка 58 · function

```
TCFRef::TCFRef(CFRefType InRef)
```

AST · строки 58–61

```
59 Инициализирует — : Ref(InRef)
60 Пустое тело функции.
```

<a id="sym-1206279"></a>

## TCFRef::TCFRef

Source/Runtime/Core/Public/Apple/CFRef.h, строка 68 · function

```
TCFRef::TCFRef(const TCFRef & Other)
```

AST · строки 68–72

```
70 Вызывает CFRetain(Other.Ref)
71 Записывает в Ref значение Other.Ref
```

<a id="sym-1206280"></a>

## TCFRef::TCFRef

Source/Runtime/Core/Public/Apple/CFRef.h, строка 79 · function

```
TCFRef::TCFRef(TCFRef && Other)
```

AST · строки 79–83

```
81 Записывает в Ref значение Other.Ref
82 Записывает в Other.Ref значение nullptr
```

<a id="sym-1206281"></a>

## TCFRef::~TCFRef

Source/Runtime/Core/Public/Apple/CFRef.h, строка 88 · function

```
TCFRef::~TCFRef()
```

AST · строки 88–94

```
90 Если (Ref)
92   Вызывает CFRelease(Ref)
```

<a id="sym-1206282"></a>

## TCFRef::operator =

Source/Runtime/Core/Public/Apple/CFRef.h, строка 101 · function

```
TCFRef & TCFRef::operator =(const TCFRef & Other)
```

Границы Ctags · строки 101–113

```
103 Если (this != &Other)
105   Если (Ref != nullptr)
107     Вызывает CFRelease(Ref)
109   Вызывает CFRetain(Other.Ref)
110   Записывает в Ref значение Other.Ref
112 Возвращает *this
```

<a id="sym-1206283"></a>

## TCFRef::operator =

Source/Runtime/Core/Public/Apple/CFRef.h, строка 120 · function

```
TCFRef & TCFRef::operator =(TCFRef && Other)
```

Границы Ctags · строки 120–132

```
122 Если (this != &Other)
124   Если (Ref)
126     Вызывает CFRelease(Ref)
128   Записывает в Ref значение Other.Ref
129   Записывает в Other.Ref значение nullptr
131 Возвращает *this
```

<a id="sym-1206284"></a>

## TCFRef::GetForAssignment

Source/Runtime/Core/Public/Apple/CFRef.h, строка 140 · function

```
CFRefType * TCFRef::GetForAssignment()
```

AST · строки 140–148

```
142 Если (Ref != nullptr)
144   Вызывает CFRelease(Ref)
145   Записывает в Ref значение nullptr
147 Возвращает &Ref
```

<a id="sym-1206285"></a>

## TCFRef::operator bool

Source/Runtime/Core/Public/Apple/CFRef.h, строка 155 · function

```
TCFRef::operator bool() const
```

Результат определяет оператор != для левого операнда Ref и правого операнда nullptr.

Границы Ctags · строки 155–158

```
157 Возвращает Ref != nullptr
```

<a id="sym-1206286"></a>

## TCFRef::operator CFRefType

Source/Runtime/Core/Public/Apple/CFRef.h, строка 165 · function

```
TCFRef::operator CFRefType() const
```

Границы Ctags · строки 165–168

```
167 Возвращает Ref
```

<a id="sym-1206287"></a>

## TCFRef::operator typename UE4CFRef_Private::TTollFreeBridgeType<T>::Type

Source/Runtime/Core/Public/Apple/CFRef.h, строка 177 · function

```
TCFRef::operator typename UE4CFRef_Private::TTollFreeBridgeType<T>::Type() const
```

Границы Ctags · строки 177–180

```
179 Возвращает static_cast<typename UE4CFRef_Private::TTollFreeBridgeType<T>::Type>(Ref)
```

<a id="sym-1206288"></a>

## FScopeAutoreleasePool::FScopeAutoreleasePool

Source/Runtime/Core/Public/Apple/ScopeAutoreleasePool.h, строка 14 · function

```
FScopeAutoreleasePool::FScopeAutoreleasePool()
```

AST с фрагментами · строки 14–17

```
16 Операция — Pool
16 Фрагмент с неоднозначным синтаксисом — = [[NSAutoreleasePool alloc] init]
```

<a id="sym-1206289"></a>

## FScopeAutoreleasePool::~FScopeAutoreleasePool

Source/Runtime/Core/Public/Apple/ScopeAutoreleasePool.h, строка 19 · function

```
FScopeAutoreleasePool::~FScopeAutoreleasePool()
```

AST с фрагментами · строки 19–22

```
21 Фрагмент с неоднозначным синтаксисом — [Pool release]
21 Операция — ;
```

<a id="sym-1206290"></a>

## SetPromise

Source/Runtime/Core/Public/Async/Async.h, строка 61 · function

```
void SetPromise(TPromise<ResultType> & Promise,CallableType && Callable)
```

AST · строки 61–64

```
63 Вызывает Promise.SetValue(Forward<CallableType>(Callable)())
```

<a id="sym-1206291"></a>

## SetPromise

Source/Runtime/Core/Public/Async/Async.h, строка 67 · function

```
void SetPromise(TPromise<void> & Promise,CallableType && Callable)
```

AST · строки 67–71

```
69 Вызывает Forward<CallableType>(Callable)()
70 Вызывает Promise.SetValue()
```

<a id="sym-1206292"></a>

## FAsyncGraphTaskBase::GetStatId

Source/Runtime/Core/Public/Async/Async.h, строка 85 · function

```
TStatId FAsyncGraphTaskBase::GetStatId() const
```

Возвращает результат GET_STATID с аргументами STAT_TaskGraph_OtherTasks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает GET_STATID(STAT_TaskGraph_OtherTasks)
```

<a id="sym-1206293"></a>

## FAsyncGraphTaskBase::GetSubsequentsMode

Source/Runtime/Core/Public/Async/Async.h, строка 95 · function

```
ESubsequentsMode::Type FAsyncGraphTaskBase::GetSubsequentsMode()
```

AST · строки 95–98

```
97 Возвращает ESubsequentsMode::FireAndForget
```

<a id="sym-1206294"></a>

## TAsyncGraphTask::TAsyncGraphTask

Source/Runtime/Core/Public/Async/Async.h, строка 117 · function

```
TAsyncGraphTask::TAsyncGraphTask(TUniqueFunction<ResultType ()> && InFunction,TPromise<ResultType> && InPromise,ENamedThreads::Type InDesiredThread=ENamedThreads::AnyThread)
```

AST · строки 117–121

```
118 Инициализирует — : Function(MoveTemp(InFunction)) , Promise(MoveTemp(InPromise)) , DesiredThread(InDesiredThread)
121 Пустое тело функции.
```

<a id="sym-1206295"></a>

## TAsyncGraphTask::DoTask

Source/Runtime/Core/Public/Async/Async.h, строка 131 · function

```
void TAsyncGraphTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление SetPromise с аргументами Promise, Function. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает SetPromise(Promise, Function)
```

<a id="sym-1206296"></a>

## TAsyncGraphTask::GetDesiredThread

Source/Runtime/Core/Public/Async/Async.h, строка 141 · function

```
ENamedThreads::Type TAsyncGraphTask::GetDesiredThread()
```

AST · строки 141–144

```
143 Возвращает DesiredThread
```

<a id="sym-1206297"></a>

## TAsyncGraphTask::GetFuture

Source/Runtime/Core/Public/Async/Async.h, строка 151 · function

```
TFuture<ResultType> TAsyncGraphTask::GetFuture()
```

Возвращает результат Promise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает Promise.GetFuture()
```

<a id="sym-1206298"></a>

## TAsyncRunnable::TAsyncRunnable

Source/Runtime/Core/Public/Async/Async.h, строка 185 · function

```
TAsyncRunnable::TAsyncRunnable(TUniqueFunction<ResultType ()> && InFunction,TPromise<ResultType> && InPromise,TFuture<FRunnableThread * > && InThreadFuture)
```

AST · строки 185–189

```
186 Инициализирует — : Function(MoveTemp(InFunction)) , Promise(MoveTemp(InPromise)) , ThreadFuture(MoveTemp(InThreadFuture))
189 Пустое тело функции.
```

<a id="sym-1206299"></a>

## TAsyncRunnable::Run

Source/Runtime/Core/Public/Async/Async.h, строка 195 · prototype

```
uint32 TAsyncRunnable::Run()
```

[Разбор связанной реализации](symbols-1207.md#sym-1206309)

<a id="sym-1206300"></a>

## TAsyncQueuedWork::TAsyncQueuedWork

Source/Runtime/Core/Public/Async/Async.h, строка 225 · function

```
TAsyncQueuedWork::TAsyncQueuedWork(TUniqueFunction<ResultType ()> && InFunction,TPromise<ResultType> && InPromise)
```

AST · строки 225–228

```
226 Инициализирует — : Function(MoveTemp(InFunction)) , Promise(MoveTemp(InPromise))
228 Пустое тело функции.
```

<a id="sym-1206301"></a>

## TAsyncQueuedWork::DoThreadedWork

Source/Runtime/Core/Public/Async/Async.h, строка 234 · function

```
void TAsyncQueuedWork::DoThreadedWork()
```

AST · строки 234–238

```
236 Вызывает SetPromise(Promise, Function)
237 Операция — delete this
```

<a id="sym-1206302"></a>

## TAsyncQueuedWork::Abandon

Source/Runtime/Core/Public/Async/Async.h, строка 240 · function

```
void TAsyncQueuedWork::Abandon()
```

AST · строки 240–243

```
241 Пустое тело функции.
```

<a id="sym-1206303"></a>

## FAsyncThreadIndex::GetNext

Source/Runtime/Core/Public/Async/Async.h, строка 260 · prototype

```
int32 FAsyncThreadIndex::GetNext()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188300)

<a id="sym-1206304"></a>

## Async

Source/Runtime/Core/Public/Async/Async.h, строка 299 · function

```
TFuture<decltype(Forward<CallableType> (Callable)()) > Async(EAsyncExecution Execution,CallableType && Callable,TUniqueFunction<void ()> CompletionCallback=nullptr)
```

AST · строки 299–395

```
301 Операция — using ResultType = decltype(Forward<CallableType>(Callable)());
302 Объявляет — TUniqueFunction<ResultType()> Function(Forward<CallableType>(Callable));
303 Объявляет — TPromise<ResultType> Promise(MoveTemp(CompletionCallback));
304 Объявляет — TFuture<ResultType> Future = Promise.GetFuture();
306 Выбор ветви — switch (Execution)
308   Ветка EAsyncExecution::TaskGraphMainThread
310   Ветка EAsyncExecution::TaskGraph
312     Вызывает TGraphTask<TAsyncGraphTask<ResultType>>::CreateTask().ConstructAndDispatchWhenReady(MoveTemp(Function), MoveTemp(Promise), Execution == EAsyncExecution::TaskGraph ? ENamedThreads::AnyThread : ENamedThreads::GameThread)
314     Выходит из ближайшего цикла или switch — break;
315   Ветка EAsyncExecution::TaskGraphMainTick
316     Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("Async_TaskGraphMainTick"), 0.0f, [Function = MoveTemp(Function), Promise = MoveTemp(Promise)](float) mutable { SetPromise(Promise, Function); return false; } )
323     Выходит из ближайшего цикла или switch — break;
324   Ветка EAsyncExecution::Thread
325     Если (FPlatformProcess::SupportsMultithreading())
327       Объявляет — TPromise<FRunnableThread*> ThreadPromise;
328       Объявляет — TAsyncRunnable<ResultType>* Runnable = new TAsyncRunnable<ResultType>(MoveTemp(Function), MoveTemp(Promise), ThreadPromise.GetFuture());
330       Объявляет — const FString TAsyncThreadName = FString::Printf(TEXT("TAsync %d"), FAsyncThreadIndex::GetNext());
331       Объявляет — FRunnableThread* RunnableThread = FRunnableThread::Create(Runnable, *TAsyncThreadName);
333       Вызывает check(RunnableThread != nullptr)
334       Вызывает check(RunnableThread->GetThreadType() == FRunnableThread::ThreadType::Real)
336       Вызывает ThreadPromise.SetValue(RunnableThread)
338     Иначе
340       Вызывает SetPromise(Promise, Function)
342     Выходит из ближайшего цикла или switch — break;
344   Ветка EAsyncExecution::ThreadIfForkSafe
345     Если (FPlatformProcess::SupportsMultithreading() || FForkProcessHelper::IsForkedMultithreadInstance())
347       Объявляет — TPromise<FRunnableThread*> ThreadPromise;
348       Объявляет — TAsyncRunnable<ResultType>* Runnable = new TAsyncRunnable<ResultType>(MoveTemp(Function), MoveTemp(Promise), ThreadPromise.GetFuture());
350       Объявляет — const FString TAsyncThreadName = FString::Printf(TEXT("TAsync %d"), FAsyncThreadIndex::GetNext());
351       Объявляет — FRunnableThread* RunnableThread = FForkProcessHelper::CreateForkableThread(Runnable, *TAsyncThreadName);
353       Вызывает check(RunnableThread != nullptr)
354       Вызывает check(RunnableThread->GetThreadType() == FRunnableThread::ThreadType::Real)
356       Вызывает ThreadPromise.SetValue(RunnableThread)
358     Иначе
360       Вызывает SetPromise(Promise, Function)
362     Выходит из ближайшего цикла или switch — break;
364   Ветка EAsyncExecution::ThreadPool
365     Если (FPlatformProcess::SupportsMultithreading())
367       Вызывает check(GThreadPool != nullptr)
368       Вызывает GThreadPool->AddQueuedWork(new TAsyncQueuedWork<ResultType>(MoveTemp(Function), MoveTemp(Promise)))
370     Иначе
372       Вызывает SetPromise(Promise, Function)
374     Выходит из ближайшего цикла или switch — break;
376   Ветка препроцессора — #if WITH_EDITOR
377     Ветка EAsyncExecution::LargeThreadPool
378       Если (FPlatformProcess::SupportsMultithreading())
380         Вызывает check(GLargeThreadPool != nullptr)
381         Вызывает GLargeThreadPool->AddQueuedWork(new TAsyncQueuedWork<ResultType>(MoveTemp(Function), MoveTemp(Promise)))
383       Иначе
385         Вызывает SetPromise(Promise, Function)
387       Выходит из ближайшего цикла или switch — break;
390   Ветка default
391     Вызывает check(false)
394 Возвращает MoveTemp(Future)
```

<a id="sym-1206305"></a>

## Async::__anone7f4c7bf0102

Source/Runtime/Core/Public/Async/Async.h, строка 318 · function

```
Async::__anone7f4c7bf0102(float)
```

Лямбда AST · строки 318–321

```
317 Захват лямбды — [Function = MoveTemp(Function), Promise = MoveTemp(Promise)]
319 Вызывает SetPromise(Promise, Function)
320 Возвращает false
```

<a id="sym-1206306"></a>

## AsyncPool

Source/Runtime/Core/Public/Async/Async.h, строка 407 · function

```
TFuture<decltype(Forward<CallableType> (Callable)()) > AsyncPool(FQueuedThreadPool & ThreadPool,CallableType && Callable,TUniqueFunction<void ()> CompletionCallback=nullptr,EQueuedWorkPriority InQueuedWorkPriority=EQueuedWorkPriority::Normal)
```

AST · строки 407–417

```
409 Операция — using ResultType = decltype(Forward<CallableType>(Callable)());
410 Объявляет — TUniqueFunction<ResultType()> Function(Forward<CallableType>(Callable));
411 Объявляет — TPromise<ResultType> Promise(MoveTemp(CompletionCallback));
412 Объявляет — TFuture<ResultType> Future = Promise.GetFuture();
414 Вызывает ThreadPool.AddQueuedWork(new TAsyncQueuedWork<ResultType>(MoveTemp(Function), MoveTemp(Promise)), InQueuedWorkPriority)
416 Возвращает MoveTemp(Future)
```

<a id="sym-1206307"></a>

## AsyncThread

Source/Runtime/Core/Public/Async/Async.h, строка 430 · function

```
TFuture<decltype(Forward<CallableType> (Callable)()) > AsyncThread(CallableType && Callable,uint32 StackSize=0,EThreadPriority ThreadPri=TPri_Normal,TUniqueFunction<void ()> CompletionCallback=nullptr)
```

AST · строки 430–455

```
432 Операция — using ResultType = decltype(Forward<CallableType>(Callable)());
433 Объявляет — TUniqueFunction<ResultType()> Function(Forward<CallableType>(Callable));
434 Объявляет — TPromise<ResultType> Promise(MoveTemp(CompletionCallback));
435 Объявляет — TFuture<ResultType> Future = Promise.GetFuture();
437 Если (FPlatformProcess::SupportsMultithreading())
439   Объявляет — TPromise<FRunnableThread*> ThreadPromise;
440   Объявляет — TAsyncRunnable<ResultType>* Runnable = new TAsyncRunnable<ResultType>(MoveTemp(Function), MoveTemp(Promise), ThreadPromise.GetFuture());
442   Объявляет — const FString TAsyncThreadName = FString::Printf(TEXT("TAsyncThread %d"), FAsyncThreadIndex::GetNext());
443   Объявляет — FRunnableThread* RunnableThread = FRunnableThread::Create(Runnable, *TAsyncThreadName, StackSize, ThreadPri);
445   Вызывает check(RunnableThread != nullptr)
447   Вызывает ThreadPromise.SetValue(RunnableThread)
449 Иначе
451   Вызывает SetPromise(Promise, Function)
454 Возвращает MoveTemp(Future)
```

<a id="sym-1206308"></a>

## AsyncTask

Source/Runtime/Core/Public/Async/Async.h, строка 463 · prototype

```
void AsyncTask(ENamedThreads::Type Thread,TUniqueFunction<void ()> Function)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188301)

Комментарий исходника

```
Convenience function for executing code asynchronously on the Task Graph.

@param Thread The name of the thread to run on.
@param Function The function to execute.
```

<a id="sym-1206309"></a>

## TAsyncRunnable::Run

Source/Runtime/Core/Public/Async/Async.h, строка 469 · function

```
uint32 TAsyncRunnable::Run()
```

AST · строки 469–482

```
471 Вызывает SetPromise(Promise, Function)
472 Объявляет — FRunnableThread* Thread = ThreadFuture.Get();
475 Вызывает Async(EAsyncExecution::TaskGraph, [Thread, this]() { delete Thread; delete this; } )
481 Возвращает 0
```

<a id="sym-1206310"></a>

## TAsyncRunnable::Run::__anone7f4c7bf0202

Source/Runtime/Core/Public/Async/Async.h, строка 475 · function

```
TAsyncRunnable::Run::__anone7f4c7bf0202()
```

Лямбда AST · строки 475–478

```
475 Захват лямбды — [Thread, this]
476 Операция — delete Thread
477 Операция — delete this
```

<a id="sym-1206311"></a>

## IAsyncReadRequestFixLayout::~IAsyncReadRequestFixLayout

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 27 · prototype

```
IAsyncReadRequestFixLayout::~IAsyncReadRequestFixLayout()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206312"></a>

## IAsyncReadRequest::IAsyncReadRequest

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 47 · function

```
IAsyncReadRequest::IAsyncReadRequest(FAsyncFileCallBack * InCallback,bool bInSizeRequest,uint8 * UserSuppliedMemory)
```

AST · строки 47–66

```
48 Инициализирует — : bSizeRequest(bInSizeRequest) , bUserSuppliedMemory(!!UserSuppliedMemory)
51 Если (InCallback)
53   Записывает в Callback значение *InCallback
55 Если (bSizeRequest)
57   Записывает в Size значение -1
58   Вызывает check(!UserSuppliedMemory && !bUserSuppliedMemory)
60 Иначе
62   Записывает в Memory значение UserSuppliedMemory
63   Вызывает check((!!Memory) == bUserSuppliedMemory)
65 Вызывает INC_DWORD_STAT(STAT_AsyncFileRequests)
```

<a id="sym-1206313"></a>

## IAsyncReadRequest::~IAsyncReadRequest

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 69 · function

```
IAsyncReadRequest::~IAsyncReadRequest()
```

AST · строки 69–76

```
72 Вызывает UE_CLOGF(!(bCompleteAndCallbackCalled.load(std::memory_order_relaxed) && (bSizeRequest || !Memory)), LogHAL, Fatal, "IAsyncReadRequests must not be deleted until they are completed." )
75 Вызывает DEC_DWORD_STAT(STAT_AsyncFileRequests)
```

<a id="sym-1206314"></a>

## IAsyncReadRequest::PollCompletion

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 82 · function

```
UE_FORCEINLINE_HINT bool IAsyncReadRequest::PollCompletion()
```

AST · строки 82–95

```
85 Если (bCompleteAndCallbackCalled.load(std::memory_order_relaxed))
91   Возвращает bCompleteAndCallbackCalled.load(std::memory_order_acquire)
94 Возвращает false
```

<a id="sym-1206315"></a>

## IAsyncReadRequest::WaitCompletion

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 102 · function

```
bool IAsyncReadRequest::WaitCompletion(float TimeLimitSeconds=0.0f)
```

AST · строки 102–110

```
104 Если (PollCompletion())
106   Возвращает true
108 Вызывает WaitCompletionImpl(TimeLimitSeconds)
109 Возвращает PollCompletion()
```

<a id="sym-1206316"></a>

## IAsyncReadRequest::EnsureCompletion

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 116 · function

```
void IAsyncReadRequest::EnsureCompletion()
```

Передаёт управление WaitCompletionImpl с аргументами 0.0f. Сам вызов записан как отдельная инструкция.

AST · строки 116–123

```
122 Вызывает WaitCompletionImpl(0.0f)
```

<a id="sym-1206317"></a>

## IAsyncReadRequest::Cancel

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 126 · function

```
void IAsyncReadRequest::Cancel()
```

AST · строки 126–138

```
128 Если (!bCanceled.load(std::memory_order_relaxed))
130   Вызывает bCanceled.store(true, std::memory_order_release)
131   Вызывает bDataIsReady.store(true, std::memory_order_release)
133   Если (!PollCompletion())
135     Возвращает CancelImpl()
```

<a id="sym-1206318"></a>

## IAsyncReadRequest::GetSizeResults

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 144 · function

```
int64 IAsyncReadRequest::GetSizeResults()
```

AST · строки 144–148

```
146 Вызывает check(bDataIsReady.load(std::memory_order_relaxed) && bSizeRequest)
147 Возвращает bCanceled.load(std::memory_order_relaxed) ? -1 : Size
```

<a id="sym-1206319"></a>

## IAsyncReadRequest::GetReadResults

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 154 · function

```
uint8 * IAsyncReadRequest::GetReadResults()
```

AST · строки 154–172

```
156 Вызывает check(bDataIsReady.load(std::memory_order_relaxed) && !bSizeRequest)
157 Объявляет — uint8* Result = Memory;
158 Если (bCanceled.load(std::memory_order_relaxed) && Result)
160   Записывает в Result значение nullptr
162 Иначе
164   Если (Memory && !bUserSuppliedMemory)
166     Вызывает ReleaseMemoryOwnershipImpl()
169   Записывает в Memory значение nullptr
171 Возвращает Result
```

<a id="sym-1206320"></a>

## IAsyncReadRequest::WaitCompletionImpl

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 180 · prototype

```
void IAsyncReadRequest::WaitCompletionImpl(float TimeLimitSeconds)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1206321"></a>

## IAsyncReadRequest::CancelImpl

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 183 · prototype

```
void IAsyncReadRequest::CancelImpl()
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1206322"></a>

## IAsyncReadRequest::ReleaseMemoryOwnershipImpl

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 190 · prototype

```
void IAsyncReadRequest::ReleaseMemoryOwnershipImpl()
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1206323"></a>

## IAsyncReadRequest::SetDataComplete

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 192 · function

```
void IAsyncReadRequest::SetDataComplete()
```

AST · строки 192–199

```
194 Вызывает bDataIsReady.store(true, std::memory_order_release)
195 Если (Callback)
197   Вызывает Callback(bCanceled.load(std::memory_order_relaxed), this)
```

<a id="sym-1206324"></a>

## IAsyncReadRequest::SetAllComplete

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 201 · function

```
void IAsyncReadRequest::SetAllComplete()
```

Передаёт управление bCompleteAndCallbackCalled.store с аргументами true, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает bCompleteAndCallbackCalled.store(true, std::memory_order_release)
```

<a id="sym-1206325"></a>

## IAsyncReadRequest::SetComplete

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 206 · function

```
void IAsyncReadRequest::SetComplete()
```

AST · строки 206–210

```
208 Вызывает SetDataComplete()
209 Вызывает SetAllComplete()
```

<a id="sym-1206326"></a>

## IAsyncReadFileHandle::IAsyncReadFileHandle

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 216 · function

```
IAsyncReadFileHandle::IAsyncReadFileHandle()
```

Передаёт управление INC_DWORD_STAT с аргументами STAT_AsyncFileHandles. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает INC_DWORD_STAT(STAT_AsyncFileHandles)
```

<a id="sym-1206327"></a>

## IAsyncReadFileHandle::~IAsyncReadFileHandle

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 221 · function

```
IAsyncReadFileHandle::~IAsyncReadFileHandle()
```

Передаёт управление DEC_DWORD_STAT с аргументами STAT_AsyncFileHandles. Сам вызов записан как отдельная инструкция.

AST · строки 221–224

```
223 Вызывает DEC_DWORD_STAT(STAT_AsyncFileHandles)
```

<a id="sym-1206328"></a>

## IAsyncReadFileHandle::SizeRequest

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 231 · prototype

```
IAsyncReadRequest * IAsyncReadFileHandle::SizeRequest(FAsyncFileCallBack * CompleteCallback=nullptr)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1206329"></a>

## IAsyncReadFileHandle::ReadRequest

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 241 · prototype

```
IAsyncReadRequest * IAsyncReadFileHandle::ReadRequest(int64 Offset,int64 BytesToRead,EAsyncIOPriorityAndFlags PriorityAndFlags=AIOP_Normal,FAsyncFileCallBack * CompleteCallback=nullptr,uint8 * UserSuppliedMemory=nullptr)
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1206330"></a>

## IAsyncReadFileHandle::UsesCache

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 244 · function

```
bool IAsyncReadFileHandle::UsesCache()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 244–247

```
246 Возвращает true
```

<a id="sym-1206331"></a>

## IAsyncReadFileHandle::ShrinkHandleBuffers

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 250 · function

```
void IAsyncReadFileHandle::ShrinkHandleBuffers()
```

AST · строки 250–251

```
251 Пустое тело функции.
```

<a id="sym-1206332"></a>

## IAsyncReadFileHandle::IAsyncReadFileHandle

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 254 · prototype

```
IAsyncReadFileHandle::IAsyncReadFileHandle(const IAsyncReadFileHandle &)
```

Явное объявление · строки 254–254

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206333"></a>

## IAsyncReadFileHandle::operator =

Source/Runtime/Core/Public/Async/AsyncFileHandle.h, строка 255 · prototype

```
IAsyncReadFileHandle & IAsyncReadFileHandle::operator =(const IAsyncReadFileHandle &)
```

Явное объявление · строки 255–255

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206334"></a>

## FAsyncReadRequestNull::FAsyncReadRequestNull

Source/Runtime/Core/Public/Async/AsyncFileHandleNull.h, строка 15 · function

```
FAsyncReadRequestNull::FAsyncReadRequestNull(FAsyncFileCallBack * InCallback,bool bInSizeRequest)
```

AST · строки 15–20

```
16 Инициализирует — : IAsyncReadRequest(InCallback, bInSizeRequest, nullptr /* UserSuppliedMemory */)
18 Записывает в bCanceled значение true
19 Вызывает SetComplete()
```

<a id="sym-1206335"></a>

## FAsyncReadRequestNull::WaitCompletionImpl

Source/Runtime/Core/Public/Async/AsyncFileHandleNull.h, строка 23 · function

```
void FAsyncReadRequestNull::WaitCompletionImpl(float TimeLimitSeconds)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1206336"></a>

## FAsyncReadRequestNull::CancelImpl

Source/Runtime/Core/Public/Async/AsyncFileHandleNull.h, строка 27 · function

```
void FAsyncReadRequestNull::CancelImpl()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1206337"></a>

## FAsyncReadRequestNull::ReleaseMemoryOwnershipImpl

Source/Runtime/Core/Public/Async/AsyncFileHandleNull.h, строка 31 · function

```
void FAsyncReadRequestNull::ReleaseMemoryOwnershipImpl()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1206338"></a>

## FAsyncReadFileHandleNull::SizeRequest

Source/Runtime/Core/Public/Async/AsyncFileHandleNull.h, строка 45 · function

```
IAsyncReadRequest * FAsyncReadFileHandleNull::SizeRequest(FAsyncFileCallBack * CompleteCallback=nullptr)
```

AST · строки 45–48

```
47 Возвращает new FAsyncReadRequestNull(CompleteCallback, true /* bInSizeRequest */)
```

<a id="sym-1206339"></a>

## FAsyncReadFileHandleNull::ReadRequest

Source/Runtime/Core/Public/Async/AsyncFileHandleNull.h, строка 50 · function

```
IAsyncReadRequest * FAsyncReadFileHandleNull::ReadRequest(int64 Offset,int64 BytesToRead,EAsyncIOPriorityAndFlags PriorityAndFlags=AIOP_Normal,FAsyncFileCallBack * CompleteCallback=nullptr,uint8 * UserSuppliedMemory=nullptr)
```

AST · строки 50–55

```
54 Возвращает new FAsyncReadRequestNull(CompleteCallback, false /* bInSizeRequest */)
```

<a id="sym-1206340"></a>

## FAsyncReadFileHandleNull::UsesCache

Source/Runtime/Core/Public/Async/AsyncFileHandleNull.h, строка 57 · function

```
bool FAsyncReadFileHandleNull::UsesCache()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–60

```
59 Возвращает false
```

<a id="sym-1206341"></a>

## TAsyncResult::TAsyncResult

Source/Runtime/Core/Public/Async/AsyncResult.h, строка 22 · function

```
TAsyncResult::TAsyncResult()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1206342"></a>

## TAsyncResult::TAsyncResult

Source/Runtime/Core/Public/Async/AsyncResult.h, строка 33 · function

```
TAsyncResult::TAsyncResult(const ArgType & Result)
```

AST · строки 33–38

```
35 Объявляет — TPromise<ResultType> Promise;
36 Вызывает Promise.SetValue(Result)
37 Записывает в Future значение Promise.GetFuture()
```

<a id="sym-1206343"></a>

## TAsyncResult::TAsyncResult

Source/Runtime/Core/Public/Async/AsyncResult.h, строка 47 · function

```
TAsyncResult::TAsyncResult(TFuture<ResultType> && InFuture,const TSharedPtr<IAsyncProgress> & InProgress,const TSharedPtr<IAsyncTask> & InTask)
```

AST · строки 47–51

```
48 Инициализирует — : Future(MoveTemp(InFuture)) , Progress(InProgress) , Task(InTask)
51 Пустое тело функции.
```

<a id="sym-1206344"></a>

## TAsyncResult::TAsyncResult

Source/Runtime/Core/Public/Async/AsyncResult.h, строка 54 · function

```
TAsyncResult::TAsyncResult(TAsyncResult && Other)
```

AST · строки 54–61

```
55 Инициализирует — : Future(MoveTemp(Other.Future)) , Progress(Other.Progress) , Task(Other.Task)
59 Вызывает Other.Progress.Reset()
60 Вызывает Other.Task.Reset()
```

<a id="sym-1206345"></a>

## TAsyncResult::operator =

Source/Runtime/Core/Public/Async/AsyncResult.h, строка 66 · function

```
TAsyncResult & TAsyncResult::operator =(TAsyncResult && Other)
```

Границы Ctags · строки 66–76

```
68 Записывает в Future значение MoveTemp(Other.Future)
69 Записывает в Progress значение Other.Progress
70 Записывает в Task значение Other.Task
72 Вызывает Other.Progress.Reset()
73 Вызывает Other.Task.Reset()
75 Возвращает *this
```

<a id="sym-1206346"></a>

## TAsyncResult::GetFuture

Source/Runtime/Core/Public/Async/AsyncResult.h, строка 85 · function

```
const TFuture<ResultType> & TAsyncResult::GetFuture() const
```

Границы Ctags · строки 85–88

```
87 Возвращает Future
```

<a id="sym-1206347"></a>

## TAsyncResult::GetProgess

Source/Runtime/Core/Public/Async/AsyncResult.h, строка 95 · function

```
TSharedPtr<IAsyncProgress> TAsyncResult::GetProgess() const
```

AST · строки 95–98

```
97 Возвращает Progress
```

<a id="sym-1206348"></a>

## TAsyncResult::GetTask

Source/Runtime/Core/Public/Async/AsyncResult.h, строка 105 · function

```
TSharedPtr<IAsyncTask> TAsyncResult::GetTask() const
```

AST · строки 105–108

```
107 Возвращает Task
```

<a id="sym-1206349"></a>

## TAsyncResult::TAsyncResult

Source/Runtime/Core/Public/Async/AsyncResult.h, строка 113 · prototype

```
TAsyncResult::TAsyncResult(const TAsyncResult &)
```

Комментарий исходника

```
Hidden copy constructor (async results cannot be copied).
```

<a id="sym-1206350"></a>

## TAsyncResult::operator =

Source/Runtime/Core/Public/Async/AsyncResult.h, строка 116 · prototype

```
TAsyncResult & TAsyncResult::operator =(const TAsyncResult &)
```

Комментарий исходника

```
Hidden copy assignment (async results cannot be copied).
```

<a id="sym-1206351"></a>

## FAutoDeleteAsyncTask::Start

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 70 · function

```
void FAutoDeleteAsyncTask::Start(bool bForceSynchronous,FQueuedThreadPool * InQueuedPool,EQueuedWorkPriority InPriority=EQueuedWorkPriority::Normal)
```

AST · строки 70–88

```
72 Вызывает CaptureInheritedContext()
73 Вызывает FPlatformMisc::MemoryBarrier()
74 Объявляет — FQueuedThreadPool* QueuedPool = InQueuedPool;
75 Если (bForceSynchronous)
77   Записывает в QueuedPool значение 0
79 Если (QueuedPool)
81   Вызывает QueuedPool->AddQueuedWork(this, InPriority)
83 Иначе
86   Вызывает DoWork()
```

<a id="sym-1206352"></a>

## FAutoDeleteAsyncTask::DoWork

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 93 · function

```
void FAutoDeleteAsyncTask::DoWork()
```

AST · строки 93–102

```
96 Объявляет — UE::FInheritedContextScope InheritedContextScope = RestoreInheritedContext();
97 Объявляет — FScopeCycleCounter Scope(Task.GetStatId(), true);
99 Вызывает Task.DoWork()
101 Операция — delete this
```

<a id="sym-1206353"></a>

## FAutoDeleteAsyncTask::DoThreadedWork

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 107 · function

```
void FAutoDeleteAsyncTask::DoThreadedWork()
```

Передаёт управление DoWork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает DoWork()
```

<a id="sym-1206354"></a>

## FAutoDeleteAsyncTask::Abandon

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 116 · function

```
void FAutoDeleteAsyncTask::Abandon(void)
```

AST · строки 116–127

```
118 Если (Task.CanAbandon())
120   Вызывает Task.Abandon()
121   Операция — delete this
123 Иначе
125   Вызывает DoWork()
```

<a id="sym-1206355"></a>

## FAutoDeleteAsyncTask::FAutoDeleteAsyncTask

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 132 · function

```
FAutoDeleteAsyncTask::FAutoDeleteAsyncTask(T &&...Args)
```

AST · строки 132–134

```
132 Инициализирует — : Task(Forward<T>(Args)...)
133 Пустое тело функции.
```

<a id="sym-1206356"></a>

## FAutoDeleteAsyncTask::StartSynchronousTask

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 139 · function

```
void FAutoDeleteAsyncTask::StartSynchronousTask()
```

Передаёт управление Start с аргументами true, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает Start(true, nullptr)
```

<a id="sym-1206357"></a>

## FAutoDeleteAsyncTask::StartBackgroundTask

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 147 · function

```
void FAutoDeleteAsyncTask::StartBackgroundTask(FQueuedThreadPool * InQueuedPool=GThreadPool,EQueuedWorkPriority InPriority=EQueuedWorkPriority::Normal)
```

Передаёт управление Start с аргументами false, InQueuedPool, InPriority. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает Start(false, InQueuedPool, InPriority)
```

<a id="sym-1206358"></a>

## FAsyncTaskBase::DestroyEvent

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 231 · function

```
void FAsyncTaskBase::DestroyEvent()
```

AST · строки 231–235

```
233 Вызывает FPlatformProcess::ReturnSynchEventToPool(DoneEvent)
234 Записывает в DoneEvent значение nullptr
```

<a id="sym-1206359"></a>

## FAsyncTaskBase::GetQueuedWorkFlags

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 237 · function

```
EQueuedWorkFlags FAsyncTaskBase::GetQueuedWorkFlags() const
```

AST · строки 237–240

```
239 Возвращает Flags
```

<a id="sym-1206360"></a>

## FAsyncTaskBase::Start

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 245 · function

```
void FAsyncTaskBase::Start(bool bForceSynchronous,FQueuedThreadPool * InQueuedPool,EQueuedWorkPriority InQueuedWorkPriority,EQueuedWorkFlags InQueuedWorkFlags,int64 InRequiredMemory,const TCHAR * InDebugName)
```

AST · строки 245–280

```
247 Вызывает CaptureInheritedContext()
249 Объявляет — FScopeCycleCounter Scope(StatId, true);
250 Вызывает DECLARE_SCOPE_CYCLE_COUNTER( TEXT( "FAsyncTask::Start" ), STAT_FAsyncTask_Start, STATGROUP_ThreadPoolAsyncTasks )
252 Записывает в RequiredMemory значение InRequiredMemory
253 Записывает в DebugName значение InDebugName
255 Вызывает FPlatformMisc::MemoryBarrier()
256 Вызывает CheckIdle()
257 Вызывает WorkNotFinishedCounter.Increment()
258 Записывает в QueuedPool значение InQueuedPool
259 Записывает в Priority значение InQueuedWorkPriority
260 Записывает в Flags значение InQueuedWorkFlags
261 Если (bForceSynchronous)
263   Записывает в QueuedPool значение 0
265 Если (QueuedPool)
267   Если (!DoneEvent)
269     Записывает в DoneEvent значение FPlatformProcess::GetSynchEventFromPool(true)
271   Вызывает DoneEvent->Reset()
272   Вызывает QueuedPool->AddQueuedWork(this, InQueuedWorkPriority)
274 Иначе
277   Вызывает DestroyEvent()
278   Вызывает DoWork()
```

<a id="sym-1206361"></a>

## FAsyncTaskBase::DoWork

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 285 · function

```
void FAsyncTaskBase::DoWork()
```

AST · строки 285–295

```
288 Объявляет — UE::FInheritedContextScope InheritedContextScope = RestoreInheritedContext();
289 Объявляет — FScopeCycleCounter Scope(StatId, true);
291 Вызывает DoTaskWork()
293 Вызывает check(WorkNotFinishedCounter.GetValue() == 1)
294 Вызывает WorkNotFinishedCounter.Decrement()
```

<a id="sym-1206362"></a>

## FAsyncTaskBase::FinishThreadedWork

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 300 · function

```
void FAsyncTaskBase::FinishThreadedWork()
```

AST · строки 300–309

```
302 Вызывает check(QueuedPool)
303 Если (DoneEvent)
305   Объявляет — FScopeCycleCounter Scope(StatId, true);
306   Вызывает DECLARE_SCOPE_CYCLE_COUNTER( TEXT( "FAsyncTask::FinishThreadedWork" ), STAT_FAsyncTask_FinishThreadedWork, STATGROUP_ThreadPoolAsyncTasks )
307   Вызывает DoneEvent->Trigger()
```

<a id="sym-1206363"></a>

## FAsyncTaskBase::DoThreadedWork

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 314 · function

```
void FAsyncTaskBase::DoThreadedWork()
```

AST · строки 314–318

```
316 Вызывает DoWork()
317 Вызывает FinishThreadedWork()
```

<a id="sym-1206364"></a>

## FAsyncTaskBase::Abandon

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 324 · function

```
void FAsyncTaskBase::Abandon()
```

AST · строки 324–336

```
326 Если (TryAbandonTask())
328   Вызывает check(WorkNotFinishedCounter.GetValue() == 1)
329   Вызывает WorkNotFinishedCounter.Decrement()
331 Иначе
333   Вызывает DoWork()
335 Вызывает FinishThreadedWork()
```

<a id="sym-1206365"></a>

## FAsyncTaskBase::SyncCompletion

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 342 · function

```
void FAsyncTaskBase::SyncCompletion(bool bIsLatencySensitive)
```

AST · строки 342–356

```
344 Вызывает FPlatformMisc::MemoryBarrier()
345 Если (QueuedPool)
347   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncTask::SyncCompletion)
348   Объявляет — FScopeCycleCounter Scope(StatId);
349   Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FAsyncTask::SyncCompletion"), STAT_FAsyncTask_SyncCompletion, STATGROUP_ThreadPoolAsyncTasks)
351   Вызывает check(DoneEvent)
352   Вызывает DoneEvent->Wait()
353   Записывает в QueuedPool значение 0
355 Вызывает CheckIdle()
```

<a id="sym-1206366"></a>

## FAsyncTaskBase::Init

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 359 · function

```
void FAsyncTaskBase::Init(TStatId InStatId)
```

Выполняет присваивание StatId из InStatId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 359–362

```
361 Записывает в StatId значение InStatId
```

<a id="sym-1206367"></a>

## FAsyncTaskBase::CheckIdle

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 367 · function

```
void FAsyncTaskBase::CheckIdle() const
```

AST · строки 367–372

```
369 Вызывает check(WorkNotFinishedCounter.GetValue() == 0)
370 Если (QueuedPool)
370   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
371 Вызывает check(!QueuedPool)
```

<a id="sym-1206368"></a>

## FAsyncTaskBase::DoTaskWork

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 375 · prototype

```
void FAsyncTaskBase::DoTaskWork()
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1206369"></a>

## FAsyncTaskBase::TryAbandonTask

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 380 · prototype

```
bool FAsyncTaskBase::TryAbandonTask()
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1206370"></a>

## FAsyncTaskBase::MarkAsCanceled

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 385 · function

```
void FAsyncTaskBase::MarkAsCanceled()
```

AST · строки 385–387

```
386 Пустое тело функции.
```

<a id="sym-1206371"></a>

## FAsyncTaskBase::~FAsyncTaskBase

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 391 · function

```
FAsyncTaskBase::~FAsyncTaskBase()
```

AST · строки 391–396

```
394 Вызывает CheckIdle()
395 Вызывает DestroyEvent()
```

<a id="sym-1206372"></a>

## FAsyncTaskBase::GetRequiredMemory

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 401 · function

```
int64 FAsyncTaskBase::GetRequiredMemory() const
```

AST · строки 401–404

```
403 Возвращает RequiredMemory
```

<a id="sym-1206373"></a>

## FAsyncTaskBase::GetDebugName

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 406 · function

```
const TCHAR * FAsyncTaskBase::GetDebugName() const
```

AST · строки 406–409

```
408 Возвращает DebugName
```

<a id="sym-1206374"></a>

## FAsyncTaskBase::StartSynchronousTask

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 415 · function

```
void FAsyncTaskBase::StartSynchronousTask(EQueuedWorkPriority InQueuedWorkPriority=EQueuedWorkPriority::Normal,EQueuedWorkFlags InQueuedWorkFlags=EQueuedWorkFlags::None,int64 InRequiredMemory=-1,const TCHAR * InDebugName=nullptr)
```

Передаёт управление Start с аргументами true, GThreadPool, InQueuedWorkPriority, InQueuedWorkFlags, InRequiredMemory, InDebugName. Сам вызов записан как отдельная инструкция.

AST · строки 415–418

```
417 Вызывает Start(true, GThreadPool, InQueuedWorkPriority, InQueuedWorkFlags, InRequiredMemory, InDebugName)
```

<a id="sym-1206375"></a>

## FAsyncTaskBase::StartBackgroundTask

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 423 · function

```
void FAsyncTaskBase::StartBackgroundTask(FQueuedThreadPool * InQueuedPool=GThreadPool,EQueuedWorkPriority InQueuedWorkPriority=EQueuedWorkPriority::Normal,EQueuedWorkFlags InQueuedWorkFlags=EQueuedWorkFlags::None,int64 InRequiredMemory=-1,const TCHAR * InDebugName=nullptr)
```

Передаёт управление Start с аргументами false, InQueuedPool, InQueuedWorkPriority, InQueuedWorkFlags, InRequiredMemory, InDebugName. Сам вызов записан как отдельная инструкция.

AST · строки 423–426

```
425 Вызывает Start(false, InQueuedPool, InQueuedWorkPriority, InQueuedWorkFlags, InRequiredMemory, InDebugName)
```

<a id="sym-1206376"></a>

## FAsyncTaskBase::EnsureCompletion

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 433 · function

```
void FAsyncTaskBase::EnsureCompletion(bool bDoWorkOnThisThreadIfNotStarted=true,bool bIsLatencySensitive=false)
```

AST · строки 433–459

```
435 Объявляет — bool DoSyncCompletion = true;
436 Если (bDoWorkOnThisThreadIfNotStarted)
438   Если (QueuedPool)
440     Если (QueuedPool->RetractQueuedWork(this))
443       Записывает в DoSyncCompletion значение false
444       Вызывает DoWork()
445       Вызывает FinishThreadedWork()
446       Записывает в QueuedPool значение 0
449   Иначе
449     Если (WorkNotFinishedCounter.GetValue())
451       Вызывает DoWork()
454 Если (DoSyncCompletion)
456   Вызывает SyncCompletion(bIsLatencySensitive)
458 Вызывает CheckIdle()
```

<a id="sym-1206377"></a>

## FAsyncTaskBase::Reschedule

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 465 · function

```
bool FAsyncTaskBase::Reschedule(FQueuedThreadPool * InQueuedPool=GThreadPool,EQueuedWorkPriority InQueuedWorkPriority=EQueuedWorkPriority::Normal)
```

AST · строки 465–479

```
467 Если (QueuedPool)
469   Если (QueuedPool->RetractQueuedWork(this))
471     Записывает в QueuedPool значение InQueuedPool
472     Записывает в Priority значение InQueuedWorkPriority
473     Вызывает QueuedPool->AddQueuedWork(this, InQueuedWorkPriority)
475     Возвращает true
478 Возвращает false
```

<a id="sym-1206378"></a>

## FAsyncTaskBase::Cancel

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 486 · function

```
bool FAsyncTaskBase::Cancel()
```

AST · строки 486–505

```
488 Если (QueuedPool)
490   Если (QueuedPool->RetractQueuedWork(this))
492     Вызывает check(WorkNotFinishedCounter.GetValue() == 1)
493     Вызывает WorkNotFinishedCounter.Decrement()
494     Вызывает FinishThreadedWork()
495     Записывает в QueuedPool значение 0
496     Возвращает true
499   Если (!IsWorkDone())
501     Вызывает MarkAsCanceled()
504 Возвращает false
```

<a id="sym-1206379"></a>

## FAsyncTaskBase::WaitCompletionWithTimeout

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 512 · function

```
bool FAsyncTaskBase::WaitCompletionWithTimeout(float TimeLimitSeconds)
```

AST · строки 512–539

```
514 Если (TimeLimitSeconds <= 0.0f)
516   Возвращает IsDone()
519 Вызывает FPlatformMisc::MemoryBarrier()
520 Если (QueuedPool)
522   Объявляет — FScopeCycleCounter Scope(StatId);
523   Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FAsyncTask::SyncCompletion"), STAT_FAsyncTask_SyncCompletion, STATGROUP_ThreadPoolAsyncTasks)
525   Объявляет — uint32 Ms = uint32(TimeLimitSeconds * 1000.0f) + 1;
526   Вызывает check(Ms)
528   Вызывает check(DoneEvent)
529   Если (DoneEvent->Wait(Ms))
531     Записывает в QueuedPool значение 0
532     Вызывает CheckIdle()
533     Возвращает true
535   Возвращает false
537 Вызывает CheckIdle()
538 Возвращает true
```

<a id="sym-1206380"></a>

## FAsyncTaskBase::IsDone

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 544 · function

```
bool FAsyncTaskBase::IsDone()
```

AST · строки 544–552

```
546 Если (!IsWorkDone())
548   Возвращает false
550 Вызывает SyncCompletion(/*bIsLatencySensitive = */false)
551 Возвращает true
```

<a id="sym-1206381"></a>

## FAsyncTaskBase::IsWorkDone

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 558 · function

```
bool FAsyncTaskBase::IsWorkDone() const
```

AST · строки 558–565

```
560 Если (WorkNotFinishedCounter.GetValue())
562   Возвращает false
564 Возвращает true
```

<a id="sym-1206382"></a>

## FAsyncTaskBase::IsIdle

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 570 · function

```
bool FAsyncTaskBase::IsIdle() const
```

AST · строки 570–573

```
572 Возвращает WorkNotFinishedCounter.GetValue() == 0 && QueuedPool == 0
```

<a id="sym-1206383"></a>

## FAsyncTaskBase::SetPriority

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 575 · function

```
bool FAsyncTaskBase::SetPriority(EQueuedWorkPriority QueuedWorkPriority)
```

Возвращает результат Reschedule с аргументами QueuedPool, QueuedWorkPriority. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–578

```
577 Возвращает Reschedule(QueuedPool, QueuedWorkPriority)
```

<a id="sym-1206384"></a>

## FAsyncTaskBase::GetPriority

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 580 · function

```
EQueuedWorkPriority FAsyncTaskBase::GetPriority() const
```

AST · строки 580–583

```
582 Возвращает Priority
```

<a id="sym-1206385"></a>

## FAsyncTask::CMarkAsCanceled::Requires

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 596 · prototype

```
decltype(Task.MarkAsCanceled ()) FAsyncTask::CMarkAsCanceled::Requires(TaskType & Task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1206386"></a>

## FAsyncTask::MarkAsCanceled

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 604 · function

```
void FAsyncTask::MarkAsCanceled()
```

AST · строки 604–610

```
606 Если (TModels_V<CMarkAsCanceled, TTask>)
608   Вызывает Task.MarkAsCanceled()
```

<a id="sym-1206387"></a>

## FAsyncTask::FAsyncTask

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 612 · function

```
FAsyncTask::FAsyncTask()
```

AST · строки 612–617

```
613 Инициализирует — : Task()
616 Вызывает Init(Task.GetStatId())
```

<a id="sym-1206388"></a>

## FAsyncTask::FAsyncTask

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 621 · function

```
FAsyncTask::FAsyncTask(Arg0Type && Arg0,ArgTypes &&...Args)
```

AST · строки 621–626

```
622 Инициализирует — : Task(Forward<Arg0Type>(Arg0), Forward<ArgTypes>(Args)...)
625 Вызывает Init(Task.GetStatId())
```

<a id="sym-1206389"></a>

## FAsyncTask::GetTask

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 631 · function

```
TTask & FAsyncTask::GetTask()
```

Границы Ctags · строки 631–635

```
633 Вызывает CheckIdle()
634 Возвращает Task
```

<a id="sym-1206390"></a>

## FAsyncTask::GetTask

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 640 · function

```
const TTask & FAsyncTask::GetTask() const
```

Границы Ctags · строки 640–644

```
642 Вызывает CheckIdle()
643 Возвращает Task
```

<a id="sym-1206391"></a>

## FAsyncTask::TryAbandonTask

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 646 · function

```
bool FAsyncTask::TryAbandonTask()
```

AST · строки 646–655

```
648 Если (Task.CanAbandon())
650   Вызывает Task.Abandon()
651   Возвращает true
654 Возвращает false
```

<a id="sym-1206392"></a>

## FAsyncTask::DoTaskWork

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 657 · function

```
void FAsyncTask::DoTaskWork()
```

Передаёт управление Task.DoWork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 657–660

```
659 Вызывает Task.DoWork()
```

<a id="sym-1206393"></a>

## FNonAbandonableTask::CanAbandon

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 669 · function

```
bool FNonAbandonableTask::CanAbandon()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 669–672

```
671 Возвращает false
```

<a id="sym-1206394"></a>

## FNonAbandonableTask::Abandon

Source/Runtime/Core/Public/Async/AsyncWork.h, строка 673 · function

```
void FNonAbandonableTask::Abandon()
```

AST · строки 673–675

```
674 Пустое тело функции.
```

<a id="sym-1206395"></a>

## UE::Private::CheckRefCountIsNonZero

Source/Runtime/Core/Public/Async/AtomicRefCount.h, строка 13 · prototype

```
void UE::Private::CheckRefCountIsNonZero()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188302)

<a id="sym-1206396"></a>

## UE::Private::TQueryableTransactionalType::TQueryableTransactionalType

Source/Runtime/Core/Public/Async/AtomicRefCount.h, строка 25 · function

```
UE::Private::TQueryableTransactionalType::TQueryableTransactionalType(IntType Init)
```

AST · строки 25–28

```
26 Инициализирует — : Payload(Init)
27 Пустое тело функции.
```

<a id="sym-1206397"></a>

## UE::Private::TQueryableTransactionalType::operator ++

Source/Runtime/Core/Public/Async/AtomicRefCount.h, строка 30 · function

```
IntType UE::Private::TQueryableTransactionalType::operator ++(int)
```

AST · строки 30–33

```
32 Возвращает Payload++
```

<a id="sym-1206398"></a>

## UE::Private::TQueryableTransactionalType::operator --

Source/Runtime/Core/Public/Async/AtomicRefCount.h, строка 35 · function

```
IntType UE::Private::TQueryableTransactionalType::operator --(int)
```

AST · строки 35–38

```
37 Возвращает Payload--
```

<a id="sym-1206399"></a>

## UE::Private::TQueryableTransactionalType::operator IntType

Source/Runtime/Core/Public/Async/AtomicRefCount.h, строка 40 · function

```
UE::Private::TQueryableTransactionalType::operator IntType() const
```

Границы Ctags · строки 40–43

```
42 Возвращает Payload
```

<a id="sym-1206400"></a>

## UE::Private::TQueryableTransactionalType::TQueryableTransactionalType

Source/Runtime/Core/Public/Async/AtomicRefCount.h, строка 50 · function

```
UE::Private::TQueryableTransactionalType::TQueryableTransactionalType(IntType Init)
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-1206401"></a>

## UE::Private::TQueryableTransactionalType::operator IntType

Source/Runtime/Core/Public/Async/AtomicRefCount.h, строка 54 · function

```
UE::Private::TQueryableTransactionalType::operator IntType() const
```

Границы Ctags · строки 54–57

```
56 Возвращает 0
```

<a id="sym-1206402"></a>

## UE::Private::TAtomicRefCount::TAtomicRefCount

Source/Runtime/Core/Public/Async/AtomicRefCount.h, строка 69 · prototype

```
UE::Private::TAtomicRefCount::TAtomicRefCount()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206403"></a>

## UE::Private::TAtomicRefCount::TAtomicRefCount

Source/Runtime/Core/Public/Async/AtomicRefCount.h, строка 71 · function

```
UE::Private::TAtomicRefCount::TAtomicRefCount(IntType InitialRefCount)
```

AST · строки 71–74

```
72 Инициализирует — : RefCount(InitialRefCount)
73 Пустое тело функции.
```

<a id="sym-1206404"></a>

## UE::Private::TAtomicRefCount::AddRef

Source/Runtime/Core/Public/Async/AtomicRefCount.h, строка 77 · function

```
IntType UE::Private::TAtomicRefCount::AddRef() const
```

AST с фрагментами · строки 77–117

```
79 Если (!AutoRTFM::IsClosed())
81   Возвращает ++RefCount
84 Объявляет — IntType Refs;
86 Операция — UE_AUTORTFM_OPEN { Refs = RefCount.fetch_add(1, std::memory_order_relaxed); }
99 Если (Refs == 0)
101   Вложенное определение — UE_AUTORTFM_ONABORT(this)
106   Операция — ;
108 Иначе
110   Вложенное определение — UE_AUTORTFM_ONABORT(this)
113   Операция — ;
116 Возвращает Refs + 1 - TransactionallyDeferredReleaseCount
```

<a id="sym-1206405"></a>

## UE::Private::TAtomicRefCount::Release

Source/Runtime/Core/Public/Async/AtomicRefCount.h, строка 120 · function

```
IntType UE::Private::TAtomicRefCount::Release() const
```

AST с фрагментами · строки 120–178

```
122 Ветка препроцессора — #if DO_GUARD_SLOW
123   Если (RefCount.load(std::memory_order_relaxed) == 0)
125     Вызывает CheckRefCountIsNonZero()
129 Если (AutoRTFM::IsClosed())
131   Объявляет — IntType Refs;
133   Операция — UE_AUTORTFM_OPEN { if constexpr (Queryable == ERefCountIsQueryable::Yes) { TransactionallyDeferredReleaseCount++; } Refs = RefCount.load(std::memory_order_relaxed) - TransactionallyDeferredReleaseCount; }
142   Если (Queryable == ERefCountIsQueryable::Yes)
144     Вложенное определение — UE_AUTORTFM_ONABORT(this)
153     Операция — ;
157   Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
170   Операция — ;
172   Возвращает Refs
174 Иначе
176   Возвращает ImmediatelyRelease<DeleteFn>() - 1
```

<a id="sym-1206406"></a>

## UE::Private::TAtomicRefCount::GetRefCount

Source/Runtime/Core/Public/Async/AtomicRefCount.h, строка 184 · function

```
IntType UE::Private::TAtomicRefCount::GetRefCount() const
```

AST с фрагментами · строки 184–200

```
187 Если (AutoRTFM::IsClosed())
189   Объявляет — IntType Refs;
190   Операция — UE_AUTORTFM_OPEN { Refs = RefCount.load(std::memory_order_relaxed) - TransactionallyDeferredReleaseCount; }
194   Возвращает Refs
196 Иначе
198   Возвращает RefCount.load(std::memory_order_relaxed)
```

<a id="sym-1206407"></a>

## UE::Private::TAtomicRefCount::ImmediatelyRelease

Source/Runtime/Core/Public/Async/AtomicRefCount.h, строка 204 · function

```
IntType UE::Private::TAtomicRefCount::ImmediatelyRelease() const
```

AST · строки 204–227

```
210 Объявляет — IntType RefsBeforeRelease = RefCount.fetch_sub(1, std::memory_order_acq_rel);
212 Ветка препроцессора — #if DO_GUARD_SLOW
214   Если (RefsBeforeRelease == 0)
216     Вызывает CheckRefCountIsNonZero()
221 Если (RefsBeforeRelease == 1)
223   Вызывает DeleteFn(const_cast<TAtomicRefCount*>(this))
226 Возвращает RefsBeforeRelease
```

<a id="sym-1206408"></a>

## UE::TEventCountToken::operator bool

Source/Runtime/Core/Public/Async/EventCount.h, строка 23 · function

```
UE::TEventCountToken::operator bool() const
```

Границы Ctags · строки 23–23

```
23 Возвращает !(Value & 1)
```

<a id="sym-1206409"></a>

## UE::TEventCount::TEventCount

Source/Runtime/Core/Public/Async/EventCount.h, строка 65 · prototype

```
UE::TEventCount::TEventCount()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206410"></a>

## UE::TEventCount::TEventCount

Source/Runtime/Core/Public/Async/EventCount.h, строка 67 · prototype

```
UE::TEventCount::TEventCount(const TEventCount &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206411"></a>

## UE::TEventCount::operator =

Source/Runtime/Core/Public/Async/EventCount.h, строка 68 · prototype

```
TEventCount & UE::TEventCount::operator =(const TEventCount &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206412"></a>

## UE::TEventCount::PrepareWait

Source/Runtime/Core/Public/Async/EventCount.h, строка 77 · function

```
TEventCountToken<CounterType> UE::TEventCount::PrepareWait()
```

AST · строки 77–92

```
79 Объявляет — TEventCountToken<CounterType> Token;
81 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
86   Записывает в Token.Value значение Count.load(std::memory_order_relaxed) & ~CounterType(1)
87   Вызывает Count.fetch_or(1, std::memory_order_acq_rel)
88   Ветка препроцессора — #else
89     Записывает в Token.Value значение Count.fetch_or(1, std::memory_order_acq_rel) & ~CounterType(1)
91 Возвращает Token
```

<a id="sym-1206413"></a>

## UE::TEventCount::Wait

Source/Runtime/Core/Public/Async/EventCount.h, строка 99 · function

```
void UE::TEventCount::Wait(TEventCountToken<CounterType> Compare)
```

AST · строки 99–105

```
101 Если ((Count.load(std::memory_order_acquire) & ~CounterType(1)) == Compare.Value)
103   Вызывает ParkingLot::Wait(&Count, [this, Compare] { return (Count.load(std::memory_order_acquire) & ~CounterType(1)) == Compare.Value; }, nullptr)
```

<a id="sym-1206414"></a>

## UE::TEventCount::Wait::__anon0d60696c0102

Source/Runtime/Core/Public/Async/EventCount.h, строка 103 · function

```
UE::TEventCount::Wait::__anon0d60696c0102
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [this, Compare]
103 Возвращает (Count.load(std::memory_order_acquire) & ~CounterType(1)) == Compare.Value
```

<a id="sym-1206415"></a>

## UE::TEventCount::WaitFor

Source/Runtime/Core/Public/Async/EventCount.h, строка 114 · function

```
bool UE::TEventCount::WaitFor(TEventCountToken<CounterType> Compare,FMonotonicTimeSpan WaitTime)
```

AST · строки 114–124

```
116 Если ((Count.load(std::memory_order_acquire) & ~CounterType(1)) == Compare.Value)
118   Объявляет — const ParkingLot::FWaitState WaitState = ParkingLot::WaitFor(&Count, [this, Compare] { return (Count.load(std::memory_order_acquire) & ~CounterType(1)) == Compare.Value; }, nullptr, WaitTime);
121   Возвращает WaitState.bDidWake || !WaitState.bDidWait
123 Возвращает true
```

<a id="sym-1206416"></a>

## UE::TEventCount::WaitFor::__anon0d60696c0202

Source/Runtime/Core/Public/Async/EventCount.h, строка 118 · function

```
UE::TEventCount::WaitFor::__anon0d60696c0202
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — [this, Compare]
118 Возвращает (Count.load(std::memory_order_acquire) & ~CounterType(1)) == Compare.Value
```

<a id="sym-1206417"></a>

## UE::TEventCount::WaitUntil

Source/Runtime/Core/Public/Async/EventCount.h, строка 133 · function

```
bool UE::TEventCount::WaitUntil(TEventCountToken<CounterType> Compare,FMonotonicTimePoint WaitTime)
```

AST · строки 133–143

```
135 Если ((Count.load(std::memory_order_acquire) & ~CounterType(1)) == Compare.Value)
137   Объявляет — const ParkingLot::FWaitState WaitState = ParkingLot::WaitUntil(&Count, [this, Compare] { return (Count.load(std::memory_order_acquire) & ~CounterType(1)) == Compare.Value; }, nullptr, WaitTime);
140   Возвращает WaitState.bDidWake || !WaitState.bDidWait
142 Возвращает true
```

<a id="sym-1206418"></a>

## UE::TEventCount::WaitUntil::__anon0d60696c0302

Source/Runtime/Core/Public/Async/EventCount.h, строка 137 · function

```
UE::TEventCount::WaitUntil::__anon0d60696c0302
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — [this, Compare]
137 Возвращает (Count.load(std::memory_order_acquire) & ~CounterType(1)) == Compare.Value
```

<a id="sym-1206419"></a>

## UE::TEventCount::Notify

Source/Runtime/Core/Public/Async/EventCount.h, строка 151 · function

```
void UE::TEventCount::Notify()
```

AST · строки 151–170

```
165 Объявляет — CounterType Value = Count.fetch_add(0, std::memory_order_acq_rel);
166 Если ((Value & 1) && Count.compare_exchange_strong(Value, Value + 1, std::memory_order_release))
168   Вызывает ParkingLot::WakeAll(&Count)
```

<a id="sym-1206420"></a>

## UE::TEventCount::NotifyWeak

Source/Runtime/Core/Public/Async/EventCount.h, строка 180 · function

```
void UE::TEventCount::NotifyWeak()
```

AST · строки 180–208

```
184 Ветка препроцессора — #if PLATFORM_WEAKLY_CONSISTENT_MEMORY
197   Объявляет — CounterType Value = Count.fetch_add(0, std::memory_order_acq_rel);
198   Ветка препроцессора — #else
202     Объявляет — CounterType Value = Count.load(std::memory_order_relaxed);
204 Если ((Value & 1) && Count.compare_exchange_strong(Value, Value + 1, std::memory_order_release))
206   Вызывает ParkingLot::WakeAll(&Count)
```

<a id="sym-1206421"></a>

## UE::TExternalMutex::TExternalMutex

Source/Runtime/Core/Public/Async/ExternalMutex.h, строка 29 · prototype

```
UE::TExternalMutex::TExternalMutex(const TExternalMutex &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206422"></a>

## UE::TExternalMutex::operator =

Source/Runtime/Core/Public/Async/ExternalMutex.h, строка 30 · prototype

```
TExternalMutex & UE::TExternalMutex::operator =(const TExternalMutex &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206423"></a>

## UE::TExternalMutex::TExternalMutex

Source/Runtime/Core/Public/Async/ExternalMutex.h, строка 32 · function

```
UE::TExternalMutex::TExternalMutex(std::atomic<StateType> & InState)
```

AST · строки 32–35

```
33 Инициализирует — : State(InState)
34 Пустое тело функции.
```

<a id="sym-1206424"></a>

## UE::TExternalMutex::IsLocked

Source/Runtime/Core/Public/Async/ExternalMutex.h, строка 37 · function

```
bool UE::TExternalMutex::IsLocked() const
```

AST · строки 37–40

```
39 Возвращает TIntrusiveMutex<ParamsType>::IsLocked(State)
```

<a id="sym-1206425"></a>

## UE::TExternalMutex::TryLock

Source/Runtime/Core/Public/Async/ExternalMutex.h, строка 42 · function

```
bool UE::TExternalMutex::TryLock()
```

AST · строки 42–45

```
44 Возвращает TIntrusiveMutex<ParamsType>::TryLock(State)
```

<a id="sym-1206426"></a>

## UE::TExternalMutex::Lock

Source/Runtime/Core/Public/Async/ExternalMutex.h, строка 47 · function

```
void UE::TExternalMutex::Lock()
```

AST · строки 47–50

```
49 Вызывает TIntrusiveMutex<ParamsType>::Lock(State)
```

<a id="sym-1206427"></a>

## UE::TExternalMutex::Unlock

Source/Runtime/Core/Public/Async/ExternalMutex.h, строка 52 · function

```
void UE::TExternalMutex::Unlock()
```

AST · строки 52–55

```
54 Вызывает TIntrusiveMutex<ParamsType>::Unlock(State)
```

<a id="sym-1206428"></a>

## LowLevelTasks::LocalQueue_Impl::TWorkStealingQueueBase2::Put

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 43 · function

```
bool LowLevelTasks::LocalQueue_Impl::TWorkStealingQueueBase2::Put(uintptr_t Item)
```

AST · строки 43–59

```
45 Вызывает checkSlow(Item != uintptr_t(ESlotState::Free))
46 Вызывает checkSlow(Item != uintptr_t(ESlotState::Taken))
48 Объявляет — uint32 Idx = (Head + 1) % NumItems;
49 Объявляет — uintptr_t Slot = ItemSlots[Idx].Value.load(std::memory_order_acquire);
51 Если (Slot == uintptr_t(ESlotState::Free))
53   Вызывает ItemSlots[Idx].Value.store(Item, std::memory_order_release)
54   Операция — Head++
55   Вызывает checkSlow(Head % NumItems == Idx)
56   Возвращает true
58 Возвращает false
```

<a id="sym-1206429"></a>

## LowLevelTasks::LocalQueue_Impl::TWorkStealingQueueBase2::Get

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 62 · function

```
bool LowLevelTasks::LocalQueue_Impl::TWorkStealingQueueBase2::Get(uintptr_t & Item)
```

AST · строки 62–75

```
64 Объявляет — uint32 Idx = Head % NumItems;
65 Объявляет — uintptr_t Slot = ItemSlots[Idx].Value.load(std::memory_order_acquire);
67 Если (Slot > uintptr_t(ESlotState::Taken) && ItemSlots[Idx].Value.compare_exchange_strong(Slot, uintptr_t(ESlotState::Free), std::memory_order_acq_rel))
69   Операция — Head--
70   Вызывает checkSlow((Head + 1) % NumItems == Idx)
71   Записывает в Item значение Slot
72   Возвращает true
74 Возвращает false
```

<a id="sym-1206430"></a>

## LowLevelTasks::LocalQueue_Impl::TWorkStealingQueueBase2::Steal

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 78 · function

```
bool LowLevelTasks::LocalQueue_Impl::TWorkStealingQueueBase2::Steal(uintptr_t & Item)
```

AST с фрагментами · строки 78–125

```
80 Ветка препроцессора — #if UE_ASYNC_WORK_STEALING_QUEUE_USES_RETRY_LIMIT
81   Объявляет — int32 Retries = GWorkStealingQueueRetryLimit;
84 Тело цикла — do
86   Объявляет — uint32 IdxVer = Tail.load(std::memory_order_acquire);
87   Объявляет — uint32 Idx = IdxVer % NumItems;
88   Объявляет — uintptr_t Slot = ItemSlots[Idx].Value.load(std::memory_order_acquire);
90   Если (Slot == uintptr_t(ESlotState::Free))
96     Если (IdxVer != Tail.load(std::memory_order_acquire))
98       Переходит к следующей итерации — continue;
100     Возвращает false
102   Иначе
102     Если (Slot != uintptr_t(ESlotState::Taken))
104       Если (ItemSlots[Idx].Value.compare_exchange_weak(Slot, uintptr_t(ESlotState::Taken), std::memory_order_acq_rel))
106         Если (IdxVer == Tail.load(std::memory_order_acquire))
108           Объявляет — uint32 Prev = Tail.fetch_add(1, std::memory_order_release);
108           Операция — (void)Prev
109           Вызывает checkSlow(Prev % NumItems == Idx)
110           Вызывает ItemSlots[Idx].Value.store(uintptr_t(ESlotState::Free), std::memory_order_release)
111           Записывает в Item значение Slot
112           Возвращает true
114         Вызывает ItemSlots[Idx].Value.store(Slot, std::memory_order_release)
117   Ветка препроцессора — #if UE_ASYNC_WORK_STEALING_QUEUE_USES_RETRY_LIMIT
118     Объявляет — else if (Retries-- == 0)
120     Вызывает FPlatformProcess::YieldThread()
121     Записывает в Retries значение GWorkStealingQueueRetryLimit
84 Условие продолжения — (true)
```

<a id="sym-1206431"></a>

## LowLevelTasks::LocalQueue_Impl::TWorkStealingQueue2::Put

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 144 · function

```
bool LowLevelTasks::LocalQueue_Impl::TWorkStealingQueue2::Put(PointerType Item)
```

AST · строки 144–147

```
146 Возвращает TWorkStealingQueueBase2<NumItems>::Put(reinterpret_cast<uintptr_t>(Item))
```

<a id="sym-1206432"></a>

## LowLevelTasks::LocalQueue_Impl::TWorkStealingQueue2::Get

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 149 · function

```
bool LowLevelTasks::LocalQueue_Impl::TWorkStealingQueue2::Get(PointerType & Item)
```

AST · строки 149–152

```
151 Возвращает TWorkStealingQueueBase2<NumItems>::Get(reinterpret_cast<uintptr_t&>(Item))
```

<a id="sym-1206433"></a>

## LowLevelTasks::LocalQueue_Impl::TWorkStealingQueue2::Steal

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 154 · function

```
bool LowLevelTasks::LocalQueue_Impl::TWorkStealingQueue2::Steal(PointerType & Item)
```

AST · строки 154–157

```
156 Возвращает TWorkStealingQueueBase2<NumItems>::Steal(reinterpret_cast<uintptr_t&>(Item))
```

<a id="sym-1206434"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::Rand

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 180 · function

```
uint32 LowLevelTasks::Private::TLocalQueueRegistry::Rand()
```

AST · строки 180–186

```
182 Объявляет — uint32 State = FPlatformTime::Cycles();
183 Записывает в State значение State * 747796405u + 2891336453u
184 Записывает в State значение ((State >> ((State >> 28u) + 4u)) ^ State) * 277803737u
185 Возвращает (State >> 22u) ^ State
```

<a id="sym-1206435"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::TLocalQueue

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 203 · prototype

```
LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::TLocalQueue()
```

Явное объявление · строки 203–203

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206436"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::TLocalQueue

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 205 · function

```
LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::TLocalQueue(TLocalQueueRegistry & InRegistry,ELocalQueueType InQueueType)
```

Передаёт управление Init с аргументами InRegistry, InQueueType. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает Init(InRegistry, InQueueType)
```

<a id="sym-1206437"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::Init

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 210 · function

```
void LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::Init(TLocalQueueRegistry & InRegistry,ELocalQueueType InQueueType)
```

AST · строки 210–228

```
212 Если (bIsInitialized.exchange(true, std::memory_order_relaxed))
214   Вызывает checkf(false, TEXT("Trying to initialize local queue more than once"))
216 Иначе
218   Записывает в Registry значение &InRegistry
219   Записывает в QueueType значение InQueueType
222   Вызывает Registry->AddLocalQueue(this)
223   Цикл — for (int32 PriorityIndex = 0; PriorityIndex < int32(ETaskPriority::Count); ++PriorityIndex)
225     Записывает в DequeueHazards[PriorityIndex] значение Registry->OverflowQueues[PriorityIndex].getHeadHazard()
```

<a id="sym-1206438"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::~TLocalQueue

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 230 · function

```
LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::~TLocalQueue()
```

AST · строки 230–247

```
232 Если (bIsInitialized.exchange(false, std::memory_order_relaxed))
234   Цикл — for (int32 PriorityIndex = 0; PriorityIndex < int32(ETaskPriority::Count); PriorityIndex++)
236     Цикл с условием — while (true)
238       Объявляет — FTask* Item;
239       Если (!LocalQueues[PriorityIndex].Get(Item))
241         Выходит из ближайшего цикла или switch — break;
243       Вызывает Registry->OverflowQueues[PriorityIndex].enqueue(Item)
```

<a id="sym-1206439"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::Enqueue

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 251 · function

```
void LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::Enqueue(FTask * Item,uint32 PriorityIndex)
```

AST · строки 251–261

```
253 Вызывает checkSlow(Registry)
254 Вызывает checkSlow(PriorityIndex < int32(ETaskPriority::Count))
255 Вызывает checkSlow(Item != nullptr)
257 Если (!LocalQueues[PriorityIndex].Put(Item))
259   Вызывает Registry->OverflowQueues[PriorityIndex].enqueue(Item)
```

<a id="sym-1206440"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::StealLocal

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 263 · function

```
FTask * LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::StealLocal(int32 PriorityIndex)
```

AST · строки 263–272

```
265 Объявляет — FTask* Item;
266 Если (LocalQueues[PriorityIndex].Steal(Item))
268   Возвращает Item
271 Возвращает nullptr
```

<a id="sym-1206441"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::StealLocal

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 274 · function

```
FTask * LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::StealLocal(bool bPermitBackgroundTasks)
```

AST · строки 274–286

```
276 Объявляет — const int32 MaxPriority = bPermitBackgroundTasks ? int32(ETaskPriority::Count) : int32(ETaskPriority::ForegroundCount);
278 Цикл — for (int32 PriorityIndex = 0; PriorityIndex < MaxPriority; ++PriorityIndex)
280   Если (FTask* Item = StealLocal(PriorityIndex))
282     Возвращает Item
285 Возвращает nullptr
```

<a id="sym-1206442"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::Dequeue

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 289 · function

```
FTask * LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::Dequeue(int32 PriorityIndex)
```

AST · строки 289–304

```
291 Объявляет — FTask* Item;
292 Если (LocalQueues[PriorityIndex].Get(Item))
294   Возвращает Item
297 Записывает в Item значение Registry->OverflowQueues[PriorityIndex].dequeue(DequeueHazards[PriorityIndex])
298 Если (Item)
300   Возвращает Item
303 Возвращает nullptr
```

<a id="sym-1206443"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::Dequeue

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 307 · function

```
FTask * LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::Dequeue(bool bPermitBackgroundTasks)
```

AST · строки 307–320

```
309 Объявляет — const int32 MaxPriority = bPermitBackgroundTasks ? int32(ETaskPriority::Count) : int32(ETaskPriority::ForegroundCount);
311 Цикл — for (int32 PriorityIndex = 0; PriorityIndex < MaxPriority; ++PriorityIndex)
313   Если (FTask* Item = Dequeue(PriorityIndex))
315     Возвращает Item
319 Возвращает nullptr
```

<a id="sym-1206444"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::DequeueSteal

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 322 · function

```
FTask * LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueue::DequeueSteal(bool bPermitBackgroundTasks)
```

AST · строки 322–335

```
324 Если (CachedRandomIndex == InvalidIndex)
326   Записывает в CachedRandomIndex значение Rand()
329 Объявляет — FTask* Result = Registry->StealItem(CachedRandomIndex, CachedPriorityIndex, bPermitBackgroundTasks);
330 Если (Result)
332   Возвращает Result
334 Возвращает nullptr
```

<a id="sym-1206445"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueueRegistry

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 348 · function

```
LowLevelTasks::Private::TLocalQueueRegistry::TLocalQueueRegistry()
```

AST · строки 348–350

```
349 Пустое тело функции.
```

<a id="sym-1206446"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::AddLocalQueue

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 354 · function

```
void LowLevelTasks::Private::TLocalQueueRegistry::AddLocalQueue(TLocalQueue * QueueToAdd)
```

AST · строки 354–361

```
356 Объявляет — uint32 Index = NumLocalQueues.fetch_add(1, std::memory_order_relaxed);
357 Вызывает UE_CLOGF(Index >= MaxLocalQueues, LowLevelTasks, Fatal, "Attempting to add more than the maximum allowed number of queues (%d)", MaxLocalQueues)
360 Вызывает LocalQueues[Index].store(QueueToAdd, std::memory_order_release)
```

<a id="sym-1206447"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::StealItem

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 365 · function

```
FTask * LowLevelTasks::Private::TLocalQueueRegistry::StealItem(uint32 & CachedRandomIndex,uint32 & CachedPriorityIndex,bool GetBackGroundTasks)
```

AST · строки 365–391

```
367 Объявляет — uint32 NumQueues = NumLocalQueues.load(std::memory_order_relaxed);
368 Объявляет — uint32 MaxPriority = GetBackGroundTasks ? int32(ETaskPriority::Count) : int32(ETaskPriority::ForegroundCount);
369 Записывает в CachedRandomIndex значение CachedRandomIndex % NumQueues
371 Цикл — for (uint32 Index = 0; Index < NumLocalQueues; Index++)
374   Если (TLocalQueue* LocalQueue = LocalQueues[Index].load(std::memory_order_acquire))
376     Цикл — for(uint32 PriorityIndex = 0; PriorityIndex < MaxPriority; PriorityIndex++)
378       Объявляет — FTask* Item;
379       Если (LocalQueue->LocalQueues[PriorityIndex].Steal(Item))
381         Возвращает Item
383       Записывает в CachedPriorityIndex значение ++CachedPriorityIndex < MaxPriority ? CachedPriorityIndex : 0
385     Записывает в CachedRandomIndex значение ++CachedRandomIndex < NumQueues ? CachedRandomIndex : 0
388 Записывает в CachedPriorityIndex значение 0
389 Записывает в CachedRandomIndex значение TLocalQueue::InvalidIndex
390 Возвращает nullptr
```

<a id="sym-1206448"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::Enqueue

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 395 · function

```
void LowLevelTasks::Private::TLocalQueueRegistry::Enqueue(FTask * Item,uint32 PriorityIndex)
```

AST · строки 395–401

```
397 Вызывает check(PriorityIndex < int32(ETaskPriority::Count))
398 Вызывает check(Item != nullptr)
400 Вызывает OverflowQueues[PriorityIndex].enqueue(Item)
```

<a id="sym-1206449"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::DequeueGlobal

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 404 · function

```
FTask * LowLevelTasks::Private::TLocalQueueRegistry::DequeueGlobal(bool GetBackGroundTasks=true)
```

AST · строки 404–416

```
406 Объявляет — const int32 MaxPriority = GetBackGroundTasks ? int32(ETaskPriority::Count) : int32(ETaskPriority::ForegroundCount);
408 Цикл — for (int32 PriorityIndex = 0; PriorityIndex < MaxPriority; ++PriorityIndex)
410   Если (FTask* Item = OverflowQueues[PriorityIndex].dequeue())
412     Возвращает Item
415 Возвращает nullptr
```

<a id="sym-1206450"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::DequeueSteal

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 418 · function

```
FTask * LowLevelTasks::Private::TLocalQueueRegistry::DequeueSteal(bool GetBackGroundTasks)
```

AST · строки 418–428

```
420 Объявляет — uint32 CachedRandomIndex = Rand();
421 Объявляет — uint32 CachedPriorityIndex = 0;
422 Объявляет — FTask* Result = StealItem(CachedRandomIndex, CachedPriorityIndex, GetBackGroundTasks);
423 Если (Result)
425   Возвращает Result
427 Возвращает nullptr
```

<a id="sym-1206451"></a>

## LowLevelTasks::Private::TLocalQueueRegistry::Reset

Source/Runtime/Core/Public/Async/Fundamental/LocalQueue.h, строка 431 · function

```
void LowLevelTasks::Private::TLocalQueueRegistry::Reset()
```

AST · строки 431–440

```
433 Объявляет — uint32 NumQueues = NumLocalQueues.load(std::memory_order_relaxed);
434 Цикл — for (uint32 Index = 0; Index < NumQueues; Index++)
436   Вызывает LocalQueues[Index].store(0, std::memory_order_relaxed)
439 Вызывает NumLocalQueues.store(0, std::memory_order_release)
```

<a id="sym-1206452"></a>

## LowLevelTasks::Private::FOversubscriptionTls::GetIsOversubscriptionAllowedRef

Source/Runtime/Core/Public/Async/Fundamental/Oversubscription.h, строка 16 · prototype

```
bool & LowLevelTasks::Private::FOversubscriptionTls::GetIsOversubscriptionAllowedRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-1206453"></a>

## LowLevelTasks::Private::FOversubscriptionTls::IsOversubscriptionAllowed

Source/Runtime/Core/Public/Async/Fundamental/Oversubscription.h, строка 19 · function

```
bool LowLevelTasks::Private::FOversubscriptionTls::IsOversubscriptionAllowed()
```

AST · строки 19–19

```
19 Возвращает bIsOversubscriptionAllowed
```

<a id="sym-1206454"></a>

## LowLevelTasks::Private::FOversubscriptionAllowedScope::UE_NONCOPYABLE

Source/Runtime/Core/Public/Async/Fundamental/Oversubscription.h, строка 24 · prototype

```
LowLevelTasks::Private::FOversubscriptionAllowedScope::UE_NONCOPYABLE(FOversubscriptionAllowedScope)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1206455"></a>

## LowLevelTasks::Private::FOversubscriptionAllowedScope::FOversubscriptionAllowedScope

Source/Runtime/Core/Public/Async/Fundamental/Oversubscription.h, строка 27 · function

```
LowLevelTasks::Private::FOversubscriptionAllowedScope::FOversubscriptionAllowedScope(bool bIsOversubscriptionAllowed)
```

AST · строки 27–32

```
28 Инициализирует — : bValue(FOversubscriptionTls::GetIsOversubscriptionAllowedRef()) , bPreviousValue(bValue)
31 Записывает в bValue значение bIsOversubscriptionAllowed
```

<a id="sym-1206456"></a>

## LowLevelTasks::Private::FOversubscriptionAllowedScope::~FOversubscriptionAllowedScope

Source/Runtime/Core/Public/Async/Fundamental/Oversubscription.h, строка 34 · function

```
LowLevelTasks::Private::FOversubscriptionAllowedScope::~FOversubscriptionAllowedScope()
```

Выполняет присваивание bValue из bPreviousValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в bValue значение bPreviousValue
```

<a id="sym-1206457"></a>

## LowLevelTasks::FOversubscriptionScope::UE_NONCOPYABLE

Source/Runtime/Core/Public/Async/Fundamental/Oversubscription.h, строка 51 · prototype

```
LowLevelTasks::FOversubscriptionScope::UE_NONCOPYABLE(FOversubscriptionScope)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1206458"></a>

## LowLevelTasks::FOversubscriptionScope::FOversubscriptionScope

Source/Runtime/Core/Public/Async/Fundamental/Oversubscription.h, строка 54 · function

```
LowLevelTasks::FOversubscriptionScope::FOversubscriptionScope(bool bCondition=true)
```

AST · строки 54–60

```
56 Если (bCondition)
58   Вызывает TryIncrementOversubscription()
```

<a id="sym-1206459"></a>

## LowLevelTasks::FOversubscriptionScope::~FOversubscriptionScope

Source/Runtime/Core/Public/Async/Fundamental/Oversubscription.h, строка 62 · function

```
LowLevelTasks::FOversubscriptionScope::~FOversubscriptionScope()
```

AST · строки 62–68

```
64 Если (bIncrementOversubscriptionEmitted)
66   Вызывает DecrementOversubscription()
```

<a id="sym-1206460"></a>

## LowLevelTasks::FOversubscriptionScope::TryIncrementOversubscription

Source/Runtime/Core/Public/Async/Fundamental/Oversubscription.h, строка 71 · prototype

```
void LowLevelTasks::FOversubscriptionScope::TryIncrementOversubscription()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 58](symbols-1207.md#sym-1206458)

<a id="sym-1206461"></a>

## LowLevelTasks::FOversubscriptionScope::DecrementOversubscription

Source/Runtime/Core/Public/Async/Fundamental/Oversubscription.h, строка 72 · prototype

```
void LowLevelTasks::FOversubscriptionScope::DecrementOversubscription()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 66](symbols-1207.md#sym-1206459)

<a id="sym-1206462"></a>

## LowLevelTasks::FSchedulerTls::FTlsValues::IsBackgroundWorker

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 63 · function

```
bool LowLevelTasks::FSchedulerTls::FTlsValues::IsBackgroundWorker()
```

Результат определяет оператор == для левого операнда WorkerType и правого операнда EWorkerType::Background.

AST · строки 63–66

```
65 Возвращает WorkerType == EWorkerType::Background
```

<a id="sym-1206463"></a>

## LowLevelTasks::FSchedulerTls::FTlsValues::IsStandbyWorker

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 68 · function

```
bool LowLevelTasks::FSchedulerTls::FTlsValues::IsStandbyWorker()
```

AST · строки 68–71

```
70 Возвращает bIsStandbyWorker
```

<a id="sym-1206464"></a>

## LowLevelTasks::FSchedulerTls::FTlsValues::SetStandbyWorker

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 73 · function

```
void LowLevelTasks::FSchedulerTls::FTlsValues::SetStandbyWorker(bool bInIsStandbyWorker)
```

Выполняет присваивание bIsStandbyWorker из bInIsStandbyWorker. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–76

```
75 Записывает в bIsStandbyWorker значение bInIsStandbyWorker
```

<a id="sym-1206465"></a>

## LowLevelTasks::FSchedulerTls::FTlsValues::operator new

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 78 · prototype

```
void * LowLevelTasks::FSchedulerTls::FTlsValues::operator new(size_t Size)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188307)

<a id="sym-1206466"></a>

## LowLevelTasks::FSchedulerTls::FTlsValues::operator delete

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 79 · prototype

```
void LowLevelTasks::FSchedulerTls::FTlsValues::operator delete(void * Ptr)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188308)

<a id="sym-1206467"></a>

## LowLevelTasks::FSchedulerTls::FTlsValuesHolder::FTlsValuesHolder

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 84 · prototype

```
LowLevelTasks::FSchedulerTls::FTlsValuesHolder::FTlsValuesHolder()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188312)

<a id="sym-1206468"></a>

## LowLevelTasks::FSchedulerTls::FTlsValuesHolder::~FTlsValuesHolder

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 85 · prototype

```
LowLevelTasks::FSchedulerTls::FTlsValuesHolder::~FTlsValuesHolder()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188313)

<a id="sym-1206469"></a>

## LowLevelTasks::FSchedulerTls::IsWorkerThread

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 94 · prototype

```
bool LowLevelTasks::FSchedulerTls::IsWorkerThread() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188334)

<a id="sym-1206470"></a>

## LowLevelTasks::FSchedulerTls::HasPendingWakeUp

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 97 · prototype

```
bool LowLevelTasks::FSchedulerTls::HasPendingWakeUp() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188328)

<a id="sym-1206471"></a>

## LowLevelTasks::FSchedulerTls::GetTlsValuesRef

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 99 · prototype

```
FTlsValues & LowLevelTasks::FSchedulerTls::GetTlsValuesRef()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188317)

<a id="sym-1206472"></a>

## LowLevelTasks::FScheduler::UE_NONCOPYABLE

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 104 · prototype

```
LowLevelTasks::FScheduler::UE_NONCOPYABLE(FScheduler)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1206473"></a>

## LowLevelTasks::FScheduler::Get

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 113 · prototype

```
FScheduler & LowLevelTasks::FScheduler::Get()
```

[Разбор связанной реализации](symbols-1207.md#sym-1206501)

<a id="sym-1206474"></a>

## LowLevelTasks::FScheduler::StartWorkers

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 116 · prototype

```
void LowLevelTasks::FScheduler::StartWorkers(uint32 NumForegroundWorkers=0,uint32 NumBackgroundWorkers=0,FThread::EForkable IsForkable=FThread::NonForkable,EThreadPriority InWorkerPriority=EThreadPriority::TPri_Normal,EThreadPriority InBackgroundPriority=EThreadPriority::TPri_BelowNormal,uint64 InWorkerAffinity=0,uint64 InBackgroundAffinity=0,uint32 InWorkersStackSize=0)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188320)

Комментарий исходника

```
start number of workers where 0 is the system default
```

<a id="sym-1206475"></a>

## LowLevelTasks::FScheduler::StopWorkers

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 117 · prototype

```
void LowLevelTasks::FScheduler::StopWorkers(bool DrainGlobalQueue=true)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188327)

<a id="sym-1206476"></a>

## LowLevelTasks::FScheduler::RestartWorkers

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 118 · prototype

```
void LowLevelTasks::FScheduler::RestartWorkers(uint32 NumForegroundWorkers=0,uint32 NumBackgroundWorkers=0,FThread::EForkable IsForkable=FThread::NonForkable,EThreadPriority WorkerPriority=EThreadPriority::TPri_Normal,EThreadPriority BackgroundPriority=EThreadPriority::TPri_BelowNormal,uint64 InWorkerAffinity=0,uint64 InBackgroundAffinity=0,uint32 InWorkersStackSize=0)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188329)

<a id="sym-1206477"></a>

## LowLevelTasks::FScheduler::TryLaunch

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 121 · prototype

```
bool LowLevelTasks::FScheduler::TryLaunch(FTask & Task,EQueuePreference QueuePreference=EQueuePreference::DefaultPreference,bool bWakeUpWorker=true)
```

[Разбор связанной реализации](symbols-1207.md#sym-1206497)

Комментарий исходника

```
try to launch the task, the return value will specify if the task was in the ready state and has been launched
```

<a id="sym-1206478"></a>

## LowLevelTasks::FScheduler::GetNumWorkers

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 124 · prototype

```
uint32 LowLevelTasks::FScheduler::GetNumWorkers() const
```

[Разбор связанной реализации](symbols-1207.md#sym-1206498)

Комментарий исходника

```
number of instantiated workers
```

<a id="sym-1206479"></a>

## LowLevelTasks::FScheduler::GetMaxNumWorkers

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 127 · prototype

```
uint32 LowLevelTasks::FScheduler::GetMaxNumWorkers() const
```

[Разбор связанной реализации](symbols-1207.md#sym-1206499)

Комментарий исходника

```
maximum number of workers, including standby workers (Oversubscription)
```

<a id="sym-1206480"></a>

## LowLevelTasks::FScheduler::GetWorkerPriority

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 130 · function

```
EThreadPriority LowLevelTasks::FScheduler::GetWorkerPriority() const
```

AST · строки 130–130

```
130 Возвращает WorkerPriority
```

<a id="sym-1206481"></a>

## LowLevelTasks::FScheduler::GetBackgroundPriority

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 133 · function

```
EThreadPriority LowLevelTasks::FScheduler::GetBackgroundPriority() const
```

AST · строки 133–133

```
133 Возвращает BackgroundPriority
```

<a id="sym-1206482"></a>

## LowLevelTasks::FScheduler::IsOversubscriptionLimitReached

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 136 · prototype

```
bool LowLevelTasks::FScheduler::IsOversubscriptionLimitReached(ETaskPriority TaskPriority) const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188324)

Комментарий исходника

```
determine if we're currently out of workers for a given task priority
```

<a id="sym-1206483"></a>

## LowLevelTasks::FScheduler::GetOversubscriptionLimitReachedEvent

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 142 · prototype

```
FOversubscriptionLimitReached & LowLevelTasks::FScheduler::GetOversubscriptionLimitReachedEvent()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188325)

Комментарий исходника

```
event that will fire when the scheduler has reached its oversubscription limit (all threads are waiting).
note: This event can be broadcasted from any thread so the receiver needs to be thread-safe
For optimal performance, avoid binding UObjects to this event and use AddRaw/AddLambda instead.
Also, what's happening inside that callback should be as brief and simple as possible (i.e. raising an event)
```

<a id="sym-1206484"></a>

## LowLevelTasks::FScheduler::FScheduler

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 144 · prototype

```
LowLevelTasks::FScheduler::FScheduler()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206485"></a>

## LowLevelTasks::FScheduler::~FScheduler

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 145 · prototype

```
LowLevelTasks::FScheduler::~FScheduler()
```

[Разбор связанной реализации](symbols-1207.md#sym-1206502)

<a id="sym-1206486"></a>

## LowLevelTasks::FScheduler::ExecuteTask

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 148 · prototype

```
FTask * LowLevelTasks::FScheduler::ExecuteTask(FTask * InTask)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188326)

<a id="sym-1206487"></a>

## LowLevelTasks::FScheduler::CreateWorker

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 149 · prototype

```
TUniquePtr<FThread> LowLevelTasks::FScheduler::CreateWorker(uint32 WorkerId,const TCHAR * Name,bool bPermitBackgroundWork=false,FThread::EForkable IsForkable=FThread::NonForkable,Private::FWaitEvent * ExternalWorkerEvent=nullptr,FSchedulerTls::FLocalQueueType * ExternalWorkerLocalQueue=nullptr,EThreadPriority Priority=EThreadPriority::TPri_Normal,uint64 InAffinity=0,uint32 StackSize=0)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188318)

<a id="sym-1206488"></a>

## LowLevelTasks::FScheduler::WorkerMain

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 150 · prototype

```
void LowLevelTasks::FScheduler::WorkerMain(Private::FWaitEvent * WorkerEvent,FSchedulerTls::FLocalQueueType * ExternalWorkerLocalQueue,uint32 WaitCycles,bool bPermitBackgroundWork)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188340)

<a id="sym-1206489"></a>

## LowLevelTasks::FScheduler::StandbyLoop

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 151 · prototype

```
void LowLevelTasks::FScheduler::StandbyLoop(Private::FWaitEvent * WorkerEvent,FSchedulerTls::FLocalQueueType * ExternalWorkerLocalQueue,uint32 WaitCycles,bool bPermitBackgroundWork)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188338)

<a id="sym-1206490"></a>

## LowLevelTasks::FScheduler::WorkerLoop

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 152 · prototype

```
void LowLevelTasks::FScheduler::WorkerLoop(Private::FWaitEvent * WorkerEvent,FSchedulerTls::FLocalQueueType * ExternalWorkerLocalQueue,uint32 WaitCycles,bool bPermitBackgroundWork)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188339)

<a id="sym-1206491"></a>

## LowLevelTasks::FScheduler::LaunchInternal

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 153 · prototype

```
void LowLevelTasks::FScheduler::LaunchInternal(FTask & Task,EQueuePreference QueuePreference,bool bWakeUpWorker)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188330)

<a id="sym-1206492"></a>

## LowLevelTasks::FScheduler::WakeUpWorker

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 154 · prototype

```
bool LowLevelTasks::FScheduler::WakeUpWorker(bool bBackgroundWorker)
```

[Разбор связанной реализации](symbols-1207.md#sym-1206500)

<a id="sym-1206493"></a>

## LowLevelTasks::FScheduler::IncrementOversubscription

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 155 · prototype

```
void LowLevelTasks::FScheduler::IncrementOversubscription()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188331)

<a id="sym-1206494"></a>

## LowLevelTasks::FScheduler::DecrementOversubscription

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 156 · prototype

```
void LowLevelTasks::FScheduler::DecrementOversubscription()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188332)

<a id="sym-1206495"></a>

## LowLevelTasks::FScheduler::TryExecuteTaskFrom

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 158 · prototype

```
bool LowLevelTasks::FScheduler::TryExecuteTaskFrom(Private::FWaitEvent * WaitEvent,QueueType * Queue,Private::FOutOfWork & OutOfWork,bool bPermitBackgroundWork)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188335)

<a id="sym-1206496"></a>

## LowLevelTasks::TryLaunch

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 182 · function

```
UE_FORCEINLINE_HINT bool LowLevelTasks::TryLaunch(FTask & Task,EQueuePreference QueuePreference=EQueuePreference::DefaultPreference,bool bWakeUpWorker=true)
```

AST · строки 182–185

```
184 Возвращает FScheduler::Get().TryLaunch(Task, QueuePreference, bWakeUpWorker)
```

<a id="sym-1206497"></a>

## LowLevelTasks::FScheduler::TryLaunch

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 190 · function

```
bool LowLevelTasks::FScheduler::TryLaunch(FTask & Task,EQueuePreference QueuePreference,bool bWakeUpWorker)
```

AST · строки 190–198

```
192 Если (Task.TryPrepareLaunch())
194   Вызывает LaunchInternal(Task, QueuePreference, bWakeUpWorker)
195   Возвращает true
197 Возвращает false
```

<a id="sym-1206498"></a>

## LowLevelTasks::FScheduler::GetNumWorkers

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 200 · function

```
uint32 LowLevelTasks::FScheduler::GetNumWorkers() const
```

Возвращает результат ActiveWorkers.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает ActiveWorkers.load(std::memory_order_relaxed)
```

<a id="sym-1206499"></a>

## LowLevelTasks::FScheduler::GetMaxNumWorkers

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 206 · function

```
uint32 LowLevelTasks::FScheduler::GetMaxNumWorkers() const
```

Возвращает результат WorkerLocalQueues.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает WorkerLocalQueues.Num()
```

<a id="sym-1206500"></a>

## LowLevelTasks::FScheduler::WakeUpWorker

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 211 · function

```
bool LowLevelTasks::FScheduler::WakeUpWorker(bool bBackgroundWorker)
```

AST · строки 211–214

```
213 Возвращает WaitingQueue[bBackgroundWorker].Notify() != 0
```

<a id="sym-1206501"></a>

## LowLevelTasks::FScheduler::Get

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 216 · function

```
FScheduler & LowLevelTasks::FScheduler::Get()
```

Границы Ctags · строки 216–219

```
218 Возвращает Singleton
```

<a id="sym-1206502"></a>

## LowLevelTasks::FScheduler::~FScheduler

Source/Runtime/Core/Public/Async/Fundamental/Scheduler.h, строка 221 · function

```
LowLevelTasks::FScheduler::~FScheduler()
```

Передаёт управление StopWorkers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 221–224

```
223 Вызывает StopWorkers()
```

<a id="sym-1206503"></a>

## LowLevelTasks::DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 17 · prototype

```
LowLevelTasks::DECLARE_LOG_CATEGORY_EXTERN(LowLevelTasks,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1206504"></a>

## LowLevelTasks::ToString

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 35 · function

```
const TCHAR * LowLevelTasks::ToString(ETaskPriority Priority)
```

AST · строки 35–51

```
37 Если (Priority < ETaskPriority::High || Priority >= ETaskPriority::Count)
39   Возвращает nullptr
42 Объявляет — const TCHAR* TaskPriorityToStr[] = { TEXT("High"), TEXT("Normal"), TEXT("BackgroundHigh"), TEXT("BackgroundNormal"), TEXT("BackgroundLow") };
50 Возвращает TaskPriorityToStr[(int32)Priority]
```

<a id="sym-1206505"></a>

## LowLevelTasks::ToTaskPriority

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 53 · function

```
bool LowLevelTasks::ToTaskPriority(const TCHAR * PriorityStr,ETaskPriority & OutPriority)
```

AST · строки 53–86

```
55 Если (FCString::Stricmp(PriorityStr, ToString(ETaskPriority::High)) == 0)
57   Записывает в OutPriority значение ETaskPriority::High
58   Возвращает true
61 Если (FCString::Stricmp(PriorityStr, ToString(ETaskPriority::Normal)) == 0)
63   Записывает в OutPriority значение ETaskPriority::Normal
64   Возвращает true
67 Если (FCString::Stricmp(PriorityStr, ToString(ETaskPriority::BackgroundHigh)) == 0)
69   Записывает в OutPriority значение ETaskPriority::BackgroundHigh
70   Возвращает true
73 Если (FCString::Stricmp(PriorityStr, ToString(ETaskPriority::BackgroundNormal)) == 0)
75   Записывает в OutPriority значение ETaskPriority::BackgroundNormal
76   Возвращает true
79 Если (FCString::Stricmp(PriorityStr, ToString(ETaskPriority::BackgroundLow)) == 0)
81   Записывает в OutPriority значение ETaskPriority::BackgroundLow
82   Возвращает true
85 Возвращает false
```

<a id="sym-1206506"></a>

## LowLevelTasks::TDeleter::TDeleter

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 166 · function

```
LowLevelTasks::TDeleter::TDeleter(Type * InValue)
```

AST · строки 166–168

```
166 Инициализирует — : Value(InValue)
167 Пустое тело функции.
```

<a id="sym-1206507"></a>

## LowLevelTasks::TDeleter::TDeleter

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 170 · prototype

```
LowLevelTasks::TDeleter::TDeleter(const TDeleter &)
```

Явное объявление · строки 170–170

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206508"></a>

## LowLevelTasks::TDeleter::TDeleter

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 171 · function

```
LowLevelTasks::TDeleter::TDeleter(TDeleter && Other)
```

AST · строки 171–174

```
171 Инициализирует — : Value(Other.Value)
173 Записывает в Other.Value значение nullptr
```

<a id="sym-1206509"></a>

## LowLevelTasks::TDeleter::operator ->

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 176 · function

```
Type * LowLevelTasks::TDeleter::operator ->() const
```

AST · строки 176–179

```
178 Возвращает Value
```

<a id="sym-1206510"></a>

## LowLevelTasks::TDeleter::~TDeleter

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 181 · function

```
LowLevelTasks::TDeleter::~TDeleter()
```

AST с фрагментами · строки 181–187

```
183 Если (Value)
185   Вызывает (Value->*DeleteFunction)()
```

<a id="sym-1206511"></a>

## LowLevelTasks::Tasks_Impl::FTaskBase::UE_NONCOPYABLE

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 203 · prototype

```
LowLevelTasks::Tasks_Impl::FTaskBase::UE_NONCOPYABLE(FTaskBase)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1206512"></a>

## LowLevelTasks::Tasks_Impl::FTaskBase::FPackedData::FPackedData

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 218 · function

```
LowLevelTasks::Tasks_Impl::FTaskBase::FPackedData::FPackedData(uintptr_t InPackedData)
```

AST · строки 218–219

```
218 Инициализирует — : PackedData(InPackedData)
219 Пустое тело функции.
```

<a id="sym-1206513"></a>

## LowLevelTasks::Tasks_Impl::FTaskBase::FPackedData::FPackedData

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 221 · function

```
LowLevelTasks::Tasks_Impl::FTaskBase::FPackedData::FPackedData()
```

AST · строки 221–230

```
222 Инициализирует — : State((uintptr_t)ETaskState::CompletedFlag) , DebugName(0ull) , Priority((uintptr_t)ETaskPriority::Count) , Flags((uintptr_t)ETaskFlags::DefaultFlags)
227 Операция — static_assert(uintptr_t(ETaskPriority::Count) <= (1ull << 3), "Not enough bits to store ETaskPriority");
228 Операция — static_assert(uintptr_t(ETaskState::Count) <= (1ull << 6), "Not enough bits to store ETaskState");
229 Операция — static_assert(uintptr_t(ETaskFlags::AllowEverything) < (1ull << 2), "Not enough bits to store ETaskFlags");
```

<a id="sym-1206514"></a>

## LowLevelTasks::Tasks_Impl::FTaskBase::FPackedData::FPackedData

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 233 · function

```
LowLevelTasks::Tasks_Impl::FTaskBase::FPackedData::FPackedData(const TCHAR * InDebugName,ETaskPriority InPriority,ETaskState InState,ETaskFlags InFlags)
```

AST · строки 233–245

```
234 Инициализирует — : State((uintptr_t)InState) , DebugName(reinterpret_cast<uintptr_t>(InDebugName)) , Priority((uintptr_t)InPriority) , Flags((uintptr_t)InFlags)
240 Вызывает checkSlow(reinterpret_cast<uintptr_t>(InDebugName) < (1ull << 53))
241 Вызывает checkSlow((uintptr_t)InPriority < (1ull << 3))
242 Вызывает checkSlow((uintptr_t)InState < (1ull << 6))
243 Вызывает checkSlow((uintptr_t)InFlags < (1ull << 2))
244 Операция — static_assert(sizeof(FPackedData) == sizeof(uintptr_t), "Packed data needs to be pointer size");
```

<a id="sym-1206515"></a>

## LowLevelTasks::Tasks_Impl::FTaskBase::FPackedData::FPackedData

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 247 · function

```
LowLevelTasks::Tasks_Impl::FTaskBase::FPackedData::FPackedData(const FPackedData & Other,ETaskState State)
```

AST · строки 247–250

```
248 Инициализирует — : FPackedData(Other.GetDebugName(), Other.GetPriority(), State, Other.GetFlags())
249 Пустое тело функции.
```

<a id="sym-1206516"></a>

## LowLevelTasks::Tasks_Impl::FTaskBase::FPackedData::GetDebugName

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 252 · function

```
const TCHAR * LowLevelTasks::Tasks_Impl::FTaskBase::FPackedData::GetDebugName() const
```

AST · строки 252–255

```
254 Возвращает reinterpret_cast<const TCHAR*>(DebugName)
```

<a id="sym-1206517"></a>

## LowLevelTasks::Tasks_Impl::FTaskBase::FPackedData::GetPriority

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 257 · function

```
ETaskPriority LowLevelTasks::Tasks_Impl::FTaskBase::FPackedData::GetPriority() const
```

Возвращает результат ETaskPriority с аргументами Priority. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает ETaskPriority(Priority)
```

<a id="sym-1206518"></a>

## LowLevelTasks::Tasks_Impl::FTaskBase::FPackedData::GetState

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 262 · function

```
ETaskState LowLevelTasks::Tasks_Impl::FTaskBase::FPackedData::GetState() const
```

Возвращает результат ETaskState с аргументами State. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает ETaskState(State)
```

<a id="sym-1206519"></a>

## LowLevelTasks::Tasks_Impl::FTaskBase::FPackedData::GetFlags

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 267 · function

```
ETaskFlags LowLevelTasks::Tasks_Impl::FTaskBase::FPackedData::GetFlags() const
```

Возвращает результат ETaskFlags с аргументами Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает ETaskFlags(Flags)
```

<a id="sym-1206520"></a>

## LowLevelTasks::Tasks_Impl::FTaskBase::FPackedDataAtomic::fetch_or

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 278 · function

```
ETaskState LowLevelTasks::Tasks_Impl::FTaskBase::FPackedDataAtomic::fetch_or(ETaskState State,std::memory_order Order)
```

AST · строки 278–281

```
280 Возвращает ETaskState(FPackedData(PackedData.fetch_or(uintptr_t(State), Order)).State)
```

<a id="sym-1206521"></a>

## LowLevelTasks::Tasks_Impl::FTaskBase::FPackedDataAtomic::compare_exchange_strong

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 283 · function

```
bool LowLevelTasks::Tasks_Impl::FTaskBase::FPackedDataAtomic::compare_exchange_strong(FPackedData & Expected,FPackedData Desired,std::memory_order Success,std::memory_order Failure)
```

Возвращает результат PackedData.compare_exchange_strong с аргументами Expected.PackedData, Desired.PackedData, Success, Failure. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает PackedData.compare_exchange_strong(Expected.PackedData, Desired.PackedData, Success, Failure)
```

<a id="sym-1206522"></a>

## LowLevelTasks::Tasks_Impl::FTaskBase::FPackedDataAtomic::compare_exchange_strong

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 288 · function

```
bool LowLevelTasks::Tasks_Impl::FTaskBase::FPackedDataAtomic::compare_exchange_strong(FPackedData & Expected,FPackedData Desired,std::memory_order Order)
```

Возвращает результат PackedData.compare_exchange_strong с аргументами Expected.PackedData, Desired.PackedData, Order. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает PackedData.compare_exchange_strong(Expected.PackedData, Desired.PackedData, Order)
```

<a id="sym-1206523"></a>

## LowLevelTasks::Tasks_Impl::FTaskBase::FPackedDataAtomic::load

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 293 · function

```
FPackedData LowLevelTasks::Tasks_Impl::FTaskBase::FPackedDataAtomic::load(std::memory_order Order) const
```

Возвращает результат PackedData.load с аргументами Order. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает PackedData.load(Order)
```

<a id="sym-1206524"></a>

## LowLevelTasks::Tasks_Impl::FTaskBase::FPackedDataAtomic::store

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 298 · function

```
void LowLevelTasks::Tasks_Impl::FTaskBase::FPackedDataAtomic::store(const FPackedData & Expected,std::memory_order Order)
```

Передаёт управление PackedData.store с аргументами Expected.PackedData, Order. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает PackedData.store(Expected.PackedData, Order)
```

<a id="sym-1206525"></a>

## LowLevelTasks::Tasks_Impl::FTaskBase::FTaskBase

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 311 · prototype

```
LowLevelTasks::Tasks_Impl::FTaskBase::FTaskBase()
```

Явное объявление · строки 311–311

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206526"></a>

## LowLevelTasks::FTask::UE_NONCOPYABLE

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 323 · prototype

```
LowLevelTasks::FTask::UE_NONCOPYABLE(FTask)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1206527"></a>

## LowLevelTasks::FTask::IsCompleted

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 330 · function

```
bool LowLevelTasks::FTask::IsCompleted(std::memory_order MemoryOrder=std::memory_order_seq_cst) const
```

AST · строки 330–334

```
332 Объявляет — ETaskState State = PackedData.load(MemoryOrder).GetState();
333 Возвращает EnumHasAnyFlags(State, ETaskState::CompletedFlag)
```

<a id="sym-1206528"></a>

## LowLevelTasks::FTask::WasCanceled

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 337 · function

```
bool LowLevelTasks::FTask::WasCanceled() const
```

AST · строки 337–341

```
339 Объявляет — ETaskState State = PackedData.load(std::memory_order_relaxed).GetState();
340 Возвращает EnumHasAnyFlags(State, ETaskState::CanceledFlag)
```

<a id="sym-1206529"></a>

## LowLevelTasks::FTask::WasExpedited

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 344 · function

```
bool LowLevelTasks::FTask::WasExpedited() const
```

AST · строки 344–348

```
346 Объявляет — ETaskState State = PackedData.load(std::memory_order_acquire).GetState();
347 Возвращает EnumHasAnyFlags(State, ETaskState::ExpeditedFlag | ETaskState::CompletedFlag)
```

<a id="sym-1206530"></a>

## LowLevelTasks::FTask::IsReady

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 351 · function

```
bool LowLevelTasks::FTask::IsReady() const
```

AST · строки 351–355

```
353 Объявляет — ETaskState State = PackedData.load(std::memory_order_relaxed).GetState();
354 Возвращает !EnumHasAnyFlags(State, ~ETaskState::CanceledFlag)
```

<a id="sym-1206531"></a>

## LowLevelTasks::FTask::GetActiveTask

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 359 · prototype

```
const FTask * LowLevelTasks::FTask::GetActiveTask()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188333)

Комментарий исходника

```
Called by internal code to get the low level task executing on the current thread, may return null
```

<a id="sym-1206532"></a>

## LowLevelTasks::FTask::GetActiveTask

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 361 · function

```
UE_FORCEINLINE_HINT const FTask * LowLevelTasks::FTask::GetActiveTask()
```

AST · строки 361–364

```
363 Возвращает ActiveTask
```

<a id="sym-1206533"></a>

## LowLevelTasks::FTask::TryCancel

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 368 · prototype

```
bool LowLevelTasks::FTask::TryCancel(ECancellationFlags CancellationFlags=ECancellationFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1207.md#sym-1206565)

Комментарий исходника

```
Try to cancel the task if it has not been launched yet
```

<a id="sym-1206534"></a>

## LowLevelTasks::FTask::TryRevive

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 374 · prototype

```
bool LowLevelTasks::FTask::TryRevive()
```

[Разбор связанной реализации](symbols-1207.md#sym-1206566)

Комментарий исходника

```
Try to revive a canceled task (as in reverting the cancellation as if it never happened).
If it had been canceled and the scheduler has not run it yet this will succeed and return true.
```

<a id="sym-1206535"></a>

## LowLevelTasks::FTask::TryExpedite

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 382 · prototype

```
bool LowLevelTasks::FTask::TryExpedite()
```

[Разбор связанной реализации](symbols-1207.md#sym-1206571)

Комментарий исходника

```
Try to expedite the task, if possible it will run immediately 
but it will not set the completed state until the scheduler has executed it, because the scheduler still holds a reference.
To check for completion in the context of expediting use WasExpedited. The TaskHandle cannot be reused until IsCompleted returns true.
@param Continuation: optional Continuation that needs to be executed or scheduled by the caller (can only be non null if the operation returned true)
```

<a id="sym-1206536"></a>

## LowLevelTasks::FTask::TryExpedite

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 383 · prototype

```
bool LowLevelTasks::FTask::TryExpedite(FTask * & Continuation)
```

[Разбор связанной реализации](symbols-1207.md#sym-1206570)

<a id="sym-1206537"></a>

## LowLevelTasks::FTask::TryExecute

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 389 · prototype

```
bool LowLevelTasks::FTask::TryExecute()
```

[Разбор связанной реализации](symbols-1207.md#sym-1206568)

Комментарий исходника

```
Try to execute the task, if it has not been launched yet the task will execute immediately.
@param Continuation: optional Continuation that needs to be executed or scheduled by the caller (can only be non null if the operation returned true)
```

<a id="sym-1206538"></a>

## LowLevelTasks::FTask::TryExecute

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 390 · prototype

```
bool LowLevelTasks::FTask::TryExecute(FTask * & Continuation)
```

[Разбор связанной реализации](symbols-1207.md#sym-1206567)

<a id="sym-1206539"></a>

## LowLevelTasks::FTask::Init

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 394 · prototype

```
void LowLevelTasks::FTask::Init(const TCHAR * InDebugName,ETaskPriority InPriority,TRunnable && InRunnable,ETaskFlags Flags=ETaskFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1207.md#sym-1206559)

Комментарий исходника

```
Initialize a new task and prepare for execution
```

<a id="sym-1206540"></a>

## LowLevelTasks::FTask::Init

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 397 · prototype

```
void LowLevelTasks::FTask::Init(const TCHAR * InDebugName,TRunnable && InRunnable,ETaskFlags Flags=ETaskFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1207.md#sym-1206562)

<a id="sym-1206541"></a>

## LowLevelTasks::FTask::GetDebugName

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 399 · prototype

```
const TCHAR * LowLevelTasks::FTask::GetDebugName() const
```

[Разбор связанной реализации](symbols-1207.md#sym-1206573)

<a id="sym-1206542"></a>

## LowLevelTasks::FTask::GetPriority

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 400 · prototype

```
ETaskPriority LowLevelTasks::FTask::GetPriority() const
```

[Разбор связанной реализации](symbols-1207.md#sym-1206557)

<a id="sym-1206543"></a>

## LowLevelTasks::FTask::IsBackgroundTask

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 401 · prototype

```
bool LowLevelTasks::FTask::IsBackgroundTask() const
```

[Разбор связанной реализации](symbols-1207.md#sym-1206574)

<a id="sym-1206544"></a>

## LowLevelTasks::FTask::AllowBusyWaiting

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 402 · prototype

```
bool LowLevelTasks::FTask::AllowBusyWaiting() const
```

[Разбор связанной реализации](symbols-1207.md#sym-1206575)

<a id="sym-1206545"></a>

## LowLevelTasks::FTask::AllowCancellation

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 403 · prototype

```
bool LowLevelTasks::FTask::AllowCancellation() const
```

[Разбор связанной реализации](symbols-1207.md#sym-1206576)

<a id="sym-1206546"></a>

## LowLevelTasks::FTask::GetInitData

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 411 · prototype

```
FInitData LowLevelTasks::FTask::GetInitData() const
```

[Разбор связанной реализации](symbols-1207.md#sym-1206577)

<a id="sym-1206547"></a>

## LowLevelTasks::FTask::GetUserData

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 413 · function

```
void * LowLevelTasks::FTask::GetUserData() const
```

AST · строки 413–413

```
413 Возвращает UserData
```

<a id="sym-1206548"></a>

## LowLevelTasks::FTask::SetUserData

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 414 · function

```
void LowLevelTasks::FTask::SetUserData(void * NewUserData) const
```

Выполняет присваивание UserData из NewUserData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 414–414

```
414 Записывает в UserData значение NewUserData
```

<a id="sym-1206549"></a>

## LowLevelTasks::FTask::FTask

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 416 · prototype

```
LowLevelTasks::FTask::FTask()
```

Явное объявление · строки 416–416

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206550"></a>

## LowLevelTasks::FTask::~FTask

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 417 · prototype

```
LowLevelTasks::FTask::~FTask()
```

[Разбор связанной реализации](symbols-1207.md#sym-1206563)

<a id="sym-1206551"></a>

## LowLevelTasks::FTask::PermitBackgroundWork

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 420 · function

```
bool LowLevelTasks::FTask::PermitBackgroundWork()
```

AST · строки 420–423

```
422 Возвращает ActiveTask && ActiveTask->IsBackgroundTask()
```

<a id="sym-1206552"></a>

## LowLevelTasks::FTask::WasCanceledOrIsExpediting

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 425 · function

```
bool LowLevelTasks::FTask::WasCanceledOrIsExpediting() const
```

AST · строки 425–429

```
427 Объявляет — ETaskState State = PackedData.load(std::memory_order_relaxed).GetState();
428 Возвращает EnumHasAnyFlags(State, ETaskState::CanceledFlag | ETaskState::RunningFlag)
```

<a id="sym-1206553"></a>

## LowLevelTasks::FTask::TryPrepareLaunch

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 431 · prototype

```
bool LowLevelTasks::FTask::TryPrepareLaunch()
```

[Разбор связанной реализации](symbols-1207.md#sym-1206564)

<a id="sym-1206554"></a>

## LowLevelTasks::FTask::TryFinish

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 434 · prototype

```
void LowLevelTasks::FTask::TryFinish()
```

[Разбор связанной реализации](symbols-1207.md#sym-1206569)

Комментарий исходника

```
after calling this function the task can be considered dead
```

<a id="sym-1206555"></a>

## LowLevelTasks::FTask::ExecuteTask

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 436 · prototype

```
FTask * LowLevelTasks::FTask::ExecuteTask()
```

[Разбор связанной реализации](symbols-1207.md#sym-1206572)

<a id="sym-1206556"></a>

## LowLevelTasks::FTask::InheritParentData

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 437 · prototype

```
void LowLevelTasks::FTask::InheritParentData(ETaskPriority & Priority)
```

[Разбор связанной реализации](symbols-1207.md#sym-1206558)

<a id="sym-1206557"></a>

## LowLevelTasks::FTask::GetPriority

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 444 · function

```
ETaskPriority LowLevelTasks::FTask::GetPriority() const
```

AST · строки 444–447

```
446 Возвращает PackedData.load(std::memory_order_relaxed).GetPriority()
```

<a id="sym-1206558"></a>

## LowLevelTasks::FTask::InheritParentData

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 449 · function

```
void LowLevelTasks::FTask::InheritParentData(ETaskPriority & Priority)
```

AST · строки 449–468

```
451 Объявляет — const FTask* LocalActiveTask = FTask::GetActiveTask();
452 Если (LocalActiveTask != nullptr)
454   Если (Priority == ETaskPriority::Inherit)
456     Записывает в Priority значение LocalActiveTask->GetPriority()
458   Записывает в UserData значение LocalActiveTask->GetUserData()
460 Иначе
462   Если (Priority == ETaskPriority::Inherit)
464     Записывает в Priority значение ETaskPriority::Default
466   Записывает в UserData значение nullptr
```

<a id="sym-1206559"></a>

## LowLevelTasks::FTask::Init

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 471 · function

```
void LowLevelTasks::FTask::Init(const TCHAR * InDebugName,ETaskPriority InPriority,TRunnable && InRunnable,ETaskFlags Flags)
```

AST · строки 471–502

```
473 Вызывает checkf(IsCompleted(), TEXT("State: %d"), int32{EnumToUnderlyingType(PackedData.load(std::memory_order_relaxed).GetState())})
474 Вызывает checkSlow(!Runnable.IsSet())
477 Если (std::is_same_v<FTask*, decltype(UE::Core::Private::IsInvocable::DeclVal<TRunnable>()())>)
479   Записывает в Runnable значение [LocalRunnable = Forward<TRunnable>(InRunnable)](const bool bNotCanceled) mutable -> FTask* { if (bNotCanceled) { FTask* Task = LocalRunnable(); return Task; } return nullptr; }
489 Иначе
491   Записывает в Runnable значение [LocalRunnable = Forward<TRunnable>(InRunnable)](const bool bNotCanceled) mutable -> FTask* { if (bNotCanceled) { LocalRunnable(); } return nullptr; }
500 Вызывает InheritParentData(InPriority)
501 Вызывает PackedData.store(FPackedData(InDebugName, InPriority, ETaskState::Ready, Flags), std::memory_order_release)
```

<a id="sym-1206560"></a>

## LowLevelTasks::FTask::Init::__anon7d4049920202

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 480 · function

```
FTask * LowLevelTasks::FTask::Init::__anon7d4049920202(const bool bNotCanceled)
```

Лямбда AST · строки 480–487

```
479 Захват лямбды — [LocalRunnable = Forward<TRunnable>(InRunnable)]
481 Если (bNotCanceled)
483   Объявляет — FTask* Task = LocalRunnable();
484   Возвращает Task
486 Возвращает nullptr
```

<a id="sym-1206561"></a>

## LowLevelTasks::FTask::Init::__anon7d4049920302

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 492 · function

```
FTask * LowLevelTasks::FTask::Init::__anon7d4049920302(const bool bNotCanceled)
```

Лямбда AST · строки 492–498

```
491 Захват лямбды — [LocalRunnable = Forward<TRunnable>(InRunnable)]
493 Если (bNotCanceled)
495   Вызывает LocalRunnable()
497 Возвращает nullptr
```

<a id="sym-1206562"></a>

## LowLevelTasks::FTask::Init

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 505 · function

```
void LowLevelTasks::FTask::Init(const TCHAR * InDebugName,TRunnable && InRunnable,ETaskFlags Flags)
```

AST · строки 505–508

```
507 Вызывает Init(InDebugName, ETaskPriority::Default, Forward<TRunnable>(InRunnable), Flags)
```

<a id="sym-1206563"></a>

## LowLevelTasks::FTask::~FTask

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 510 · function

```
LowLevelTasks::FTask::~FTask()
```

AST · строки 510–513

```
512 Вызывает checkf(IsCompleted(), TEXT("State: %d"), int32{EnumToUnderlyingType(PackedData.load(std::memory_order_relaxed).GetState())})
```

<a id="sym-1206564"></a>

## LowLevelTasks::FTask::TryPrepareLaunch

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 515 · function

```
bool LowLevelTasks::FTask::TryPrepareLaunch()
```

AST · строки 515–518

```
517 Возвращает !EnumHasAnyFlags(PackedData.fetch_or(ETaskState::ScheduledFlag, std::memory_order_release), ETaskState::ScheduledFlag)
```

<a id="sym-1206565"></a>

## LowLevelTasks::FTask::TryCancel

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 520 · function

```
bool LowLevelTasks::FTask::TryCancel(ECancellationFlags CancellationFlags)
```

AST · строки 520–539

```
522 Объявляет — bool bPrelaunchCancellation = EnumHasAnyFlags(CancellationFlags, ECancellationFlags::PrelaunchCancellation);
523 Объявляет — bool bTryLaunchOnSuccess = EnumHasAllFlags(CancellationFlags, ECancellationFlags::PrelaunchCancellation | ECancellationFlags::TryLaunchOnSuccess);
525 Объявляет — FPackedData LocalPackedData = PackedData.load(std::memory_order_relaxed);
526 Объявляет — FPackedData ReadyState(LocalPackedData, ETaskState::Ready);
527 Объявляет — FPackedData ScheduledState(LocalPackedData, ETaskState::Scheduled);
529 Объявляет — bool WasCanceled = EnumHasAnyFlags(LocalPackedData.GetFlags(), ETaskFlags::AllowCancellation) && ((bPrelaunchCancellation && PackedData.compare_exchange_strong(ReadyState, FPackedData(LocalPackedData, ETaskState::CanceledAndReady), std::memory_order_acquire)) || PackedData.compare_exchange_strong(ScheduledState, FPackedData(LocalPackedData, ETaskState::Canceled), std::memory_order_acquire));
533 Если (bTryLaunchOnSuccess && WasCanceled && TryPrepareLaunch())
535   Вызывает verifySlow(ExecuteTask() == nullptr)
536   Возвращает true
538 Возвращает WasCanceled
```

<a id="sym-1206566"></a>

## LowLevelTasks::FTask::TryRevive

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 541 · function

```
bool LowLevelTasks::FTask::TryRevive()
```

AST · строки 541–554

```
543 Объявляет — FPackedData LocalPackedData = PackedData.load(std::memory_order_relaxed);
544 Вызывает checkSlow(EnumHasAnyFlags(LocalPackedData.GetState(), ETaskState::CanceledFlag))
545 Если (EnumHasAnyFlags(LocalPackedData.GetState(), ETaskState::RunningFlag))
547   Возвращает false
550 Объявляет — FPackedData CanceledReadyState(LocalPackedData, ETaskState::CanceledAndReady);
551 Объявляет — FPackedData CanceledState(LocalPackedData, ETaskState::Canceled);
552 Возвращает PackedData.compare_exchange_strong(CanceledReadyState, FPackedData(LocalPackedData, ETaskState::Ready), std::memory_order_release) || PackedData.compare_exchange_strong(CanceledState, FPackedData(LocalPackedData, ETaskState::Scheduled), std::memory_order_release)
```

<a id="sym-1206567"></a>

## LowLevelTasks::FTask::TryExecute

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 556 · function

```
bool LowLevelTasks::FTask::TryExecute(FTask * & OutContinuation)
```

AST · строки 556–564

```
558 Если (TryPrepareLaunch())
560   Записывает в OutContinuation значение ExecuteTask()
561   Возвращает true
563 Возвращает false
```

<a id="sym-1206568"></a>

## LowLevelTasks::FTask::TryExecute

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 566 · function

```
bool LowLevelTasks::FTask::TryExecute()
```

AST · строки 566–572

```
568 Объявляет — FTask* Continuation = nullptr;
569 Объявляет — bool Result = TryExecute(Continuation);
570 Вызывает checkSlow(Continuation == nullptr)
571 Возвращает Result
```

<a id="sym-1206569"></a>

## LowLevelTasks::FTask::TryFinish

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 575 · function

```
void LowLevelTasks::FTask::TryFinish()
```

AST · строки 575–591

```
577 Объявляет — const ETaskState NextState = bIsExpeditingThread ? ETaskState::ExpeditedFlag | ETaskState::ExpeditingFlag : ETaskState::ExpeditingFlag;
578 Объявляет — ETaskState PreviousState = PackedData.fetch_or(NextState, std::memory_order_acq_rel);
579 Если (bIsExpeditingThread)
581   Вызывает checkSlow(PreviousState == ETaskState::Running || PreviousState == ETaskState::Expediting)
583 Если (EnumHasAnyFlags(PreviousState, ETaskState::ExpeditingFlag))
585   Объявляет — FTaskDelegate LocalRunnable = MoveTemp(Runnable);
588   Записывает в PreviousState значение PackedData.fetch_or(ETaskState::CompletedFlag, std::memory_order_seq_cst)
589   Вызывает checkSlow(PreviousState == ETaskState::Expedited)
```

<a id="sym-1206570"></a>

## LowLevelTasks::FTask::TryExpedite

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 593 · function

```
bool LowLevelTasks::FTask::TryExpedite(FTask * & OutContinuation)
```

AST · строки 593–604

```
595 Объявляет — FPackedData LocalPackedData = PackedData.load(std::memory_order_relaxed);
596 Объявляет — FPackedData ScheduledState(LocalPackedData, ETaskState::Scheduled);
597 Если (PackedData.compare_exchange_strong(ScheduledState, FPackedData(LocalPackedData, ETaskState::Running), std::memory_order_acquire))
599   Записывает в OutContinuation значение Runnable(true)
600   Вызывает TryFinish<true>()
601   Возвращает true
603 Возвращает false
```

<a id="sym-1206571"></a>

## LowLevelTasks::FTask::TryExpedite

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 606 · function

```
bool LowLevelTasks::FTask::TryExpedite()
```

AST · строки 606–612

```
608 Объявляет — FTask* Continuation = nullptr;
609 Объявляет — bool Result = TryExpedite(Continuation);
610 Вызывает checkSlow(Continuation == nullptr)
611 Возвращает Result
```

<a id="sym-1206572"></a>

## LowLevelTasks::FTask::ExecuteTask

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 614 · function

```
FTask * LowLevelTasks::FTask::ExecuteTask()
```

AST · строки 614–636

```
616 Объявляет — ETaskState PreviousState = PackedData.fetch_or(ETaskState::RunningFlag, std::memory_order_acquire);
617 Вызывает checkSlow(EnumHasAnyFlags(PreviousState, ETaskState::ScheduledFlag))
619 Объявляет — FTask* Continuation = nullptr;
620 Если (!EnumHasAnyFlags(PreviousState, ETaskState::RunningFlag))
622   Объявляет — FTaskDelegate LocalRunnable;
623   Записывает в Continuation значение Runnable.CallAndMove(LocalRunnable, !EnumHasAnyFlags(PreviousState, ETaskState::CanceledFlag))
626   Записывает в PreviousState значение PackedData.fetch_or(ETaskState::CompletedFlag, std::memory_order_seq_cst)
627   Вызывает checkSlow(PreviousState == ETaskState::Running || PreviousState == ETaskState::CanceledAndRunning)
629 Иначе
631   Вызывает checkSlow(PreviousState == ETaskState::Running || PreviousState == ETaskState::Expediting || PreviousState == ETaskState::Expedited)
632   Вызывает TryFinish<false>()
635 Возвращает Continuation
```

<a id="sym-1206573"></a>

## LowLevelTasks::FTask::GetDebugName

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 638 · function

```
const TCHAR * LowLevelTasks::FTask::GetDebugName() const
```

AST · строки 638–641

```
640 Возвращает PackedData.load(std::memory_order_relaxed).GetDebugName()
```

<a id="sym-1206574"></a>

## LowLevelTasks::FTask::IsBackgroundTask

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 643 · function

```
bool LowLevelTasks::FTask::IsBackgroundTask() const
```

AST · строки 643–646

```
645 Возвращает PackedData.load(std::memory_order_relaxed).GetPriority() >= ETaskPriority::ForegroundCount
```

<a id="sym-1206575"></a>

## LowLevelTasks::FTask::AllowBusyWaiting

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 648 · function

```
bool LowLevelTasks::FTask::AllowBusyWaiting() const
```

AST · строки 648–651

```
650 Возвращает EnumHasAnyFlags(PackedData.load(std::memory_order_relaxed).GetFlags(), ETaskFlags::AllowBusyWaiting)
```

<a id="sym-1206576"></a>

## LowLevelTasks::FTask::AllowCancellation

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 653 · function

```
bool LowLevelTasks::FTask::AllowCancellation() const
```

AST · строки 653–656

```
655 Возвращает EnumHasAnyFlags(PackedData.load(std::memory_order_relaxed).GetFlags(), ETaskFlags::AllowCancellation)
```

<a id="sym-1206577"></a>

## LowLevelTasks::FTask::GetInitData

Source/Runtime/Core/Public/Async/Fundamental/Task.h, строка 658 · function

```
FTask::FInitData LowLevelTasks::FTask::GetInitData() const
```

AST · строки 658–662

```
660 Объявляет — FPackedData LocalPackedData = PackedData.load(std::memory_order_relaxed);
661 Возвращает { LocalPackedData.GetDebugName(), LocalPackedData.GetPriority(), LocalPackedData.GetFlags() }
```

<a id="sym-1206578"></a>

## LowLevelTasks::TTaskDelegate_Impl::MakeDummyValue

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 26 · function

```
ReturnType LowLevelTasks::TTaskDelegate_Impl::MakeDummyValue()
```

AST · строки 26–29

```
28 Возвращает *(reinterpret_cast<ReturnType*>(uintptr_t(1)))
```

<a id="sym-1206579"></a>

## LowLevelTasks::TTaskDelegate_Impl::MakeDummyValue

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 32 · function

```
void LowLevelTasks::TTaskDelegate_Impl::MakeDummyValue()
```

AST · строки 32–35

```
34 Завершает вызов без значения
```

<a id="sym-1206580"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateBase::Move

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 51 · function

```
void LowLevelTasks::TTaskDelegate::TTaskDelegateBase::Move(TTaskDelegateBase &,void *,void *,uint32)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает checkNoEntry()
```

<a id="sym-1206581"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateBase::Call

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 56 · function

```
ReturnType LowLevelTasks::TTaskDelegate::TTaskDelegateBase::Call(void *,ParamTypes...) const
```

AST · строки 56–60

```
58 Вызывает checkNoEntry()
59 Возвращает TTaskDelegate_Impl::MakeDummyValue<ReturnType>()
```

<a id="sym-1206582"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateBase::CallAndMove

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 62 · function

```
ReturnType LowLevelTasks::TTaskDelegate::TTaskDelegateBase::CallAndMove(ThisClass &,void *,uint32,ParamTypes...)
```

AST · строки 62–66

```
64 Вызывает checkNoEntry()
65 Возвращает TTaskDelegate_Impl::MakeDummyValue<ReturnType>()
```

<a id="sym-1206583"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateBase::Destroy

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 68 · function

```
void LowLevelTasks::TTaskDelegate::TTaskDelegateBase::Destroy(void *)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает checkNoEntry()
```

<a id="sym-1206584"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateBase::IsHeapAllocated

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 73 · function

```
bool LowLevelTasks::TTaskDelegate::TTaskDelegateBase::IsHeapAllocated() const
```

AST · строки 73–77

```
75 Вызывает checkNoEntry()
76 Возвращает false
```

<a id="sym-1206585"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateBase::IsSet

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 79 · function

```
bool LowLevelTasks::TTaskDelegate::TTaskDelegateBase::IsSet() const
```

AST · строки 79–83

```
81 Вызывает checkNoEntry()
82 Возвращает false
```

<a id="sym-1206586"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateBase::DelegateSize

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 85 · function

```
uint32 LowLevelTasks::TTaskDelegate::TTaskDelegateBase::DelegateSize() const
```

AST · строки 85–89

```
87 Вызывает checkNoEntry()
88 Возвращает 0
```

<a id="sym-1206587"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateDummy::Move

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 94 · function

```
void LowLevelTasks::TTaskDelegate::TTaskDelegateDummy::Move(TTaskDelegateBase &,void *,void *,uint32)
```

AST · строки 94–96

```
95 Пустое тело функции.
```

<a id="sym-1206588"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateDummy::Call

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 98 · function

```
ReturnType LowLevelTasks::TTaskDelegate::TTaskDelegateDummy::Call(void *,ParamTypes...) const
```

AST · строки 98–102

```
100 Вызывает checkf(false, TEXT("trying to Call a dummy TaskDelegate"))
101 Возвращает TTaskDelegate_Impl::MakeDummyValue<ReturnType>()
```

<a id="sym-1206589"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateDummy::CallAndMove

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 104 · function

```
ReturnType LowLevelTasks::TTaskDelegate::TTaskDelegateDummy::CallAndMove(ThisClass &,void *,uint32,ParamTypes...)
```

AST · строки 104–108

```
106 Вызывает checkf(false, TEXT("trying to Call a dummy TaskDelegate"))
107 Возвращает TTaskDelegate_Impl::MakeDummyValue<ReturnType>()
```

<a id="sym-1206590"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateDummy::Destroy

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 110 · function

```
void LowLevelTasks::TTaskDelegate::TTaskDelegateDummy::Destroy(void *)
```

AST · строки 110–112

```
111 Пустое тело функции.
```

<a id="sym-1206591"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateDummy::IsHeapAllocated

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 114 · function

```
bool LowLevelTasks::TTaskDelegate::TTaskDelegateDummy::IsHeapAllocated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 114–117

```
116 Возвращает false
```

<a id="sym-1206592"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateDummy::IsSet

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 119 · function

```
bool LowLevelTasks::TTaskDelegate::TTaskDelegateDummy::IsSet() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–122

```
121 Возвращает false
```

<a id="sym-1206593"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateDummy::DelegateSize

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 124 · function

```
uint32 LowLevelTasks::TTaskDelegate::TTaskDelegateDummy::DelegateSize() const
```

AST · строки 124–127

```
126 Возвращает 0
```

<a id="sym-1206594"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::TTaskDelegateImpl

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 137 · function

```
LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::TTaskDelegateImpl(CallableT && Callable,void * InlineData)
```

AST · строки 137–143

```
139 Операция — static_assert(::TIsInvocable<TCallableType, ParamTypes...>::Value, "TCallableType is not invocable");
140 Операция — static_assert(std::is_same_v<ReturnType, decltype(Callable(UE::Core::Private::IsInvocable::DeclVal<ParamTypes>()...))>, "TCallableType return type does not match");
141 Операция — static_assert(sizeof(TTaskDelegateImpl<TCallableType, false>) == sizeof(TTaskDelegateBase), "Size must match the Baseclass");
142 Операция — new (InlineData) TCallableType(Forward<CallableT>(Callable))
```

<a id="sym-1206595"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::Move

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 145 · function

```
void LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::Move(TTaskDelegateBase & DstWrapper,void * DstData,void * SrcData,uint32 DestInlineSize)
```

AST · строки 145–157

```
147 Объявляет — TCallableType* SrcPtr = reinterpret_cast<TCallableType*>(SrcData);
148 Если ((sizeof(TCallableType) <= DestInlineSize) && (uintptr_t(DstData) % alignof(TCallableType)) == 0)
150   Операция — new (&DstWrapper) TTaskDelegateImpl<TCallableType, false>(MoveTemp(*SrcPtr), DstData)
152 Иначе
154   Операция — new (&DstWrapper) TTaskDelegateImpl<TCallableType, true>(MoveTemp(*SrcPtr), DstData)
156 Операция — new (this) TTaskDelegateDummy()
```

<a id="sym-1206596"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::Call

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 159 · function

```
ReturnType LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::Call(void * InlineData,ParamTypes...Params) const
```

AST · строки 159–163

```
161 Объявляет — TCallableType* LocalPtr = reinterpret_cast<TCallableType*>(InlineData);
162 Возвращает Invoke(*LocalPtr, Params...)
```

<a id="sym-1206597"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::CallAndMove

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 165 · function

```
ReturnType LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::CallAndMove(ThisClass & Destination,void * InlineData,uint32 DestInlineSize,ParamTypes...Params)
```

AST с фрагментами · строки 165–172

```
167 Операция — ON_SCOPE_EXIT { Move(Destination.CallableWrapper, Destination.InlineStorage, InlineData, DestInlineSize); }
171 Возвращает Call(InlineData, Params...)
```

<a id="sym-1206598"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::Destroy

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 174 · function

```
void LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::Destroy(void * InlineData)
```

AST · строки 174–178

```
176 Объявляет — TCallableType* LocalPtr = reinterpret_cast<TCallableType*>(InlineData);
177 Вызывает LocalPtr->~TCallableType()
```

<a id="sym-1206599"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::IsHeapAllocated

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 180 · function

```
bool LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::IsHeapAllocated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 180–183

```
182 Возвращает false
```

<a id="sym-1206600"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::IsSet

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 185 · function

```
bool LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::IsSet() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 185–188

```
187 Возвращает true
```

<a id="sym-1206601"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::DelegateSize

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 190 · function

```
uint32 LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::DelegateSize() const
```

Возвращает результат sizeof с аргументами TCallableType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает sizeof(TCallableType)
```

<a id="sym-1206602"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::TTaskDelegateImpl

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 200 · function

```
LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::TTaskDelegateImpl(void * DstData,void * SrcData)
```

AST · строки 200–203

```
202 Вызывает memcpy(DstData, SrcData, sizeof(TCallableType*))
```

<a id="sym-1206603"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::TTaskDelegateImpl

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 207 · function

```
LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::TTaskDelegateImpl(CallableT && Callable,void * InlineData)
```

AST · строки 207–216

```
209 Операция — static_assert(::TIsInvocable<TCallableType, ParamTypes...>::Value, "TCallableType is not invocable");
210 Операция — static_assert(std::is_same_v<ReturnType, decltype(Callable(UE::Core::Private::IsInvocable::DeclVal<ParamTypes>()...))>, "TCallableType return type does not match");
211 Операция — static_assert(sizeof(TTaskDelegateImpl<TCallableType, true>) == sizeof(TTaskDelegateBase), "Size must match the Baseclass");
212 Операция — static_assert(alignof(TCallableType) <= FLowLevelTasksBlockAllocationTag::Allocator::MaxAlignment);
213 Объявляет — TCallableType** HeapPtr = reinterpret_cast<TCallableType**>(InlineData);
214 Записывает в *HeapPtr значение reinterpret_cast<TCallableType*>(TConcurrentLinearAllocator<FLowLevelTasksBlockAllocationTag>::template Malloc<alignof(TCallableType)>(sizeof(TCallableType)))
215 Операция — new (*HeapPtr) TCallableType(Forward<CallableT>(Callable))
```

<a id="sym-1206604"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::Move

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 218 · function

```
void LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::Move(TTaskDelegateBase & DstWrapper,void * DstData,void * SrcData,uint32 DestInlineSize)
```

AST · строки 218–222

```
220 Операция — new (&DstWrapper) TTaskDelegateImpl<TCallableType, true>(DstData, SrcData)
221 Операция — new (this) TTaskDelegateDummy()
```

<a id="sym-1206605"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::Call

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 224 · function

```
ReturnType LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::Call(void * InlineData,ParamTypes...Params) const
```

AST · строки 224–228

```
226 Объявляет — TCallableType* HeapPtr = reinterpret_cast<TCallableType*>(*reinterpret_cast<void* const*>(InlineData));
227 Возвращает Invoke(*HeapPtr, Params...)
```

<a id="sym-1206606"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::CallAndMove

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 230 · function

```
ReturnType LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::CallAndMove(ThisClass & Destination,void * InlineData,uint32 DestInlineSize,ParamTypes...Params)
```

AST с фрагментами · строки 230–237

```
232 Операция — ON_SCOPE_EXIT { Move(Destination.CallableWrapper, Destination.InlineStorage, InlineData, DestInlineSize); }
236 Возвращает Call(InlineData, Params...)
```

<a id="sym-1206607"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::Destroy

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 239 · function

```
void LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::Destroy(void * InlineData)
```

AST с фрагментами · строки 239–246

```
241 Объявляет — TCallableType* HeapPtr = reinterpret_cast<TCallableType*>(*reinterpret_cast<void**>(InlineData));
243 Операция — using DestructorType = TCallableType;
244 Вызывает HeapPtr->DestructorType::~TCallableType()
245 Вызывает TConcurrentLinearAllocator<FLowLevelTasksBlockAllocationTag>::Free(HeapPtr)
```

<a id="sym-1206608"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::IsHeapAllocated

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 248 · function

```
bool LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::IsHeapAllocated() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 248–251

```
250 Возвращает true
```

<a id="sym-1206609"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::IsSet

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 253 · function

```
bool LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::IsSet() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 253–256

```
255 Возвращает true
```

<a id="sym-1206610"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::DelegateSize

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 258 · function

```
uint32 LowLevelTasks::TTaskDelegate::TTaskDelegateImpl::DelegateSize() const
```

Возвращает результат sizeof с аргументами TCallableType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает sizeof(TCallableType)
```

<a id="sym-1206611"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegate

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 265 · function

```
LowLevelTasks::TTaskDelegate::TTaskDelegate()
```

AST · строки 265–270

```
267 Операция — static_assert(TotalSize % 8 == 0, "Totalsize must be dividable by 8");
268 Операция — static_assert(TotalSize >= (sizeof(TTaskDelegateBase) + sizeof(void*)), "Totalsize must be large enough to fit a vtable and pointer");
269 Операция — new (&CallableWrapper) TTaskDelegateDummy()
```

<a id="sym-1206612"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegate

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 273 · prototype

```
LowLevelTasks::TTaskDelegate::TTaskDelegate(const TTaskDelegate<ReturnType (ParamTypes...),SourceTotalSize> &)
```

Явное объявление · строки 273–273

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206613"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegate

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 276 · function

```
LowLevelTasks::TTaskDelegate::TTaskDelegate(TTaskDelegate<ReturnType (ParamTypes...),SourceTotalSize> && Other)
```

AST · строки 276–279

```
278 Вызывает Other.GetWrapper()->Move(CallableWrapper, InlineStorage, Other.InlineStorage, InlineStorageSize)
```

<a id="sym-1206614"></a>

## LowLevelTasks::TTaskDelegate::TTaskDelegate

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 282 · function

```
LowLevelTasks::TTaskDelegate::TTaskDelegate(CallableT && Callable)
```

AST · строки 282–293

```
284 Операция — using TCallableType = std::decay_t<CallableT>;
285 Если ((sizeof(TCallableType) <= InlineStorageSize) && ((uintptr_t(InlineStorageSize) % alignof(TCallableType)) == 0))
287   Операция — new (&CallableWrapper) TTaskDelegateImpl<TCallableType, false>(Forward<CallableT>(Callable), InlineStorage)
289 Иначе
291   Операция — new (&CallableWrapper) TTaskDelegateImpl<TCallableType, true>(Forward<CallableT>(Callable), InlineStorage)
```

<a id="sym-1206615"></a>

## LowLevelTasks::TTaskDelegate::~TTaskDelegate

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 295 · function

```
LowLevelTasks::TTaskDelegate::~TTaskDelegate()
```

AST · строки 295–298

```
297 Вызывает GetWrapper()->Destroy(InlineStorage)
```

<a id="sym-1206616"></a>

## LowLevelTasks::TTaskDelegate::operator ()

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 300 · function

```
ReturnType LowLevelTasks::TTaskDelegate::operator ()(ParamTypes...Params) const
```

AST · строки 300–303

```
302 Возвращает GetWrapper()->Call(InlineStorage, Params...)
```

<a id="sym-1206617"></a>

## LowLevelTasks::TTaskDelegate::CallAndMove

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 306 · function

```
ReturnType LowLevelTasks::TTaskDelegate::CallAndMove(TTaskDelegate<ReturnType (ParamTypes...),DestTotalSize> & Destination,ParamTypes...Params)
```

AST · строки 306–310

```
308 Вызывает checkSlow(!Destination.IsSet())
309 Возвращает GetWrapper()->CallAndMove(Destination, InlineStorage, TTaskDelegate<ReturnType(ParamTypes...), DestTotalSize>::InlineStorageSize, Params...)
```

<a id="sym-1206618"></a>

## LowLevelTasks::TTaskDelegate::operator =

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 313 · prototype

```
ThisClass & LowLevelTasks::TTaskDelegate::operator =(const TTaskDelegate<ReturnType (ParamTypes...),SourceTotalSize> &)
```

Явное объявление · строки 313–313

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206619"></a>

## LowLevelTasks::TTaskDelegate::operator =

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 316 · function

```
ThisClass & LowLevelTasks::TTaskDelegate::operator =(TTaskDelegate<ReturnType (ParamTypes...),SourceTotalSize> && Other)
```

Границы Ctags · строки 316–321

```
318 Вызывает GetWrapper()->Destroy(InlineStorage)
319 Вызывает Other.GetWrapper()->Move(CallableWrapper, InlineStorage, Other.InlineStorage, InlineStorageSize)
320 Возвращает *this
```

<a id="sym-1206620"></a>

## LowLevelTasks::TTaskDelegate::operator =

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 324 · function

```
ThisClass & LowLevelTasks::TTaskDelegate::operator =(CallableT && Callable)
```

Границы Ctags · строки 324–337

```
326 Операция — using TCallableType = std::decay_t<CallableT>;
327 Вызывает GetWrapper()->Destroy(InlineStorage)
328 Если ((sizeof(TCallableType) <= InlineStorageSize) && ((uintptr_t(InlineStorageSize) % alignof(TCallableType)) == 0))
330   Операция — new (&CallableWrapper) TTaskDelegateImpl<TCallableType, false>(Forward<CallableT>(Callable), InlineStorage)
332 Иначе
334   Операция — new (&CallableWrapper) TTaskDelegateImpl<TCallableType, true>(Forward<CallableT>(Callable), InlineStorage)
336 Возвращает *this
```

<a id="sym-1206621"></a>

## LowLevelTasks::TTaskDelegate::Destroy

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 339 · function

```
void LowLevelTasks::TTaskDelegate::Destroy()
```

AST · строки 339–343

```
341 Вызывает GetWrapper()->Destroy(InlineStorage)
342 Операция — new (&CallableWrapper) TTaskDelegateDummy()
```

<a id="sym-1206622"></a>

## LowLevelTasks::TTaskDelegate::IsHeapAllocated

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 345 · function

```
bool LowLevelTasks::TTaskDelegate::IsHeapAllocated() const
```

AST · строки 345–348

```
347 Возвращает GetWrapper()->IsHeapAllocated()
```

<a id="sym-1206623"></a>

## LowLevelTasks::TTaskDelegate::IsSet

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 350 · function

```
bool LowLevelTasks::TTaskDelegate::IsSet() const
```

AST · строки 350–353

```
352 Возвращает GetWrapper()->IsSet()
```

<a id="sym-1206624"></a>

## LowLevelTasks::TTaskDelegate::DelegateSize

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 355 · function

```
uint32 LowLevelTasks::TTaskDelegate::DelegateSize() const
```

AST · строки 355–358

```
357 Возвращает GetWrapper()->DelegateSize()
```

<a id="sym-1206625"></a>

## LowLevelTasks::TTaskDelegate::GetWrapper

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 365 · function

```
TTaskDelegateBase * LowLevelTasks::TTaskDelegate::GetWrapper()
```

AST · строки 365–368

```
367 Возвращает UE_LAUNDER(static_cast<TTaskDelegateBase*>(&CallableWrapper))
```

<a id="sym-1206626"></a>

## LowLevelTasks::TTaskDelegate::GetWrapper

Source/Runtime/Core/Public/Async/Fundamental/TaskDelegate.h, строка 370 · function

```
const TTaskDelegateBase * LowLevelTasks::TTaskDelegate::GetWrapper() const
```

AST · строки 370–373

```
372 Возвращает UE_LAUNDER(static_cast<const TTaskDelegateBase*>(&CallableWrapper))
```

<a id="sym-1206627"></a>

## LowLevelTasks::DECLARE_TS_MULTICAST_DELEGATE

Source/Runtime/Core/Public/Async/Fundamental/TaskShared.h, строка 12 · prototype

```
LowLevelTasks::DECLARE_TS_MULTICAST_DELEGATE(FOversubscriptionLimitReached)
```

[Одноимённые определения макроса](macros.md#macro-374)

<a id="sym-1206628"></a>

## LowLevelTasks::Private::FOutOfWork::~FOutOfWork

Source/Runtime/Core/Public/Async/Fundamental/TaskShared.h, строка 28 · function

```
LowLevelTasks::Private::FOutOfWork::~FOutOfWork()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Stop()
```

<a id="sym-1206629"></a>

## LowLevelTasks::Private::FOutOfWork::Start

Source/Runtime/Core/Public/Async/Fundamental/TaskShared.h, строка 33 · function

```
bool LowLevelTasks::Private::FOutOfWork::Start()
```

AST · строки 33–49

```
35 Если (!ActivelyLookingForWork)
37   Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
38     Если (CpuChannel)
40       Объявляет — static uint32 WorkerLookingForWorkTraceId = FCpuProfilerTrace::OutputEventType("TaskWorkerIsLookingForWork");
41       Вызывает FCpuProfilerTrace::OutputBeginEvent(WorkerLookingForWorkTraceId)
42       Записывает в bCpuBeginEventEmitted значение true
45   Записывает в ActivelyLookingForWork значение true
46   Возвращает true
48 Возвращает false
```

<a id="sym-1206630"></a>

## LowLevelTasks::Private::FOutOfWork::Stop

Source/Runtime/Core/Public/Async/Fundamental/TaskShared.h, строка 51 · function

```
bool LowLevelTasks::Private::FOutOfWork::Stop()
```

AST · строки 51–66

```
53 Если (ActivelyLookingForWork)
55   Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
56     Если (bCpuBeginEventEmitted)
58       Вызывает FCpuProfilerTrace::OutputEndEvent()
59       Записывает в bCpuBeginEventEmitted значение false
62   Записывает в ActivelyLookingForWork значение false
63   Возвращает true
65 Возвращает false
```

<a id="sym-1206631"></a>

## LowLevelTasks::Private::FWaitingQueue::FWaitingQueue

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 54 · function

```
LowLevelTasks::Private::FWaitingQueue::FWaitingQueue(TAlignedArray<FWaitEvent> & InNodesArray,FOversubscriptionLimitReached & InOversubscriptionLimitReachedEvent)
```

AST · строки 54–58

```
55 Инициализирует — : NodesArray(InNodesArray) , OversubscriptionLimitReachedEvent(InOversubscriptionLimitReachedEvent)
57 Пустое тело функции.
```

<a id="sym-1206632"></a>

## LowLevelTasks::Private::FWaitingQueue::Init

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 60 · prototype

```
void LowLevelTasks::Private::FWaitingQueue::Init(uint32 InThreadCount,uint32 InMaxThreadCount,TFunction<void ()> InCreateThread,uint32 InActiveThreadCount)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188387)

<a id="sym-1206633"></a>

## LowLevelTasks::Private::FWaitingQueue::StartShutdown

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 61 · prototype

```
void LowLevelTasks::Private::FWaitingQueue::StartShutdown()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188395)

<a id="sym-1206634"></a>

## LowLevelTasks::Private::FWaitingQueue::FinishShutdown

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 62 · prototype

```
void LowLevelTasks::Private::FWaitingQueue::FinishShutdown()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188388)

<a id="sym-1206635"></a>

## LowLevelTasks::Private::FWaitingQueue::PrepareStandby

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 65 · prototype

```
void LowLevelTasks::Private::FWaitingQueue::PrepareStandby(FWaitEvent * Node)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188396)

Комментарий исходника

```
First step to execute when no more work is found in the queues.
```

<a id="sym-1206636"></a>

## LowLevelTasks::Private::FWaitingQueue::CommitStandby

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 67 · prototype

```
bool LowLevelTasks::Private::FWaitingQueue::CommitStandby(FWaitEvent * Node,FOutOfWork & OutOfWork)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188398)

Комментарий исходника

```
Second step to execute when no more work is found in the queues.
```

<a id="sym-1206637"></a>

## LowLevelTasks::Private::FWaitingQueue::ConditionalStandby

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 70 · prototype

```
void LowLevelTasks::Private::FWaitingQueue::ConditionalStandby(FWaitEvent * Node)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188397)

Комментарий исходника

```
Immediately goes to sleep if oversubscription period is finished and we're over the allowed thread count.
```

<a id="sym-1206638"></a>

## LowLevelTasks::Private::FWaitingQueue::PrepareWait

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 73 · prototype

```
void LowLevelTasks::Private::FWaitingQueue::PrepareWait(FWaitEvent * Node)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188389)

Комментарий исходника

```
First step run by normal workers when no more work is found in the queues.
```

<a id="sym-1206639"></a>

## LowLevelTasks::Private::FWaitingQueue::CommitWait

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 75 · prototype

```
bool LowLevelTasks::Private::FWaitingQueue::CommitWait(FWaitEvent * Node,FOutOfWork & OutOfWork,int32 SpinCycles,int32 WaitCycles)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188393)

Комментарий исходника

```
Second step run by normal workers when no more work is found in the queues.
```

<a id="sym-1206640"></a>

## LowLevelTasks::Private::FWaitingQueue::CancelWait

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 79 · prototype

```
bool LowLevelTasks::Private::FWaitingQueue::CancelWait(FWaitEvent * Node)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188394)

Комментарий исходника

```
Step to run by normal workers if they detect new work after they called prepare wait.
Returns true if we need to wake up a new worker.
```

<a id="sym-1206641"></a>

## LowLevelTasks::Private::FWaitingQueue::IncrementOversubscription

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 83 · prototype

```
void LowLevelTasks::Private::FWaitingQueue::IncrementOversubscription()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188399)

Комментарий исходника

```
Increment oversubscription and notify a thread if we're under the allowed thread count.
If dynamic thread creation is allowed, this could spawn a new thread if needed.
```

<a id="sym-1206642"></a>

## LowLevelTasks::Private::FWaitingQueue::DecrementOversubscription

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 87 · prototype

```
void LowLevelTasks::Private::FWaitingQueue::DecrementOversubscription()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188400)

Комментарий исходника

```
Decrement oversubscription only, any active threads will finish their current task and will
go to sleep if conditional standby determines we're now over the active thread count.
```

<a id="sym-1206643"></a>

## LowLevelTasks::Private::FWaitingQueue::IsOversubscriptionLimitReached

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 90 · prototype

```
bool LowLevelTasks::Private::FWaitingQueue::IsOversubscriptionLimitReached() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188390)

Комментарий исходника

```
Is the current waiting queue out of workers
```

<a id="sym-1206644"></a>

## LowLevelTasks::Private::FWaitingQueue::Notify

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 94 · function

```
int32 LowLevelTasks::Private::FWaitingQueue::Notify(int32 Count=1)
```

Возвращает результат NotifyInternal с аргументами Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает NotifyInternal(Count)
```

<a id="sym-1206645"></a>

## LowLevelTasks::Private::FWaitingQueue::TryStartNewThread

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 100 · prototype

```
bool LowLevelTasks::Private::FWaitingQueue::TryStartNewThread()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188401)

<a id="sym-1206646"></a>

## LowLevelTasks::Private::FWaitingQueue::NotifyInternal

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 101 · prototype

```
int32 LowLevelTasks::Private::FWaitingQueue::NotifyInternal(int32 Count)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188402)

<a id="sym-1206647"></a>

## LowLevelTasks::Private::FWaitingQueue::Park

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 102 · prototype

```
void LowLevelTasks::Private::FWaitingQueue::Park(FWaitEvent * Node,FOutOfWork & OutOfWork,int32 SpinCycles,int32 WaitCycles)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188403)

<a id="sym-1206648"></a>

## LowLevelTasks::Private::FWaitingQueue::Unpark

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 103 · prototype

```
int32 LowLevelTasks::Private::FWaitingQueue::Unpark(FWaitEvent * InNode)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188404)

<a id="sym-1206649"></a>

## LowLevelTasks::Private::FWaitingQueue::CheckState

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 104 · prototype

```
void LowLevelTasks::Private::FWaitingQueue::CheckState(uint64 State,bool bIsWaiter=false)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188391)

<a id="sym-1206650"></a>

## LowLevelTasks::Private::FWaitingQueue::CheckStandbyState

Source/Runtime/Core/Public/Async/Fundamental/WaitingQueue.h, строка 105 · prototype

```
void LowLevelTasks::Private::FWaitingQueue::CheckStandbyState(uint64 State)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188392)

<a id="sym-1206651"></a>

## FFutureState::FFutureState

Source/Runtime/Core/Public/Async/Future.h, строка 29 · prototype

```
FFutureState::FFutureState()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206652"></a>

## FFutureState::FFutureState

Source/Runtime/Core/Public/Async/Future.h, строка 36 · function

```
FFutureState::FFutureState(TUniqueFunction<void ()> && InCompletionCallback)
```

AST · строки 36–39

```
37 Инициализирует — : CompletionCallback(MoveTemp(InCompletionCallback))
38 Пустое тело функции.
```

<a id="sym-1206653"></a>

## FFutureState::IsComplete

Source/Runtime/Core/Public/Async/Future.h, строка 49 · function

```
bool FFutureState::IsComplete() const
```

AST · строки 49–52

```
51 Возвращает bComplete
```

<a id="sym-1206654"></a>

## FFutureState::WaitFor

Source/Runtime/Core/Public/Async/Future.h, строка 61 · function

```
bool FFutureState::WaitFor(const FTimespan & Duration) const
```

AST · строки 61–69

```
63 Если (CompletionEvent->Wait(Duration))
65   Возвращает true
68 Возвращает false
```

<a id="sym-1206655"></a>

## FFutureState::SetContinuation

Source/Runtime/Core/Public/Async/Future.h, строка 75 · function

```
void FFutureState::SetContinuation(TUniqueFunction<void ()> && Continuation)
```

AST · строки 75–91

```
77 Объявляет — bool bShouldJustRun = IsComplete();
78 Если (!bShouldJustRun)
80   Объявляет — FScopeLock Lock(&Mutex);
81   Записывает в bShouldJustRun значение IsComplete()
82   Если (!bShouldJustRun)
84     Записывает в CompletionCallback значение MoveTemp(Continuation)
87 Если (bShouldJustRun && Continuation)
89   Вызывает Continuation()
```

<a id="sym-1206656"></a>

## FFutureState::MarkComplete

Source/Runtime/Core/Public/Async/Future.h, строка 96 · function

```
void FFutureState::MarkComplete()
```

AST · строки 96–110

```
98 Объявляет — TUniqueFunction<void()> Continuation;
100 Объявляет — FScopeLock Lock(&Mutex);
101 Записывает в Continuation значение MoveTemp(CompletionCallback)
102 Записывает в bComplete значение true
104 Вызывает CompletionEvent->Trigger()
106 Если (Continuation)
108   Вызывает Continuation()
```

<a id="sym-1206657"></a>

## TFutureState::TFutureState

Source/Runtime/Core/Public/Async/Future.h, строка 140 · function

```
TFutureState::TFutureState()
```

AST · строки 140–142

```
141 Инициализирует — : FFutureState()
142 Пустое тело функции.
```

<a id="sym-1206658"></a>

## TFutureState::~TFutureState

Source/Runtime/Core/Public/Async/Future.h, строка 144 · function

```
TFutureState::~TFutureState()
```

AST · строки 144–150

```
146 Если (IsComplete())
148   Вызывает Result.DestroyUnchecked()
```

<a id="sym-1206659"></a>

## TFutureState::TFutureState

Source/Runtime/Core/Public/Async/Future.h, строка 157 · function

```
TFutureState::TFutureState(TUniqueFunction<void ()> && CompletionCallback)
```

AST · строки 157–159

```
158 Инициализирует — : FFutureState(MoveTemp(CompletionCallback))
159 Пустое тело функции.
```

<a id="sym-1206660"></a>

## TFutureState::GetResult

Source/Runtime/Core/Public/Async/Future.h, строка 169 · function

```
MutableResultType TFutureState::GetResult()
```

AST · строки 169–177

```
171 Цикл с условием — while (!IsComplete())
173   Вызывает WaitFor(FTimespan::MaxValue())
176 Возвращает Result.GetUnchecked()
```

<a id="sym-1206661"></a>

## TFutureState::GetResult

Source/Runtime/Core/Public/Async/Future.h, строка 178 · function

```
ConstResultType TFutureState::GetResult() const
```

AST · строки 178–181

```
180 Возвращает const_cast<TFutureState*>(this)->GetResult()
```

<a id="sym-1206662"></a>

## TFutureState::EmplaceResult

Source/Runtime/Core/Public/Async/Future.h, строка 190 · function

```
void TFutureState::EmplaceResult(ArgTypes &&...Args)
```

AST · строки 190–195

```
192 Вызывает check(!IsComplete())
193 Вызывает Result.EmplaceUnchecked(Forward<ArgTypes>(Args)...)
194 Вызывает MarkComplete()
```

<a id="sym-1206663"></a>

## TFutureBase::Get

Source/Runtime/Core/Public/Async/Future.h, строка 226 · function

```
ConstResultType TFutureBase::Get() const
```

AST · строки 226–230

```
229 Возвращает this->GetState()->GetResult()
```

<a id="sym-1206664"></a>

## TFutureBase::Get

Source/Runtime/Core/Public/Async/Future.h, строка 231 · function

```
ConstResultType TFutureBase::Get() const
```

Границы Ctags · строки 231–235

```
234 Возвращает this->GetState()->GetResult()
```

<a id="sym-1206665"></a>

## TFutureBase::IsReady

Source/Runtime/Core/Public/Async/Future.h, строка 243 · function

```
bool TFutureBase::IsReady() const
```

AST · строки 243–246

```
245 Возвращает State.IsValid() ? State->IsComplete() : false
```

<a id="sym-1206666"></a>

## TFutureBase::IsValid

Source/Runtime/Core/Public/Async/Future.h, строка 254 · function

```
bool TFutureBase::IsValid() const
```

Возвращает результат State.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает State.IsValid()
```

<a id="sym-1206667"></a>

## TFutureBase::Wait

Source/Runtime/Core/Public/Async/Future.h, строка 267 · function

```
void TFutureBase::Wait() const
```

AST · строки 267–273

```
269 Если (State.IsValid())
271   Цикл с условием — while (!WaitFor(FTimespan::MaxValue()))
271     Операция — ;
```

<a id="sym-1206668"></a>

## TFutureBase::WaitFor

Source/Runtime/Core/Public/Async/Future.h, строка 282 · function

```
bool TFutureBase::WaitFor(const FTimespan & Duration) const
```

AST · строки 282–285

```
284 Возвращает State.IsValid() ? State->WaitFor(Duration) : false
```

<a id="sym-1206669"></a>

## TFutureBase::WaitUntil

Source/Runtime/Core/Public/Async/Future.h, строка 294 · function

```
bool TFutureBase::WaitUntil(const FDateTime & Time) const
```

AST · строки 294–297

```
296 Возвращает WaitFor(Time - FDateTime::UtcNow())
```

<a id="sym-1206670"></a>

## TFutureBase::TFutureBase

Source/Runtime/Core/Public/Async/Future.h, строка 302 · prototype

```
TFutureBase::TFutureBase()
```

Явное объявление · строки 302–302

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206671"></a>

## TFutureBase::TFutureBase

Source/Runtime/Core/Public/Async/Future.h, строка 309 · function

```
TFutureBase::TFutureBase(TSharedPtr<StateType> && InState)
```

AST · строки 309–312

```
310 Инициализирует — : State(MoveTemp(InState))
311 Пустое тело функции.
```

<a id="sym-1206672"></a>

## TFutureBase::TFutureBase

Source/Runtime/Core/Public/Async/Future.h, строка 313 · function

```
TFutureBase::TFutureBase(const TSharedPtr<StateType> & InState)
```

AST · строки 313–316

```
314 Инициализирует — : State(InState)
315 Пустое тело функции.
```

<a id="sym-1206673"></a>

## TFutureBase::GetState

Source/Runtime/Core/Public/Async/Future.h, строка 323 · function

```
const TSharedPtr<StateType> & TFutureBase::GetState() const
```

Границы Ctags · строки 323–331

```
328 Вызывает check(State.IsValid())
330 Возвращает State
```

<a id="sym-1206674"></a>

## TFutureBase::Then

Source/Runtime/Core/Public/Async/Future.h, строка 341 · prototype

```
auto TFutureBase::Then(Func Continuation)
```

[Разбор связанной реализации](symbols-1207.md#sym-1206703)

Комментарий исходника

```
Set a completion callback that will be called once the future completes
or immediately if already completed

@param Continuation a continuation taking an argument of type TFuture<ResultType>
@return nothing at the moment but could return another future to allow future chaining
```

<a id="sym-1206675"></a>

## TFutureBase::Next

Source/Runtime/Core/Public/Async/Future.h, строка 351 · prototype

```
auto TFutureBase::Next(Func Continuation)
```

[Разбор связанной реализации](symbols-1207.md#sym-1206705)

Комментарий исходника

```
Convenience wrapper for Then that
set a completion callback that will be called once the future completes
or immediately if already completed
@param Continuation a continuation taking an argument of type ResultType
@return nothing at the moment but could return another future to allow future chaining
```

<a id="sym-1206676"></a>

## TFutureBase::Reset

Source/Runtime/Core/Public/Async/Future.h, строка 358 · function

```
void TFutureBase::Reset()
```

AST · строки 358–365

```
360 Если (IsValid())
362   Вызывает this->State->SetContinuation(nullptr)
363   Вызывает this->State.Reset()
```

<a id="sym-1206677"></a>

## TFuture::TFuture

Source/Runtime/Core/Public/Async/Future.h, строка 396 · prototype

```
TFuture::TFuture()
```

Явное объявление · строки 396–396

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206678"></a>

## TFuture::TFuture

Source/Runtime/Core/Public/Async/Future.h, строка 399 · prototype

```
TFuture::TFuture(TFuture &&)
```

Явное объявление · строки 399–399

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206679"></a>

## TFuture::TFuture

Source/Runtime/Core/Public/Async/Future.h, строка 400 · prototype

```
TFuture::TFuture(const TFuture &)
```

Явное объявление · строки 400–400

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206680"></a>

## TFuture::operator =

Source/Runtime/Core/Public/Async/Future.h, строка 401 · prototype

```
TFuture & TFuture::operator =(TFuture &&)
```

Явное объявление · строки 401–401

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1206681"></a>

## TFuture::operator =

Source/Runtime/Core/Public/Async/Future.h, строка 402 · prototype

```
TFuture & TFuture::operator =(const TFuture &)
```

Явное объявление · строки 402–402

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206682"></a>

## TFuture::~TFuture

Source/Runtime/Core/Public/Async/Future.h, строка 403 · prototype

```
TFuture::~TFuture()
```

Явное объявление · строки 403–403

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206683"></a>

## TFuture::GetMutable

Source/Runtime/Core/Public/Async/Future.h, строка 411 · function

```
MutableResultType TFuture::GetMutable()
```

AST · строки 411–415

```
414 Возвращает (MutableResultType)this->Get()
```

<a id="sym-1206684"></a>

## TFuture::GetMutable

Source/Runtime/Core/Public/Async/Future.h, строка 416 · function

```
MutableResultType TFuture::GetMutable()
```

Границы Ctags · строки 416–420

```
419 Возвращает (MutableResultType)this->Get()
```

<a id="sym-1206685"></a>

## TFuture::Consume

Source/Runtime/Core/Public/Async/Future.h, строка 428 · function

```
ResultType TFuture::Consume()
```

AST · строки 428–432

```
430 Объявляет — TFuture Local(MoveTemp(*this));
431 Возвращает (RvalueResultType)Local.Get()
```

<a id="sym-1206686"></a>

## TFuture::Share

Source/Runtime/Core/Public/Async/Future.h, строка 439 · function

```
TSharedFuture<ResultType> TFuture::Share()
```

AST · строки 439–442

```
441 Возвращает TSharedFuture<ResultType>(MoveTemp(*this))
```

<a id="sym-1206687"></a>

## TSharedFuture::TSharedFuture

Source/Runtime/Core/Public/Async/Future.h, строка 490 · prototype

```
TSharedFuture::TSharedFuture()
```

Явное объявление · строки 490–490

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206688"></a>

## TSharedFuture::TSharedFuture

Source/Runtime/Core/Public/Async/Future.h, строка 497 · function

```
TSharedFuture::TSharedFuture(TFuture<ResultType> && Future)
```

AST · строки 497–499

```
498 Инициализирует — : BaseType(MoveTemp(Future))
499 Пустое тело функции.
```

<a id="sym-1206689"></a>

## TSharedFuture::Get

Source/Runtime/Core/Public/Async/Future.h, строка 507 · function

```
ConstResultType TSharedFuture::Get() const
```

Возвращает результат BaseType::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–512

```
511 Возвращает BaseType::Get()
```

<a id="sym-1206690"></a>

## TPromise::TPromise

Source/Runtime/Core/Public/Async/Future.h, строка 537 · function

```
TPromise::TPromise()
```

AST · строки 537–540

```
538 Инициализирует — : State(MakeShared<TFutureState<ResultType>>())
539 Пустое тело функции.
```

<a id="sym-1206691"></a>

## TPromise::TPromise

Source/Runtime/Core/Public/Async/Future.h, строка 547 · function

```
TPromise::TPromise(TUniqueFunction<void ()> && CompletionCallback)
```

AST · строки 547–550

```
548 Инициализирует — : State(MakeShared<TFutureState<ResultType>>(MoveTemp(CompletionCallback)))
549 Пустое тело функции.
```

<a id="sym-1206692"></a>

## TPromise::TPromise

Source/Runtime/Core/Public/Async/Future.h, строка 553 · prototype

```
TPromise::TPromise(TPromise && Other)
```

Явное объявление · строки 553–553

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206693"></a>

## TPromise::TPromise

Source/Runtime/Core/Public/Async/Future.h, строка 554 · prototype

```
TPromise::TPromise(const TPromise & Other)
```

Явное объявление · строки 554–554

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206694"></a>

## TPromise::operator =

Source/Runtime/Core/Public/Async/Future.h, строка 555 · prototype

```
TPromise & TPromise::operator =(TPromise && Other)
```

Явное объявление · строки 555–555

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1206695"></a>

## TPromise::operator =

Source/Runtime/Core/Public/Async/Future.h, строка 556 · prototype

```
TPromise & TPromise::operator =(const TPromise & Other)
```

Явное объявление · строки 556–556

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206696"></a>

## TPromise::~TPromise

Source/Runtime/Core/Public/Async/Future.h, строка 559 · function

```
TPromise::~TPromise()
```

AST · строки 559–567

```
561 Если (State.IsValid())
565   Вызывает check(State->IsComplete())
```

<a id="sym-1206697"></a>

## TPromise::GetFuture

Source/Runtime/Core/Public/Async/Future.h, строка 574 · function

```
TFuture<ResultType> TPromise::GetFuture()
```

AST · строки 574–580

```
576 Вызывает check(!bFutureRetrieved)
577 Записывает в bFutureRetrieved значение true
579 Возвращает TFuture<ResultType>(this->GetState())
```

<a id="sym-1206698"></a>

## TPromise::SetValue

Source/Runtime/Core/Public/Async/Future.h, строка 590 · function

```
void TPromise::SetValue(const SetType & Result)
```

Передаёт управление EmplaceValue с аргументами Result. Сам вызов записан как отдельная инструкция.

AST · строки 590–594

```
593 Вызывает EmplaceValue(Result)
```

<a id="sym-1206699"></a>

## TPromise::SetValue

Source/Runtime/Core/Public/Async/Future.h, строка 595 · function

```
void TPromise::SetValue(SetType && Result)
```

AST · строки 595–599

```
598 Вызывает EmplaceValue(MoveTemp(Result))
```

<a id="sym-1206700"></a>

## TPromise::SetValue

Source/Runtime/Core/Public/Async/Future.h, строка 600 · function

```
void TPromise::SetValue()
```

Передаёт управление EmplaceValue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 600–604

```
603 Вызывает EmplaceValue()
```

<a id="sym-1206701"></a>

## TPromise::EmplaceValue

Source/Runtime/Core/Public/Async/Future.h, строка 615 · function

```
void TPromise::EmplaceValue(ArgTypes &&...Args)
```

AST · строки 615–618

```
617 Вызывает this->GetState()->EmplaceResult(Forward<ArgTypes>(Args)...)
```

<a id="sym-1206702"></a>

## TPromise::GetState

Source/Runtime/Core/Public/Async/Future.h, строка 626 · function

```
const TSharedPtr<StateType> & TPromise::GetState()
```

Границы Ctags · строки 626–633

```
630 Вызывает check(State.IsValid())
632 Возвращает State
```

<a id="sym-1206703"></a>

## TFutureBase::Then

Source/Runtime/Core/Public/Async/Future.h, строка 649 · function

```
auto TFutureBase::Then(Func Continuation)
```

AST · строки 649–673

```
651 Вызывает check(IsValid())
652 Операция — using ReturnValue = decltype(Continuation(MoveTemp(TFuture<ResultType>())));
654 Объявляет — TPromise<ReturnValue> Promise;
655 Объявляет — TFuture<ReturnValue> FutureResult = Promise.GetFuture();
656 Объявляет — TUniqueFunction<void()> Callback = [PromiseCapture = MoveTemp(Promise), ContinuationCapture = MoveTemp(Continuation), StateCapture = this->State]() mutable { if constexpr (std::is_void_v<ReturnValue>) { ContinuationCapture(TFuture<ResultType>(MoveTemp(StateCapture))); PromiseCapture.SetValue(); } else { PromiseCapture.SetValue(ContinuationCapture(TFuture<ResultType>(MoveTemp(StateCapture)))); } };
670 Объявляет — TSharedPtr<StateType> MovedState = MoveTemp(this->State);
671 Вызывает MovedState->SetContinuation(MoveTemp(Callback))
672 Возвращает FutureResult
```

<a id="sym-1206704"></a>

## TFutureBase::Then::__anon12a95e7c0102

Source/Runtime/Core/Public/Async/Future.h, строка 657 · function

```
TFutureBase::Then::__anon12a95e7c0102()
```

Лямбда AST · строки 657–667

```
656 Захват лямбды — [PromiseCapture = MoveTemp(Promise), ContinuationCapture = MoveTemp(Continuation), StateCapture = this->State]
658 Если (std::is_void_v<ReturnValue>)
660   Вызывает ContinuationCapture(TFuture<ResultType>(MoveTemp(StateCapture)))
661   Вызывает PromiseCapture.SetValue()
663 Иначе
665   Вызывает PromiseCapture.SetValue(ContinuationCapture(TFuture<ResultType>(MoveTemp(StateCapture))))
```

<a id="sym-1206705"></a>

## TFutureBase::Next

Source/Runtime/Core/Public/Async/Future.h, строка 678 · function

```
auto TFutureBase::Next(Func Continuation)
```

AST · строки 678–692

```
680 Возвращает this->Then([Continuation = MoveTemp(Continuation)](TFuture<ResultType> Self) mutable { if constexpr (std::is_void_v<ResultType>) { Self.Consume(); return Continuation(); } else { return Continuation(Self.Consume()); } })
```

<a id="sym-1206706"></a>

## TFutureBase::Next::__anon12a95e7c0202

Source/Runtime/Core/Public/Async/Future.h, строка 681 · function

```
TFutureBase::Next::__anon12a95e7c0202(TFuture<ResultType> Self)
```

Лямбда AST · строки 681–691

```
680 Захват лямбды — [Continuation = MoveTemp(Continuation)]
682 Если (std::is_void_v<ResultType>)
684   Вызывает Self.Consume()
685   Возвращает Continuation()
687 Иначе
689   Возвращает Continuation(Self.Consume())
```

<a id="sym-1206707"></a>

## MakeFulfilledPromise

Source/Runtime/Core/Public/Async/Future.h, строка 696 · function

```
TPromise<ResultType> MakeFulfilledPromise(ArgTypes &&...Args)
```

AST · строки 696–701

```
698 Объявляет — TPromise<ResultType> Promise;
699 Вызывает Promise.EmplaceValue(Forward<ArgTypes>(Args)...)
700 Возвращает Promise
```

<a id="sym-1206708"></a>

## IAsyncProgress::GetCompletion

Source/Runtime/Core/Public/Async/IAsyncProgress.h, строка 27 · prototype

```
TOptional<float> IAsyncProgress::GetCompletion()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1206709"></a>

## IAsyncProgress::GetStatusText

Source/Runtime/Core/Public/Async/IAsyncProgress.h, строка 35 · prototype

```
FText IAsyncProgress::GetStatusText()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1206710"></a>

## IAsyncProgress::OnProgressChanged

Source/Runtime/Core/Public/Async/IAsyncProgress.h, строка 40 · prototype

```
FSimpleDelegate & IAsyncProgress::OnProgressChanged()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1206711"></a>

## IAsyncProgress::~IAsyncProgress

Source/Runtime/Core/Public/Async/IAsyncProgress.h, строка 45 · prototype

```
IAsyncProgress::~IAsyncProgress()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206712"></a>

## IAsyncTask::Cancel

Source/Runtime/Core/Public/Async/IAsyncTask.h, строка 47 · prototype

```
void IAsyncTask::Cancel()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1206713"></a>

## IAsyncTask::GetTaskState

Source/Runtime/Core/Public/Async/IAsyncTask.h, строка 54 · prototype

```
EAsyncTaskState IAsyncTask::GetTaskState()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1206714"></a>

## IAsyncTask::~IAsyncTask

Source/Runtime/Core/Public/Async/IAsyncTask.h, строка 59 · prototype

```
IAsyncTask::~IAsyncTask()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206715"></a>

## UE::FLLMActiveTagsCapture::CaptureActiveTagData

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 19 · function

```
void UE::FLLMActiveTagsCapture::CaptureActiveTagData()
```

AST · строки 19–27

```
21 Цикл — for (int32 TagSetIndex = 0; TagSetIndex < static_cast<int32>(ELLMTagSet::Max); ++TagSetIndex)
23   Записывает в LLMTags[TagSetIndex] значение FLowLevelMemTracker::IsEnabled() ? FLowLevelMemTracker::Get().GetActiveTagData(ELLMTracker::Default, static_cast<ELLMTagSet>(TagSetIndex)) : nullptr
```

<a id="sym-1206716"></a>

## UE::FLLMActiveTagsScope::FLLMActiveTagsScope

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 37 · function

```
UE::FLLMActiveTagsScope::FLLMActiveTagsScope(const FLLMActiveTagsCapture & InActiveTagsCapture)
```

Передаёт управление CaptureLLMScopes с аргументами InActiveTagsCapture. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает CaptureLLMScopes(InActiveTagsCapture)
```

<a id="sym-1206717"></a>

## UE::FLLMActiveTagsScope::CaptureLLMScopes

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 42 · function

```
void UE::FLLMActiveTagsScope::CaptureLLMScopes(const FLLMActiveTagsCapture & InActiveTagsCapture)
```

AST · строки 42–48

```
44 Цикл — for (int32 TagSetIndex = 0; TagSetIndex < static_cast<int32>(ELLMTagSet::Max); ++TagSetIndex)
46   Вызывает LLMScopes.Emplace(InActiveTagsCapture.LLMTags[TagSetIndex], false /* bIsStatTag */, static_cast<ELLMTagSet>(TagSetIndex), ELLMTracker::Default)
```

<a id="sym-1206718"></a>

## UE::FInheritedContextExtension::IsValid

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 80 · function

```
bool UE::FInheritedContextExtension::IsValid() const
```

Возвращает результат Impl.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает Impl.IsValid()
```

<a id="sym-1206719"></a>

## UE::FInheritedContextExtension::GetState

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 83 · function

```
T & UE::FInheritedContextExtension::GetState() const
```

Границы Ctags · строки 83–83

```
83 Возвращает *static_cast<T*>(Impl->UserData)
```

<a id="sym-1206720"></a>

## UE::MakeInheritedContextExtension

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 96 · function

```
FInheritedContextExtension UE::MakeInheritedContextExtension(Func GetVar)
```

AST · строки 96–133

```
98 Операция — using ReturnType = decltype(GetVar());
99 Операция — static_assert(std::is_lvalue_reference_v<ReturnType>, "Accessor must return an lvalue reference (e.g. []() -> bool& { return GMyFlag; })");
100 Операция — using T = std::remove_reference_t<ReturnType>;
101 Операция — using FuncPtr = T& (*)();
103 Операция — static_assert(sizeof(FuncPtr) <= sizeof(void*), "Function pointer must fit in void*");
105 Объявляет — FuncPtr FnPtr = GetVar;
107 Объявляет — FInheritedContextExtension Ext;
108 Записывает в Ext.Impl значение MakeShared<FInheritedContextExtension::FInterface>()
109 Записывает в Ext.Impl->Capture значение [](void* DataDst, void* UserData) { auto Fn = reinterpret_cast<T& (*)()>(UserData); new (DataDst) T(Fn()); }
114 Записывает в Ext.Impl->Apply значение [](const void* DataSrc, void* SaveDst, void* UserData) { auto Fn = reinterpret_cast<T& (*)()>(UserData); new (SaveDst) T(Fn()); Fn() = *static_cast<const T*>(DataSrc); }
120 Записывает в Ext.Impl->Restore значение [](const void* SaveSrc, void* UserData) { auto Fn = reinterpret_cast<T& (*)()>(UserData); Fn() = *static_cast<const T*>(SaveSrc); }
125 Записывает в Ext.Impl->Destroy значение [](const void* DataSrc, void* /*UserData*/) { static_cast<const T*>(DataSrc)->~T(); }
129 Записывает в Ext.Impl->DataSize значение sizeof(T)
130 Записывает в Ext.Impl->DataAlign значение alignof(T)
131 Записывает в Ext.Impl->UserData значение reinterpret_cast<void*>(FnPtr)
132 Возвращает Ext
```

<a id="sym-1206721"></a>

## UE::MakeInheritedContextExtension::__anon976a4fc20102

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 110 · function

```
UE::MakeInheritedContextExtension::__anon976a4fc20102(void* DataDst, void* UserData)
```

Лямбда AST · строки 110–113

```
109 Захват лямбды — []
111 Объявляет — auto Fn = reinterpret_cast<T& (*)()>(UserData);
112 Операция — new (DataDst) T(Fn())
```

<a id="sym-1206722"></a>

## UE::MakeInheritedContextExtension::__anon976a4fc20202

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 115 · function

```
UE::MakeInheritedContextExtension::__anon976a4fc20202(const void* DataSrc, void* SaveDst, void* UserData)
```

Лямбда AST · строки 115–119

```
114 Захват лямбды — []
116 Объявляет — auto Fn = reinterpret_cast<T& (*)()>(UserData);
117 Операция — new (SaveDst) T(Fn())
118 Записывает в Fn() значение *static_cast<const T*>(DataSrc)
```

<a id="sym-1206723"></a>

## UE::MakeInheritedContextExtension::__anon976a4fc20302

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 121 · function

```
UE::MakeInheritedContextExtension::__anon976a4fc20302(const void* SaveSrc, void* UserData)
```

Лямбда AST · строки 121–124

```
120 Захват лямбды — []
122 Объявляет — auto Fn = reinterpret_cast<T& (*)()>(UserData);
123 Записывает в Fn() значение *static_cast<const T*>(SaveSrc)
```

<a id="sym-1206724"></a>

## UE::MakeInheritedContextExtension::__anon976a4fc20402

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 126 · function

```
UE::MakeInheritedContextExtension::__anon976a4fc20402(const void* DataSrc, void* )
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — []
127 Вызывает static_cast<const T*>(DataSrc)->~T()
```

<a id="sym-1206725"></a>

## UE::MakeInheritedContextExtension

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 144 · function

```
FInheritedContextExtension UE::MakeInheritedContextExtension()
```

AST · строки 144–171

```
146 Операция — using T = std::decay_t<decltype(Getter())>;
148 Объявляет — FInheritedContextExtension Ext;
149 Записывает в Ext.Impl значение MakeShared<FInheritedContextExtension::FInterface>()
150 Записывает в Ext.Impl->Capture значение [](void* DataDst, void* /*UserData*/) { new (DataDst) T(Getter()); }
154 Записывает в Ext.Impl->Apply значение [](const void* DataSrc, void* SaveDst, void* /*UserData*/) { new (SaveDst) T(Getter()); Setter(*static_cast<const T*>(DataSrc)); }
159 Записывает в Ext.Impl->Restore значение [](const void* SaveSrc, void* /*UserData*/) { Setter(*static_cast<const T*>(SaveSrc)); }
163 Записывает в Ext.Impl->Destroy значение [](const void* DataSrc, void* /*UserData*/) { static_cast<const T*>(DataSrc)->~T(); }
167 Записывает в Ext.Impl->DataSize значение sizeof(T)
168 Записывает в Ext.Impl->DataAlign значение alignof(T)
169 Записывает в Ext.Impl->UserData значение nullptr
170 Возвращает Ext
```

<a id="sym-1206726"></a>

## UE::MakeInheritedContextExtension::__anon976a4fc20502

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 151 · function

```
UE::MakeInheritedContextExtension::__anon976a4fc20502(void* DataDst, void* )
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — []
152 Операция — new (DataDst) T(Getter())
```

<a id="sym-1206727"></a>

## UE::MakeInheritedContextExtension::__anon976a4fc20602

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 155 · function

```
UE::MakeInheritedContextExtension::__anon976a4fc20602(const void* DataSrc, void* SaveDst, void* )
```

Лямбда AST · строки 155–158

```
154 Захват лямбды — []
156 Операция — new (SaveDst) T(Getter())
157 Вызывает Setter(*static_cast<const T*>(DataSrc))
```

<a id="sym-1206728"></a>

## UE::MakeInheritedContextExtension::__anon976a4fc20702

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 160 · function

```
UE::MakeInheritedContextExtension::__anon976a4fc20702(const void* SaveSrc, void* )
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — []
161 Вызывает Setter(*static_cast<const T*>(SaveSrc))
```

<a id="sym-1206729"></a>

## UE::MakeInheritedContextExtension::__anon976a4fc20802

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 164 · function

```
UE::MakeInheritedContextExtension::__anon976a4fc20802(const void* DataSrc, void* )
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — []
165 Вызывает static_cast<const T*>(DataSrc)->~T()
```

<a id="sym-1206730"></a>

## UE::TStatefulContextExtensionImpl::TStatefulContextExtensionImpl

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 186 · function

```
UE::TStatefulContextExtensionImpl::TStatefulContextExtensionImpl(CtorArgs &&...InArgs)
```

AST · строки 186–186

```
186 Инициализирует — : State(Forward<CtorArgs>(InArgs)...)
186 Пустое тело функции.
```

<a id="sym-1206731"></a>

## UE::MakeStatefulInheritedContextExtension

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 208 · function

```
FInheritedContextExtension UE::MakeStatefulInheritedContextExtension(ArgsType &&...Args)
```

AST · строки 208–245

```
210 Операция — using SavedState = std::decay_t<decltype(ApplyFn())>;
215 Объявляет — constexpr uint32 Size = static_cast<uint32>(sizeof(T*) > sizeof(SavedState) ? sizeof(T*) : sizeof(SavedState));
216 Объявляет — constexpr uint32 Align = static_cast<uint32>(alignof(T*) > alignof(SavedState) ? alignof(T*) : alignof(SavedState));
218 Операция — using FStatefulImpl = TStatefulContextExtensionImpl<T>;
219 Объявляет — auto StatefulRef = MakeShared<FStatefulImpl>(Forward<ArgsType>(Args)...);
221 Записывает в StatefulRef->Capture значение [](void* DataDst, void* UserData) { // Store the shared state pointer so it propagates through the chain *static_cast<T**>(DataDst) = static_cast<T*>(UserData); }
226 Записывает в StatefulRef->Apply значение [](const void* /*DataSrc*/, void* SaveDst, void* /*UserData*/) { // Call ApplyFn to begin scope (e.g. record start time) new (SaveDst) SavedState(ApplyFn()); }
231 Записывает в StatefulRef->Restore значение [](const void* SaveSrc, void* UserData) { // Call RestoreFn with saved state and shared state RestoreFn(*static_cast<const SavedState*>(SaveSrc), *static_cast<T*>(UserData)); static_cast<const SavedState*>(SaveSrc)->~SavedState(); }
237 Записывает в StatefulRef->Destroy значение nullptr
238 Записывает в StatefulRef->DataSize значение Size
239 Записывает в StatefulRef->DataAlign значение Align
240 Записывает в StatefulRef->UserData значение &StatefulRef->State
242 Объявляет — FInheritedContextExtension Ext;
243 Записывает в Ext.Impl значение TSharedPtr<FInheritedContextExtension::FInterface>(StatefulRef)
244 Возвращает Ext
```

<a id="sym-1206732"></a>

## UE::MakeStatefulInheritedContextExtension::__anon976a4fc20902

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 222 · function

```
UE::MakeStatefulInheritedContextExtension::__anon976a4fc20902(void* DataDst, void* UserData)
```

Лямбда AST · строки 222–225

```
221 Захват лямбды — []
224 Записывает в *static_cast<T**>(DataDst) значение static_cast<T*>(UserData)
```

<a id="sym-1206733"></a>

## UE::MakeStatefulInheritedContextExtension::__anon976a4fc20a02

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 227 · function

```
UE::MakeStatefulInheritedContextExtension::__anon976a4fc20a02(const void* , void* SaveDst, void* )
```

Лямбда AST · строки 227–230

```
226 Захват лямбды — []
229 Операция — new (SaveDst) SavedState(ApplyFn())
```

<a id="sym-1206734"></a>

## UE::MakeStatefulInheritedContextExtension::__anon976a4fc20b02

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 232 · function

```
UE::MakeStatefulInheritedContextExtension::__anon976a4fc20b02(const void* SaveSrc, void* UserData)
```

Лямбда AST · строки 232–236

```
231 Захват лямбды — []
234 Вызывает RestoreFn(*static_cast<const SavedState*>(SaveSrc), *static_cast<T*>(UserData))
235 Вызывает static_cast<const SavedState*>(SaveSrc)->~SavedState()
```

<a id="sym-1206735"></a>

## UE::FInheritedContextExtensionScope::UE_NONCOPYABLE

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 254 · prototype

```
UE::FInheritedContextExtensionScope::UE_NONCOPYABLE(FInheritedContextExtensionScope)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1206736"></a>

## UE::FInheritedContextExtensionScope::FInheritedContextExtensionScope

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 256 · prototype

```
UE::FInheritedContextExtensionScope::FInheritedContextExtensionScope(const FInheritedContextExtension & InExtension)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188412)

<a id="sym-1206737"></a>

## UE::FInheritedContextExtensionScope::~FInheritedContextExtensionScope

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 257 · prototype

```
UE::FInheritedContextExtensionScope::~FInheritedContextExtensionScope()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188413)

<a id="sym-1206738"></a>

## UE::FInheritedContextScope::~FInheritedContextScope

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 271 · prototype

```
UE::FInheritedContextScope::~FInheritedContextScope()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188415)

<a id="sym-1206739"></a>

## UE::FInheritedContextScope::UE_NONCOPYABLE

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 274 · prototype

```
UE::FInheritedContextScope::UE_NONCOPYABLE(FInheritedContextScope)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1206740"></a>

## UE::FInheritedContextScope::FInheritedContextScope

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 278 · prototype

```
UE::FInheritedContextScope::FInheritedContextScope(TSharedPtr<const FAppTime> AppTime,const FLLMActiveTagsCapture & InInheritedLLMTag,int32 InInheritedMemTag,uint32 InInheritedMetadataId,FInheritedContextExtensionData * InExtensionData)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188414)

<a id="sym-1206741"></a>

## UE::FInheritedContextBase::FInheritedContextBase

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 314 · prototype

```
UE::FInheritedContextBase::FInheritedContextBase()
```

Явное объявление · строки 314–314

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206742"></a>

## UE::FInheritedContextBase::~FInheritedContextBase

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 315 · prototype

```
UE::FInheritedContextBase::~FInheritedContextBase()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188417)

<a id="sym-1206743"></a>

## UE::FInheritedContextBase::FInheritedContextBase

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 317 · prototype

```
UE::FInheritedContextBase::FInheritedContextBase(const FInheritedContextBase &)
```

Явное объявление · строки 317–317

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206744"></a>

## UE::FInheritedContextBase::operator =

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 318 · prototype

```
FInheritedContextBase & UE::FInheritedContextBase::operator =(const FInheritedContextBase &)
```

Явное объявление · строки 318–318

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206745"></a>

## UE::FInheritedContextBase::FInheritedContextBase

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 320 · function

```
UE::FInheritedContextBase::FInheritedContextBase(FInheritedContextBase && Other)
```

Выполняет присваивание Other.ExtensionData из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 320–334

```
333 Записывает в Other.ExtensionData значение nullptr
```

<a id="sym-1206746"></a>

## UE::FInheritedContextBase::operator =

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 336 · prototype

```
FInheritedContextBase & UE::FInheritedContextBase::operator =(FInheritedContextBase && Other)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188418)

<a id="sym-1206747"></a>

## UE::FInheritedContextBase::CaptureInheritedContext

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 339 · prototype

```
void UE::FInheritedContextBase::CaptureInheritedContext()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188416)

Комментарий исходника

```
must be called in the inherited context, e.g. on launching an async task
```

<a id="sym-1206748"></a>

## UE::FInheritedContextBase::RestoreInheritedContext

Source/Runtime/Core/Public/Async/InheritedContext.h, строка 342 · prototype

```
FInheritedContextScope UE::FInheritedContextBase::RestoreInheritedContext()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188419)

Комментарий исходника

```
must be called where the inherited context should be restored, e.g. at the start of an async task execution
```

<a id="sym-1206749"></a>

## TInheritedGuardValue::TInheritedGuardValue

Source/Runtime/Core/Public/Async/InheritedGuardValue.h, строка 29 · function

```
TInheritedGuardValue::TInheritedGuardValue(Func GetVar,const AssignedType & NewValue)
```

AST · строки 29–36

```
30 Инициализирует — : Extension(UE::MakeInheritedContextExtension(GetVar)) , Scope(Extension) , RefValue(GetVar()) , OriginalValue(RefValue)
35 Записывает в RefValue значение NewValue
```

<a id="sym-1206750"></a>

## TInheritedGuardValue::TInheritedGuardValue

Source/Runtime/Core/Public/Async/InheritedGuardValue.h, строка 43 · function

```
TInheritedGuardValue::TInheritedGuardValue(const UE::FInheritedContextExtension & InExtension,RefType & ReferenceValue,const AssignedType & NewValue)
```

AST · строки 43–50

```
44 Инициализирует — : Extension(InExtension) , Scope(Extension) , RefValue(ReferenceValue) , OriginalValue(ReferenceValue)
49 Записывает в RefValue значение NewValue
```

<a id="sym-1206751"></a>

## TInheritedGuardValue::~TInheritedGuardValue

Source/Runtime/Core/Public/Async/InheritedGuardValue.h, строка 52 · function

```
TInheritedGuardValue::~TInheritedGuardValue()
```

Выполняет присваивание RefValue из OriginalValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в RefValue значение OriginalValue
```

<a id="sym-1206752"></a>

## TInheritedGuardValue::GetOriginalValue

Source/Runtime/Core/Public/Async/InheritedGuardValue.h, строка 62 · function

```
UE_FORCEINLINE_HINT const AssignedType & TInheritedGuardValue::GetOriginalValue() const
```

Границы Ctags · строки 62–65

```
64 Возвращает OriginalValue
```

<a id="sym-1206753"></a>

## TInheritedGuardValueAccessors::TInheritedGuardValueAccessors

Source/Runtime/Core/Public/Async/InheritedGuardValue.h, строка 96 · function

```
TInheritedGuardValueAccessors::TInheritedGuardValueAccessors(const ValueType & NewValue)
```

AST · строки 96–102

```
97 Инициализирует — : Extension(UE::MakeInheritedContextExtension<Getter, Setter>()) , Scope(Extension) , OriginalValue(Getter())
101 Вызывает Setter(NewValue)
```

<a id="sym-1206754"></a>

## TInheritedGuardValueAccessors::TInheritedGuardValueAccessors

Source/Runtime/Core/Public/Async/InheritedGuardValue.h, строка 109 · function

```
TInheritedGuardValueAccessors::TInheritedGuardValueAccessors(const UE::FInheritedContextExtension & InExtension,const ValueType & NewValue)
```

AST · строки 109–115

```
110 Инициализирует — : Extension(InExtension) , Scope(Extension) , OriginalValue(Getter())
114 Вызывает Setter(NewValue)
```

<a id="sym-1206755"></a>

## TInheritedGuardValueAccessors::~TInheritedGuardValueAccessors

Source/Runtime/Core/Public/Async/InheritedGuardValue.h, строка 117 · function

```
TInheritedGuardValueAccessors::~TInheritedGuardValueAccessors()
```

Передаёт управление Setter с аргументами OriginalValue. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает Setter(OriginalValue)
```

<a id="sym-1206756"></a>

## TInheritedGuardValueAccessors::GetOriginalValue

Source/Runtime/Core/Public/Async/InheritedGuardValue.h, строка 127 · function

```
UE_FORCEINLINE_HINT const ValueType & TInheritedGuardValueAccessors::GetOriginalValue() const
```

Границы Ctags · строки 127–130

```
129 Возвращает OriginalValue
```

<a id="sym-1206757"></a>

## UE::TIntrusiveMutex::TIntrusiveMutex

Source/Runtime/Core/Public/Async/IntrusiveMutex.h, строка 62 · prototype

```
UE::TIntrusiveMutex::TIntrusiveMutex()
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206758"></a>

## UE::TIntrusiveMutex::__anon2abb679d0102

Source/Runtime/Core/Public/Async/IntrusiveMutex.h, строка 70 · function

```
UE::TIntrusiveMutex::__anon2abb679d0102
```

Лямбда AST · строки 70–79

```
69 Захват лямбды — []
71 Если (requires { ParamsType::IsLockedMask; })
73   Возвращает ParamsType::IsLockedMask
75 Иначе
77   Возвращает ParamsType::IsLockedFlag
```

<a id="sym-1206759"></a>

## UE::TIntrusiveMutex::__anon2abb679d0202

Source/Runtime/Core/Public/Async/IntrusiveMutex.h, строка 82 · function

```
UE::TIntrusiveMutex::__anon2abb679d0202
```

Лямбда AST · строки 82–91

```
81 Захват лямбды — []
83 Если (requires { ParamsType::SpinLimit; })
85   Возвращает ParamsType::SpinLimit
87 Иначе
89   Возвращает 40
```

<a id="sym-1206760"></a>

## UE::TIntrusiveMutex::GetWaitAddress

Source/Runtime/Core/Public/Async/IntrusiveMutex.h, строка 100 · function

```
const void * UE::TIntrusiveMutex::GetWaitAddress(const std::atomic<StateType> & State)
```

AST · строки 100–110

```
102 Если (requires { ParamsType::GetWaitAddress; })
104   Возвращает ParamsType::GetWaitAddress(State)
106 Иначе
108   Возвращает &State
```

<a id="sym-1206761"></a>

## UE::TIntrusiveMutex::IsLocked

Source/Runtime/Core/Public/Async/IntrusiveMutex.h, строка 113 · function

```
bool UE::TIntrusiveMutex::IsLocked(const std::atomic<StateType> & State)
```

AST · строки 113–116

```
115 Возвращает !!(State.load(std::memory_order_relaxed) & IsLockedFlag)
```

<a id="sym-1206762"></a>

## UE::TIntrusiveMutex::TryLock

Source/Runtime/Core/Public/Async/IntrusiveMutex.h, строка 118 · function

```
bool UE::TIntrusiveMutex::TryLock(std::atomic<StateType> & State)
```

AST · строки 118–123

```
120 Объявляет — StateType Expected = State.load(std::memory_order_relaxed);
121 Возвращает !(Expected & IsLockedMask) && State.compare_exchange_strong(Expected, Expected | IsLockedFlag, std::memory_order_acquire, std::memory_order_relaxed)
```

<a id="sym-1206763"></a>

## UE::TIntrusiveMutex::Lock

Source/Runtime/Core/Public/Async/IntrusiveMutex.h, строка 125 · function

```
void UE::TIntrusiveMutex::Lock(std::atomic<StateType> & State)
```

AST · строки 125–133

```
127 Объявляет — StateType Expected = State.load(std::memory_order_relaxed) & ~IsLockedMask & ~MayHaveWaitingLockFlag;
128 Если (LIKELY(State.compare_exchange_weak(Expected, Expected | IsLockedFlag, std::memory_order_acquire, std::memory_order_relaxed)))
130   Завершает вызов без значения
132 Вызывает LockSlow(State)
```

<a id="sym-1206764"></a>

## UE::TIntrusiveMutex::LockLoop

Source/Runtime/Core/Public/Async/IntrusiveMutex.h, строка 135 · function

```
void UE::TIntrusiveMutex::LockLoop(std::atomic<StateType> & State)
```

AST · строки 135–182

```
137 Объявляет — int32 SpinCount = 0;
138 Цикл — for (StateType CurrentState = State.load(std::memory_order_relaxed);;)
142   Если (LIKELY(!(CurrentState & IsLockedMask)))
144     Если (LIKELY(State.compare_exchange_weak(CurrentState, CurrentState | IsLockedFlag, std::memory_order_acquire, std::memory_order_relaxed)))
146       Завершает вызов без значения
148     Переходит к следующей итерации — continue;
152   Если (LIKELY(!(CurrentState & MayHaveWaitingLockFlag) && SpinCount < SpinLimit))
154     Вызывает FPlatformProcess::Yield()
155     Операция — ++SpinCount
156     Записывает в CurrentState значение State.load(std::memory_order_relaxed)
157     Переходит к следующей итерации — continue;
161   Если (LIKELY(!(CurrentState & MayHaveWaitingLockFlag)))
163     Если (UNLIKELY(!State.compare_exchange_weak(CurrentState, CurrentState | MayHaveWaitingLockFlag, std::memory_order_relaxed)))
165       Переходит к следующей итерации — continue;
167     Обновляет CurrentState операцией |= с MayHaveWaitingLockFlag
172   Объявляет — LowLevelTasks::Private::FOversubscriptionAllowedScope _(false);
175   Вызывает ParkingLot::Wait(GetWaitAddress(State), [&State] { const StateType NewState = State.load(std::memory_order_relaxed); return (NewState & IsLockedMask) && (NewState & MayHaveWaitingLockFlag); }, nullptr)
180   Записывает в CurrentState значение State.load(std::memory_order_relaxed)
```

<a id="sym-1206765"></a>

## UE::TIntrusiveMutex::LockLoop::__anon2abb679d0302

Source/Runtime/Core/Public/Async/IntrusiveMutex.h, строка 176 · function

```
UE::TIntrusiveMutex::LockLoop::__anon2abb679d0302
```

Лямбда AST · строки 176–179

```
175 Захват лямбды — [&State]
177 Объявляет — const StateType NewState = State.load(std::memory_order_relaxed);
178 Возвращает (NewState & IsLockedMask) && (NewState & MayHaveWaitingLockFlag)
```

<a id="sym-1206766"></a>

## UE::TIntrusiveMutex::Unlock

Source/Runtime/Core/Public/Async/IntrusiveMutex.h, строка 184 · function

```
void UE::TIntrusiveMutex::Unlock(std::atomic<StateType> & State)
```

AST · строки 184–193

```
187 Объявляет — const StateType LastState = State.fetch_sub(IsLockedFlag, std::memory_order_release);
188 Если (LIKELY(!(LastState & MayHaveWaitingLockFlag)))
190   Завершает вызов без значения
192 Вызывает UnlockSlow(State)
```

<a id="sym-1206767"></a>

## UE::TIntrusiveMutex::WakeWaitingThread

Source/Runtime/Core/Public/Async/IntrusiveMutex.h, строка 195 · function

```
void UE::TIntrusiveMutex::WakeWaitingThread(std::atomic<StateType> & State)
```

AST · строки 195–207

```
197 Вызывает ParkingLot::WakeOne(GetWaitAddress(State), [&State](ParkingLot::FWakeState WakeState) -> uint64 { if (!WakeState.bDidWake) { // Keep the flag until no thread wakes, otherwise shared locks may win before // an exclusive lock has a chance. State.fetch_and(~MayHaveWaitingLockFlag, std::memory_order_relaxed); } return 0; })
```

<a id="sym-1206768"></a>

## UE::TIntrusiveMutex::WakeWaitingThread::__anon2abb679d0402

Source/Runtime/Core/Public/Async/IntrusiveMutex.h, строка 198 · function

```
uint64 UE::TIntrusiveMutex::WakeWaitingThread::__anon2abb679d0402(ParkingLot::FWakeState WakeState)
```

Лямбда AST · строки 198–206

```
197 Захват лямбды — [&State]
199 Если (!WakeState.bDidWake)
203   Вызывает State.fetch_and(~MayHaveWaitingLockFlag, std::memory_order_relaxed)
205 Возвращает 0
```

<a id="sym-1206769"></a>

## UE::TIntrusiveMutex::TryWakeWaitingThread

Source/Runtime/Core/Public/Async/IntrusiveMutex.h, строка 209 · function

```
bool UE::TIntrusiveMutex::TryWakeWaitingThread(std::atomic<StateType> & State)
```

AST · строки 209–224

```
211 Объявляет — bool bDidWake = false;
212 Вызывает ParkingLot::WakeOne(GetWaitAddress(State), [&State, &bDidWake](ParkingLot::FWakeState WakeState) -> uint64 { if (!WakeState.bDidWake) { // Keep the flag until no thread wakes, otherwise shared locks may win before // an exclusive lock has a chance. State.fetch_and(~MayHaveWaitingLockFlag, std::memory_order_relaxed); } bDidWake = WakeState.bDidWake; return 0; })
223 Возвращает bDidWake
```

<a id="sym-1206770"></a>

## UE::TIntrusiveMutex::TryWakeWaitingThread::__anon2abb679d0502

Source/Runtime/Core/Public/Async/IntrusiveMutex.h, строка 213 · function

```
uint64 UE::TIntrusiveMutex::TryWakeWaitingThread::__anon2abb679d0502(ParkingLot::FWakeState WakeState)
```

Лямбда AST · строки 213–222

```
212 Захват лямбды — [&State, &bDidWake]
214 Если (!WakeState.bDidWake)
218   Вызывает State.fetch_and(~MayHaveWaitingLockFlag, std::memory_order_relaxed)
220 Записывает в bDidWake значение WakeState.bDidWake
221 Возвращает 0
```

<a id="sym-1206771"></a>

## UE::TIntrusiveMutex::LockSlow

Source/Runtime/Core/Public/Async/IntrusiveMutex.h, строка 227 · function

```
FORCENOINLINE void UE::TIntrusiveMutex::LockSlow(std::atomic<StateType> & State)
```

Передаёт управление LockLoop с аргументами State. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает LockLoop(State)
```

<a id="sym-1206772"></a>

## UE::TIntrusiveMutex::UnlockSlow

Source/Runtime/Core/Public/Async/IntrusiveMutex.h, строка 232 · function

```
FORCENOINLINE void UE::TIntrusiveMutex::UnlockSlow(std::atomic<StateType> & State)
```

Передаёт управление WakeWaitingThread с аргументами State. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает WakeWaitingThread(State)
```

<a id="sym-1206773"></a>

## UE::TIntrusiveUniqueLock::TIntrusiveUniqueLock

Source/Runtime/Core/Public/Async/IntrusiveUniqueLock.h, строка 22 · prototype

```
UE::TIntrusiveUniqueLock::TIntrusiveUniqueLock(TIntrusiveUniqueLock & NoCopyConstruction)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206774"></a>

## UE::TIntrusiveUniqueLock::operator =

Source/Runtime/Core/Public/Async/IntrusiveUniqueLock.h, строка 23 · prototype

```
TIntrusiveUniqueLock & UE::TIntrusiveUniqueLock::operator =(TIntrusiveUniqueLock & NoAssignment)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206775"></a>

## UE::TIntrusiveUniqueLock::TIntrusiveUniqueLock

Source/Runtime/Core/Public/Async/IntrusiveUniqueLock.h, строка 25 · function

```
UE::TIntrusiveUniqueLock::TIntrusiveUniqueLock(std::atomic<StateType> & InState)
```

AST · строки 25–29

```
26 Инициализирует — : State(InState)
28 Вызывает UE::TIntrusiveMutex<ParamsType>::Lock(State)
```

<a id="sym-1206776"></a>

## UE::TIntrusiveUniqueLock::~TIntrusiveUniqueLock

Source/Runtime/Core/Public/Async/IntrusiveUniqueLock.h, строка 31 · function

```
UE::TIntrusiveUniqueLock::~TIntrusiveUniqueLock()
```

AST · строки 31–34

```
33 Вызывает UE::TIntrusiveMutex<ParamsType>::Unlock(State)
```

<a id="sym-1206777"></a>

## TYCombinator::TYCombinator

Source/Runtime/Core/Public/Async/LocalWorkQueue.h, строка 19 · function

```
TYCombinator::TYCombinator(LAMBDA && InLambda)
```

AST · строки 19–20

```
19 Инициализирует — : Lambda(MoveTemp(InLambda))
20 Пустое тело функции.
```

<a id="sym-1206778"></a>

## TYCombinator::TYCombinator

Source/Runtime/Core/Public/Async/LocalWorkQueue.h, строка 22 · function

```
TYCombinator::TYCombinator(const LAMBDA & InLambda)
```

AST · строки 22–23

```
22 Инициализирует — : Lambda(InLambda)
23 Пустое тело функции.
```

<a id="sym-1206779"></a>

## TYCombinator::operator ()

Source/Runtime/Core/Public/Async/LocalWorkQueue.h, строка 26 · function

```
decltype(Lambda (static_cast<const TYCombinator<LAMBDA> &> (* this),Forward<ARGS> (Args)...)) TYCombinator::operator ()(ARGS &&...Args) const
```

AST · строки 26–29

```
28 Возвращает Lambda(static_cast<const TYCombinator<LAMBDA>&>(*this), Forward<ARGS>(Args)...)
```

<a id="sym-1206780"></a>

## TYCombinator::operator ()

Source/Runtime/Core/Public/Async/LocalWorkQueue.h, строка 32 · function

```
decltype(Lambda (static_cast<TYCombinator<LAMBDA> &> (* this),Forward<ARGS> (Args)...)) TYCombinator::operator ()(ARGS &&...Args)
```

AST · строки 32–35

```
34 Возвращает Lambda(static_cast<TYCombinator<LAMBDA>&>(*this), Forward<ARGS>(Args)...)
```

<a id="sym-1206781"></a>

## MakeYCombinator

Source/Runtime/Core/Public/Async/LocalWorkQueue.h, строка 39 · function

```
auto MakeYCombinator(LAMBDA && Lambda)
```

AST · строки 39–42

```
41 Возвращает TYCombinator<std::decay_t<LAMBDA>>(Forward<LAMBDA>(Lambda))
```

<a id="sym-1206782"></a>

## TLocalWorkQueue::UE_NONCOPYABLE

Source/Runtime/Core/Public/Async/LocalWorkQueue.h, строка 47 · prototype

```
TLocalWorkQueue::UE_NONCOPYABLE(TLocalWorkQueue)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1206783"></a>

## TLocalWorkQueue::FInternalData::~FInternalData

Source/Runtime/Core/Public/Async/LocalWorkQueue.h, строка 56 · function

```
TLocalWorkQueue::FInternalData::~FInternalData()
```

AST · строки 56–60

```
58 Вызывает check(ActiveWorkers == 0)
59 Вызывает check(TaskQueue.dequeue() == nullptr)
```

<a id="sym-1206784"></a>

## TLocalWorkQueue::TLocalWorkQueue

Source/Runtime/Core/Public/Async/LocalWorkQueue.h, строка 68 · function

```
TLocalWorkQueue::TLocalWorkQueue(TaskType * InitialWork,LowLevelTasks::ETaskPriority InPriority=LowLevelTasks::ETaskPriority::Count)
```

AST · строки 68–94

```
68 Инициализирует — : Priority(InPriority)
70 Если (Priority == LowLevelTasks::ETaskPriority::Count)
72   Объявляет — const LowLevelTasks::FTask* ActiveTask = LowLevelTasks::FTask::GetActiveTask();
73   Если (ActiveTask)
75     Записывает в Priority значение ActiveTask->GetPriority()
76     Если (Priority == LowLevelTasks::ETaskPriority::BackgroundLow)
78       Записывает в Priority значение LowLevelTasks::ETaskPriority::BackgroundNormal
80     Иначе
80       Если (Priority == LowLevelTasks::ETaskPriority::BackgroundNormal)
82         Записывает в Priority значение LowLevelTasks::ETaskPriority::BackgroundHigh
85   Иначе
87     Записывает в Priority значение LowLevelTasks::ETaskPriority::Default
91 Записывает в InternalData значение new FInternalData()
93 Вызывает AddTask(InitialWork)
```

<a id="sym-1206785"></a>

## TLocalWorkQueue::AddTask

Source/Runtime/Core/Public/Async/LocalWorkQueue.h, строка 97 · function

```
void TLocalWorkQueue::AddTask(TaskType * NewWork)
```

AST · строки 97–101

```
99 Вызывает check(!InternalData->CheckDone.load(std::memory_order_relaxed))
100 Вызывает InternalData->TaskQueue.enqueue(NewWork)
```

<a id="sym-1206786"></a>

## TLocalWorkQueue::AddWorkers

Source/Runtime/Core/Public/Async/LocalWorkQueue.h, строка 103 · function

```
void TLocalWorkQueue::AddWorkers(uint16 NumWorkers)
```

AST · строки 103–130

```
105 Вызывает check(!InternalData->CheckDone.load(std::memory_order_relaxed))
106 Вызывает check(DoWork != nullptr)
108 Цикл — for (uint16 Index = 0; Index < NumWorkers; Index++)
110   Операция — using FTaskHandle = TSharedPtr<LowLevelTasks::FTask, ESPMode::ThreadSafe>;
111   Объявляет — FTaskHandle TaskHandle = MakeShared<LowLevelTasks::FTask, ESPMode::ThreadSafe>();
113   Объявляет — TFunctionRef<void(TaskType*)>* LocalDoWork = DoWork;
114   Вызывает TaskHandle->Init(TEXT("TLocalWorkQueue::AddWorkers"), Priority, [LocalDoWork, InternalData = InternalData, TaskHandle]() { TRACE_CPUPROFILER_EVENT_SCOPE(TLocalWorkQueue::AddWorkers); InternalData->ActiveWorkers.fetch_add(1, std::memory_order_acquire); while (TaskType* Work = InternalData->TaskQueue.dequeue()) { check(!InternalData->CheckDone.load(std::memory_order_relaxed)); (*LocalDoWork)(Work); } if (InternalData->ActiveWorkers.fetch_sub(1, std::memory_order_release) == 1) { InternalData->FinishedEvent.Notify(); } })
128   Вызывает verify(TryLaunch(*TaskHandle, LowLevelTasks::EQueuePreference::GlobalQueuePreference))
```

<a id="sym-1206787"></a>

## TLocalWorkQueue::AddWorkers::__anon72174ef40102

Source/Runtime/Core/Public/Async/LocalWorkQueue.h, строка 115 · function

```
TLocalWorkQueue::AddWorkers::__anon72174ef40102()
```

Лямбда AST · строки 115–127

```
114 Захват лямбды — [LocalDoWork, InternalData = InternalData, TaskHandle]
116 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TLocalWorkQueue::AddWorkers)
117 Вызывает InternalData->ActiveWorkers.fetch_add(1, std::memory_order_acquire)
118 Цикл с условием — while (TaskType* Work = InternalData->TaskQueue.dequeue())
120   Вызывает check(!InternalData->CheckDone.load(std::memory_order_relaxed))
121   Вызывает (*LocalDoWork)(Work)
123 Если (InternalData->ActiveWorkers.fetch_sub(1, std::memory_order_release) == 1)
125   Вызывает InternalData->FinishedEvent.Notify()
```

<a id="sym-1206788"></a>

## TLocalWorkQueue::Run

Source/Runtime/Core/Public/Async/LocalWorkQueue.h, строка 132 · function

```
void TLocalWorkQueue::Run(TFunctionRef<void (TaskType *)> InDoWork)
```

AST · строки 132–164

```
134 Записывает в DoWork значение &InDoWork
136 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TLocalWorkQueue::Run)
138 Цикл с условием — while (true)
140   Объявляет — bool bNoActiveWorkers = InternalData->ActiveWorkers.load(std::memory_order_acquire) == 0;
141   Если (TaskType* Work = InternalData->TaskQueue.dequeue())
143     Вызывает InDoWork(Work)
145   Иначе
145     Если (bNoActiveWorkers && InternalData->ActiveWorkers.load(std::memory_order_acquire) == 0)
147       Выходит из ближайшего цикла или switch — break;
149     Иначе
151       Объявляет — auto Token = InternalData->FinishedEvent.PrepareWait();
152       Если (InternalData->ActiveWorkers.load(std::memory_order_acquire) == 0)
154         Переходит к следующей итерации — continue;
157       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TLocalWorkQueue::WaitingForWorkers)
158       Вызывает InternalData->FinishedEvent.Wait(Token)
162 Вызывает InternalData->CheckDone.store(true)
163 Вызывает check(InternalData->TaskQueue.dequeue() == nullptr)
```

<a id="sym-1206789"></a>

## UE::FAcquireLock::FAcquireLock

Source/Runtime/Core/Public/Async/LockTags.h, строка 9 · prototype

```
UE::FAcquireLock::FAcquireLock()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206790"></a>

## UE::FDeferLock::FDeferLock

Source/Runtime/Core/Public/Async/LockTags.h, строка 12 · prototype

```
UE::FDeferLock::FDeferLock()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206791"></a>

## UE::FManualResetEvent::FManualResetEvent

Source/Runtime/Core/Public/Async/ManualResetEvent.h, строка 17 · prototype

```
UE::FManualResetEvent::FManualResetEvent()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206792"></a>

## UE::FManualResetEvent::FManualResetEvent

Source/Runtime/Core/Public/Async/ManualResetEvent.h, строка 19 · prototype

```
UE::FManualResetEvent::FManualResetEvent(const FManualResetEvent &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206793"></a>

## UE::FManualResetEvent::operator =

Source/Runtime/Core/Public/Async/ManualResetEvent.h, строка 20 · prototype

```
FManualResetEvent & UE::FManualResetEvent::operator =(const FManualResetEvent &)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206794"></a>

## UE::FManualResetEvent::IsNotified

Source/Runtime/Core/Public/Async/ManualResetEvent.h, строка 25 · function

```
bool UE::FManualResetEvent::IsNotified() const
```

AST · строки 25–28

```
27 Возвращает !!(State.load(std::memory_order_acquire) & IsNotifiedFlag)
```

<a id="sym-1206795"></a>

## UE::FManualResetEvent::Wait

Source/Runtime/Core/Public/Async/ManualResetEvent.h, строка 33 · function

```
void UE::FManualResetEvent::Wait()
```

AST · строки 33–36

```
35 Вызывает WaitUntil(FMonotonicTimePoint::Infinity())
```

<a id="sym-1206796"></a>

## UE::FManualResetEvent::WaitFor

Source/Runtime/Core/Public/Async/ManualResetEvent.h, строка 44 · function

```
bool UE::FManualResetEvent::WaitFor(FMonotonicTimeSpan WaitTime)
```

AST · строки 44–47

```
46 Возвращает WaitTime.IsZero() ? IsNotified() : WaitUntil(FMonotonicTimePoint::Now() + WaitTime)
```

<a id="sym-1206797"></a>

## UE::FManualResetEvent::WaitUntil

Source/Runtime/Core/Public/Async/ManualResetEvent.h, строка 55 · function

```
bool UE::FManualResetEvent::WaitUntil(FMonotonicTimePoint WaitTime)
```

AST · строки 55–78

```
57 Цикл — for (;;)
59   Объявляет — uint8 CurrentState = State.load(std::memory_order_acquire);
60   Если (CurrentState & IsNotifiedFlag)
62     Возвращает true
64   Если (!WaitTime.IsInfinity() && WaitTime <= FMonotonicTimePoint::Now())
66     Возвращает false
68   Если ((CurrentState & MaybeWaitingFlag) || State.compare_exchange_weak(CurrentState, MaybeWaitingFlag, std::memory_order_acq_rel))
71     Вызывает ParkingLot::WaitUntil(&State, [this] { uint8 NewState = State.load(std::memory_order_relaxed); return !(NewState & IsNotifiedFlag) && (NewState & MaybeWaitingFlag); }, nullptr, WaitTime)
```

<a id="sym-1206798"></a>

## UE::FManualResetEvent::WaitUntil::__anond9eec5840102

Source/Runtime/Core/Public/Async/ManualResetEvent.h, строка 72 · function

```
UE::FManualResetEvent::WaitUntil::__anond9eec5840102
```

Лямбда AST · строки 72–75

```
71 Захват лямбды — [this]
73 Объявляет — uint8 NewState = State.load(std::memory_order_relaxed);
74 Возвращает !(NewState & IsNotifiedFlag) && (NewState & MaybeWaitingFlag)
```

<a id="sym-1206799"></a>

## UE::FManualResetEvent::Notify

Source/Runtime/Core/Public/Async/ManualResetEvent.h, строка 83 · function

```
void UE::FManualResetEvent::Notify()
```

AST · строки 83–90

```
85 Объявляет — const uint8 CurrentState = State.exchange(IsNotifiedFlag, std::memory_order_release);
86 Если (!(CurrentState & IsNotifiedFlag) && (CurrentState & MaybeWaitingFlag))
88   Вызывает ParkingLot::WakeAll(&State)
```

<a id="sym-1206800"></a>

## UE::FManualResetEvent::Reset

Source/Runtime/Core/Public/Async/ManualResetEvent.h, строка 95 · function

```
void UE::FManualResetEvent::Reset()
```

Передаёт управление State.fetch_and с аргументами ~IsNotifiedFlag, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает State.fetch_and(~IsNotifiedFlag, std::memory_order_release)
```

<a id="sym-1206801"></a>

## IMappedFileRegion::CheckInvariants

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 23 · function

```
UE_FORCEINLINE_HINT void IMappedFileRegion::CheckInvariants()
```

Передаёт управление check с аргументами MappedPtr && MappedSize. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает check(MappedPtr && MappedSize)
```

<a id="sym-1206802"></a>

## IMappedFileRegion::IMappedFileRegion

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 30 · function

```
IMappedFileRegion::IMappedFileRegion(const uint8 * InMappedPtr,size_t InMappedSize,const FString & InDebugFilename,size_t InDebugOffsetRelativeToFile)
```

AST · строки 30–39

```
31 Инициализирует — : MappedPtr(InMappedPtr) , MappedSize(InMappedSize) , DebugFilename(InDebugFilename) , DebugOffsetRelativeToFile(InDebugOffsetRelativeToFile)
36 Вызывает CheckInvariants()
37 Вызывает INC_DWORD_STAT(STAT_MappedFileRegions)
38 Вызывает INC_MEMORY_STAT_BY(STAT_MappedFileMemory, MappedSize)
```

<a id="sym-1206803"></a>

## IMappedFileRegion::~IMappedFileRegion

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 41 · function

```
IMappedFileRegion::~IMappedFileRegion()
```

AST · строки 41–46

```
43 Вызывает check(MappedSize)
44 Вызывает DEC_MEMORY_STAT_BY(STAT_MappedFileMemory, MappedSize)
45 Вызывает DEC_DWORD_STAT(STAT_MappedFileRegions)
```

<a id="sym-1206804"></a>

## IMappedFileRegion::GetMappedPtr

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 53 · function

```
const uint8 * IMappedFileRegion::GetMappedPtr()
```

AST · строки 53–57

```
55 Вызывает CheckInvariants()
56 Возвращает MappedPtr
```

<a id="sym-1206805"></a>

## IMappedFileRegion::GetMappedSize

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 62 · function

```
int64 IMappedFileRegion::GetMappedSize()
```

AST · строки 62–66

```
64 Вызывает CheckInvariants()
65 Возвращает MappedSize
```

<a id="sym-1206806"></a>

## IMappedFileRegion::PreloadHint

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 75 · function

```
void IMappedFileRegion::PreloadHint(int64 PreloadOffset=0,int64 BytesToPreload=MAX_int64)
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1206807"></a>

## IMappedFileRegion::Flush

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 86 · function

```
void IMappedFileRegion::Flush(int64 FlushOffset=0,int64 BytesToFlush=MAX_int64)
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-1206808"></a>

## IMappedFileRegion::IMappedFileRegion

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 91 · prototype

```
IMappedFileRegion::IMappedFileRegion(const IMappedFileRegion &)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206809"></a>

## IMappedFileRegion::operator =

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 92 · prototype

```
IMappedFileRegion & IMappedFileRegion::operator =(const IMappedFileRegion &)
```

Явное объявление · строки 92–92

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206810"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 103 · prototype

```
ENUM_CLASS_FLAGS(EMappedFileFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1206811"></a>

## FFileMappingFlags::FFileMappingFlags

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 108 · function

```
FFileMappingFlags::FFileMappingFlags()
```

AST · строки 108–108

```
108 Инициализирует — : Flags(EMappedFileFlags::ENone)
108 Пустое тело функции.
```

<a id="sym-1206812"></a>

## FFileMappingFlags::FFileMappingFlags

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 109 · function

```
FFileMappingFlags::FFileMappingFlags(bool bPreloadHint)
```

AST · строки 109–109

```
109 Инициализирует — : Flags(bPreloadHint ? EMappedFileFlags::EPreloadHint : EMappedFileFlags::ENone)
109 Пустое тело функции.
```

<a id="sym-1206813"></a>

## FFileMappingFlags::FFileMappingFlags

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 110 · function

```
FFileMappingFlags::FFileMappingFlags(EMappedFileFlags InFlags)
```

AST · строки 110–110

```
110 Инициализирует — : Flags(InFlags)
110 Пустое тело функции.
```

<a id="sym-1206814"></a>

## IMappedFileHandle::IMappedFileHandle

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 119 · function

```
IMappedFileHandle::IMappedFileHandle(size_t InFileSize)
```

AST · строки 119–123

```
120 Инициализирует — : MappedFileSize(InFileSize)
122 Вызывает INC_DWORD_STAT(STAT_MappedFileHandles)
```

<a id="sym-1206815"></a>

## IMappedFileHandle::~IMappedFileHandle

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 125 · function

```
IMappedFileHandle::~IMappedFileHandle()
```

Передаёт управление DEC_DWORD_STAT с аргументами STAT_MappedFileHandles. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает DEC_DWORD_STAT(STAT_MappedFileHandles)
```

<a id="sym-1206816"></a>

## IMappedFileHandle::GetFileSize

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 133 · function

```
UE_FORCEINLINE_HINT int64 IMappedFileHandle::GetFileSize() const
```

AST · строки 133–136

```
135 Возвращает MappedFileSize
```

<a id="sym-1206817"></a>

## IMappedFileHandle::MapRegion

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 145 · prototype

```
IMappedFileRegion * IMappedFileHandle::MapRegion(int64 Offset=0,int64 BytesToMap=MAX_int64,FFileMappingFlags Flags=EMappedFileFlags::ENone)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1206818"></a>

## IMappedFileHandle::Flush

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 147 · function

```
void IMappedFileHandle::Flush(void)
```

AST · строки 147–149

```
148 Пустое тело функции.
```

<a id="sym-1206819"></a>

## IMappedFileHandle::IMappedFileHandle

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 152 · prototype

```
IMappedFileHandle::IMappedFileHandle(const IMappedFileHandle &)
```

Явное объявление · строки 152–152

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206820"></a>

## IMappedFileHandle::operator =

Source/Runtime/Core/Public/Async/MappedFileHandle.h, строка 153 · prototype

```
IMappedFileHandle & IMappedFileHandle::operator =(const IMappedFileHandle &)
```

Явное объявление · строки 153–153

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206821"></a>

## UE::FMutex::FMutex

Source/Runtime/Core/Public/Async/Mutex.h, строка 21 · prototype

```
UE::FMutex::FMutex()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206822"></a>

## UE::FMutex::FMutex

Source/Runtime/Core/Public/Async/Mutex.h, строка 24 · function

```
UE::FMutex::FMutex(FAcquireLock)
```

AST · строки 24–27

```
25 Инициализирует — : State(IsLockedFlag)
26 Пустое тело функции.
```

<a id="sym-1206823"></a>

## UE::FMutex::FMutex

Source/Runtime/Core/Public/Async/Mutex.h, строка 29 · prototype

```
UE::FMutex::FMutex(const FMutex &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206824"></a>

## UE::FMutex::operator =

Source/Runtime/Core/Public/Async/Mutex.h, строка 30 · prototype

```
FMutex & UE::FMutex::operator =(const FMutex &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206825"></a>

## UE::FMutex::IsLocked

Source/Runtime/Core/Public/Async/Mutex.h, строка 32 · function

```
bool UE::FMutex::IsLocked() const
```

AST · строки 32–36

```
34 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(Mutex)
35 Возвращает !!(State.load(std::memory_order_relaxed) & IsLockedFlag)
```

<a id="sym-1206826"></a>

## UE::FMutex::TryLock

Source/Runtime/Core/Public/Async/Mutex.h, строка 38 · function

```
bool UE::FMutex::TryLock()
```

AST · строки 38–44

```
40 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(Mutex)
41 Объявляет — uint8 Expected = State.load(std::memory_order_relaxed);
42 Возвращает !(Expected & IsLockedFlag) && State.compare_exchange_strong(Expected, Expected | IsLockedFlag, std::memory_order_acquire, std::memory_order_relaxed)
```

<a id="sym-1206827"></a>

## UE::FMutex::Lock

Source/Runtime/Core/Public/Async/Mutex.h, строка 46 · function

```
void UE::FMutex::Lock()
```

AST · строки 46–55

```
48 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(Mutex)
49 Объявляет — uint8 Expected = 0;
50 Если (LIKELY(State.compare_exchange_weak(Expected, IsLockedFlag, std::memory_order_acquire, std::memory_order_relaxed)))
52   Завершает вызов без значения
54 Вызывает LockSlow()
```

<a id="sym-1206828"></a>

## UE::FMutex::Unlock

Source/Runtime/Core/Public/Async/Mutex.h, строка 57 · function

```
void UE::FMutex::Unlock()
```

AST · строки 57–67

```
60 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(Mutex)
61 Объявляет — const uint8 LastState = State.fetch_sub(IsLockedFlag, std::memory_order_release);
62 Если (LIKELY(!(LastState & MayHaveWaitingLockFlag)))
64   Завершает вызов без значения
66 Вызывает WakeWaitingThread()
```

<a id="sym-1206829"></a>

## UE::FMutex::LockSlow

Source/Runtime/Core/Public/Async/Mutex.h, строка 70 · prototype

```
UE_API void UE::FMutex::LockSlow()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 54](symbols-1207.md#sym-1206827)

<a id="sym-1206830"></a>

## UE::FMutex::WakeWaitingThread

Source/Runtime/Core/Public/Async/Mutex.h, строка 71 · prototype

```
UE_API void UE::FMutex::WakeWaitingThread()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 66](symbols-1207.md#sym-1206828)

<a id="sym-1206831"></a>

## ParallelForImpl::CallBody

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 72 · function

```
void ParallelForImpl::CallBody(const FunctionType & Body,const TArrayView<ContextType> & Contexts,int32 TaskIndex,int32 Index)
```

Передаёт управление Body с аргументами Contexts[TaskIndex], Index. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Body(Contexts[TaskIndex], Index)
```

<a id="sym-1206832"></a>

## ParallelForImpl::CallBody

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 79 · function

```
void ParallelForImpl::CallBody(const FunctionType & Body,const TArrayView<TYPE_OF_NULLPTR> &,int32,int32 Index)
```

Передаёт управление Body с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает Body(Index)
```

<a id="sym-1206833"></a>

## ParallelForImpl::GetNumberOfThreadTasks

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 84 · function

```
int32 ParallelForImpl::GetNumberOfThreadTasks(int32 Num,int32 MinBatchSize,EParallelForFlags Flags)
```

AST · строки 84–102

```
86 Объявляет — int32 NumThreadTasks = 0;
87 Объявляет — const bool bIsMultithread = FApp::ShouldUseThreadingForPerformance() || FForkProcessHelper::IsForkedMultithreadInstance();
88 Если (Num > 1 && (Flags & EParallelForFlags::ForceSingleThread) == EParallelForFlags::None && bIsMultithread)
90   Записывает в NumThreadTasks значение FMath::Min(int32(LowLevelTasks::FScheduler::Get().GetNumWorkers()), (Num + (MinBatchSize/2))/MinBatchSize)
93 Если (!LowLevelTasks::FScheduler::Get().IsWorkerThread())
95   Операция — NumThreadTasks++
99 Записывает в NumThreadTasks значение FMath::Min(NumThreadTasks, FPlatformMisc::NumberOfCoresIncludingHyperthreads())
101 Возвращает FMath::Max(NumThreadTasks, 1)
```

<a id="sym-1206834"></a>

## ParallelForImpl::ParallelForInternal

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 116 · function

```
void ParallelForImpl::ParallelForInternal(const TCHAR * DebugName,int32 Num,int32 MinBatchSize,BodyType Body,PreWorkType CurrentThreadWorkToDoBeforeHelping,EParallelForFlags Flags,const TArrayView<ContextType> & Contexts)
```

AST с фрагментами · строки 116–471

```
118 Если (Num == 0)
122   Вызывает CurrentThreadWorkToDoBeforeHelping()
123   Завершает вызов без значения
126 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParallelFor)
127 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ParallelFor)
128 Вызывает check(Num >= 0)
131 Если (AutoRTFM::IsClosed())
133   Записывает в Flags значение EParallelForFlags::ForceSingleThread
136 Объявляет — int32 NumWorkers = GetNumberOfThreadTasks(Num, MinBatchSize, Flags);
138 Если (!Contexts.IsEmpty())
141   Записывает в NumWorkers значение FMath::Min(NumWorkers, Contexts.Num())
145 Если (NumWorkers <= 1)
148   Вызывает CurrentThreadWorkToDoBeforeHelping()
150   Цикл — for(int32 Index = 0; Index < Num; Index++)
152     Вызывает CallBody(Body, Contexts, 0, Index)
154   Завершает вызов без значения
158 Объявляет — int32 BatchSize = 1;
159 Объявляет — int32 NumBatches = Num;
160 Объявляет — bool bIsUnbalanced = (Flags & EParallelForFlags::Unbalanced) == EParallelForFlags::Unbalanced;
161 Если (!bIsUnbalanced)
163   Цикл — for (int32 Div = 6; Div; Div--)
165     Если (Num >= (NumWorkers * Div))
167       Записывает в BatchSize значение FMath::DivideAndRoundUp<int32>(Num, (NumWorkers * Div))
168       Записывает в NumBatches значение FMath::DivideAndRoundUp<int32>(Num, BatchSize)
170       Если (NumBatches >= NumWorkers)
172         Выходит из ближайшего цикла или switch — break;
177 Операция — NumWorkers--
178 Вызывает checkSlow(BatchSize * NumBatches >= Num)
182 Объявляет — const ETaskTag LatencySensitiveTasks = ETaskTag::EStaticInit | ETaskTag::EGameThread | ETaskTag::ESlateThread | ETaskTag::ERenderingThread | ETaskTag::ERhiThread;
189 Объявляет — const bool bBackgroundPriority = (Flags & EParallelForFlags::BackgroundPriority) != EParallelForFlags::None;
190 Объявляет — const bool bIsLatencySensitive = (FTaskTagScope::GetCurrentTag() & LatencySensitiveTasks) != ETaskTag::ENone;
192 Объявляет — LowLevelTasks::ETaskPriority Priority = LowLevelTasks::ETaskPriority::Inherit;
193 Если (bIsLatencySensitive && !bBackgroundPriority)
195   Записывает в Priority значение LowLevelTasks::ETaskPriority::High
197 Иначе
197   Если (bBackgroundPriority)
199     Записывает в Priority значение LowLevelTasks::ETaskPriority::BackgroundNormal
202 Операция — struct FTracedTask { LowLevelTasks::FTask Task; std::atomic<TaskTrace::FId> TraceId = TaskTrace::InvalidId; }
209 Операция — struct alignas(PLATFORM_CACHE_LINE_SIZE) FParallelForData : public TConcurrentLinearObject<FParallelForData, FTaskGraphBlockAllocationTag> , public FRefCountedObject , private UE::FInheritedContextBase { using UE::FInheritedContextBase::RestoreInheritedContext; FParallelForData(const TCHAR* InDebugName, int32 InNum, int32 InBatchSize, int32 InNumBatches, int32 InNumWorkers, const TArrayView<ContextType>& InContexts, const BodyType& InBody, FEventRef& InFinishedSignal, LowLevelTasks::ETaskPriority InPriority) : DebugName(InDebugName) , Num(InNum) , BatchSize(InBatchSize) , NumBatches(InNumBatches) , Contexts(InContexts) , Body(InBody) , FinishedSignal(InFinishedSignal) , Priority(InPriority) { IncompleteBatches.store(NumBatches, std::memory_order_relaxed); Tasks.AddDefaulted(InNumWorkers); CaptureInheritedContext(); } ~FParallelForData() { for (FTracedTask& Task : Tasks) { if (Task.TraceId != TaskTrace::InvalidId) { TaskTrace::Destroyed(Task.TraceId); } } } int32 GetNextWorkerIndexToLaunch() { const int32 WorkerIndex = LaunchedWorkers.fetch_add(1, std::memory_order_relaxed); return WorkerIndex >= Tasks.Num() ? -1 : WorkerIndex; } const TCHAR* DebugName; std::atomic_int BatchItem { 0 }; std::atomic_int IncompleteBatches { 0 }; std::atomic_int LaunchedWorkers { 0 }; int32 Num; int32 BatchSize; int32 NumBatches; const TArrayView<ContextType>& Contexts; const BodyType& Body; FEventRef& FinishedSignal; LowLevelTasks::ETaskPriority Priority; TArray<FTracedTask, TConcurrentLinearArrayAllocator<FTaskGraphBlockAllocationTag>> Tasks; }
263 Операция — using FDataHandle = TRefCountPtr<FParallelForData>;
266 Операция — class FParallelExecutor { mutable FDataHandle Data; int32 WorkerIndex; mutable bool bReschedule = false; public: inline FParallelExecutor(FDataHandle&& InData, int32 InWorkerIndex) : Data(MoveTemp(InData)) , WorkerIndex(InWorkerIndex) { } FParallelExecutor(const FParallelExecutor&) = delete; FParallelExecutor(FParallelExecutor&& Other) = default; ~FParallelExecutor() { if (Data.IsValid() && bReschedule) { FParallelExecutor::LaunchTask(MoveTemp(Data), WorkerIndex); } } inline const FDataHandle& GetData() const { return Data; } inline bool operator()(const bool bIsMaster = false) const noexcept { UE::FInheritedContextScope InheritedContextScope = Data->RestoreInheritedContext(); FMemMark Mark(FMemStack::Get()); TaskTrace::FId TraceId = TaskTrace::InvalidId; if (!bIsMaster) { TraceId = Data->Tasks[WorkerIndex].TraceId; TaskTrace::Started(TraceId); } ON_SCOPE_EXIT { if (!bIsMaster) { TaskTrace::Completed(TraceId); } }; const int32 NumBatches = Data->NumBatches; // We're going to consume one ourself, so we need at least 2 left to consider launching a new worker
				// We also do not launch a worker from the master as we already launched one before doing prework.
				if (bIsMaster == false && Data->BatchItem.load(std::memory_order_relaxed) + 2 <= NumBatches)
				{
					LaunchAnotherWorkerIfNeeded(Data);
				}

				TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(Data->DebugName);

				auto Now = [] { return FTimespan::FromSeconds(FPlatformTime::Seconds()); };
				FTimespan Start = FTimespan::MinValue();
				FTimespan YieldingThreshold;
				const bool bIsBackgroundPriority = !bIsMaster && (Data->Priority >= LowLevelTasks::ETaskPriority::BackgroundNormal);

				if (bIsBackgroundPriority)
				{
					Start = Now();
					YieldingThreshold = FTimespan::FromMilliseconds(FMath::Max(0, GParallelForBackgroundYieldingTimeoutMs));
				}

				const int32 Num = Data->Num;
				const int32 BatchSize = Data->BatchSize;
				const TArrayView<ContextType>& Contexts = Data->Contexts;
				const BodyType& Body = Data->Body;

				const bool bSaveLastBlockForMaster = (Num > NumBatches);
				for(;;)
				{
					int32 BatchIndex = Data->BatchItem.fetch_add(1, std::memory_order_relaxed);
					
					// Save the last block for the master to avoid an event
					if (bSaveLastBlockForMaster && BatchIndex >= NumBatches - 1)
					{
						if (!bIsMaster)
						{
							return false;
						}
						BatchIndex = (NumBatches - 1);
					}

					int32 StartIndex = BatchIndex * BatchSize;
					int32 EndIndex = FMath::Min<int32>(StartIndex + BatchSize, Num);
					for (int32 Index = StartIndex; Index < EndIndex; Index++)
					{
						CallBody(Body, Contexts, WorkerIndex, Index);
					}

					// We need to decrement IncompleteBatches when processing a Batch because we need to know if we are the last one
					// so that if the main thread is the last one we can avoid an FEvent call.

					// Memory ordering is also very important here as it is what's making sure memory manipulated // by the parallelfor is properly published before exiting so that it's safe to be read // without other synchronization mechanism. if (StartIndex < Num && Data->IncompleteBatches.fetch_sub(1, std::memory_order_acq_rel) == 1) { if (!bIsMaster) { Data->FinishedSignal->Trigger(); } return true; } else if (EndIndex >= Num) { return false; } else if (!bIsBackgroundPriority) { continue; } auto PassedTime = [Start, &Now]() { return Now() - Start; }; if (PassedTime() > YieldingThreshold) { // Abort and reschedule to give higher priority tasks a chance to run bReschedule = true; return false; } } } static void LaunchTask(FDataHandle&& InData, int32 InWorkerIndex, bool bWakeUpWorker = true) { FTracedTask& TracedTask = InData->Tasks[InWorkerIndex]; if (TracedTask.TraceId != TaskTrace::InvalidId) // reused task { TaskTrace::Destroyed(TracedTask.TraceId); } const TCHAR* DebugName = InData->DebugName; LowLevelTasks::ETaskPriority Priority = InData->Priority; TracedTask.TraceId = TaskTrace::GenerateTaskId(); TaskTrace::Launched(TracedTask.TraceId, DebugName, false, ENamedThreads::AnyThread, 0); TracedTask.Task.Init(DebugName, Priority, FParallelExecutor(MoveTemp(InData), InWorkerIndex)); verify(LowLevelTasks::TryLaunch(TracedTask.Task, LowLevelTasks::EQueuePreference::GlobalQueuePreference, bWakeUpWorker)); } static void LaunchAnotherWorkerIfNeeded(FDataHandle& InData) { const int32 WorkerIndex = InData->GetNextWorkerIndexToLaunch(); if (WorkerIndex != -1) { LaunchTask(FDataHandle(InData), WorkerIndex); } } }
427 Объявляет — FEventRef FinishedSignal { EEventMode::ManualReset };
428 Объявляет — FDataHandle Data = new FParallelForData(DebugName, Num, BatchSize, NumBatches, NumWorkers, Contexts, Body, FinishedSignal, Priority);
431 Вызывает FParallelExecutor::LaunchAnotherWorkerIfNeeded(Data)
434 Вызывает CurrentThreadWorkToDoBeforeHelping()
437 Объявляет — FParallelExecutor LocalExecutor(MoveTemp(Data), NumWorkers);
438 Объявляет — const bool bFinishedLast = LocalExecutor(true);
440 Если (!bFinishedLast)
442   Объявляет — const bool bPumpRenderingThread = (Flags & EParallelForFlags::PumpRenderingThread) != EParallelForFlags::None;
443   Если (bPumpRenderingThread && IsInActualRenderingThread())
447     Цикл с условием — while (!FinishedSignal->Wait(1))
449       Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GetRenderThread_Local())
452   Иначе
456     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ParallelFor.Wait)
458     Если (GParallelForDisableOversubscription)
460       Объявляет — LowLevelTasks::Private::FOversubscriptionAllowedScope Scope(false);
461       Вызывает FinishedSignal->Wait()
463     Иначе
466       Вызывает FinishedSignal->Wait()
470 Вызывает checkSlow(LocalExecutor.GetData()->BatchItem.load(std::memory_order_relaxed) * LocalExecutor.GetData()->BatchSize >= LocalExecutor.GetData()->Num)
```

<a id="sym-1206835"></a>

## ParallelForImpl::ParallelForInternal::FParallelForData::FParallelForData

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 216 · function

```
ParallelForImpl::ParallelForInternal::FParallelForData::FParallelForData(const TCHAR * InDebugName,int32 InNum,int32 InBatchSize,int32 InNumBatches,int32 InNumWorkers,const TArrayView<ContextType> & InContexts,const BodyType & InBody,FEventRef & InFinishedSignal,LowLevelTasks::ETaskPriority InPriority)
```

AST · строки 216–230

```
217 Инициализирует — : DebugName(InDebugName) , Num(InNum) , BatchSize(InBatchSize) , NumBatches(InNumBatches) , Contexts(InContexts) , Body(InBody) , FinishedSignal(InFinishedSignal) , Priority(InPriority)
226 Вызывает IncompleteBatches.store(NumBatches, std::memory_order_relaxed)
227 Вызывает Tasks.AddDefaulted(InNumWorkers)
229 Вызывает CaptureInheritedContext()
```

<a id="sym-1206836"></a>

## ParallelForImpl::ParallelForInternal::FParallelForData::~FParallelForData

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 232 · function

```
ParallelForImpl::ParallelForInternal::FParallelForData::~FParallelForData()
```

AST · строки 232–241

```
234 Перебор — for (FTracedTask& Task : Tasks)
236   Если (Task.TraceId != TaskTrace::InvalidId)
238     Вызывает TaskTrace::Destroyed(Task.TraceId)
```

<a id="sym-1206837"></a>

## ParallelForImpl::ParallelForInternal::FParallelForData::GetNextWorkerIndexToLaunch

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 243 · function

```
int32 ParallelForImpl::ParallelForInternal::FParallelForData::GetNextWorkerIndexToLaunch()
```

AST · строки 243–247

```
245 Объявляет — const int32 WorkerIndex = LaunchedWorkers.fetch_add(1, std::memory_order_relaxed);
246 Возвращает WorkerIndex >= Tasks.Num() ? -1 : WorkerIndex
```

<a id="sym-1206838"></a>

## ParallelForImpl::ParallelForInternal::FParallelExecutor::FParallelExecutor

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 273 · function

```
ParallelForImpl::ParallelForInternal::FParallelExecutor::FParallelExecutor(FDataHandle && InData,int32 InWorkerIndex)
```

AST · строки 273–277

```
274 Инициализирует — : Data(MoveTemp(InData)) , WorkerIndex(InWorkerIndex)
276 Пустое тело функции.
```

<a id="sym-1206839"></a>

## ParallelForImpl::ParallelForInternal::FParallelExecutor::FParallelExecutor

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 279 · prototype

```
ParallelForImpl::ParallelForInternal::FParallelExecutor::FParallelExecutor(const FParallelExecutor &)
```

Явное объявление · строки 279–279

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206840"></a>

## ParallelForImpl::ParallelForInternal::FParallelExecutor::FParallelExecutor

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 280 · prototype

```
ParallelForImpl::ParallelForInternal::FParallelExecutor::FParallelExecutor(FParallelExecutor && Other)
```

Явное объявление · строки 280–280

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206841"></a>

## ParallelForImpl::ParallelForInternal::FParallelExecutor::~FParallelExecutor

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 282 · function

```
ParallelForImpl::ParallelForInternal::FParallelExecutor::~FParallelExecutor()
```

AST · строки 282–288

```
284 Если (Data.IsValid() && bReschedule)
286   Вызывает FParallelExecutor::LaunchTask(MoveTemp(Data), WorkerIndex)
```

<a id="sym-1206842"></a>

## ParallelForImpl::ParallelForInternal::FParallelExecutor::GetData

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 290 · function

```
const FDataHandle & ParallelForImpl::ParallelForInternal::FParallelExecutor::GetData() const
```

Границы Ctags · строки 290–293

```
292 Возвращает Data
```

<a id="sym-1206843"></a>

## ParallelForImpl::ParallelForInternal::FParallelExecutor::operator ()

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 295 · function

```
bool ParallelForImpl::ParallelForInternal::FParallelExecutor::operator ()(const bool bIsMaster=false) const
```

AST с фрагментами · строки 295–395

```
297 Объявляет — UE::FInheritedContextScope InheritedContextScope = Data->RestoreInheritedContext();
298 Объявляет — FMemMark Mark(FMemStack::Get());
300 Объявляет — TaskTrace::FId TraceId = TaskTrace::InvalidId;
301 Если (!bIsMaster)
303   Записывает в TraceId значение Data->Tasks[WorkerIndex].TraceId
304   Вызывает TaskTrace::Started(TraceId)
306 Операция — ON_SCOPE_EXIT { if (!bIsMaster) { TaskTrace::Completed(TraceId); } }
314 Объявляет — const int32 NumBatches = Data->NumBatches;
318 Если (bIsMaster == false && Data->BatchItem.load(std::memory_order_relaxed) + 2 <= NumBatches)
320   Вызывает LaunchAnotherWorkerIfNeeded(Data)
323 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(Data->DebugName)
325 Объявляет — auto Now = [] { return FTimespan::FromSeconds(FPlatformTime::Seconds()); };
326 Объявляет — FTimespan Start = FTimespan::MinValue();
327 Объявляет — FTimespan YieldingThreshold;
328 Объявляет — const bool bIsBackgroundPriority = !bIsMaster && (Data->Priority >= LowLevelTasks::ETaskPriority::BackgroundNormal);
330 Если (bIsBackgroundPriority)
332   Записывает в Start значение Now()
333   Записывает в YieldingThreshold значение FTimespan::FromMilliseconds(FMath::Max(0, GParallelForBackgroundYieldingTimeoutMs))
336 Объявляет — const int32 Num = Data->Num;
337 Объявляет — const int32 BatchSize = Data->BatchSize;
338 Объявляет — const TArrayView<ContextType>& Contexts = Data->Contexts;
339 Объявляет — const BodyType& Body = Data->Body;
341 Объявляет — const bool bSaveLastBlockForMaster = (Num > NumBatches);
342 Цикл — for(;;)
344   Объявляет — int32 BatchIndex = Data->BatchItem.fetch_add(1, std::memory_order_relaxed);
347   Если (bSaveLastBlockForMaster && BatchIndex >= NumBatches - 1)
349     Если (!bIsMaster)
351       Возвращает false
353     Записывает в BatchIndex значение (NumBatches - 1)
356   Объявляет — int32 StartIndex = BatchIndex * BatchSize;
357   Объявляет — int32 EndIndex = FMath::Min<int32>(StartIndex + BatchSize, Num);
358   Цикл — for (int32 Index = StartIndex; Index < EndIndex; Index++)
360     Вызывает CallBody(Body, Contexts, WorkerIndex, Index)
369   Если (StartIndex < Num && Data->IncompleteBatches.fetch_sub(1, std::memory_order_acq_rel) == 1)
371     Если (!bIsMaster)
373       Вызывает Data->FinishedSignal->Trigger()
376     Возвращает true
378   Иначе
378     Если (EndIndex >= Num)
380       Возвращает false
382     Иначе
382       Если (!bIsBackgroundPriority)
384         Переходит к следующей итерации — continue;
387   Объявляет — auto PassedTime = [Start, &Now]() { return Now() - Start; };
388   Если (PassedTime() > YieldingThreshold)
391     Записывает в bReschedule значение true
392     Возвращает false
```

<a id="sym-1206844"></a>

## ParallelForImpl::ParallelForInternal::FParallelExecutor::operator ()::__anonc8c577150102

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 325 · function

```
ParallelForImpl::ParallelForInternal::FParallelExecutor::operator ()::__anonc8c577150102
```

Лямбда AST · строки 325–325

```
325 Захват лямбды — []
325 Возвращает FTimespan::FromSeconds(FPlatformTime::Seconds())
```

<a id="sym-1206845"></a>

## ParallelForImpl::ParallelForInternal::FParallelExecutor::operator ()::__anonc8c577150202

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 387 · function

```
ParallelForImpl::ParallelForInternal::FParallelExecutor::operator ()::__anonc8c577150202()
```

Лямбда AST · строки 387–387

```
387 Захват лямбды — [Start, &Now]
387 Возвращает Now() - Start
```

<a id="sym-1206846"></a>

## ParallelForImpl::ParallelForInternal::FParallelExecutor::LaunchTask

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 397 · function

```
void ParallelForImpl::ParallelForInternal::FParallelExecutor::LaunchTask(FDataHandle && InData,int32 InWorkerIndex,bool bWakeUpWorker=true)
```

AST · строки 397–414

```
399 Объявляет — FTracedTask& TracedTask = InData->Tasks[InWorkerIndex];
401 Если (TracedTask.TraceId != TaskTrace::InvalidId)
403   Вызывает TaskTrace::Destroyed(TracedTask.TraceId)
406 Объявляет — const TCHAR* DebugName = InData->DebugName;
407 Объявляет — LowLevelTasks::ETaskPriority Priority = InData->Priority;
409 Записывает в TracedTask.TraceId значение TaskTrace::GenerateTaskId()
410 Вызывает TaskTrace::Launched(TracedTask.TraceId, DebugName, false, ENamedThreads::AnyThread, 0)
412 Вызывает TracedTask.Task.Init(DebugName, Priority, FParallelExecutor(MoveTemp(InData), InWorkerIndex))
413 Вызывает verify(LowLevelTasks::TryLaunch(TracedTask.Task, LowLevelTasks::EQueuePreference::GlobalQueuePreference, bWakeUpWorker))
```

<a id="sym-1206847"></a>

## ParallelForImpl::ParallelForInternal::FParallelExecutor::LaunchAnotherWorkerIfNeeded

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 416 · function

```
void ParallelForImpl::ParallelForInternal::FParallelExecutor::LaunchAnotherWorkerIfNeeded(FDataHandle & InData)
```

AST · строки 416–423

```
418 Объявляет — const int32 WorkerIndex = InData->GetNextWorkerIndexToLaunch();
419 Если (WorkerIndex != -1)
421   Вызывает LaunchTask(FDataHandle(InData), WorkerIndex)
```

<a id="sym-1206848"></a>

## ParallelFor

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 481 · function

```
void ParallelFor(int32 Num,TFunctionRef<void (int32)> Body,bool bForceSingleThread,bool bPumpRenderingThread=false)
```

AST · строки 481–486

```
483 Вызывает ParallelForImpl::ParallelForInternal(TEXT("ParallelFor Task"), Num, 1, Body, [](){}, (bForceSingleThread ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None) | (bPumpRenderingThread ? EParallelForFlags::PumpRenderingThread : EParallelForFlags::None), TArrayView<TYPE_OF_NULLPTR>())
```

<a id="sym-1206849"></a>

## ParallelFor::__anonc8c577150302

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 483 · function

```
ParallelFor::__anonc8c577150302()
```

Лямбда AST · строки 483–483

```
483 Захват лямбды — []
483 Пустое тело функции.
```

<a id="sym-1206850"></a>

## ParallelForTemplate

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 496 · function

```
void ParallelForTemplate(int32 Num,const FunctionType & Body,EParallelForFlags Flags=EParallelForFlags::None)
```

AST · строки 496–499

```
498 Вызывает ParallelForImpl::ParallelForInternal(TEXT("ParallelFor Task"), Num, 1, Body, [](){}, Flags, TArrayView<TYPE_OF_NULLPTR>())
```

<a id="sym-1206851"></a>

## ParallelForTemplate::__anonc8c577150402

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 498 · function

```
ParallelForTemplate::__anonc8c577150402()
```

Лямбда AST · строки 498–498

```
498 Захват лямбды — []
498 Пустое тело функции.
```

<a id="sym-1206852"></a>

## ParallelForTemplate

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 511 · function

```
void ParallelForTemplate(const TCHAR * DebugName,int32 Num,int32 MinBatchSize,const FunctionType & Body,EParallelForFlags Flags=EParallelForFlags::None)
```

AST · строки 511–514

```
513 Вызывает ParallelForImpl::ParallelForInternal(DebugName, Num, MinBatchSize, Body, [](){}, Flags, TArrayView<TYPE_OF_NULLPTR>())
```

<a id="sym-1206853"></a>

## ParallelForTemplate::__anonc8c577150502

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 513 · function

```
ParallelForTemplate::__anonc8c577150502()
```

Лямбда AST · строки 513–513

```
513 Захват лямбды — []
513 Пустое тело функции.
```

<a id="sym-1206854"></a>

## ParallelFor

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 526 · function

```
void ParallelFor(int32 Num,TFunctionRef<void (int32)> Body,EParallelForFlags Flags=EParallelForFlags::None)
```

AST · строки 526–529

```
528 Вызывает ParallelForImpl::ParallelForInternal(TEXT("ParallelFor Task"), Num, 1, Body, [](){}, Flags, TArrayView<TYPE_OF_NULLPTR>())
```

<a id="sym-1206855"></a>

## ParallelFor::__anonc8c577150602

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 528 · function

```
ParallelFor::__anonc8c577150602()
```

Лямбда AST · строки 528–528

```
528 Захват лямбды — []
528 Пустое тело функции.
```

<a id="sym-1206856"></a>

## ParallelFor

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 543 · function

```
void ParallelFor(const TCHAR * DebugName,int32 Num,int32 MinBatchSize,TFunctionRef<void (int32)> Body,EParallelForFlags Flags=EParallelForFlags::None)
```

AST · строки 543–546

```
545 Вызывает ParallelForImpl::ParallelForInternal(DebugName, Num, MinBatchSize, Body, [](){}, Flags, TArrayView<TYPE_OF_NULLPTR>())
```

<a id="sym-1206857"></a>

## ParallelFor::__anonc8c577150702

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 545 · function

```
ParallelFor::__anonc8c577150702()
```

Лямбда AST · строки 545–545

```
545 Захват лямбды — []
545 Пустое тело функции.
```

<a id="sym-1206858"></a>

## ParallelForWithPreWork

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 556 · function

```
void ParallelForWithPreWork(int32 Num,TFunctionRef<void (int32)> Body,TFunctionRef<void ()> CurrentThreadWorkToDoBeforeHelping,bool bForceSingleThread,bool bPumpRenderingThread=false)
```

AST · строки 556–561

```
558 Вызывает ParallelForImpl::ParallelForInternal(TEXT("ParallelFor Task"), Num, 1, Body, CurrentThreadWorkToDoBeforeHelping, (bForceSingleThread ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None) | (bPumpRenderingThread ? EParallelForFlags::PumpRenderingThread : EParallelForFlags::None), TArrayView<TYPE_OF_NULLPTR>())
```

<a id="sym-1206859"></a>

## ParallelForWithPreWork

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 571 · function

```
void ParallelForWithPreWork(int32 Num,TFunctionRef<void (int32)> Body,TFunctionRef<void ()> CurrentThreadWorkToDoBeforeHelping,EParallelForFlags Flags=EParallelForFlags::None)
```

AST · строки 571–574

```
573 Вызывает ParallelForImpl::ParallelForInternal(TEXT("ParallelFor Task"), Num, 1, Body, CurrentThreadWorkToDoBeforeHelping, Flags, TArrayView<TYPE_OF_NULLPTR>())
```

<a id="sym-1206860"></a>

## ParallelForWithPreWork

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 586 · function

```
void ParallelForWithPreWork(const TCHAR * DebugName,int32 Num,int32 MinBatchSize,TFunctionRef<void (int32)> Body,TFunctionRef<void ()> CurrentThreadWorkToDoBeforeHelping,EParallelForFlags Flags=EParallelForFlags::None)
```

AST · строки 586–589

```
588 Вызывает ParallelForImpl::ParallelForInternal(DebugName, Num, MinBatchSize, Body, CurrentThreadWorkToDoBeforeHelping, Flags, TArrayView<TYPE_OF_NULLPTR>())
```

<a id="sym-1206861"></a>

## ParallelForWithPreWorkWithTaskContext

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 604 · function

```
void ParallelForWithPreWorkWithTaskContext(const TCHAR * DebugName,TArray<ContextType,ContextAllocatorType> & OutContexts,int32 Num,int32 MinBatchSize,ContextConstructorType && ContextConstructor,BodyType && Body,PreWorkType && CurrentThreadWorkToDoBeforeHelping,EParallelForFlags Flags=EParallelForFlags::None)
```

AST · строки 604–624

```
614 Если (Num > 0)
616   Объявляет — const int32 NumContexts = ParallelForImpl::GetNumberOfThreadTasks(Num, MinBatchSize, Flags);
617   Вызывает OutContexts.Reset(NumContexts)
618   Цикл — for (int32 ContextIndex = 0; ContextIndex < NumContexts; ++ContextIndex)
620     Вызывает OutContexts.Emplace(ContextConstructor(ContextIndex, NumContexts))
622   Вызывает ParallelForImpl::ParallelForInternal(DebugName, Num, MinBatchSize, Forward<BodyType>(Body), Forward<PreWorkType>(CurrentThreadWorkToDoBeforeHelping), Flags, TArrayView<ContextType>(OutContexts))
```

<a id="sym-1206862"></a>

## ParallelForWithPreWorkWithTaskContext

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 638 · function

```
void ParallelForWithPreWorkWithTaskContext(const TCHAR * DebugName,TArray<ContextType,ContextAllocatorType> & OutContexts,int32 Num,int32 MinBatchSize,BodyType && Body,PreWorkType && CurrentThreadWorkToDoBeforeHelping,EParallelForFlags Flags=EParallelForFlags::None)
```

AST · строки 638–654

```
647 Если (Num > 0)
649   Объявляет — const int32 NumContexts = ParallelForImpl::GetNumberOfThreadTasks(Num, MinBatchSize, Flags);
650   Вызывает OutContexts.Reset()
651   Вызывает OutContexts.AddDefaulted(NumContexts)
652   Вызывает ParallelForImpl::ParallelForInternal(DebugName, Num, MinBatchSize, Forward<BodyType>(Body), Forward<PreWorkType>(CurrentThreadWorkToDoBeforeHelping), Flags, TArrayView<ContextType>(OutContexts))
```

<a id="sym-1206863"></a>

## ParallelForWithPreWorkWithExistingTaskContext

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 668 · function

```
void ParallelForWithPreWorkWithExistingTaskContext(const TCHAR * DebugName,TArrayView<ContextType> Contexts,int32 Num,int32 MinBatchSize,BodyType && Body,PreWorkType && CurrentThreadWorkToDoBeforeHelping,EParallelForFlags Flags=EParallelForFlags::None)
```

AST · строки 668–678

```
677 Вызывает ParallelForImpl::ParallelForInternal(DebugName, Num, MinBatchSize, Forward<BodyType>(Body), Forward<PreWorkType>(CurrentThreadWorkToDoBeforeHelping), Flags, Contexts)
```

<a id="sym-1206864"></a>

## ParallelForWithTaskContext

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 694 · function

```
void ParallelForWithTaskContext(const TCHAR * DebugName,TArray<ContextType,ContextAllocatorType> & OutContexts,int32 Num,const ContextConstructorType & ContextConstructor,const FunctionType & Body,EParallelForFlags Flags=EParallelForFlags::None)
```

AST · строки 694–707

```
696 Если (Num > 0)
698   Объявляет — const int32 NumContexts = ParallelForImpl::GetNumberOfThreadTasks(Num, 1, Flags);
699   Вызывает OutContexts.Reset()
700   Вызывает OutContexts.AddUninitialized(NumContexts)
701   Цикл — for (int32 ContextIndex = 0; ContextIndex < NumContexts; ++ContextIndex)
703     Операция — new(&OutContexts[ContextIndex]) ContextType(ContextConstructor(ContextIndex, NumContexts))
705   Вызывает ParallelForImpl::ParallelForInternal(DebugName, Num, 1, Body, [](){}, Flags, TArrayView<ContextType>(OutContexts))
```

<a id="sym-1206865"></a>

## ParallelForWithTaskContext::__anonc8c577150802

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 705 · function

```
ParallelForWithTaskContext::__anonc8c577150802()
```

Лямбда AST · строки 705–705

```
705 Захват лямбды — []
705 Пустое тело функции.
```

<a id="sym-1206866"></a>

## ParallelForWithTaskContext

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 722 · function

```
void ParallelForWithTaskContext(TArray<ContextType,ContextAllocatorType> & OutContexts,int32 Num,const ContextConstructorType & ContextConstructor,const FunctionType & Body,EParallelForFlags Flags=EParallelForFlags::None)
```

AST · строки 722–725

```
724 Вызывает ParallelForWithTaskContext(TEXT("ParallelFor Task"), OutContexts, Num, ContextConstructor, Body, Flags)
```

<a id="sym-1206867"></a>

## ParallelForWithTaskContext

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 738 · function

```
void ParallelForWithTaskContext(TArray<ContextType,ContextAllocatorType> & OutContexts,int32 Num,const FunctionType & Body,EParallelForFlags Flags=EParallelForFlags::None)
```

AST · строки 738–747

```
740 Если (Num > 0)
742   Объявляет — const int32 NumContexts = ParallelForImpl::GetNumberOfThreadTasks(Num, 1, Flags);
743   Вызывает OutContexts.Reset()
744   Вызывает OutContexts.AddDefaulted(NumContexts)
745   Вызывает ParallelForImpl::ParallelForInternal(TEXT("ParallelFor Task"), Num, 1, Body, [](){}, Flags, TArrayView<ContextType>(OutContexts))
```

<a id="sym-1206868"></a>

## ParallelForWithTaskContext::__anonc8c577150902

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 745 · function

```
ParallelForWithTaskContext::__anonc8c577150902()
```

Лямбда AST · строки 745–745

```
745 Захват лямбды — []
745 Пустое тело функции.
```

<a id="sym-1206869"></a>

## ParallelForWithTaskContext

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 764 · function

```
void ParallelForWithTaskContext(const TCHAR * DebugName,TArray<ContextType,ContextAllocatorType> & OutContexts,int32 Num,int32 MinBatchSize,const ContextConstructorType & ContextConstructor,const FunctionType & Body,EParallelForFlags Flags=EParallelForFlags::None)
```

AST · строки 764–777

```
766 Если (Num > 0)
768   Объявляет — const int32 NumContexts = ParallelForImpl::GetNumberOfThreadTasks(Num, MinBatchSize, Flags);
769   Вызывает OutContexts.Reset()
770   Вызывает OutContexts.AddUninitialized(NumContexts)
771   Цикл — for (int32 ContextIndex = 0; ContextIndex < NumContexts; ++ContextIndex)
773     Операция — new(&OutContexts[ContextIndex]) ContextType(ContextConstructor(ContextIndex, NumContexts))
775   Вызывает ParallelForImpl::ParallelForInternal(DebugName, Num, MinBatchSize, Body, [](){}, Flags, TArrayView<ContextType>(OutContexts))
```

<a id="sym-1206870"></a>

## ParallelForWithTaskContext::__anonc8c577150a02

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 775 · function

```
ParallelForWithTaskContext::__anonc8c577150a02()
```

Лямбда AST · строки 775–775

```
775 Захват лямбды — []
775 Пустое тело функции.
```

<a id="sym-1206871"></a>

## ParallelForWithTaskContext

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 792 · function

```
void ParallelForWithTaskContext(const TCHAR * DebugName,TArray<ContextType,ContextAllocatorType> & OutContexts,int32 Num,int32 MinBatchSize,const FunctionType & Body,EParallelForFlags Flags=EParallelForFlags::None)
```

AST · строки 792–801

```
794 Если (Num > 0)
796   Объявляет — const int32 NumContexts = ParallelForImpl::GetNumberOfThreadTasks(Num, MinBatchSize, Flags);
797   Вызывает OutContexts.Reset()
798   Вызывает OutContexts.AddDefaulted(NumContexts)
799   Вызывает ParallelForImpl::ParallelForInternal(DebugName, Num, MinBatchSize, Body, [](){}, Flags, TArrayView<ContextType>(OutContexts))
```

<a id="sym-1206872"></a>

## ParallelForWithTaskContext::__anonc8c577150b02

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 799 · function

```
ParallelForWithTaskContext::__anonc8c577150b02()
```

Лямбда AST · строки 799–799

```
799 Захват лямбды — []
799 Пустое тело функции.
```

<a id="sym-1206873"></a>

## ParallelForWithExistingTaskContext

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 815 · function

```
void ParallelForWithExistingTaskContext(TArrayView<ContextType> Contexts,int32 Num,int32 MinBatchSize,const FunctionType & Body,EParallelForFlags Flags=EParallelForFlags::None)
```

AST · строки 815–818

```
817 Вызывает ParallelForImpl::ParallelForInternal(TEXT("ParallelFor Task"), Num, MinBatchSize, Body, [](){}, Flags, Contexts)
```

<a id="sym-1206874"></a>

## ParallelForWithExistingTaskContext::__anonc8c577150c02

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 817 · function

```
ParallelForWithExistingTaskContext::__anonc8c577150c02()
```

Лямбда AST · строки 817–817

```
817 Захват лямбды — []
817 Пустое тело функции.
```

<a id="sym-1206875"></a>

## ParallelForWithExistingTaskContext

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 833 · function

```
void ParallelForWithExistingTaskContext(const TCHAR * DebugName,TArrayView<ContextType> Contexts,int32 Num,int32 MinBatchSize,const FunctionType & Body,EParallelForFlags Flags=EParallelForFlags::None)
```

AST · строки 833–836

```
835 Вызывает ParallelForImpl::ParallelForInternal(DebugName, Num, MinBatchSize, Body, [](){}, Flags, Contexts)
```

<a id="sym-1206876"></a>

## ParallelForWithExistingTaskContext::__anonc8c577150d02

Source/Runtime/Core/Public/Async/ParallelFor.h, строка 835 · function

```
ParallelForWithExistingTaskContext::__anonc8c577150d02()
```

Лямбда AST · строки 835–835

```
835 Захват лямбды — []
835 Пустое тело функции.
```

<a id="sym-1206877"></a>

## UE::ParkingLot::Private::Wait

Source/Runtime/Core/Public/Async/ParkingLot.h, строка 39 · prototype

```
UE_API FWaitState UE::ParkingLot::Private::Wait(const void * Address,bool (* CanWait)(void *),void * CanWaitContext,void (* BeforeWait)(void *),void * BeforeWaitContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1206878"></a>

## UE::ParkingLot::Private::WaitFor

Source/Runtime/Core/Public/Async/ParkingLot.h, строка 40 · prototype

```
UE_API FWaitState UE::ParkingLot::Private::WaitFor(const void * Address,bool (* CanWait)(void *),void * CanWaitContext,void (* BeforeWait)(void *),void * BeforeWaitContext,FMonotonicTimeSpan WaitTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1206879"></a>

## UE::ParkingLot::Private::WaitUntil

Source/Runtime/Core/Public/Async/ParkingLot.h, строка 41 · prototype

```
UE_API FWaitState UE::ParkingLot::Private::WaitUntil(const void * Address,bool (* CanWait)(void *),void * CanWaitContext,void (* BeforeWait)(void *),void * BeforeWaitContext,FMonotonicTimePoint WaitTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1206880"></a>

## UE::ParkingLot::Private::WakeOne

Source/Runtime/Core/Public/Async/ParkingLot.h, строка 42 · prototype

```
UE_API void UE::ParkingLot::Private::WakeOne(const void * Address,uint64 (* OnWakeState)(void *,FWakeState),void * OnWakeStateContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1206881"></a>

## UE::ParkingLot::Wait

Source/Runtime/Core/Public/Async/ParkingLot.h, строка 60 · function

```
FWaitState UE::ParkingLot::Wait(const void * Address,TFunctionWithContext<bool ()> CanWait,TFunctionWithContext<void ()> BeforeWait)
```

AST · строки 60–63

```
62 Возвращает Private::Wait(Address, CanWait.GetFunction(), CanWait.GetContext(), BeforeWait.GetFunction(), BeforeWait.GetContext())
```

<a id="sym-1206882"></a>

## UE::ParkingLot::WaitFor

Source/Runtime/Core/Public/Async/ParkingLot.h, строка 73 · function

```
FWaitState UE::ParkingLot::WaitFor(const void * Address,TFunctionWithContext<bool ()> CanWait,TFunctionWithContext<void ()> BeforeWait,FMonotonicTimeSpan WaitTime)
```

AST · строки 73–76

```
75 Возвращает Private::WaitFor(Address, CanWait.GetFunction(), CanWait.GetContext(), BeforeWait.GetFunction(), BeforeWait.GetContext(), WaitTime)
```

<a id="sym-1206883"></a>

## UE::ParkingLot::WaitUntil

Source/Runtime/Core/Public/Async/ParkingLot.h, строка 86 · function

```
FWaitState UE::ParkingLot::WaitUntil(const void * Address,TFunctionWithContext<bool ()> CanWait,TFunctionWithContext<void ()> BeforeWait,FMonotonicTimePoint WaitTime)
```

AST · строки 86–89

```
88 Возвращает Private::WaitUntil(Address, CanWait.GetFunction(), CanWait.GetContext(), BeforeWait.GetFunction(), BeforeWait.GetContext(), WaitTime)
```

<a id="sym-1206884"></a>

## UE::ParkingLot::WakeOne

Source/Runtime/Core/Public/Async/ParkingLot.h, строка 97 · function

```
void UE::ParkingLot::WakeOne(const void * Address,TFunctionWithContext<uint64 (FWakeState)> OnWakeState)
```

AST · строки 97–100

```
99 Возвращает Private::WakeOne(Address, OnWakeState.GetFunction(), OnWakeState.GetContext())
```

<a id="sym-1206885"></a>

## UE::ParkingLot::WakeOne

Source/Runtime/Core/Public/Async/ParkingLot.h, строка 108 · prototype

```
UE_API FWakeState UE::ParkingLot::WakeOne(const void * Address)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188508)

Комментарий исходника

```
Wake one thread from the queue of threads waiting on the address.

@param Address   Address to use as the key for the queue. Must match the address used in Wait.
@return The wake state, which includes whether a thread woke up and whether there are more queued.
```

<a id="sym-1206886"></a>

## UE::ParkingLot::WakeMultiple

Source/Runtime/Core/Public/Async/ParkingLot.h, строка 117 · prototype

```
UE_API uint32 UE::ParkingLot::WakeMultiple(const void * Address,uint32 WakeCount)
```

Комментарий исходника

```
Wake up to WakeCount threads from the queue of threads waiting on the address.

@param Address     Address to use as the key for the queue. Must match the address used in Wait.
@param WakeCount   The maximum number of threads to wake.
@return The number of threads that this call woke up.
```

<a id="sym-1206887"></a>

## UE::ParkingLot::WakeAll

Source/Runtime/Core/Public/Async/ParkingLot.h, строка 125 · prototype

```
UE_API uint32 UE::ParkingLot::WakeAll(const void * Address)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188511)

Комментарий исходника

```
Wake all threads from the queue of threads waiting on the address.

@param Address   Address to use as the key for the queue. Must match the address used in Wait.
@return The number of threads that this call woke up.
```

<a id="sym-1206888"></a>

## UE::FRecursiveMutex::FRecursiveMutex

Source/Runtime/Core/Public/Async/RecursiveMutex.h, строка 22 · prototype

```
UE::FRecursiveMutex::FRecursiveMutex()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206889"></a>

## UE::FRecursiveMutex::FRecursiveMutex

Source/Runtime/Core/Public/Async/RecursiveMutex.h, строка 24 · prototype

```
UE::FRecursiveMutex::FRecursiveMutex(const FRecursiveMutex &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206890"></a>

## UE::FRecursiveMutex::operator =

Source/Runtime/Core/Public/Async/RecursiveMutex.h, строка 25 · prototype

```
FRecursiveMutex & UE::FRecursiveMutex::operator =(const FRecursiveMutex &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206891"></a>

## UE::FRecursiveMutex::IsLocked

Source/Runtime/Core/Public/Async/RecursiveMutex.h, строка 27 · function

```
bool UE::FRecursiveMutex::IsLocked() const
```

AST · строки 27–31

```
29 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(RecursiveMutex)
30 Возвращает !!(State.load(std::memory_order_relaxed) & LockCountMask)
```

<a id="sym-1206892"></a>

## UE::FRecursiveMutex::IsLockedByCurrentThread

Source/Runtime/Core/Public/Async/RecursiveMutex.h, строка 33 · prototype

```
UE_API bool UE::FRecursiveMutex::IsLockedByCurrentThread() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188512)

<a id="sym-1206893"></a>

## UE::FRecursiveMutex::TryLock

Source/Runtime/Core/Public/Async/RecursiveMutex.h, строка 34 · prototype

```
UE_API bool UE::FRecursiveMutex::TryLock()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188513)

<a id="sym-1206894"></a>

## UE::FRecursiveMutex::Lock

Source/Runtime/Core/Public/Async/RecursiveMutex.h, строка 35 · prototype

```
UE_API void UE::FRecursiveMutex::Lock()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188514)

<a id="sym-1206895"></a>

## UE::FRecursiveMutex::Unlock

Source/Runtime/Core/Public/Async/RecursiveMutex.h, строка 36 · prototype

```
UE_API void UE::FRecursiveMutex::Unlock()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188517)

<a id="sym-1206896"></a>

## UE::FRecursiveMutex::LockSlow

Source/Runtime/Core/Public/Async/RecursiveMutex.h, строка 39 · prototype

```
void UE::FRecursiveMutex::LockSlow(uint32 CurrentState,uint32 CurrentThreadId)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 76](symbols-1189.md#sym-1188514)

<a id="sym-1206897"></a>

## UE::FRecursiveMutex::WakeWaitingThread

Source/Runtime/Core/Public/Async/RecursiveMutex.h, строка 40 · prototype

```
void UE::FRecursiveMutex::WakeWaitingThread()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 146](symbols-1189.md#sym-1188517)

<a id="sym-1206898"></a>

## UE::FRecursiveWordMutex::IsLocked

Source/Runtime/Core/Public/Async/RecursiveWordMutex.h, строка 25 · function

```
bool UE::FRecursiveWordMutex::IsLocked() const
```

Возвращает результат Mutex.IsLocked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает Mutex.IsLocked()
```

<a id="sym-1206899"></a>

## UE::FRecursiveWordMutex::IsLockedByCurrentThread

Source/Runtime/Core/Public/Async/RecursiveWordMutex.h, строка 30 · prototype

```
UE_API bool UE::FRecursiveWordMutex::IsLockedByCurrentThread() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188520)

<a id="sym-1206900"></a>

## UE::FRecursiveWordMutex::TryLock

Source/Runtime/Core/Public/Async/RecursiveWordMutex.h, строка 31 · prototype

```
UE_API bool UE::FRecursiveWordMutex::TryLock()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188521)

<a id="sym-1206901"></a>

## UE::FRecursiveWordMutex::Lock

Source/Runtime/Core/Public/Async/RecursiveWordMutex.h, строка 32 · prototype

```
UE_API void UE::FRecursiveWordMutex::Lock()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188522)

<a id="sym-1206902"></a>

## UE::FRecursiveWordMutex::Unlock

Source/Runtime/Core/Public/Async/RecursiveWordMutex.h, строка 33 · prototype

```
UE_API void UE::FRecursiveWordMutex::Unlock()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188523)

<a id="sym-1206903"></a>

## UE::TSharedLock::TSharedLock

Source/Runtime/Core/Public/Async/SharedLock.h, строка 24 · prototype

```
UE::TSharedLock::TSharedLock(const TSharedLock &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206904"></a>

## UE::TSharedLock::operator =

Source/Runtime/Core/Public/Async/SharedLock.h, строка 25 · prototype

```
TSharedLock & UE::TSharedLock::operator =(const TSharedLock &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206905"></a>

## UE::TSharedLock::TSharedLock

Source/Runtime/Core/Public/Async/SharedLock.h, строка 27 · function

```
UE::TSharedLock::TSharedLock(LockType & Lock)
```

AST · строки 27–31

```
28 Инициализирует — : Mutex(Lock)
30 Вызывает Mutex.LockShared()
```

<a id="sym-1206906"></a>

## UE::TSharedLock::~TSharedLock

Source/Runtime/Core/Public/Async/SharedLock.h, строка 33 · function

```
UE::TSharedLock::~TSharedLock()
```

Передаёт управление Mutex.UnlockShared без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Mutex.UnlockShared()
```

<a id="sym-1206907"></a>

## UE::TDynamicSharedLock::TDynamicSharedLock

Source/Runtime/Core/Public/Async/SharedLock.h, строка 53 · prototype

```
UE::TDynamicSharedLock::TDynamicSharedLock()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206908"></a>

## UE::TDynamicSharedLock::TDynamicSharedLock

Source/Runtime/Core/Public/Async/SharedLock.h, строка 55 · prototype

```
UE::TDynamicSharedLock::TDynamicSharedLock(const TDynamicSharedLock &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206909"></a>

## UE::TDynamicSharedLock::operator =

Source/Runtime/Core/Public/Async/SharedLock.h, строка 56 · prototype

```
TDynamicSharedLock & UE::TDynamicSharedLock::operator =(const TDynamicSharedLock &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206910"></a>

## UE::TDynamicSharedLock::TDynamicSharedLock

Source/Runtime/Core/Public/Async/SharedLock.h, строка 59 · function

```
UE::TDynamicSharedLock::TDynamicSharedLock(LockType & Lock)
```

AST · строки 59–64

```
60 Инициализирует — : Mutex(&Lock)
62 Вызывает Mutex->LockShared()
63 Записывает в bLocked значение true
```

<a id="sym-1206911"></a>

## UE::TDynamicSharedLock::TDynamicSharedLock

Source/Runtime/Core/Public/Async/SharedLock.h, строка 67 · function

```
UE::TDynamicSharedLock::TDynamicSharedLock(LockType & Lock,FDeferLock)
```

AST · строки 67–70

```
68 Инициализирует — : Mutex(&Lock)
69 Пустое тело функции.
```

<a id="sym-1206912"></a>

## UE::TDynamicSharedLock::TDynamicSharedLock

Source/Runtime/Core/Public/Async/SharedLock.h, строка 73 · function

```
UE::TDynamicSharedLock::TDynamicSharedLock(TDynamicSharedLock && Other)
```

AST · строки 73–79

```
74 Инициализирует — : Mutex(Other.Mutex) , bLocked(Other.bLocked)
77 Записывает в Other.Mutex значение nullptr
78 Записывает в Other.bLocked значение false
```

<a id="sym-1206913"></a>

## UE::TDynamicSharedLock::operator =

Source/Runtime/Core/Public/Async/SharedLock.h, строка 82 · function

```
TDynamicSharedLock & UE::TDynamicSharedLock::operator =(TDynamicSharedLock && Other)
```

Границы Ctags · строки 82–93

```
84 Если (bLocked)
86   Вызывает Mutex->UnlockShared()
88 Записывает в Mutex значение Other.Mutex
89 Записывает в bLocked значение Other.bLocked
90 Записывает в Other.Mutex значение nullptr
91 Записывает в Other.bLocked значение false
92 Возвращает *this
```

<a id="sym-1206914"></a>

## UE::TDynamicSharedLock::~TDynamicSharedLock

Source/Runtime/Core/Public/Async/SharedLock.h, строка 96 · function

```
UE::TDynamicSharedLock::~TDynamicSharedLock()
```

AST · строки 96–102

```
98 Если (bLocked)
100   Вызывает Mutex->UnlockShared()
```

<a id="sym-1206915"></a>

## UE::TDynamicSharedLock::TryLock

Source/Runtime/Core/Public/Async/SharedLock.h, строка 105 · function

```
bool UE::TDynamicSharedLock::TryLock()
```

AST · строки 105–111

```
107 Вызывает check(!bLocked)
108 Вызывает check(Mutex)
109 Записывает в bLocked значение Mutex->TryLockShared()
110 Возвращает bLocked
```

<a id="sym-1206916"></a>

## UE::TDynamicSharedLock::Lock

Source/Runtime/Core/Public/Async/SharedLock.h, строка 114 · function

```
void UE::TDynamicSharedLock::Lock()
```

AST · строки 114–120

```
116 Вызывает check(!bLocked)
117 Вызывает check(Mutex)
118 Вызывает Mutex->LockShared()
119 Записывает в bLocked значение true
```

<a id="sym-1206917"></a>

## UE::TDynamicSharedLock::Unlock

Source/Runtime/Core/Public/Async/SharedLock.h, строка 123 · function

```
void UE::TDynamicSharedLock::Unlock()
```

AST · строки 123–128

```
125 Вызывает check(bLocked)
126 Записывает в bLocked значение false
127 Вызывает Mutex->UnlockShared()
```

<a id="sym-1206918"></a>

## UE::TDynamicSharedLock::OwnsLock

Source/Runtime/Core/Public/Async/SharedLock.h, строка 131 · function

```
bool UE::TDynamicSharedLock::OwnsLock() const
```

AST · строки 131–134

```
133 Возвращает bLocked
```

<a id="sym-1206919"></a>

## UE::TDynamicSharedLock::operator bool

Source/Runtime/Core/Public/Async/SharedLock.h, строка 137 · function

```
UE::TDynamicSharedLock::operator bool() const
```

Возвращает результат OwnsLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 137–140

```
139 Возвращает OwnsLock()
```

<a id="sym-1206920"></a>

## UE::FSharedMutex::FSharedMutex

Source/Runtime/Core/Public/Async/SharedMutex.h, строка 25 · prototype

```
UE::FSharedMutex::FSharedMutex()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206921"></a>

## UE::FSharedMutex::FSharedMutex

Source/Runtime/Core/Public/Async/SharedMutex.h, строка 27 · prototype

```
UE::FSharedMutex::FSharedMutex(const FSharedMutex &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206922"></a>

## UE::FSharedMutex::operator =

Source/Runtime/Core/Public/Async/SharedMutex.h, строка 28 · prototype

```
FSharedMutex & UE::FSharedMutex::operator =(const FSharedMutex &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206923"></a>

## UE::FSharedMutex::IsLocked

Source/Runtime/Core/Public/Async/SharedMutex.h, строка 30 · function

```
bool UE::FSharedMutex::IsLocked() const
```

AST · строки 30–34

```
32 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(SharedMutex)
33 Возвращает !!(State.load(std::memory_order_relaxed) & IsLockedFlag)
```

<a id="sym-1206924"></a>

## UE::FSharedMutex::TryLock

Source/Runtime/Core/Public/Async/SharedMutex.h, строка 36 · function

```
bool UE::FSharedMutex::TryLock()
```

AST · строки 36–43

```
38 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(SharedMutex)
39 Объявляет — uint32 Expected = State.load(std::memory_order_relaxed);
40 Возвращает !(Expected & (IsLockedFlag | SharedLockCountMask)) && State.compare_exchange_strong(Expected, Expected | IsLockedFlag, std::memory_order_acquire, std::memory_order_relaxed)
```

<a id="sym-1206925"></a>

## UE::FSharedMutex::Lock

Source/Runtime/Core/Public/Async/SharedMutex.h, строка 45 · function

```
void UE::FSharedMutex::Lock()
```

AST · строки 45–54

```
47 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(SharedMutex)
48 Объявляет — uint32 Expected = 0;
49 Если (LIKELY(State.compare_exchange_weak(Expected, IsLockedFlag, std::memory_order_acquire, std::memory_order_relaxed)))
51   Завершает вызов без значения
53 Вызывает LockSlow()
```

<a id="sym-1206926"></a>

## UE::FSharedMutex::Unlock

Source/Runtime/Core/Public/Async/SharedMutex.h, строка 56 · function

```
void UE::FSharedMutex::Unlock()
```

AST · строки 56–67

```
58 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(SharedMutex)
60 Объявляет — uint32 LastState = State.fetch_sub(IsLockedFlag, std::memory_order_release);
61 Вызывает checkSlow(LastState & IsLockedFlag)
62 Если (LIKELY(!(LastState & (MayHaveWaitingLockFlag | MayHaveWaitingSharedLockFlag))))
64   Завершает вызов без значения
66 Вызывает WakeWaitingThreads(LastState)
```

<a id="sym-1206927"></a>

## UE::FSharedMutex::IsLockShared

Source/Runtime/Core/Public/Async/SharedMutex.h, строка 69 · function

```
bool UE::FSharedMutex::IsLockShared() const
```

AST · строки 69–73

```
71 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(SharedMutex)
72 Возвращает !!(State.load(std::memory_order_relaxed) & SharedLockCountMask)
```

<a id="sym-1206928"></a>

## UE::FSharedMutex::TryLockShared

Source/Runtime/Core/Public/Async/SharedMutex.h, строка 75 · function

```
bool UE::FSharedMutex::TryLockShared()
```

AST · строки 75–88

```
77 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(SharedMutex)
78 Объявляет — uint32 Expected = State.load(std::memory_order_relaxed);
79 Цикл с условием — while (LIKELY(!(Expected & (IsLockedFlag | MayHaveWaitingLockFlag))))
81   Если (LIKELY(State.compare_exchange_weak(Expected, Expected + (1 << SharedLockCountShift), std::memory_order_acquire, std::memory_order_relaxed)))
84     Возвращает true
87 Возвращает false
```

<a id="sym-1206929"></a>

## UE::FSharedMutex::LockShared

Source/Runtime/Core/Public/Async/SharedMutex.h, строка 90 · function

```
void UE::FSharedMutex::LockShared()
```

AST · строки 90–101

```
92 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(SharedMutex)
93 Объявляет — uint32 Expected = State.load(std::memory_order_relaxed);
94 Если (LIKELY(!(Expected & (IsLockedFlag | MayHaveWaitingLockFlag)) && State.compare_exchange_weak(Expected, Expected + (1 << SharedLockCountShift), std::memory_order_acquire, std::memory_order_relaxed)))
98   Завершает вызов без значения
100 Вызывает LockSharedSlow()
```

<a id="sym-1206930"></a>

## UE::FSharedMutex::UnlockShared

Source/Runtime/Core/Public/Async/SharedMutex.h, строка 103 · function

```
void UE::FSharedMutex::UnlockShared()
```

AST · строки 103–117

```
105 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(SharedMutex)
109 Объявляет — const uint32 LastState = State.fetch_sub(1 << SharedLockCountShift, std::memory_order_release);
110 Вызывает checkSlow(LastState & SharedLockCountMask)
111 Объявляет — constexpr uint32 WakeState = MayHaveWaitingLockFlag | (1 << SharedLockCountShift);
112 Если (LIKELY((LastState & ~MayHaveWaitingSharedLockFlag) != WakeState))
114   Завершает вызов без значения
116 Вызывает WakeWaitingThread()
```

<a id="sym-1206931"></a>

## UE::FSharedMutex::LockSlow

Source/Runtime/Core/Public/Async/SharedMutex.h, строка 120 · prototype

```
UE_API void UE::FSharedMutex::LockSlow()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188526)

<a id="sym-1206932"></a>

## UE::FSharedMutex::LockSharedSlow

Source/Runtime/Core/Public/Async/SharedMutex.h, строка 121 · prototype

```
UE_API void UE::FSharedMutex::LockSharedSlow()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188527)

<a id="sym-1206933"></a>

## UE::FSharedMutex::WakeWaitingThread

Source/Runtime/Core/Public/Async/SharedMutex.h, строка 122 · prototype

```
UE_API void UE::FSharedMutex::WakeWaitingThread()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 116](symbols-1207.md#sym-1206930)

<a id="sym-1206934"></a>

## UE::FSharedMutex::WakeWaitingThreads

Source/Runtime/Core/Public/Async/SharedMutex.h, строка 123 · prototype

```
UE_API void UE::FSharedMutex::WakeWaitingThreads(uint32 LastState)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 66](symbols-1207.md#sym-1206926)

<a id="sym-1206935"></a>

## UE::FSharedMutex::GetSharedLockAddress

Source/Runtime/Core/Public/Async/SharedMutex.h, строка 125 · prototype

```
const void * UE::FSharedMutex::GetSharedLockAddress() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188525)

<a id="sym-1206936"></a>

## UE::Core::Private::FSharedRecursiveMutexLink::Owns

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 18 · prototype

```
bool UE::Core::Private::FSharedRecursiveMutexLink::Owns(const FSharedRecursiveMutex * Mutex)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188533)

<a id="sym-1206937"></a>

## UE::Core::Private::FSharedRecursiveMutexLink::Push

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 19 · prototype

```
void UE::Core::Private::FSharedRecursiveMutexLink::Push(const FSharedRecursiveMutex * Mutex)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188534)

<a id="sym-1206938"></a>

## UE::Core::Private::FSharedRecursiveMutexLink::Pop

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 20 · prototype

```
void UE::Core::Private::FSharedRecursiveMutexLink::Pop()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188535)

<a id="sym-1206939"></a>

## UE::FSharedRecursiveMutex::FSharedRecursiveMutex

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 42 · prototype

```
UE::FSharedRecursiveMutex::FSharedRecursiveMutex()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206940"></a>

## UE::FSharedRecursiveMutex::FSharedRecursiveMutex

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 44 · prototype

```
UE::FSharedRecursiveMutex::FSharedRecursiveMutex(const FSharedRecursiveMutex &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206941"></a>

## UE::FSharedRecursiveMutex::operator =

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 45 · prototype

```
FSharedRecursiveMutex & UE::FSharedRecursiveMutex::operator =(const FSharedRecursiveMutex &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206942"></a>

## UE::FSharedRecursiveMutex::IsLocked

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 47 · function

```
bool UE::FSharedRecursiveMutex::IsLocked() const
```

AST · строки 47–50

```
49 Возвращает !!(State.load(std::memory_order_relaxed) & LockCountMask)
```

<a id="sym-1206943"></a>

## UE::FSharedRecursiveMutex::IsLockedByCurrentThread

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 52 · prototype

```
UE_API bool UE::FSharedRecursiveMutex::IsLockedByCurrentThread() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188538)

<a id="sym-1206944"></a>

## UE::FSharedRecursiveMutex::TryLock

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 53 · prototype

```
UE_API bool UE::FSharedRecursiveMutex::TryLock()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188539)

<a id="sym-1206945"></a>

## UE::FSharedRecursiveMutex::Lock

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 54 · prototype

```
UE_API void UE::FSharedRecursiveMutex::Lock()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188540)

<a id="sym-1206946"></a>

## UE::FSharedRecursiveMutex::Unlock

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 55 · prototype

```
UE_API void UE::FSharedRecursiveMutex::Unlock()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188543)

<a id="sym-1206947"></a>

## UE::FSharedRecursiveMutex::IsLockShared

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 57 · function

```
bool UE::FSharedRecursiveMutex::IsLockShared() const
```

AST · строки 57–60

```
59 Возвращает !!(State.load(std::memory_order_relaxed) & SharedLockCountMask)
```

<a id="sym-1206948"></a>

## UE::FSharedRecursiveMutex::TryLockShared

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 63 · prototype

```
UE_API bool UE::FSharedRecursiveMutex::TryLockShared(Core::Private::FSharedRecursiveMutexLink & Link)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188544)

Комментарий исходника

```
Use TSharedLock or TDynamicSharedLock to acquire a shared lock.
```

<a id="sym-1206949"></a>

## UE::FSharedRecursiveMutex::LockShared

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 64 · prototype

```
UE_API void UE::FSharedRecursiveMutex::LockShared(Core::Private::FSharedRecursiveMutexLink & Link)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188545)

Комментарий исходника

```
Use TSharedLock or TDynamicSharedLock to acquire a shared lock.
```

<a id="sym-1206950"></a>

## UE::FSharedRecursiveMutex::UnlockShared

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 65 · prototype

```
UE_API void UE::FSharedRecursiveMutex::UnlockShared(Core::Private::FSharedRecursiveMutexLink & Link)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188548)

<a id="sym-1206951"></a>

## UE::FSharedRecursiveMutex::LockSlow

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 68 · prototype

```
void UE::FSharedRecursiveMutex::LockSlow(uint32 CurrentState,uint32 CurrentThreadId)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 139](symbols-1189.md#sym-1188540)

<a id="sym-1206952"></a>

## UE::FSharedRecursiveMutex::LockSharedSlow

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 69 · prototype

```
void UE::FSharedRecursiveMutex::LockSharedSlow(Core::Private::FSharedRecursiveMutexLink & Link)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 268](symbols-1189.md#sym-1188545)

<a id="sym-1206953"></a>

## UE::FSharedRecursiveMutex::WakeWaitingThreads

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 70 · prototype

```
void UE::FSharedRecursiveMutex::WakeWaitingThreads(uint32 CurrentState)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 210](symbols-1189.md#sym-1188543)

<a id="sym-1206954"></a>

## UE::FSharedRecursiveMutex::GetLockAddress

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 72 · prototype

```
const void * UE::FSharedRecursiveMutex::GetLockAddress() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188536)

<a id="sym-1206955"></a>

## UE::FSharedRecursiveMutex::GetSharedLockAddress

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 73 · prototype

```
const void * UE::FSharedRecursiveMutex::GetSharedLockAddress() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188537)

<a id="sym-1206956"></a>

## UE::TSharedLock::TSharedLock

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 90 · prototype

```
UE::TSharedLock::TSharedLock(const TSharedLock &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206957"></a>

## UE::TSharedLock::operator =

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 91 · prototype

```
TSharedLock & UE::TSharedLock::operator =(const TSharedLock &)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206958"></a>

## UE::TSharedLock::TSharedLock

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 93 · function

```
UE::TSharedLock::TSharedLock(FSharedRecursiveMutex & Lock)
```

AST · строки 93–97

```
94 Инициализирует — : Mutex(Lock)
96 Вызывает Mutex.LockShared(Link)
```

<a id="sym-1206959"></a>

## UE::TSharedLock::~TSharedLock

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 99 · function

```
UE::TSharedLock::~TSharedLock()
```

Передаёт управление Mutex.UnlockShared с аргументами Link. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает Mutex.UnlockShared(Link)
```

<a id="sym-1206960"></a>

## UE::TDynamicSharedLock::TDynamicSharedLock

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 113 · prototype

```
UE::TDynamicSharedLock::TDynamicSharedLock()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206961"></a>

## UE::TDynamicSharedLock::TDynamicSharedLock

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 115 · prototype

```
UE::TDynamicSharedLock::TDynamicSharedLock(const TDynamicSharedLock &)
```

Явное объявление · строки 115–115

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1206962"></a>

## UE::TDynamicSharedLock::operator =

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 116 · prototype

```
TDynamicSharedLock & UE::TDynamicSharedLock::operator =(const TDynamicSharedLock &)
```

Явное объявление · строки 116–116

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1206963"></a>

## UE::TDynamicSharedLock::TDynamicSharedLock

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 118 · function

```
UE::TDynamicSharedLock::TDynamicSharedLock(FSharedRecursiveMutex & Lock)
```

AST · строки 118–123

```
119 Инициализирует — : Mutex(&Lock)
121 Вызывает Mutex->LockShared(Link)
122 Записывает в bLocked значение true
```

<a id="sym-1206964"></a>

## UE::TDynamicSharedLock::TDynamicSharedLock

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 125 · function

```
UE::TDynamicSharedLock::TDynamicSharedLock(FSharedRecursiveMutex & Lock,FDeferLock)
```

AST · строки 125–128

```
126 Инициализирует — : Mutex(&Lock)
127 Пустое тело функции.
```

<a id="sym-1206965"></a>

## UE::TDynamicSharedLock::TDynamicSharedLock

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 130 · function

```
UE::TDynamicSharedLock::TDynamicSharedLock(TDynamicSharedLock && Other)
```

AST · строки 130–141

```
131 Инициализирует — : Mutex(Other.Mutex) , bLocked(Other.bLocked)
134 Если (bLocked)
136   Вызывает Mutex->LockShared(Link)
137   Вызывает Mutex->UnlockShared(Other.Link)
139 Записывает в Other.Mutex значение nullptr
140 Записывает в Other.bLocked значение false
```

<a id="sym-1206966"></a>

## UE::TDynamicSharedLock::operator =

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 143 · function

```
TDynamicSharedLock & UE::TDynamicSharedLock::operator =(TDynamicSharedLock && Other)
```

Границы Ctags · строки 143–159

```
145 Если (bLocked)
147   Вызывает Mutex->UnlockShared(Link)
149 Записывает в Mutex значение Other.Mutex
150 Записывает в bLocked значение Other.bLocked
151 Если (bLocked)
153   Вызывает Mutex->LockShared(Link)
154   Вызывает Mutex->UnlockShared(Other.Link)
156 Записывает в Other.Mutex значение nullptr
157 Записывает в Other.bLocked значение false
158 Возвращает *this
```

<a id="sym-1206967"></a>

## UE::TDynamicSharedLock::~TDynamicSharedLock

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 161 · function

```
UE::TDynamicSharedLock::~TDynamicSharedLock()
```

AST · строки 161–167

```
163 Если (bLocked)
165   Вызывает Mutex->UnlockShared(Link)
```

<a id="sym-1206968"></a>

## UE::TDynamicSharedLock::TryLock

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 169 · function

```
bool UE::TDynamicSharedLock::TryLock()
```

AST · строки 169–175

```
171 Вызывает check(!bLocked)
172 Вызывает check(Mutex)
173 Записывает в bLocked значение Mutex->TryLockShared(Link)
174 Возвращает bLocked
```

<a id="sym-1206969"></a>

## UE::TDynamicSharedLock::Lock

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 177 · function

```
void UE::TDynamicSharedLock::Lock()
```

AST · строки 177–183

```
179 Вызывает check(!bLocked)
180 Вызывает check(Mutex)
181 Вызывает Mutex->LockShared(Link)
182 Записывает в bLocked значение true
```

<a id="sym-1206970"></a>

## UE::TDynamicSharedLock::Unlock

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 185 · function

```
void UE::TDynamicSharedLock::Unlock()
```

AST · строки 185–190

```
187 Вызывает check(bLocked)
188 Записывает в bLocked значение false
189 Вызывает Mutex->UnlockShared(Link)
```

<a id="sym-1206971"></a>

## UE::TDynamicSharedLock::OwnsLock

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 192 · function

```
bool UE::TDynamicSharedLock::OwnsLock() const
```

AST · строки 192–195

```
194 Возвращает bLocked
```

<a id="sym-1206972"></a>

## UE::TDynamicSharedLock::operator bool

Source/Runtime/Core/Public/Async/SharedRecursiveMutex.h, строка 197 · function

```
UE::TDynamicSharedLock::operator bool() const
```

Возвращает результат OwnsLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 197–200

```
199 Возвращает OwnsLock()
```

<a id="sym-1206973"></a>

## ENamedThreads::GetRenderThread

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 123 · function

```
UE_FORCEINLINE_HINT Type ENamedThreads::GetRenderThread()
```

Возвращает результат FRenderThreadStatics::RenderThread.Load с аргументами EMemoryOrder::Relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает FRenderThreadStatics::RenderThread.Load(EMemoryOrder::Relaxed)
```

<a id="sym-1206974"></a>

## ENamedThreads::GetRenderThread_Local

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 128 · function

```
UE_FORCEINLINE_HINT Type ENamedThreads::GetRenderThread_Local()
```

Возвращает результат FRenderThreadStatics::RenderThread_Local.Load с аргументами EMemoryOrder::Relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает FRenderThreadStatics::RenderThread_Local.Load(EMemoryOrder::Relaxed)
```

<a id="sym-1206975"></a>

## ENamedThreads::SetRenderThread

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 133 · function

```
UE_FORCEINLINE_HINT void ENamedThreads::SetRenderThread(Type Thread)
```

Передаёт управление FRenderThreadStatics::RenderThread.Store с аргументами Thread, EMemoryOrder::Relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает FRenderThreadStatics::RenderThread.Store(Thread, EMemoryOrder::Relaxed)
```

<a id="sym-1206976"></a>

## ENamedThreads::SetRenderThread_Local

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 138 · function

```
UE_FORCEINLINE_HINT void ENamedThreads::SetRenderThread_Local(Type Thread)
```

Передаёт управление FRenderThreadStatics::RenderThread_Local.Store с аргументами Thread, EMemoryOrder::Relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает FRenderThreadStatics::RenderThread_Local.Store(Thread, EMemoryOrder::Relaxed)
```

<a id="sym-1206977"></a>

## ENamedThreads::GetThreadIndex

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 148 · function

```
UE_FORCEINLINE_HINT Type ENamedThreads::GetThreadIndex(Type ThreadAndIndex)
```

AST · строки 148–151

```
150 Возвращает ((ThreadAndIndex & ThreadIndexMask) == AnyThread) ? AnyThread : Type(ThreadAndIndex & ThreadIndexMask)
```

<a id="sym-1206978"></a>

## ENamedThreads::GetQueueIndex

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 153 · function

```
UE_FORCEINLINE_HINT int32 ENamedThreads::GetQueueIndex(Type ThreadAndIndex)
```

AST · строки 153–156

```
155 Возвращает (ThreadAndIndex & QueueIndexMask) >> QueueIndexShift
```

<a id="sym-1206979"></a>

## ENamedThreads::GetTaskPriority

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 158 · function

```
UE_FORCEINLINE_HINT int32 ENamedThreads::GetTaskPriority(Type ThreadAndIndex)
```

AST · строки 158–161

```
160 Возвращает (ThreadAndIndex & TaskPriorityMask) >> TaskPriorityShift
```

<a id="sym-1206980"></a>

## ENamedThreads::GetThreadPriorityIndex

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 163 · function

```
int32 ENamedThreads::GetThreadPriorityIndex(Type ThreadAndIndex)
```

AST · строки 163–168

```
165 Объявляет — int32 Result = (ThreadAndIndex & ThreadPriorityMask) >> ThreadPriorityShift;
166 Вызывает check(Result >= 0 && Result < NumThreadPriorities)
167 Возвращает Result
```

<a id="sym-1206981"></a>

## ENamedThreads::SetPriorities

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 170 · function

```
Type ENamedThreads::SetPriorities(Type ThreadAndIndex,Type ThreadPriority,Type TaskPriority)
```

AST · строки 170–179

```
172 Вызывает check( !(ThreadAndIndex & ~ThreadIndexMask) && // not a thread index !(ThreadPriority & ~ThreadPriorityMask) && // not a thread priority (ThreadPriority & ThreadPriorityMask) != ThreadPriorityMask && // not a valid thread priority !(TaskPriority & ~TaskPriorityMask) // not a task priority )
178 Возвращает Type(ThreadAndIndex | ThreadPriority | TaskPriority)
```

<a id="sym-1206982"></a>

## ENamedThreads::SetPriorities

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 181 · function

```
Type ENamedThreads::SetPriorities(Type ThreadAndIndex,int32 PriorityIndex,bool bHiPri)
```

AST · строки 181–188

```
183 Вызывает check( !(ThreadAndIndex & ~ThreadIndexMask) && // not a thread index PriorityIndex >= 0 && PriorityIndex < NumThreadPriorities // not a valid thread priority )
187 Возвращает Type(ThreadAndIndex | (PriorityIndex << ThreadPriorityShift) | (bHiPri ? HighTaskPriority : NormalTaskPriority))
```

<a id="sym-1206983"></a>

## ENamedThreads::SetThreadPriority

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 190 · function

```
Type ENamedThreads::SetThreadPriority(Type ThreadAndIndex,Type ThreadPriority)
```

AST · строки 190–198

```
192 Вызывает check( !(ThreadAndIndex & ~ThreadIndexMask) && // not a thread index !(ThreadPriority & ~ThreadPriorityMask) && // not a thread priority (ThreadPriority & ThreadPriorityMask) != ThreadPriorityMask // not a valid thread priority )
197 Возвращает Type(ThreadAndIndex | ThreadPriority)
```

<a id="sym-1206984"></a>

## ENamedThreads::SetTaskPriority

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 200 · function

```
Type ENamedThreads::SetTaskPriority(Type ThreadAndIndex,Type TaskPriority)
```

AST · строки 200–207

```
202 Вызывает check( !(ThreadAndIndex & ~ThreadIndexMask) && // not a thread index !(TaskPriority & ~TaskPriorityMask) // not a task priority )
206 Возвращает Type(ThreadAndIndex | TaskPriority)
```

<a id="sym-1206985"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 210 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(ENamedThreads::Type)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1206986"></a>

## FAutoConsoleTaskPriority::CreateFullHelpText

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 221 · prototype

```
FString FAutoConsoleTaskPriority::CreateFullHelpText(const TCHAR * Name,const TCHAR * OriginalHelp)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188577)

<a id="sym-1206987"></a>

## FAutoConsoleTaskPriority::ConfigStringFromPriorities

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 222 · prototype

```
FString FAutoConsoleTaskPriority::ConfigStringFromPriorities(ENamedThreads::Type InThreadPriority,ENamedThreads::Type InTaskPriority,ENamedThreads::Type InTaskPriorityBackup)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188578)

<a id="sym-1206988"></a>

## FAutoConsoleTaskPriority::OnSettingChanged

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 223 · prototype

```
void FAutoConsoleTaskPriority::OnSettingChanged(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188579)

<a id="sym-1206989"></a>

## FAutoConsoleTaskPriority::FAutoConsoleTaskPriority

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 226 · prototype

```
FAutoConsoleTaskPriority::FAutoConsoleTaskPriority(const TCHAR * Name,const TCHAR * Help,ENamedThreads::Type DefaultThreadPriority,ENamedThreads::Type DefaultTaskPriority,ENamedThreads::Type DefaultTaskPriorityIfForcedToNormalThreadPriority=ENamedThreads::UnusedAnchor)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188576)

<a id="sym-1206990"></a>

## FAutoConsoleTaskPriority::Get

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 228 · function

```
ENamedThreads::Type FAutoConsoleTaskPriority::Get(ENamedThreads::Type Thread=ENamedThreads::AnyThread)
```

AST · строки 228–242

```
232 Если (ThreadPriority == ENamedThreads::HighThreadPriority && !ENamedThreads::bHasHighPriorityThreads)
234   Возвращает ENamedThreads::SetTaskPriority(Thread, TaskPriorityIfForcedToNormalThreadPriority)
237 Если (ThreadPriority == ENamedThreads::BackgroundThreadPriority && !ENamedThreads::bHasBackgroundThreads)
239   Возвращает ENamedThreads::SetTaskPriority(Thread, TaskPriorityIfForcedToNormalThreadPriority)
241 Возвращает ENamedThreads::SetPriorities(Thread, ThreadPriority, TaskPriority)
```

<a id="sym-1206991"></a>

## GetTraceIds

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 261 · prototype

```
TArray<TaskTrace::FId> GetTraceIds(const FGraphEventArray & Tasks)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188565)

Комментарий исходника

```
returns trace IDs of given tasks *
```

<a id="sym-1206992"></a>

## FTaskGraphInterface::QueueTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 275 · prototype

```
void FTaskGraphInterface::QueueTask(class FBaseGraphTask * Task,bool bWakeUpWorker,ENamedThreads::Type ThreadToExecuteOn,ENamedThreads::Type CurrentThreadIfKnown=ENamedThreads::AnyThread)
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1206993"></a>

## FTaskGraphInterface::~FTaskGraphInterface

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 279 · prototype

```
FTaskGraphInterface::~FTaskGraphInterface()
```

Явное объявление · строки 279–279

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1206994"></a>

## FTaskGraphInterface::Startup

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 287 · prototype

```
void FTaskGraphInterface::Startup(int32 NumThreads)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188653)

Комментарий исходника

```
Explicit start call for the system. The ordinary singleton pattern does not work because internal threads start asking for the singleton before the constructor has returned.
@param	NumThreads; Total number of threads in the system, must be 0 to disable separate taskgraph thread, at least 2 if !threadedrendering, else at least 3
```

<a id="sym-1206995"></a>

## FTaskGraphInterface::Shutdown

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 291 · prototype

```
void FTaskGraphInterface::Shutdown()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188654)

Комментарий исходника

```
Explicit start call to shutdown the system. This is unlikely to work unless the system is idle.
```

<a id="sym-1206996"></a>

## FTaskGraphInterface::IsRunning

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 295 · prototype

```
bool FTaskGraphInterface::IsRunning()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188655)

Комментарий исходника

```
Check to see if the system is running.
```

<a id="sym-1206997"></a>

## FTaskGraphInterface::Get

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 300 · prototype

```
FTaskGraphInterface & FTaskGraphInterface::Get()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188656)

Комментарий исходника

```
Singleton for the system
@return a reference to the task graph system
```

<a id="sym-1206998"></a>

## FTaskGraphInterface::IsMultithread

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 306 · prototype

```
bool FTaskGraphInterface::IsMultithread()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188657)

Комментарий исходника

```
The task graph is always multi-threaded for platforms that support it.
For forked processes, the taskgraph will be singlethread for the master process but becomes multithread in the forked process
```

<a id="sym-1206999"></a>

## FTaskGraphInterface::GetCurrentThreadIfKnown

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 309 · prototype

```
ENamedThreads::Type FTaskGraphInterface::GetCurrentThreadIfKnown(bool bLocalQueue=false)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1207000"></a>

## FTaskGraphInterface::IsCurrentThreadKnown

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 312 · prototype

```
bool FTaskGraphInterface::IsCurrentThreadKnown()
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

