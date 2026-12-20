# Записи 1225001–1226000

[По модулям](README.md) · [Предыдущий том](symbols-1225.md) · [Следующий том](symbols-1227.md)

<a id="sym-1225001"></a>

## FCoreDelegates::TSPreSaveConfigFileDelegate

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 322 · prototype

```
TTSMulticastDelegate<void (const TCHAR * IniFilename,const FString & ContentsToSave,int32 & SavedCount)> & FCoreDelegates::TSPreSaveConfigFileDelegate()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 531](symbols-1199.md#sym-1198708)

<a id="sym-1225002"></a>

## FCoreDelegates::TSPreDeleteConfigFileDelegate

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 323 · prototype

```
TTSMulticastDelegate<void (const TCHAR * IniFilename,bool & bOutDeleted)> & FCoreDelegates::TSPreDeleteConfigFileDelegate()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 566](symbols-1199.md#sym-1198709)

<a id="sym-1225003"></a>

## FCoreDelegates::TSOnFConfigCreated

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 324 · prototype

```
TTSMulticastDelegate<void (const FConfigFile *)> & FCoreDelegates::TSOnFConfigCreated()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199117)

<a id="sym-1225004"></a>

## FCoreDelegates::TSOnFConfigDeleted

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 325 · prototype

```
TTSMulticastDelegate<void (const FConfigFile *)> & FCoreDelegates::TSOnFConfigDeleted()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199118)

<a id="sym-1225005"></a>

## FCoreDelegates::TSOnConfigValueRead

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 326 · prototype

```
TTSMulticastDelegate<void (const TCHAR * IniFilename,const TCHAR * SectionName,const TCHAR * Key)> & FCoreDelegates::TSOnConfigValueRead()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4901](symbols-1199.md#sym-1198866) · [строка 4956](symbols-1199.md#sym-1198867) · [строка 5458](symbols-1199.md#sym-1198891) · [строка 642](symbols-1200.md#sym-1199069)

<a id="sym-1225006"></a>

## FCoreDelegates::TSOnConfigSectionRead

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 327 · prototype

```
TTSMulticastDelegate<void (const TCHAR * IniFilename,const TCHAR * SectionName)> & FCoreDelegates::TSOnConfigSectionRead()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4983](symbols-1199.md#sym-1198868) · [строка 5012](symbols-1199.md#sym-1198869) · [строка 643](symbols-1200.md#sym-1199069) · [строка 650](symbols-1200.md#sym-1199070)

<a id="sym-1225007"></a>

## FCoreDelegates::TSOnConfigSectionNameRead

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 328 · prototype

```
TTSMulticastDelegate<void (const TCHAR * IniFilename,const TCHAR * SectionName)> & FCoreDelegates::TSOnConfigSectionNameRead()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5031](symbols-1199.md#sym-1198870) · [строка 5216](symbols-1199.md#sym-1198880) · [строка 5261](symbols-1199.md#sym-1198881) · [строка 644](symbols-1200.md#sym-1199069)

<a id="sym-1225008"></a>

## FCoreDelegates::TSOnConfigSectionsChanged

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 329 · prototype

```
TTSMulticastDelegate<void (const FString & IniFilename,const TSet<FString> & SectionNames)> & FCoreDelegates::TSOnConfigSectionsChanged()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 572](symbols-1197.md#sym-1196714) · [строка 580](symbols-1197.md#sym-1196715) · [строка 6808](symbols-1199.md#sym-1198964)

<a id="sym-1225009"></a>

## FCoreDelegates::TSOnConfigBranchUnloaded

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 330 · prototype

```
TTSMulticastDelegate<void (const TCHAR * IniFilename)> & FCoreDelegates::TSOnConfigBranchUnloaded()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3912](symbols-1199.md#sym-1198823)

<a id="sym-1225010"></a>

## FCoreDelegates::TSOnConfigBranchReloaded

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 331 · prototype

```
TTSMulticastDelegate<void (const TCHAR * IniFilename,float ReloadTimeMs)> & FCoreDelegates::TSOnConfigBranchReloaded()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3976](symbols-1199.md#sym-1198824)

<a id="sym-1225011"></a>

## FCoreDelegates::GetApplicationWillTerminateDelegate

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 366 · prototype

```
TTSMulticastDelegate<void ()> & FCoreDelegates::GetApplicationWillTerminateDelegate()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199111)

Комментарий исходника

```
This *may* be called when the application is getting terminated by the OS.
There is no guarantee that this will ever be called on a mobile device,
save state when ApplicationWillEnterBackgroundDelegate is called instead.
```

<a id="sym-1225012"></a>

## FCoreDelegates::GetPreMainInitDelegate

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 502 · prototype

```
TMulticastDelegate<void ()> & FCoreDelegates::GetPreMainInitDelegate()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199101)

Комментарий исходника

```
Callback for platform specific very early init code.
```

<a id="sym-1225013"></a>

## FCoreDelegates::TSConfigReadyForUse

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 505 · prototype

```
TTSMulticastDelegate<void ()> & FCoreDelegates::TSConfigReadyForUse()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199126)

Комментарий исходника

```
Sent when GConfig is finished initializing
```

<a id="sym-1225014"></a>

## FCoreDelegates::GetMemoryTrimDelegate

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 523 · prototype

```
FSimpleMulticastDelegate & FCoreDelegates::GetMemoryTrimDelegate()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199129)

Комментарий исходника

```
Called to request that systems free whatever memory they are able to. Called early in LoadMap.
Caller is responsible for flushing rendering etc. See UEngine::TrimMemory
```

<a id="sym-1225015"></a>

## FCoreDelegates::GetLowLevelAllocatorMemoryTrimDelegate

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 526 · prototype

```
FSimpleMulticastDelegate & FCoreDelegates::GetLowLevelAllocatorMemoryTrimDelegate()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199130)

Комментарий исходника

```
Called to request that low level allocator free whatever memory they are able to.
```

<a id="sym-1225016"></a>

## FCoreDelegates::GetRefreshLowLevelAllocatorDelegate

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 529 · prototype

```
FSimpleMulticastDelegate & FCoreDelegates::GetRefreshLowLevelAllocatorDelegate()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199131)

Комментарий исходника

```
Called to request that low level allocator must refreshed
```

<a id="sym-1225017"></a>

## FCoreDelegates::GetOutOfMemoryDelegate

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 532 · prototype

```
FSimpleMulticastDelegate & FCoreDelegates::GetOutOfMemoryDelegate()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199132)

Комментарий исходника

```
Called when OOM event occurs, after backup memory has been freed, so there's some hope of being effective
```

<a id="sym-1225018"></a>

## FCoreDelegates::GetGPUOutOfMemoryDelegate

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 535 · prototype

```
TMulticastDelegate<void (const uint64,const uint64)> & FCoreDelegates::GetGPUOutOfMemoryDelegate()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199133)

Комментарий исходника

```
Called from TerminateOnOutOfMemory in D3D11Util.cpp/D3D12Util.cpp
```

<a id="sym-1225019"></a>

## FCoreDelegates::FExtraBinaryConfigData::FExtraBinaryConfigData

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 597 · function

```
FCoreDelegates::FExtraBinaryConfigData::FExtraBinaryConfigData(class FConfigCacheIni & InConfig,bool InIsGenerating)
```

AST · строки 597–601

```
598 Инициализирует — : Config(InConfig) , bIsGenerating(InIsGenerating)
600 Пустое тело функции.
```

<a id="sym-1225020"></a>

## FCoreDelegates::TSAccessExtraBinaryConfigData

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 617 · prototype

```
TTSMulticastDelegate<void (FExtraBinaryConfigData &)> & FCoreDelegates::TSAccessExtraBinaryConfigData()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 6608](symbols-1199.md#sym-1198961)

<a id="sym-1225021"></a>

## FCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 641 · prototype

```
FCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNamedCommandParsed,const TCHAR *)
```

Явное объявление · строки 641–641

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNamedCommandParsed,const TCHAR *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1225022"></a>

## FCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 645 · prototype

```
FCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDisallowedExecCommandCalled,const TCHAR *)
```

Явное объявление · строки 645–645

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDisallowedExecCommandCalled,const TCHAR *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1225023"></a>

## FCoreDelegates::FCoreDelegates

Source/Runtime/Core/Public/Misc/CoreDelegates.h, строка 670 · prototype

```
FCoreDelegates::FCoreDelegates()
```

Явное объявление · строки 670–670

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225024"></a>

## FSelfRegisteringExec::FSelfRegisteringExec

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 31 · prototype

```
FSelfRegisteringExec::FSelfRegisteringExec()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199256)

Комментарий исходника

```
Constructor, registering this instance.
```

<a id="sym-1225025"></a>

## FSelfRegisteringExec::~FSelfRegisteringExec

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 33 · prototype

```
FSelfRegisteringExec::~FSelfRegisteringExec()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199257)

Комментарий исходника

```
Destructor, unregistering this instance.
```

<a id="sym-1225026"></a>

## FSelfRegisteringExec::StaticExec

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 36 · prototype

```
bool FSelfRegisteringExec::StaticExec(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199258)

Комментарий исходника

```
Routes a command to the self-registered execs.
```

<a id="sym-1225027"></a>

## FStaticSelfRegisteringExec::FStaticSelfRegisteringExec

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 45 · prototype

```
FStaticSelfRegisteringExec::FStaticSelfRegisteringExec(bool (* InStaticExecFunc)(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar))
```

[Разбор связанной реализации](symbols-1200.md#sym-1199259)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1225028"></a>

## FStaticSelfRegisteringExec::Exec

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 49 · prototype

```
bool FStaticSelfRegisteringExec::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199260)

<a id="sym-1225029"></a>

## FStaticSelfRegisteringExec_Dev::FStaticSelfRegisteringExec_Dev

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 64 · prototype

```
FStaticSelfRegisteringExec_Dev::FStaticSelfRegisteringExec_Dev(bool (* InStaticExecFunc)(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar))
```

[Разбор связанной реализации](symbols-1200.md#sym-1199261)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1225030"></a>

## FStaticSelfRegisteringExec_Dev::Exec_Dev

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 67 · prototype

```
bool FStaticSelfRegisteringExec_Dev::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199262)

Комментарий исходника

```
~ Begin Exec Interface
```

<a id="sym-1225031"></a>

## FStaticSelfRegisteringExec_Editor::FStaticSelfRegisteringExec_Editor

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 81 · prototype

```
FStaticSelfRegisteringExec_Editor::FStaticSelfRegisteringExec_Editor(bool (* InStaticExecFunc)(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar))
```

[Разбор связанной реализации](symbols-1200.md#sym-1199263)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1225032"></a>

## FStaticSelfRegisteringExec_Editor::Exec_Editor

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 84 · prototype

```
bool FStaticSelfRegisteringExec_Editor::Exec_Editor(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199264)

Комментарий исходника

```
~ Begin Exec Interface
```

<a id="sym-1225033"></a>

## FContextSupplier::~FContextSupplier

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 96 · prototype

```
FContextSupplier::~FContextSupplier()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225034"></a>

## FContextSupplier::GetContext

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 97 · prototype

```
FString FContextSupplier::GetContext()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225035"></a>

## FMaintenance::DeleteOldLogs

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 104 · prototype

```
void FMaintenance::DeleteOldLogs()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199660)

Комментарий исходника

```
deletes log files older than a number of days specified in the Engine ini file
```

<a id="sym-1225036"></a>

## GetDerivedDataCache

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 112 · prototype

```
class:FDerivedDataCacheInterface * GetDerivedDataCache()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199265)

Комментарий исходника

```
Returns the derived data cache interface if it is available, otherwise null.
```

<a id="sym-1225037"></a>

## GetDerivedDataCacheRef

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 115 · prototype

```
class:FDerivedDataCacheInterface & GetDerivedDataCacheRef()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199266)

Комментарий исходника

```
Returns the derived data cache interface, or fatal error if it is not available.
```

<a id="sym-1225038"></a>

## TryGetDerivedDataCache

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 118 · prototype

```
class:FDerivedDataCacheInterface * TryGetDerivedDataCache()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199267)

Комментарий исходника

```
Returns the derived data cache interface if it is available and initialized, otherwise null.
```

<a id="sym-1225039"></a>

## GetTargetPlatformManager

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 126 · prototype

```
class:ITargetPlatformManagerModule * GetTargetPlatformManager(bool bFailOnInitErrors=true)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199268)

Комментарий исходника

```
Return the Target Platform Manager interface, if it is available, otherwise return nullptr.

@param bFailOnInitErrors If true (default) and errors occur during init of the TPM, an error will be logged and the process may terminate, otherwise will return whether there was an error or not.
@return The Target Platform Manager interface, if it is available, otherwise return nullptr.
```

<a id="sym-1225040"></a>

## GetTargetPlatformManagerRef

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 129 · prototype

```
class:ITargetPlatformManagerModule & GetTargetPlatformManagerRef()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199269)

Комментарий исходника

```
Return the Target Platform Manager interface, fatal error if it is not available. *
```

<a id="sym-1225041"></a>

## WillNeedAudioVisualData

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 135 · prototype

```
bool WillNeedAudioVisualData()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199270)

Комментарий исходника

```
Return true if we are currently in a commandlet is targeting platforms with AV requirements (ie not a server) 
or we are not targetingother platforms, and the current platform needs to render (CanEverRender())
```

<a id="sym-1225042"></a>

## StaticDedicatedServerCheck

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 142 · prototype

```
int32 StaticDedicatedServerCheck()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199273)

<a id="sym-1225043"></a>

## StaticGameCheck

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 143 · prototype

```
int32 StaticGameCheck()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199274)

<a id="sym-1225044"></a>

## StaticClientOnlyCheck

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 144 · prototype

```
int32 StaticClientOnlyCheck()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199275)

<a id="sym-1225045"></a>

## IsRunningDedicatedServer

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 152 · function

```
bool IsRunningDedicatedServer()
```

AST · строки 152–169

```
154 Если (FPlatformProperties::IsServerOnly())
156   Возвращает true
159 Если (FPlatformProperties::IsGameOnly())
161   Возвращает false
164 Ветка препроцессора — #if UE_EDITOR
165   Возвращает (StaticDedicatedServerCheck() == 1)
166   Ветка препроцессора — #else
167     Возвращает false
```

<a id="sym-1225046"></a>

## IsRunningGame

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 177 · function

```
bool IsRunningGame()
```

AST · строки 177–194

```
179 Если (FPlatformProperties::IsGameOnly())
181   Возвращает true
184 Если (FPlatformProperties::IsServerOnly())
186   Возвращает false
189 Ветка препроцессора — #if UE_EDITOR
190   Возвращает (StaticGameCheck() == 1)
191   Ветка препроцессора — #else
192     Возвращает false
```

<a id="sym-1225047"></a>

## IsRunningClientOnly

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 202 · function

```
bool IsRunningClientOnly()
```

AST · строки 202–214

```
204 Если (FPlatformProperties::IsClientOnly())
206   Возвращает true
209 Ветка препроцессора — #if UE_EDITOR
210   Возвращает (StaticClientOnlyCheck() == 1)
211   Ветка препроцессора — #else
212     Возвращает false
```

<a id="sym-1225048"></a>

## FUrlConfig::Init

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 231 · prototype

```
void FUrlConfig::Init()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199276)

Комментарий исходника

```
Initialize with defaults from ini
```

<a id="sym-1225049"></a>

## FUrlConfig::Reset

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 236 · prototype

```
void FUrlConfig::Reset()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199277)

Комментарий исходника

```
Reset state
```

<a id="sym-1225050"></a>

## StringHasBadDashes

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 239 · prototype

```
bool StringHasBadDashes(const TCHAR * Str)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199278)

<a id="sym-1225051"></a>

## FBoolConfigValueHelper::FBoolConfigValueHelper

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 247 · prototype

```
FBoolConfigValueHelper::FBoolConfigValueHelper(const TCHAR * Section,const TCHAR * Key,const FString & Filename=GEditorIni)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199279)

<a id="sym-1225052"></a>

## FBoolConfigValueHelper::operator bool

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 249 · function

```
FBoolConfigValueHelper::operator bool() const
```

Границы Ctags · строки 249–252

```
251 Возвращает bValue
```

<a id="sym-1225053"></a>

## FScriptExceptionHandler::Get

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 271 · prototype

```
FScriptExceptionHandler & FScriptExceptionHandler::Get()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199280)

Комментарий исходника

```
Get the exception handler for the current thread
```

<a id="sym-1225054"></a>

## FScriptExceptionHandler::PushExceptionHandler

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 276 · prototype

```
void FScriptExceptionHandler::PushExceptionHandler(const FScriptExceptionHandlerFunc & InFunc)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199281)

Комментарий исходника

```
Push an exception handler onto the stack
```

<a id="sym-1225055"></a>

## FScriptExceptionHandler::PopExceptionHandler

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 281 · prototype

```
void FScriptExceptionHandler::PopExceptionHandler()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199282)

Комментарий исходника

```
Pop an exception handler from the stack
```

<a id="sym-1225056"></a>

## FScriptExceptionHandler::HandleException

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 286 · prototype

```
void FScriptExceptionHandler::HandleException(ELogVerbosity::Type Verbosity,const TCHAR * ExceptionMessage,const TCHAR * StackMessage)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199283)

Комментарий исходника

```
Handle an exception using the active exception handler
```

<a id="sym-1225057"></a>

## FScriptExceptionHandler::AssertionExceptionHandler

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 291 · prototype

```
void FScriptExceptionHandler::AssertionExceptionHandler(ELogVerbosity::Type Verbosity,const TCHAR * ExceptionMessage,const TCHAR * StackMessage)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199284)

Комментарий исходника

```
Handler for a script exception that emits an ensure (for warnings or errors)
```

<a id="sym-1225058"></a>

## FScriptExceptionHandler::LoggingExceptionHandler

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 296 · prototype

```
void FScriptExceptionHandler::LoggingExceptionHandler(ELogVerbosity::Type Verbosity,const TCHAR * ExceptionMessage,const TCHAR * StackMessage)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199285)

Комментарий исходника

```
Handler for a script exception that emits a log message
```

<a id="sym-1225059"></a>

## FScopedScriptExceptionHandler::FScopedScriptExceptionHandler

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 316 · prototype

```
FScopedScriptExceptionHandler::FScopedScriptExceptionHandler(const FScriptExceptionHandlerFunc & InFunc)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199286)

<a id="sym-1225060"></a>

## FScopedScriptExceptionHandler::~FScopedScriptExceptionHandler

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 317 · prototype

```
FScopedScriptExceptionHandler::~FScopedScriptExceptionHandler()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199287)

<a id="sym-1225061"></a>

## FAutoNamedEventsToggler::Update

Source/Runtime/Core/Public/Misc/CoreMisc.h, строка 328 · prototype

```
void FAutoNamedEventsToggler::Update(bool bIsProfiling)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199291)

<a id="sym-1225062"></a>

## FPlatformUserId::IsValid

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 467 · function

```
UE_FORCEINLINE_HINT bool FPlatformUserId::IsValid() const
```

Результат определяет оператор != для левого операнда InternalId и правого операнда INDEX_NONE.

AST · строки 467–470

```
469 Возвращает InternalId != INDEX_NONE
```

<a id="sym-1225063"></a>

## FPlatformUserId::GetInternalId

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 473 · function

```
UE_FORCEINLINE_HINT int32 FPlatformUserId::GetInternalId() const
```

AST · строки 473–476

```
475 Возвращает InternalId
```

<a id="sym-1225064"></a>

## FPlatformUserId::CreateFromInternalId

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 479 · function

```
FPlatformUserId FPlatformUserId::CreateFromInternalId(int32 InInternalId)
```

AST · строки 479–484

```
481 Объявляет — FPlatformUserId IdToReturn;
482 Записывает в IdToReturn.InternalId значение InInternalId
483 Возвращает IdToReturn
```

<a id="sym-1225065"></a>

## FPlatformUserId::operator ==

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 486 · function

```
UE_FORCEINLINE_HINT bool FPlatformUserId::operator ==(const FPlatformUserId & Other) const
```

Результат определяет оператор == для левого операнда InternalId и правого операнда Other.InternalId.

AST · строки 486–489

```
488 Возвращает InternalId == Other.InternalId
```

<a id="sym-1225066"></a>

## FPlatformUserId::operator !=

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 491 · function

```
UE_FORCEINLINE_HINT bool FPlatformUserId::operator !=(const FPlatformUserId & Other) const
```

Результат определяет оператор != для левого операнда InternalId и правого операнда Other.InternalId.

AST · строки 491–494

```
493 Возвращает InternalId != Other.InternalId
```

<a id="sym-1225067"></a>

## GetTypeHash

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 496 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const FPlatformUserId & UserId)
```

AST · строки 496–499

```
498 Возвращает UserId.InternalId
```

<a id="sym-1225068"></a>

## FPlatformUserId::operator int32

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 503 · function

```
UE_FORCEINLINE_HINT  FPlatformUserId::operator int32() const
```

Границы Ctags · строки 503–503

```
503 Возвращает InternalId
```

<a id="sym-1225069"></a>

## FInputDeviceId::CreateFromInternalId

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 521 · function

```
FInputDeviceId FInputDeviceId::CreateFromInternalId(int32 InInternalId)
```

AST · строки 521–526

```
523 Объявляет — FInputDeviceId IdToReturn;
524 Записывает в IdToReturn.InternalId значение InInternalId
525 Возвращает IdToReturn
```

<a id="sym-1225070"></a>

## FInputDeviceId::GetId

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 528 · function

```
UE_FORCEINLINE_HINT int32 FInputDeviceId::GetId() const
```

AST · строки 528–531

```
530 Возвращает InternalId
```

<a id="sym-1225071"></a>

## FInputDeviceId::IsValid

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 534 · function

```
UE_FORCEINLINE_HINT bool FInputDeviceId::IsValid() const
```

Результат определяет оператор >= для левого операнда InternalId и правого операнда 0.

AST · строки 534–537

```
536 Возвращает InternalId >= 0
```

<a id="sym-1225072"></a>

## FInputDeviceId::operator ==

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 539 · function

```
UE_FORCEINLINE_HINT bool FInputDeviceId::operator ==(const FInputDeviceId & Other) const
```

Результат определяет оператор == для левого операнда InternalId и правого операнда Other.InternalId.

AST · строки 539–542

```
541 Возвращает InternalId == Other.InternalId
```

<a id="sym-1225073"></a>

## FInputDeviceId::operator !=

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 544 · function

```
UE_FORCEINLINE_HINT bool FInputDeviceId::operator !=(const FInputDeviceId & Other) const
```

Результат определяет оператор != для левого операнда InternalId и правого операнда Other.InternalId.

AST · строки 544–547

```
546 Возвращает InternalId != Other.InternalId
```

<a id="sym-1225074"></a>

## FInputDeviceId::operator <

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 549 · function

```
UE_FORCEINLINE_HINT bool FInputDeviceId::operator <(const FInputDeviceId & Other) const
```

Результат определяет оператор < для левого операнда InternalId и правого операнда Other.InternalId.

AST · строки 549–552

```
551 Возвращает InternalId < Other.InternalId
```

<a id="sym-1225075"></a>

## FInputDeviceId::operator <=

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 554 · function

```
UE_FORCEINLINE_HINT bool FInputDeviceId::operator <=(const FInputDeviceId & Other) const
```

Результат определяет оператор <= для левого операнда InternalId и правого операнда Other.InternalId.

AST · строки 554–557

```
556 Возвращает InternalId <= Other.InternalId
```

<a id="sym-1225076"></a>

## FInputDeviceId::operator >

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 559 · function

```
UE_FORCEINLINE_HINT bool FInputDeviceId::operator >(const FInputDeviceId & Other) const
```

Результат определяет оператор > для левого операнда InternalId и правого операнда Other.InternalId.

AST · строки 559–562

```
561 Возвращает InternalId > Other.InternalId
```

<a id="sym-1225077"></a>

## FInputDeviceId::operator >=

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 564 · function

```
UE_FORCEINLINE_HINT bool FInputDeviceId::operator >=(const FInputDeviceId & Other) const
```

Результат определяет оператор >= для левого операнда InternalId и правого операнда Other.InternalId.

AST · строки 564–567

```
566 Возвращает InternalId >= Other.InternalId
```

<a id="sym-1225078"></a>

## GetTypeHash

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 569 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const FInputDeviceId & InputId)
```

AST · строки 569–572

```
571 Возвращает InputId.InternalId
```

<a id="sym-1225079"></a>

## StaticEnum

Source/Runtime/Core/Public/Misc/CoreMiscDefines.h, строка 604 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1225080"></a>

## FCrc::Init

Source/Runtime/Core/Public/Misc/Crc.h, строка 24 · prototype

```
void FCrc::Init()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199298)

Комментарий исходника

```
Initializes the CRC lookup table. Must be called before any of the
CRC functions are used.
```

<a id="sym-1225081"></a>

## FCrc::MemCrc32

Source/Runtime/Core/Public/Misc/Crc.h, строка 29 · function

```
UE_FORCEINLINE_HINT uint32 FCrc::MemCrc32(const void * Data,int32 Length,uint32 CRC=0)
```

Возвращает результат MemCrc32Func с аргументами Data, Length, CRC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает MemCrc32Func(Data, Length, CRC)
```

<a id="sym-1225082"></a>

## FCrc::TypeCrc32

Source/Runtime/Core/Public/Misc/Crc.h, строка 36 · function

```
uint32 FCrc::TypeCrc32(const T & Data,uint32 CRC=0)
```

AST · строки 36–39

```
38 Возвращает MemCrc32(&Data, sizeof(T), CRC)
```

<a id="sym-1225083"></a>

## FCrc::StrCrc32

Source/Runtime/Core/Public/Misc/Crc.h, строка 43 · function

```
uint32 FCrc::StrCrc32(const CharType * Data,uint32 CRC=0)
```

AST · строки 43–61

```
48 Операция — static_assert(sizeof(CharType) <= 4, "StrCrc32 only works with CharType up to 32 bits.");
50 Записывает в CRC значение ~CRC
51 Цикл с условием — while (CharType Ch = *Data++)
53   Объявляет — uint32 V = CRC ^ Ch;
54   Записывает в CRC значение CRCTablesSB8[3][ V & 0xFF] ^ CRCTablesSB8[2][(V >> 8) & 0xFF] ^ CRCTablesSB8[1][(V >> 16) & 0xFF] ^ CRCTablesSB8[0][ V >> 24 ]
60 Возвращает ~CRC
```

<a id="sym-1225084"></a>

## FCrc::StrCrc32Len

Source/Runtime/Core/Public/Misc/Crc.h, строка 65 · function

```
uint32 FCrc::StrCrc32Len(const CharType * Data,int32 Length,uint32 CRC=0)
```

AST · строки 65–83

```
70 Операция — static_assert(sizeof(CharType) <= 4, "StrCrc32Len only works with CharType up to 32 bits.");
72 Записывает в CRC значение ~CRC
73 Цикл — for (int32 Idx = 0; Idx < Length; ++Idx)
75   Объявляет — uint32 V = CRC ^ Data[Idx];
76   Записывает в CRC значение CRCTablesSB8[3][ V & 0xFF] ^ CRCTablesSB8[2][(V >> 8) & 0xFF] ^ CRCTablesSB8[1][(V >> 16) & 0xFF] ^ CRCTablesSB8[0][ V >> 24 ]
82 Возвращает ~CRC
```

<a id="sym-1225085"></a>

## FCrc::StrCrc_DEPRECATED

Source/Runtime/Core/Public/Misc/Crc.h, строка 98 · function

```
uint32 FCrc::StrCrc_DEPRECATED(const CharType * Data)
```

AST · строки 98–113

```
101 Вызывает check(CRCTable_DEPRECATED[1] != 0)
103 Объявляет — uint32 CRC = 0xFFFFFFFF;
104 Цикл с условием — while (*Data)
106   Объявляет — CharType C = *Data++;
107   Объявляет — int32 CL = (C&255);
108   Записывает в CRC значение (CRC << 8) ^ CRCTable_DEPRECATED[(CRC >> 24) ^ CL]
109   Объявляет — int32 CH = (C>>8)&255;
110   Записывает в CRC значение (CRC << 8) ^ CRCTable_DEPRECATED[(CRC >> 24) ^ CH]
112 Возвращает ~CRC
```

<a id="sym-1225086"></a>

## FCrc::StrCrc_DEPRECATED

Source/Runtime/Core/Public/Misc/Crc.h, строка 117 · function

```
uint32 FCrc::StrCrc_DEPRECATED(const int32 DataLen,const CharType * Data)
```

AST · строки 117–132

```
120 Вызывает check(CRCTable_DEPRECATED[1] != 0)
122 Объявляет — uint32 CRC = 0xFFFFFFFF;
123 Цикл — for (int32 i = 0; i < DataLen; i++)
125   Объявляет — CharType C = *Data++;
126   Объявляет — int32 CL = (C&255);
127   Записывает в CRC значение (CRC << 8) ^ CRCTable_DEPRECATED[(CRC >> 24) ^ CL]
128   Объявляет — int32 CH = (C>>8)&255;
129   Записывает в CRC значение (CRC << 8) ^ CRCTable_DEPRECATED[(CRC >> 24) ^ CH]
131 Возвращает ~CRC
```

<a id="sym-1225087"></a>

## FCrc::Strihash_DEPRECATED

Source/Runtime/Core/Public/Misc/Crc.h, строка 135 · prototype

```
uint32 FCrc::Strihash_DEPRECATED(const CharType * Data)
```

Комментарий исходника

```
Case insensitive string hash function.
```

<a id="sym-1225088"></a>

## FCrc::Strihash_DEPRECATED

Source/Runtime/Core/Public/Misc/Crc.h, строка 136 · prototype

```
uint32 FCrc::Strihash_DEPRECATED(const int32 DataLen,const CharType * Data)
```

Комментарий исходника

```
Case insensitive string hash function.
```

<a id="sym-1225089"></a>

## FCrc::MemCrc_DEPRECATED

Source/Runtime/Core/Public/Misc/Crc.h, строка 139 · prototype

```
uint32 FCrc::MemCrc_DEPRECATED(const void * Data,int32 Length,uint32 CRC=0)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199301)

Комментарий исходника

```
generates CRC hash of the memory area
```

<a id="sym-1225090"></a>

## FCrc::Strihash_DEPRECATED

Source/Runtime/Core/Public/Misc/Crc.h, строка 143 · function

```
uint32 FCrc::Strihash_DEPRECATED(const ANSICHAR * Data)
```

AST · строки 143–156

```
146 Вызывает check(CRCTable_DEPRECATED[1] != 0)
148 Объявляет — uint32 Hash=0;
149 Цикл с условием — while( *Data )
151   Объявляет — ANSICHAR Ch = TChar<ANSICHAR>::ToUpper(*Data++);
152   Объявляет — uint8 B = Ch;
153   Записывает в Hash значение ((Hash >> 8) & 0x00FFFFFF) ^ CRCTable_DEPRECATED[(Hash ^ B) & 0x000000FF]
155 Возвращает Hash
```

<a id="sym-1225091"></a>

## FCrc::Strihash_DEPRECATED

Source/Runtime/Core/Public/Misc/Crc.h, строка 159 · function

```
uint32 FCrc::Strihash_DEPRECATED(const int32 DataLen,const ANSICHAR * Data)
```

AST · строки 159–172

```
162 Вызывает check(CRCTable_DEPRECATED[1] != 0)
164 Объявляет — uint32 Hash=0;
165 Цикл — for (int32 Idx = 0; Idx < DataLen; ++Idx)
167   Объявляет — ANSICHAR Ch = TChar<ANSICHAR>::ToUpper(*Data++);
168   Объявляет — uint8 B = Ch;
169   Записывает в Hash значение ((Hash >> 8) & 0x00FFFFFF) ^ CRCTable_DEPRECATED[(Hash ^ B) & 0x000000FF]
171 Возвращает Hash
```

<a id="sym-1225092"></a>

## FCrc::Strihash_DEPRECATED

Source/Runtime/Core/Public/Misc/Crc.h, строка 175 · function

```
uint32 FCrc::Strihash_DEPRECATED(const WIDECHAR * Data)
```

AST · строки 175–190

```
178 Вызывает check(CRCTable_DEPRECATED[1] != 0)
180 Объявляет — uint32 Hash=0;
181 Цикл с условием — while( *Data )
183   Объявляет — WIDECHAR Ch = TChar<WIDECHAR>::ToUpper(*Data++);
184   Объявляет — uint16 B = (uint16)Ch;
185   Записывает в Hash значение ((Hash >> 8) & 0x00FFFFFF) ^ CRCTable_DEPRECATED[(Hash ^ B) & 0x000000FF]
186   Записывает в B значение (uint16)Ch>>8
187   Записывает в Hash значение ((Hash >> 8) & 0x00FFFFFF) ^ CRCTable_DEPRECATED[(Hash ^ B) & 0x000000FF]
189 Возвращает Hash
```

<a id="sym-1225093"></a>

## FCrc::Strihash_DEPRECATED

Source/Runtime/Core/Public/Misc/Crc.h, строка 193 · function

```
uint32 FCrc::Strihash_DEPRECATED(const int32 DataLen,const WIDECHAR * Data)
```

AST · строки 193–208

```
196 Вызывает check(CRCTable_DEPRECATED[1] != 0)
198 Объявляет — uint32 Hash=0;
199 Цикл — for (int32 Idx = 0; Idx < DataLen; ++Idx)
201   Объявляет — WIDECHAR Ch = TChar<WIDECHAR>::ToUpper(*Data++);
202   Объявляет — uint16 B = (uint16)Ch;
203   Записывает в Hash значение ((Hash >> 8) & 0x00FFFFFF) ^ CRCTable_DEPRECATED[(Hash ^ B) & 0x000000FF]
204   Записывает в B значение (uint16)Ch>>8
205   Записывает в Hash значение ((Hash >> 8) & 0x00FFFFFF) ^ CRCTable_DEPRECATED[(Hash ^ B) & 0x000000FF]
207 Возвращает Hash
```

<a id="sym-1225094"></a>

## FCrc::Strihash_DEPRECATED

Source/Runtime/Core/Public/Misc/Crc.h, строка 211 · function

```
uint32 FCrc::Strihash_DEPRECATED(const UTF8CHAR * Data)
```

AST · строки 211–230

```
215 Объявляет — int32 Len = FPlatformString::Strlen(Data);
216 Объявляет — int32 ConvertedLen = FPlatformString::ConvertedLength<WIDECHAR>(Data, Len);
218 Объявляет — WIDECHAR* Temp = new WIDECHAR[ConvertedLen];
220 Объявляет — WIDECHAR* TempEnd = FPlatformString::Convert(Temp, ConvertedLen, Data, Len);
221 Вызывает checkf(TempEnd!=nullptr, TEXT("String conversion unsuccessful"))
225 Объявляет — uint32 Result = FCrc::Strihash_DEPRECATED(ConvertedLen, Temp);
227 Операция — delete [] Temp
229 Возвращает Result
```

<a id="sym-1225095"></a>

## FCrc::Strihash_DEPRECATED

Source/Runtime/Core/Public/Misc/Crc.h, строка 233 · function

```
uint32 FCrc::Strihash_DEPRECATED(const int32 DataLen,const UTF8CHAR * Data)
```

AST · строки 233–251

```
237 Объявляет — int32 ConvertedLen = FPlatformString::ConvertedLength<WIDECHAR>(Data, DataLen);
239 Объявляет — WIDECHAR* Temp = new WIDECHAR[ConvertedLen];
241 Объявляет — WIDECHAR* TempEnd = FPlatformString::Convert(Temp, ConvertedLen, Data, DataLen);
242 Вызывает checkf(TempEnd!=nullptr, TEXT("String conversion unsuccessful"))
246 Объявляет — uint32 Result = FCrc::Strihash_DEPRECATED(ConvertedLen, Temp);
248 Операция — delete [] Temp
250 Возвращает Result
```

<a id="sym-1225096"></a>

## ToCStr

Source/Runtime/Core/Public/Misc/Crc.h, строка 264 · function

```
UE_FORCEINLINE_HINT const TCHAR * ToCStr(const TCHAR * Ptr)
```

AST · строки 264–267

```
266 Возвращает Ptr
```

<a id="sym-1225097"></a>

## TStringPointerSetKeyFuncs_DEPRECATED::GetSetKey

Source/Runtime/Core/Public/Misc/Crc.h, строка 283 · function

```
UE_FORCEINLINE_HINT KeyInitType TStringPointerSetKeyFuncs_DEPRECATED::GetSetKey(ElementInitType Element)
```

AST · строки 283–286

```
285 Возвращает Element
```

<a id="sym-1225098"></a>

## TStringPointerSetKeyFuncs_DEPRECATED::Matches

Source/Runtime/Core/Public/Misc/Crc.h, строка 289 · function

```
UE_FORCEINLINE_HINT bool TStringPointerSetKeyFuncs_DEPRECATED::Matches(KeyInitType A,const ComparableKey & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 289–292

```
291 Возвращает A == B
```

<a id="sym-1225099"></a>

## TStringPointerSetKeyFuncs_DEPRECATED::GetKeyHash

Source/Runtime/Core/Public/Misc/Crc.h, строка 295 · function

```
UE_FORCEINLINE_HINT uint32 TStringPointerSetKeyFuncs_DEPRECATED::GetKeyHash(ComparableKey Key)
```

AST · строки 295–298

```
297 Возвращает FCrc::Strihash_DEPRECATED(ToCStr(Key))
```

<a id="sym-1225100"></a>

## TStringPointerMapKeyFuncs_DEPRECATED::GetSetKey

Source/Runtime/Core/Public/Misc/Crc.h, строка 315 · function

```
UE_FORCEINLINE_HINT KeyInitType TStringPointerMapKeyFuncs_DEPRECATED::GetSetKey(ElementInitType Element)
```

AST · строки 315–318

```
317 Возвращает Element.Key
```

<a id="sym-1225101"></a>

## TStringPointerMapKeyFuncs_DEPRECATED::Matches

Source/Runtime/Core/Public/Misc/Crc.h, строка 321 · function

```
UE_FORCEINLINE_HINT bool TStringPointerMapKeyFuncs_DEPRECATED::Matches(KeyInitType A,const ComparableKey & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 321–324

```
323 Возвращает A == B
```

<a id="sym-1225102"></a>

## TStringPointerMapKeyFuncs_DEPRECATED::GetKeyHash

Source/Runtime/Core/Public/Misc/Crc.h, строка 327 · function

```
UE_FORCEINLINE_HINT uint32 TStringPointerMapKeyFuncs_DEPRECATED::GetKeyHash(ComparableKey Key)
```

AST · строки 327–330

```
329 Возвращает FCrc::Strihash_DEPRECATED(ToCStr(Key))
```

<a id="sym-1225103"></a>

## FPlatformIconPaths::FPlatformIconPaths

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 61 · function

```
FPlatformIconPaths::FPlatformIconPaths()
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-1225104"></a>

## FPlatformIconPaths::FPlatformIconPaths

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 65 · function

```
FPlatformIconPaths::FPlatformIconPaths(const FString & InIconPath)
```

AST · строки 65–70

```
66 Инициализирует — : NormalPath(InIconPath) , LargePath(InIconPath) , XLargePath(InIconPath)
69 Пустое тело функции.
```

<a id="sym-1225105"></a>

## FPlatformIconPaths::FPlatformIconPaths

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 72 · function

```
FPlatformIconPaths::FPlatformIconPaths(const FString & InNormalPath,const FString & InLargePath)
```

AST · строки 72–77

```
73 Инициализирует — : NormalPath(InNormalPath) , LargePath(InLargePath) , XLargePath(InLargePath)
76 Пустое тело функции.
```

<a id="sym-1225106"></a>

## FPlatformIconPaths::FPlatformIconPaths

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 79 · function

```
FPlatformIconPaths::FPlatformIconPaths(const FString & InNormalPath,const FString & InLargePath,const FString & InXLargePath)
```

AST · строки 79–84

```
80 Инициализирует — : NormalPath(InNormalPath) , LargePath(InLargePath) , XLargePath(InXLargePath)
83 Пустое тело функции.
```

<a id="sym-1225107"></a>

## FDataDrivenPlatformInfo::GetCookPlatformName

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 171 · function

```
const FName & FDataDrivenPlatformInfo::GetCookPlatformName() const
```

Границы Ctags · строки 171–178

```
173 Если (!OverrideCookPlatformName.IsNone() && OverrideCookPlatformName.IsValid())
175   Возвращает OverrideCookPlatformName
177 Возвращает IniPlatformName
```

<a id="sym-1225108"></a>

## FDataDrivenPlatformInfo::GetIconStyleName

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 228 · function

```
FName FDataDrivenPlatformInfo::GetIconStyleName(const EPlatformIconSize InIconSize) const
```

AST · строки 228–242

```
230 Выбор ветви — switch (InIconSize)
232   Ветка EPlatformIconSize::Normal
233     Возвращает IconPaths.NormalStyleName
234   Ветка EPlatformIconSize::Large
235     Возвращает IconPaths.LargeStyleName
236   Ветка EPlatformIconSize::XLarge
237     Возвращает IconPaths.XLargeStyleName
238   Ветка default
239     Выходит из ближайшего цикла или switch — break;
241 Возвращает NAME_None
```

<a id="sym-1225109"></a>

## FDataDrivenPlatformInfo::GetIconPath

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 245 · function

```
const FString & FDataDrivenPlatformInfo::GetIconPath(const EPlatformIconSize InIconSize) const
```

Границы Ctags · строки 245–260

```
247 Выбор ветви — switch (InIconSize)
249   Ветка EPlatformIconSize::Normal
250     Возвращает IconPaths.NormalPath
251   Ветка EPlatformIconSize::Large
252     Возвращает IconPaths.LargePath
253   Ветка EPlatformIconSize::XLarge
254     Возвращает IconPaths.XLargePath
255   Ветка default
256     Выходит из ближайшего цикла или switch — break;
258 Объявляет — static const FString EmptyString;
259 Возвращает EmptyString
```

<a id="sym-1225110"></a>

## FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 275 · prototype

```
const TMap<FName,FDataDrivenPlatformInfo> & FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199324)

Комментарий исходника

```
Get the global set of data driven platform information
```

<a id="sym-1225111"></a>

## FDataDrivenPlatformInfoRegistry::GetPlatformDirectoryNames

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 283 · prototype

```
const TArray<FString> & FDataDrivenPlatformInfoRegistry::GetPlatformDirectoryNames(bool bCheckValid)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199329)

Комментарий исходника

```
Gets a set of platform names based on GetAllPlatformInfos, their AdditionalRestrictedFolders
This is not necessarily the same as IniParents, although there is overlap - IniParents come from chaining DDPIs, so those will be in GetAllPlatformInfos already to be checked 

@param bCheckValid	If true, the result is filtered based on what editor has support compiled for
```

<a id="sym-1225112"></a>

## FDataDrivenPlatformInfoRegistry::GetValidPlatformDirectoryNames

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 289 · function

```
const TArray<FString> & FDataDrivenPlatformInfoRegistry::GetValidPlatformDirectoryNames()
```

Возвращает результат GetPlatformDirectoryNames с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 289–289

```
289 Возвращает GetPlatformDirectoryNames(true)
```

<a id="sym-1225113"></a>

## FDataDrivenPlatformInfoRegistry::GetPlatformInfo

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 295 · prototype

```
const FDataDrivenPlatformInfo & FDataDrivenPlatformInfoRegistry::GetPlatformInfo(const FString & PlatformName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199331)

Комментарий исходника

```
Get the data driven platform info for a given platform. If the platform doesn't have any on disk,
this will return a default constructed FConfigDataDrivenPlatformInfo
```

<a id="sym-1225114"></a>

## FDataDrivenPlatformInfoRegistry::GetPlatformInfo

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 296 · prototype

```
const FDataDrivenPlatformInfo & FDataDrivenPlatformInfoRegistry::GetPlatformInfo(FName PlatformName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199330)

<a id="sym-1225115"></a>

## FDataDrivenPlatformInfoRegistry::GetPlatformInfo

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 297 · prototype

```
const FDataDrivenPlatformInfo & FDataDrivenPlatformInfoRegistry::GetPlatformInfo(const char * PlatformName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199332)

<a id="sym-1225116"></a>

## FDataDrivenPlatformInfoRegistry::GetSortedPlatformNames

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 303 · prototype

```
const TArray<FName> FDataDrivenPlatformInfoRegistry::GetSortedPlatformNames(EPlatformInfoType PlatformType)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199327)

Комментарий исходника

```
Get sorted platorm infos or names. PlatformType is used to choose between true platforms and platform groups (or other fake platforms)
```

<a id="sym-1225117"></a>

## FDataDrivenPlatformInfoRegistry::GetSortedPlatformInfos

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 304 · prototype

```
const TArray<const FDataDrivenPlatformInfo * > & FDataDrivenPlatformInfoRegistry::GetSortedPlatformInfos(EPlatformInfoType PlatformType)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199328)

<a id="sym-1225118"></a>

## FDataDrivenPlatformInfoRegistry::GetConfidentialPlatforms

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 310 · prototype

```
const TArray<FName> & FDataDrivenPlatformInfoRegistry::GetConfidentialPlatforms()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199333)

Комментарий исходника

```
Gets a list of all known confidential platforms (note these are just the platforms you have access to, so, for example PS4 won't be
returned if you are not a PS4 licensee)
```

<a id="sym-1225119"></a>

## FDataDrivenPlatformInfoRegistry::GetNumDataDrivenIniFiles

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 315 · prototype

```
int32 FDataDrivenPlatformInfoRegistry::GetNumDataDrivenIniFiles()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199307)

Комментарий исходника

```
Returns the number of discovered ini files that can be loaded with LoadDataDrivenIniFile
```

<a id="sym-1225120"></a>

## FDataDrivenPlatformInfoRegistry::LoadDataDrivenIniFile

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 320 · prototype

```
bool FDataDrivenPlatformInfoRegistry::LoadDataDrivenIniFile(int32 Index,FConfigFile & IniFile,FString & PlatformName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199308)

Комментарий исходника

```
Load the given ini file, and
```

<a id="sym-1225121"></a>

## FDataDrivenPlatformInfoRegistry::HasCompiledSupportForPlatform

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 337 · prototype

```
bool FDataDrivenPlatformInfoRegistry::HasCompiledSupportForPlatform(FName PlatformName,EPlatformNameType PlatformNameType)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199334)

<a id="sym-1225122"></a>

## FDataDrivenPlatformInfoRegistry::ClearDeviceStatus

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 342 · prototype

```
void FDataDrivenPlatformInfoRegistry::ClearDeviceStatus(FName PlatformName)
```

Комментарий исходника

```
Wipes out cached device status for all devices in a platform (or all platforms if PlatformName is empty)
```

<a id="sym-1225123"></a>

## FDataDrivenPlatformInfoRegistry::DeviceIdToInfo

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 344 · prototype

```
FDataDrivenPlatformInfo & FDataDrivenPlatformInfoRegistry::DeviceIdToInfo(FString DeviceId,FString * OutDeviceName=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1225124"></a>

## FDataDrivenPlatformInfoRegistry::GetAllPreviewPlatformMenuItems

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 349 · prototype

```
const TArray<struct FPreviewPlatformMenuItem> & FDataDrivenPlatformInfoRegistry::GetAllPreviewPlatformMenuItems()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199335)

Комментарий исходника

```
Retrieve the full list of all known preview platforms from all DDPIs
```

<a id="sym-1225125"></a>

## FDataDrivenPlatformInfoRegistry::GetMenuItemForShaderPlatformName

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 354 · prototype

```
const TArray<struct FPreviewPlatformMenuItem> * FDataDrivenPlatformInfoRegistry::GetMenuItemForShaderPlatformName(FName ShaderPlatformName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199336)

Комментарий исходника

```
Retrieve the PreviewPlatform MenuItems for ShaderPlatformName
```

<a id="sym-1225126"></a>

## FDataDrivenPlatformInfoRegistry::IsPlatformHiddenFromUI

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 357 · prototype

```
bool FDataDrivenPlatformInfoRegistry::IsPlatformHiddenFromUI(FName PlatformName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199337)

Комментарий исходника

```
Option to hide a platform from the user interface at runtime
```

<a id="sym-1225127"></a>

## FDataDrivenPlatformInfoRegistry::SetPlatformHiddenFromUI

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 358 · prototype

```
void FDataDrivenPlatformInfoRegistry::SetPlatformHiddenFromUI(FName PlatformName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199338)

<a id="sym-1225128"></a>

## FDataDrivenPlatformInfoRegistry::GetMutablePlatformInfo

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 365 · prototype

```
FDataDrivenPlatformInfo & FDataDrivenPlatformInfoRegistry::GetMutablePlatformInfo(FName PlatformName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1225129"></a>

## FDataDrivenPlatformInfoRegistry::GetMutablePlatformInfos

Source/Runtime/Core/Public/Misc/DataDrivenPlatformInfoRegistry.h, строка 366 · prototype

```
TMap<FName,FDataDrivenPlatformInfo> & FDataDrivenPlatformInfoRegistry::GetMutablePlatformInfos()
```

Реализация для этой записи пока не установлена.

<a id="sym-1225130"></a>

## FDateTime::FDateTime

Source/Runtime/Core/Public/Misc/DateTime.h, строка 80 · function

```
FDateTime::FDateTime()
```

AST · строки 80–82

```
81 Инициализирует — : Ticks(0)
82 Пустое тело функции.
```

<a id="sym-1225131"></a>

## FDateTime::FDateTime

Source/Runtime/Core/Public/Misc/DateTime.h, строка 89 · function

```
FDateTime::FDateTime(int64 InTicks)
```

AST · строки 89–91

```
90 Инициализирует — : Ticks(InTicks)
91 Пустое тело функции.
```

<a id="sym-1225132"></a>

## FDateTime::FDateTime

Source/Runtime/Core/Public/Misc/DateTime.h, строка 104 · prototype

```
FDateTime::FDateTime(int32 Year,int32 Month,int32 Day,int32 Hour=0,int32 Minute=0,int32 Second=0,int32 Millisecond=0)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199339)

Комментарий исходника

```
Creates and initializes a new instance with the specified year, month, day, hour, minute, second and millisecond.

@param Year The year.
@param Month The month.
@param Day The day.
@param Hour The hour (optional).
@param Minute The minute (optional).
@param Second The second (optional).
@param Millisecond The millisecond (optional).
```

<a id="sym-1225133"></a>

## FDateTime::operator +

Source/Runtime/Core/Public/Misc/DateTime.h, строка 114 · function

```
FDateTime FDateTime::operator +(const FTimespan & Other) const
```

AST · строки 114–117

```
116 Возвращает FDateTime(Ticks + Other.GetTicks())
```

<a id="sym-1225134"></a>

## FDateTime::operator +=

Source/Runtime/Core/Public/Misc/DateTime.h, строка 125 · function

```
FDateTime & FDateTime::operator +=(const FTimespan & Other)
```

Границы Ctags · строки 125–130

```
127 Обновляет Ticks операцией += с Other.GetTicks()
129 Возвращает *this
```

<a id="sym-1225135"></a>

## FDateTime::operator -

Source/Runtime/Core/Public/Misc/DateTime.h, строка 138 · function

```
FTimespan FDateTime::operator -(const FDateTime & Other) const
```

Возвращает результат FTimespan с аргументами Ticks - Other.Ticks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает FTimespan(Ticks - Other.Ticks)
```

<a id="sym-1225136"></a>

## FDateTime::operator -

Source/Runtime/Core/Public/Misc/DateTime.h, строка 149 · function

```
FDateTime FDateTime::operator -(const FTimespan & Other) const
```

AST · строки 149–152

```
151 Возвращает FDateTime(Ticks - Other.GetTicks())
```

<a id="sym-1225137"></a>

## FDateTime::operator -=

Source/Runtime/Core/Public/Misc/DateTime.h, строка 160 · function

```
FDateTime & FDateTime::operator -=(const FTimespan & Other)
```

Границы Ctags · строки 160–165

```
162 Обновляет Ticks операцией -= с Other.GetTicks()
164 Возвращает *this
```

<a id="sym-1225138"></a>

## FDateTime::operator ==

Source/Runtime/Core/Public/Misc/DateTime.h, строка 173 · function

```
bool FDateTime::operator ==(const FDateTime & Other) const
```

AST · строки 173–176

```
175 Возвращает (Ticks == Other.Ticks)
```

<a id="sym-1225139"></a>

## FDateTime::operator !=

Source/Runtime/Core/Public/Misc/DateTime.h, строка 184 · function

```
bool FDateTime::operator !=(const FDateTime & Other) const
```

AST · строки 184–187

```
186 Возвращает (Ticks != Other.Ticks)
```

<a id="sym-1225140"></a>

## FDateTime::operator >

Source/Runtime/Core/Public/Misc/DateTime.h, строка 195 · function

```
bool FDateTime::operator >(const FDateTime & Other) const
```

AST · строки 195–198

```
197 Возвращает (Ticks > Other.Ticks)
```

<a id="sym-1225141"></a>

## FDateTime::operator >=

Source/Runtime/Core/Public/Misc/DateTime.h, строка 206 · function

```
bool FDateTime::operator >=(const FDateTime & Other) const
```

AST · строки 206–209

```
208 Возвращает (Ticks >= Other.Ticks)
```

<a id="sym-1225142"></a>

## FDateTime::operator <

Source/Runtime/Core/Public/Misc/DateTime.h, строка 217 · function

```
bool FDateTime::operator <(const FDateTime & Other) const
```

AST · строки 217–220

```
219 Возвращает (Ticks < Other.Ticks)
```

<a id="sym-1225143"></a>

## FDateTime::operator <=

Source/Runtime/Core/Public/Misc/DateTime.h, строка 228 · function

```
bool FDateTime::operator <=(const FDateTime & Other) const
```

AST · строки 228–231

```
230 Возвращает (Ticks <= Other.Ticks)
```

<a id="sym-1225144"></a>

## FDateTime::ExportTextItem

Source/Runtime/Core/Public/Misc/DateTime.h, строка 246 · prototype

```
bool FDateTime::ExportTextItem(FString & ValueStr,FDateTime const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199340)

Комментарий исходника

```
Exports the date and time value to a string.

@param ValueStr Will hold the string value.
@param DefaultValue The default value.
@param Parent Not used.
@param PortFlags Not used.
@param ExportRootScope Not used.
@return true on success, false otherwise.
@see ImportTextItem
```

<a id="sym-1225145"></a>

## FDateTime::GetDate

Source/Runtime/Core/Public/Misc/DateTime.h, строка 255 · function

```
FDateTime FDateTime::GetDate() const
```

AST · строки 255–258

```
257 Возвращает FDateTime(Ticks - (Ticks % ETimespan::TicksPerDay))
```

<a id="sym-1225146"></a>

## FDateTime::GetDate

Source/Runtime/Core/Public/Misc/DateTime.h, строка 267 · prototype

```
void FDateTime::GetDate(int32 & OutYear,int32 & OutMonth,int32 & OutDay) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199341)

Комментарий исходника

```
Gets the date components of this date.

@param OutYear Will contain the year.
@param OutMonth Will contain the number of the month (1-12).
@param OutDay Will contain the number of the day (1-31).
```

<a id="sym-1225147"></a>

## FDateTime::GetDay

Source/Runtime/Core/Public/Misc/DateTime.h, строка 275 · prototype

```
int32 FDateTime::GetDay() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199342)

Комментарий исходника

```
Gets this date's day part (1 to 31).

@return Day of the month.
@see GetHour, GetHour12, GetMillisecond, GetMinute, GetMonth, GetSecond, GetYear
```

<a id="sym-1225148"></a>

## FDateTime::GetDayOfWeek

Source/Runtime/Core/Public/Misc/DateTime.h, строка 283 · prototype

```
EDayOfWeek FDateTime::GetDayOfWeek() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199343)

Комментарий исходника

```
Calculates this date's day of the week (Sunday - Saturday).

@return The week day.
@see GetDayOfYear, GetMonthOfYear, GetTimeOfDay
```

<a id="sym-1225149"></a>

## FDateTime::GetDayOfYear

Source/Runtime/Core/Public/Misc/DateTime.h, строка 291 · prototype

```
int32 FDateTime::GetDayOfYear() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199344)

Комментарий исходника

```
Gets this date's day of the year.

@return The day of year.
@see GetDayOfWeek, GetMonthOfYear, GetTimeOfDay
```

<a id="sym-1225150"></a>

## FDateTime::GetHour

Source/Runtime/Core/Public/Misc/DateTime.h, строка 299 · function

```
int32 FDateTime::GetHour() const
```

AST · строки 299–302

```
301 Возвращает (int32)((Ticks / ETimespan::TicksPerHour) % 24)
```

<a id="sym-1225151"></a>

## FDateTime::GetHour12

Source/Runtime/Core/Public/Misc/DateTime.h, строка 310 · prototype

```
int32 FDateTime::GetHour12() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199345)

Комментарий исходника

```
Gets this date's hour part in 12-hour clock format (1 to 12).

@return The hour in AM/PM format.
@see GetDay, GetHour, GetMillisecond, GetMinute, GetMonth, GetSecond, GetYear
```

<a id="sym-1225152"></a>

## FDateTime::GetJulianDay

Source/Runtime/Core/Public/Misc/DateTime.h, строка 322 · function

```
double FDateTime::GetJulianDay() const
```

AST · строки 322–325

```
324 Возвращает 1721425.5 + double(Ticks / ETimespan::TicksPerDay) + GetTimeOfDay().GetTotalDays()
```

<a id="sym-1225153"></a>

## FDateTime::GetModifiedJulianDay

Source/Runtime/Core/Public/Misc/DateTime.h, строка 336 · function

```
double FDateTime::GetModifiedJulianDay() const
```

AST · строки 336–339

```
338 Возвращает (GetJulianDay() - 2400000.5)
```

<a id="sym-1225154"></a>

## FDateTime::GetMillisecond

Source/Runtime/Core/Public/Misc/DateTime.h, строка 347 · function

```
int32 FDateTime::GetMillisecond() const
```

AST · строки 347–350

```
349 Возвращает (int32)((Ticks / ETimespan::TicksPerMillisecond) % 1000)
```

<a id="sym-1225155"></a>

## FDateTime::GetMinute

Source/Runtime/Core/Public/Misc/DateTime.h, строка 358 · function

```
int32 FDateTime::GetMinute() const
```

AST · строки 358–361

```
360 Возвращает (int32)((Ticks / ETimespan::TicksPerMinute) % 60)
```

<a id="sym-1225156"></a>

## FDateTime::GetMonth

Source/Runtime/Core/Public/Misc/DateTime.h, строка 369 · prototype

```
int32 FDateTime::GetMonth() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199346)

Комментарий исходника

```
Gets this date's the month part (1 to 12).

@return The month.
@see GetDay, GetHour, GetHour12, GetMillisecond, GetMinute, GetSecond, GetYear
```

<a id="sym-1225157"></a>

## FDateTime::GetMonthOfYear

Source/Runtime/Core/Public/Misc/DateTime.h, строка 377 · function

```
EMonthOfYear FDateTime::GetMonthOfYear() const
```

AST · строки 377–380

```
379 Возвращает static_cast<EMonthOfYear>(GetMonth())
```

<a id="sym-1225158"></a>

## FDateTime::GetSecond

Source/Runtime/Core/Public/Misc/DateTime.h, строка 388 · function

```
int32 FDateTime::GetSecond() const
```

AST · строки 388–391

```
390 Возвращает (int32)((Ticks / ETimespan::TicksPerSecond) % 60)
```

<a id="sym-1225159"></a>

## FDateTime::GetTicks

Source/Runtime/Core/Public/Misc/DateTime.h, строка 398 · function

```
int64 FDateTime::GetTicks() const
```

AST · строки 398–401

```
400 Возвращает Ticks
```

<a id="sym-1225160"></a>

## FDateTime::GetTimeOfDay

Source/Runtime/Core/Public/Misc/DateTime.h, строка 409 · function

```
FTimespan FDateTime::GetTimeOfDay() const
```

Возвращает результат FTimespan с аргументами Ticks % ETimespan::TicksPerDay. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает FTimespan(Ticks % ETimespan::TicksPerDay)
```

<a id="sym-1225161"></a>

## FDateTime::GetYear

Source/Runtime/Core/Public/Misc/DateTime.h, строка 420 · prototype

```
int32 FDateTime::GetYear() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199347)

Комментарий исходника

```
Gets this date's year part.

@return The year.
@see GetDay, GetHour, GetHour12, GetMillisecond, GetMinute, GetMonth, GetSecond
```

<a id="sym-1225162"></a>

## FDateTime::ImportTextItem

Source/Runtime/Core/Public/Misc/DateTime.h, строка 432 · prototype

```
bool FDateTime::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199348)

Комментарий исходника

```
Imports a date and time value from a text buffer.

@param Buffer The text buffer to import from.
@param PortFlags Not used.
@param Parent Not used.
@param ErrorText The output device for error logging.
@return true on success, false otherwise.
@see ExportTextItem
```

<a id="sym-1225163"></a>

## FDateTime::IsAfternoon

Source/Runtime/Core/Public/Misc/DateTime.h, строка 440 · function

```
bool FDateTime::IsAfternoon() const
```

AST · строки 440–443

```
442 Возвращает (GetHour() >= 12)
```

<a id="sym-1225164"></a>

## FDateTime::IsMorning

Source/Runtime/Core/Public/Misc/DateTime.h, строка 451 · function

```
bool FDateTime::IsMorning() const
```

AST · строки 451–454

```
453 Возвращает (GetHour() < 12)
```

<a id="sym-1225165"></a>

## FDateTime::Serialize

Source/Runtime/Core/Public/Misc/DateTime.h, строка 462 · prototype

```
bool FDateTime::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199349)

Комментарий исходника

```
Serializes this date and time from or into the specified archive.

@param Ar The archive to serialize from or into.
@return true on success, false otherwise.
```

<a id="sym-1225166"></a>

## FDateTime::NetSerialize

Source/Runtime/Core/Public/Misc/DateTime.h, строка 467 · prototype

```
bool FDateTime::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199350)

Комментарий исходника

```
Serializes this date and time for network transmission
```

<a id="sym-1225167"></a>

## FDateTime::ToHttpDate

Source/Runtime/Core/Public/Misc/DateTime.h, строка 477 · prototype

```
FString FDateTime::ToHttpDate() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199351)

Комментарий исходника

```
Returns the RFC 1123 string representation of the FDateTime.

The resulting string assumes that the FDateTime is in UTC.

@return String representation.
@see ParseHttpDate, ToIso8601, ToString
```

<a id="sym-1225168"></a>

## FDateTime::ToIso8601

Source/Runtime/Core/Public/Misc/DateTime.h, строка 487 · prototype

```
FString FDateTime::ToIso8601() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199352)

Комментарий исходника

```
Returns the ISO-8601 string representation of the FDateTime.

The resulting string assumes that the FDateTime is in UTC.

@return String representation.
@see ParseIso8601, ToHttpDate, ToString
```

<a id="sym-1225169"></a>

## FDateTime::ToString

Source/Runtime/Core/Public/Misc/DateTime.h, строка 498 · prototype

```
FString FDateTime::ToString() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199353)

Комментарий исходника

```
Returns the string representation of this date using a default format.

The returned string has the following format:
	yyyy.mm.dd-hh.mm.ss

@return String representation.
@see Parse, ToIso8601
```

<a id="sym-1225170"></a>

## FDateTime::ToString

Source/Runtime/Core/Public/Misc/DateTime.h, строка 521 · prototype

```
FString FDateTime::ToString(const TCHAR * Format) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199354)

Комментарий исходника

```
Returns the string representation of this date.

ToString uses a non-standard format syntax (see below). If you need strftime-like syntax, then use ToFormattedString:
	%a - am or pm
	%A - AM or PM
	%d - Day, 01-31
	%D - Day of the Year, 001-366
	%m - Month, 01-12
	%y - Year, YY
	%Y - Year, YYYY
	%h - 12h Hour, 01-12
	%H - 24h Hour, 00-23
	%M - Minute, 00-59
	%S - Second, 00-60
	%s - Millisecond, 000-999

@param Format The format of the returned string.
@return String representation.
@see Parse, ToIso8601
```

<a id="sym-1225171"></a>

## FDateTime::ToString

Source/Runtime/Core/Public/Misc/DateTime.h, строка 522 · prototype

```
void FDateTime::ToString(const TCHAR * Format,FStringBuilderBase & Result) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199355)

<a id="sym-1225172"></a>

## FDateTime::ToFormattedString

Source/Runtime/Core/Public/Misc/DateTime.h, строка 550 · prototype

```
FString FDateTime::ToFormattedString(const TCHAR * Format) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199361)

Комментарий исходника

```
Returns the string representation of this date.

Uses strftime-like syntax:
	%a - Weekday, eg) Sun
	%A - Weekday, eg) Sunday
	%w - Weekday, 0-6 (Sunday is 0)
	%y - Year, YY
	%Y - Year, YYYY
	%b - Month, eg) Jan
	%B - Month, eg) January
	%m - Month, 01-12
	%d - Day, 01-31
	%e - Day, 1-31
	%l - 12h Hour, 1-12
	%I - 12h Hour, 01-12
	%H - 24h Hour, 00-23
	%M - Minute, 00-59
	%S - Second, 00-60
	%p - AM or PM
	%P - am or pm
	%j - Day of the Year, 001-366

@param Format The format of the returned string.
@return String representation.
```

<a id="sym-1225173"></a>

## FDateTime::ToUnixTimestamp

Source/Runtime/Core/Public/Misc/DateTime.h, строка 558 · function

```
int64 FDateTime::ToUnixTimestamp() const
```

AST · строки 558–561

```
560 Возвращает (Ticks - FDateTime(1970, 1, 1).Ticks) / ETimespan::TicksPerSecond
```

<a id="sym-1225174"></a>

## FDateTime::ToUnixTimestampDecimal

Source/Runtime/Core/Public/Misc/DateTime.h, строка 569 · function

```
double FDateTime::ToUnixTimestampDecimal() const
```

AST · строки 569–572

```
571 Возвращает double(Ticks - FDateTime(1970, 1, 1).Ticks) / ETimespan::TicksPerSecond
```

<a id="sym-1225175"></a>

## FDateTime::DaysInMonth

Source/Runtime/Core/Public/Misc/DateTime.h, строка 584 · prototype

```
int32 FDateTime::DaysInMonth(int32 Year,int32 Month)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199362)

Комментарий исходника

```
Gets the number of days in the year and month.

@param Year The year.
@param Month The month.
@return The number of days
@see DaysInYear
```

<a id="sym-1225176"></a>

## FDateTime::DaysInYear

Source/Runtime/Core/Public/Misc/DateTime.h, строка 593 · prototype

```
int32 FDateTime::DaysInYear(int32 Year)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199363)

Комментарий исходника

```
Gets the number of days in the given year.

@param Year The year.
@return The number of days.
@see DaysInMonth
```

<a id="sym-1225177"></a>

## FDateTime::FromJulianDay

Source/Runtime/Core/Public/Misc/DateTime.h, строка 602 · function

```
FDateTime FDateTime::FromJulianDay(double JulianDay)
```

AST · строки 602–605

```
604 Возвращает FDateTime((int64)((JulianDay - 1721425.5) * ETimespan::TicksPerDay))
```

<a id="sym-1225178"></a>

## FDateTime::FromUnixTimestamp

Source/Runtime/Core/Public/Misc/DateTime.h, строка 614 · function

```
FDateTime FDateTime::FromUnixTimestamp(int64 UnixTime)
```

AST · строки 614–617

```
616 Возвращает FDateTime(1970, 1, 1) + FTimespan(UnixTime * ETimespan::TicksPerSecond)
```

<a id="sym-1225179"></a>

## FDateTime::FromUnixTimestampDecimal

Source/Runtime/Core/Public/Misc/DateTime.h, строка 626 · function

```
FDateTime FDateTime::FromUnixTimestampDecimal(double UnixTime)
```

AST · строки 626–629

```
628 Возвращает FDateTime(1970, 1, 1) + FTimespan(int64(UnixTime * ETimespan::TicksPerSecond))
```

<a id="sym-1225180"></a>

## FDateTime::IsLeapYear

Source/Runtime/Core/Public/Misc/DateTime.h, строка 641 · prototype

```
bool FDateTime::IsLeapYear(int32 Year)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199364)

Комментарий исходника

```
Checks whether the given year is a leap year.

A leap year is a year containing one additional day in order to keep the calendar synchronized
with the astronomical year. All years divisible by 4, but not divisible by 100 - except if they
are also divisible by 400 - are leap years.

@param Year The year to check.
@return true if the year is a leap year, false otherwise.
```

<a id="sym-1225181"></a>

## FDateTime::MaxValue

Source/Runtime/Core/Public/Misc/DateTime.h, строка 650 · function

```
FDateTime FDateTime::MaxValue()
```

Возвращает результат FDateTime с аргументами 3652059 * ETimespan::TicksPerDay - 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 650–653

```
652 Возвращает FDateTime(3652059 * ETimespan::TicksPerDay - 1)
```

<a id="sym-1225182"></a>

## FDateTime::MinValue

Source/Runtime/Core/Public/Misc/DateTime.h, строка 662 · function

```
FDateTime FDateTime::MinValue()
```

Возвращает результат FDateTime с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 662–665

```
664 Возвращает FDateTime(0)
```

<a id="sym-1225183"></a>

## FDateTime::Now

Source/Runtime/Core/Public/Misc/DateTime.h, строка 677 · prototype

```
FDateTime FDateTime::Now()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199365)

Комментарий исходника

```
Gets the local date and time on this computer.

This method takes into account the local computer's time zone and daylight saving
settings. For time zone independent time comparisons, and when comparing times
between different computers, please use UtcNow() instead.

@return Current date and time.
@see Today, UtcNow
```

<a id="sym-1225184"></a>

## FDateTime::Parse

Source/Runtime/Core/Public/Misc/DateTime.h, строка 690 · prototype

```
bool FDateTime::Parse(const FString & DateTimeString,FDateTime & OutDateTime)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199366)

Комментарий исходника

```
Converts a string to a date and time.

Currently, the string must be in the format written by either FDateTime.ToString() or
FTimeStamp.TimestampToFString(). Other formats are not supported at this time.

@param DateTimeString The string to convert.
@param OutDateTime Will contain the parsed date and time.
@return true if the string was converted successfully, false otherwise.
@see ParseHttpDate, ParseIso8601, ToString
```

<a id="sym-1225185"></a>

## FDateTime::ParseHttpDate

Source/Runtime/Core/Public/Misc/DateTime.h, строка 713 · prototype

```
bool FDateTime::ParseHttpDate(const FString & HttpDate,FDateTime & OutDateTime)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199367)

Комментарий исходника

```
Parses a date string in HTTP-date format (rfc1123-date | rfc850-date | asctime-date)
https://www.w3.org/Protocols/rfc2616/rfc2616-sec3.html#sec3.3.1

HTTP-date    = rfc1123-date | rfc850-date | asctime-date
rfc1123-date = wkday "," SP date1 SP time SP "GMT"
rfc850-date  = weekday "," SP date2 SP time SP "GMT"
asctime-date = wkday SP date3 SP time SP 4DIGIT
date1        = 2DIGIT SP month SP 4DIGIT ; day month year (e.g., 02 Jun 1982)
date2        = 2DIGIT "-" month "-" 2DIGIT ; day-month-year (e.g., 02-Jun-82)
date3        = month SP (2DIGIT | (SP 1DIGIT)) ; month day (e.g., Jun  2)
time         = 2DIGIT ":" 2DIGIT ":" 2DIGIT ; 00:00:00 - 23:59:59
wkday        = "Mon" | "Tue" | "Wed" | "Thu" | "Fri" | "Sat" | "Sun"
weekday      = "Monday" | "Tuesday" | "Wednesday" | "Thursday" | "Friday" | "Saturday" | "Sunday"
month        = "Jan" | "Feb" | "Mar" | "Apr" | "May" | "Jun" | "Jul" | "Aug" | "Sep" | "Oct" | "Nov" | "Dec"

@param HttpDate The string to be parsed
@param OutDateTime FDateTime object (assumes UTC) corresponding to the input string.
@return true if the string was converted successfully, false otherwise.
@see Parse, ToHttpDate, ParseIso8601
```

<a id="sym-1225186"></a>

## FDateTime::ParseIso8601

Source/Runtime/Core/Public/Misc/DateTime.h, строка 723 · prototype

```
bool FDateTime::ParseIso8601(const TCHAR * DateTimeString,FDateTime & OutDateTime)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199375)

Комментарий исходника

```
Parses a date string in ISO-8601 format.

@param DateTimeString The string to be parsed
@param OutDateTime FDateTime object (in UTC) corresponding to the input string (which may have been in any timezone).
@return true if the string was converted successfully, false otherwise.
@see Parse, ParseHttpDate, ToIso8601
```

<a id="sym-1225187"></a>

## FDateTime::Today

Source/Runtime/Core/Public/Misc/DateTime.h, строка 733 · function

```
FDateTime FDateTime::Today()
```

AST · строки 733–736

```
735 Возвращает Now().GetDate()
```

<a id="sym-1225188"></a>

## FDateTime::UtcNow

Source/Runtime/Core/Public/Misc/DateTime.h, строка 756 · prototype

```
FDateTime FDateTime::UtcNow()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199379)

Комментарий исходника

```
Gets the UTC date and time on this computer.

This method returns the Coordinated Universal Time (UTC), which does not take the
local computer's time zone and daylight savings settings into account. It should be
used when comparing dates and times that should be independent of the user's locale.
To get the date and time in the current locale, use Now() instead.

This method will use an estimate if USE_ESTIMATED_UTCNOW is 1. To calculate the 
estimate it will initialize a base reference time and keep track of the offset from 
that time with FPlatformTime::Cycles64().  
This is appropriate for platforms whose implementations of FPlatformTime::UtcTime 
are expensive.  To use, enable bUseEstimatedUtcNow in TargetRules.  The rebase time
is stored in time.EstimatedUtcNowRebaseTimeSeconds (default setting is 600 seconds).

@return Current date and time.
@see Now
```

<a id="sym-1225189"></a>

## FDateTime::Validate

Source/Runtime/Core/Public/Misc/DateTime.h, строка 772 · prototype

```
bool FDateTime::Validate(int32 Year,int32 Month,int32 Day,int32 Hour,int32 Minute,int32 Second,int32 Millisecond)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199380)

Комментарий исходника

```
Validates the given components of a date and time value.

The allow ranges for the components are:
	Year: 1 - 9999
	Month: 1 - 12
	Day: 1 - DaysInMonth(Month)
	Hour: 0 - 23
	Minute: 0 - 59
	Second: 0 - 59
	Millisecond: 0 - 999

@return true if the components are valid, false otherwise.
```

<a id="sym-1225190"></a>

## operator <<

Source/Runtime/Core/Public/Misc/DateTime.h, строка 783 · function

```
FArchive & operator <<(FArchive & Ar,FDateTime & DateTime)
```

Границы Ctags · строки 783–786

```
785 Возвращает Ar << DateTime.Ticks
```

<a id="sym-1225191"></a>

## operator <<

Source/Runtime/Core/Public/Misc/DateTime.h, строка 794 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FDateTime & DateTime)
```

AST · строки 794–797

```
796 Возвращает Slot << DateTime.Ticks
```

<a id="sym-1225192"></a>

## GetTypeHash

Source/Runtime/Core/Public/Misc/DateTime.h, строка 805 · function

```
uint32 GetTypeHash(const FDateTime & DateTime)
```

Возвращает результат GetTypeHash с аргументами DateTime.Ticks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–808

```
807 Возвращает GetTypeHash(DateTime.Ticks)
```

<a id="sym-1225193"></a>

## FDefaultValueHelper::TS

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 20 · prototype

```
TCHAR FDefaultValueHelper::TS(const TCHAR * Sign)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199385)

Комментарий исходника

```
Something like TEXT macro for chars is needed
```

<a id="sym-1225194"></a>

## FDefaultValueHelper::IsWhitespace

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 22 · prototype

```
bool FDefaultValueHelper::IsWhitespace(TCHAR Char)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199386)

<a id="sym-1225195"></a>

## FDefaultValueHelper::Trim

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 28 · prototype

```
bool FDefaultValueHelper::Trim(int32 & Pos,const FString & Source)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199387)

Комментарий исходника

```
advances Pos to first non-whitespace symbol
returns if some non-Whitespace sign remains in string
```

<a id="sym-1225196"></a>

## FDefaultValueHelper::StartOf

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 31 · prototype

```
const TCHAR * FDefaultValueHelper::StartOf(const FString & Source)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199384)

Комментарий исходника

```
returns address of the first char in the string
```

<a id="sym-1225197"></a>

## FDefaultValueHelper::EndOf

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 34 · prototype

```
const TCHAR * FDefaultValueHelper::EndOf(const FString & Source)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199383)

Комментарий исходника

```
returns address of the last (empty) char in the string
```

<a id="sym-1225198"></a>

## FDefaultValueHelper::Trim

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 40 · prototype

```
bool FDefaultValueHelper::Trim(const TCHAR * & Start,const TCHAR * End)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199388)

Комментарий исходника

```
advances Pos to first non-whitespace symbol
returns if some non-Whitespace sign remains in string
```

<a id="sym-1225199"></a>

## FDefaultValueHelper::IsStringValidFloat

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 46 · prototype

```
bool FDefaultValueHelper::IsStringValidFloat(const TCHAR * Start,const TCHAR * End)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199395)

Комментарий исходника

```
@param Start - address of the first symbol of the checked string
 @param End - address of the first symbol after of the checked string (also address of the terminating empty symbol)
```

<a id="sym-1225200"></a>

## FDefaultValueHelper::IsStringValidInteger

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 49 · prototype

```
bool FDefaultValueHelper::IsStringValidInteger(const TCHAR * Start,const TCHAR * End,int32 & OutBase)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199392)

Комментарий исходника

```
return if the string can be parse to an int. OutBase is the base of the integer (8, 10, 16)
```

<a id="sym-1225201"></a>

## FDefaultValueHelper::IsStringValidInteger

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 50 · prototype

```
bool FDefaultValueHelper::IsStringValidInteger(const TCHAR * Start,const TCHAR * End)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199393)

<a id="sym-1225202"></a>

## FDefaultValueHelper::GetUnqualifiedEnumValue

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 54 · prototype

```
FString FDefaultValueHelper::GetUnqualifiedEnumValue(const FString & Source)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199389)

<a id="sym-1225203"></a>

## FDefaultValueHelper::HasWhitespaces

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 56 · prototype

```
bool FDefaultValueHelper::HasWhitespaces(const FString & Source)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199390)

<a id="sym-1225204"></a>

## FDefaultValueHelper::RemoveWhitespaces

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 58 · prototype

```
FString FDefaultValueHelper::RemoveWhitespaces(const FString & Source)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199382)

<a id="sym-1225205"></a>

## FDefaultValueHelper::GetParameters

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 61 · prototype

```
bool FDefaultValueHelper::GetParameters(const FString & Source,const FString & TypeName,FString & OutForm)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199391)

Комментарий исходника

```
Shell parameters list: " TypeName ( A a, B b ) " -> "A a, B b"
```

<a id="sym-1225206"></a>

## FDefaultValueHelper::Is

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 64 · prototype

```
bool FDefaultValueHelper::Is(const FString & Source,const TCHAR * CompareStr)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199381)

Комментарий исходника

```
returns if given strings are equal, ignores initial and final white spaces in Source
```

<a id="sym-1225207"></a>

## FDefaultValueHelper::StringFromCppString

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 70 · prototype

```
bool FDefaultValueHelper::StringFromCppString(const FString & Source,const FString & TypeName,FString & OutForm)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199400)

Комментарий исходника

```
source forms:	TypeName( TEXT ("ABC") ), TEXT("ABC"), TypeName("ABC"), "ABC"
output form:		ABC
```

<a id="sym-1225208"></a>

## FDefaultValueHelper::IsStringValidInteger

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 76 · prototype

```
bool FDefaultValueHelper::IsStringValidInteger(const FString & Source)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199394)

Комментарий исходника

```
Following functions accept c++ style representations of numbers.
 e.g. 13.5e-2f for float or -0x123 for int
```

<a id="sym-1225209"></a>

## FDefaultValueHelper::IsStringValidFloat

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 78 · prototype

```
bool FDefaultValueHelper::IsStringValidFloat(const FString & Source)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199396)

<a id="sym-1225210"></a>

## FDefaultValueHelper::IsStringValidVector

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 81 · prototype

```
bool FDefaultValueHelper::IsStringValidVector(const FString & Source)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199397)

Комментарий исходника

```
accepted form: " %f, %f, %f"
```

<a id="sym-1225211"></a>

## FDefaultValueHelper::IsStringValidRotator

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 84 · prototype

```
bool FDefaultValueHelper::IsStringValidRotator(const FString & Source)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199398)

Комментарий исходника

```
accepted form: " %f, %f, %f"
```

<a id="sym-1225212"></a>

## FDefaultValueHelper::IsStringValidLinearColor

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 87 · prototype

```
bool FDefaultValueHelper::IsStringValidLinearColor(const FString & Source)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199399)

Комментарий исходника

```
accepted form: " %f, %f, %f " or " %f, %f, %f, %f " (alpha is optional)
```

<a id="sym-1225213"></a>

## FDefaultValueHelper::ParseInt

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 98 · function

```
UE_REWRITE bool FDefaultValueHelper::ParseInt(const FString & Source,int32 & OutVal)
```

Возвращает результат ParseInt с аргументами *Source, OutVal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает ParseInt(*Source, OutVal)
```

<a id="sym-1225214"></a>

## FDefaultValueHelper::ParseInt

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 102 · prototype

```
bool FDefaultValueHelper::ParseInt(const TCHAR * Source,int32 & OutVal)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199409)

<a id="sym-1225215"></a>

## FDefaultValueHelper::ParseBool

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 113 · prototype

```
bool FDefaultValueHelper::ParseBool(const FString & Source,bool & OutVal)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199410)

Комментарий исходника

```
Converts a string into a bool.
Accepted form: "true" or "false" or "1" or "0"

@param Source the input string to try to convert
@param OutVal the output boolean

@return true if the conversion happened, false otherwise
```

<a id="sym-1225216"></a>

## FDefaultValueHelper::ParseInt64

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 123 · prototype

```
bool FDefaultValueHelper::ParseInt64(const FString & Source,int64 & OutVal)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199411)

Комментарий исходника

```
Converts a string into a int64.

@param Source the input string to try to convert
@param OutVal the output integer

@return true if the conversion happened, false otherwise
```

<a id="sym-1225217"></a>

## FDefaultValueHelper::ParseFloat

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 133 · prototype

```
bool FDefaultValueHelper::ParseFloat(const FString & Source,float & OutVal)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199412)

Комментарий исходника

```
Converts a string into a float.

@param Source the input string to try to convert
@param OutVal the output float

@return true if the conversion happened, false otherwise
```

<a id="sym-1225218"></a>

## FDefaultValueHelper::ParseDouble

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 143 · prototype

```
bool FDefaultValueHelper::ParseDouble(const FString & Source,double & OutVal)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199413)

Комментарий исходника

```
Converts a string into a double.

@param Source the input string to try to convert
@param OutVal the output double

@return true if the conversion happened, false otherwise
```

<a id="sym-1225219"></a>

## FDefaultValueHelper::ParseVector

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 153 · prototype

```
bool FDefaultValueHelper::ParseVector(const FString & Source,FVector3f & OutVal)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199401)

Комментарий исходника

```
Converts a string into a FVector. Accepted form: " %f, %f, %f "

@param Source the input string to try to convert
@param OutVal the output vector

@return true if the conversion happened, false otherwise
```

<a id="sym-1225220"></a>

## FDefaultValueHelper::ParseVector

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 154 · prototype

```
bool FDefaultValueHelper::ParseVector(const FString & Source,FVector3d & OutVal)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199402)

<a id="sym-1225221"></a>

## FDefaultValueHelper::ParseVector2D

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 164 · prototype

```
bool FDefaultValueHelper::ParseVector2D(const FString & Source,FVector2f & OutVal)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199403)

Комментарий исходника

```
Converts a string into a FVector. Accepted form: " %f, %f "

@param Source the input string to try to convert
@param OutVal the output vector2D

@return true if the conversion happened, false otherwise
```

<a id="sym-1225222"></a>

## FDefaultValueHelper::ParseVector2D

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 165 · prototype

```
bool FDefaultValueHelper::ParseVector2D(const FString & Source,FVector2d & OutVal)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199404)

<a id="sym-1225223"></a>

## FDefaultValueHelper::ParseVector4

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 175 · prototype

```
bool FDefaultValueHelper::ParseVector4(const FString & Source,FVector4f & OutVal)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199405)

Комментарий исходника

```
Converts a string into a FVector4. Accepted form: " %f, %f, %f, %f "

@param Source the input string to try to convert
@param OutVal the output vector4

@return true if the conversion happened, false otherwise
```

<a id="sym-1225224"></a>

## FDefaultValueHelper::ParseVector4

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 176 · prototype

```
bool FDefaultValueHelper::ParseVector4(const FString & Source,FVector4d & OutVal)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199406)

<a id="sym-1225225"></a>

## FDefaultValueHelper::ParseRotator

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 186 · prototype

```
bool FDefaultValueHelper::ParseRotator(const FString & Source,FRotator3f & OutVal)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199407)

Комментарий исходника

```
Converts a string into a FRotator. Accepted form: " %f, %f, %f "

@param Source the input string to try to convert
@param OutVal the output rotator

@return true if the conversion happened, false otherwise
```

<a id="sym-1225226"></a>

## FDefaultValueHelper::ParseRotator

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 187 · prototype

```
bool FDefaultValueHelper::ParseRotator(const FString & Source,FRotator3d & OutVal)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199408)

<a id="sym-1225227"></a>

## FDefaultValueHelper::ParseLinearColor

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 198 · prototype

```
bool FDefaultValueHelper::ParseLinearColor(const FString & Source,FLinearColor & OutVal)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199414)

Комментарий исходника

```
Converts a string into a FLinearColor. 
Accepted forms: " %f, %f, %f " or " %f, %f, %f, %f " (alpha is optional).

@param Source the input string to try to convert
@param OutVal the output color

@return true if the conversion happened, false otherwise
```

<a id="sym-1225228"></a>

## FDefaultValueHelper::ParseColor

Source/Runtime/Core/Public/Misc/DefaultValueHelper.h, строка 209 · prototype

```
bool FDefaultValueHelper::ParseColor(const FString & Source,FColor & OutVal)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199415)

Комментарий исходника

```
Converts a string into a FLinearColor. 
Accepted forms: " %d, %d, %d " or " %d, %d, %d, %d " (alpha is optional).

@param Source the input string to try to convert
@param OutVal the output color

@return true if the conversion happened, false otherwise
```

<a id="sym-1225229"></a>

## UE::Core::Private::TPrivateAccess::TPrivateAccess

Source/Runtime/Core/Public/Misc/DefinePrivateMemberPtr.h, строка 13 · function

```
UE::Core::Private::TPrivateAccess::TPrivateAccess()
```

AST · строки 13–16

```
15 Записывает в *Storage значение PtrToMember
```

<a id="sym-1225230"></a>

## FDelayedAutoRegisterHelper::FDelayedAutoRegisterHelper

Source/Runtime/Core/Public/Misc/DelayedAutoRegister.h, строка 34 · prototype

```
FDelayedAutoRegisterHelper::FDelayedAutoRegisterHelper(EDelayedRegisterRunPhase RunPhase,TFunction<void ()> RegistrationFunction,const bool bRerunOnLiveCodingReload=false)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199419)

<a id="sym-1225231"></a>

## FDelayedAutoRegisterHelper::FDelayedAutoRegisterHelper

Source/Runtime/Core/Public/Misc/DelayedAutoRegister.h, строка 37 · prototype

```
FDelayedAutoRegisterHelper::FDelayedAutoRegisterHelper(EDelayedRegisterRunPhase RunPhase,TFunction<void (const EDelayedRegisterRunPhase)> RegistrationFunction,const bool bRerunOnLiveCodingReload=false)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199420)

Комментарий исходника

```
Overload that provides the phase being registered at the time the function is called.
```

<a id="sym-1225232"></a>

## FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates

Source/Runtime/Core/Public/Misc/DelayedAutoRegister.h, строка 39 · prototype

```
void FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase RunPhase)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199422)

<a id="sym-1225233"></a>

## TDelegateFilter::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Core/Public/Misc/DelegateFilter.h, строка 20 · prototype

```
TDelegateFilter::DECLARE_DELEGATE_RetVal_OneParam(bool,FPredicate,ItemType)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FPredicate,ItemType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1225234"></a>

## TDelegateFilter::TDelegateFilter

Source/Runtime/Core/Public/Misc/DelegateFilter.h, строка 27 · function

```
TDelegateFilter::TDelegateFilter(FPredicate InPredicate)
```

AST · строки 27–31

```
28 Инициализирует — : Predicate( InPredicate )
30 Вызывает check( Predicate.IsBound() )
```

<a id="sym-1225235"></a>

## TDelegateFilter::DECLARE_DERIVED_EVENT

Source/Runtime/Core/Public/Misc/DelegateFilter.h, строка 33 · prototype

```
TDelegateFilter::DECLARE_DERIVED_EVENT(TDelegateFilter,IFilter<ItemType>::FChangedEvent,FChangedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1225236"></a>

## TDelegateFilter::OnChanged

Source/Runtime/Core/Public/Misc/DelegateFilter.h, строка 34 · function

```
FChangedEvent & TDelegateFilter::OnChanged()
```

Границы Ctags · строки 34–34

```
34 Возвращает ChangedEvent
```

<a id="sym-1225237"></a>

## TDelegateFilter::PassesFilter

Source/Runtime/Core/Public/Misc/DelegateFilter.h, строка 42 · function

```
bool TDelegateFilter::PassesFilter(ItemType InItem) const
```

Возвращает результат Predicate.Execute с аргументами  InItem . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Predicate.Execute( InItem )
```

<a id="sym-1225238"></a>

## TDelegateFilter::BroadcastChanged

Source/Runtime/Core/Public/Misc/DelegateFilter.h, строка 48 · function

```
void TDelegateFilter::BroadcastChanged()
```

Передаёт управление ChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-1225239"></a>

## FEmbeddedDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 37 · prototype

```
FEmbeddedDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FEmbeddedCommunicationParamsDelegate,const FEmbeddedCallParamsHelper &)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FEmbeddedCommunicationParamsDelegate,const FEmbeddedCallParamsHelper &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1225240"></a>

## FEmbeddedDelegates::GetNativeToEmbeddedParamsDelegateForSubsystem

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 40 · prototype

```
FEmbeddedCommunicationParamsDelegate & FEmbeddedDelegates::GetNativeToEmbeddedParamsDelegateForSubsystem(FName SubsystemName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199424)

Комментарий исходника

```
calling in from native wrapper to engine
```

<a id="sym-1225241"></a>

## FEmbeddedDelegates::GetEmbeddedToNativeParamsDelegateForSubsystem

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 43 · prototype

```
FEmbeddedCommunicationParamsDelegate & FEmbeddedDelegates::GetEmbeddedToNativeParamsDelegateForSubsystem(FName SubsystemName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199425)

Комментарий исходника

```
calling out from engine to native wrapper
```

<a id="sym-1225242"></a>

## FEmbeddedDelegates::IsEmbeddedSubsystemAvailable

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 46 · prototype

```
bool FEmbeddedDelegates::IsEmbeddedSubsystemAvailable(FName SubsystemName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199426)

Комментарий исходника

```
returns true if NativeToEmbedded delegate for subsystem exists
```

<a id="sym-1225243"></a>

## FEmbeddedDelegates::SetNamedObject

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 52 · prototype

```
void FEmbeddedDelegates::SetNamedObject(const FString & Name,void * Object)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199427)

Комментарий исходника

```
get/set an object by name, thread safe
```

<a id="sym-1225244"></a>

## FEmbeddedDelegates::GetNamedObject

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 53 · prototype

```
void * FEmbeddedDelegates::GetNamedObject(const FString & Name)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199428)

<a id="sym-1225245"></a>

## FEmbeddedDelegates::FEmbeddedDelegates

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 58 · function

```
FEmbeddedDelegates::FEmbeddedDelegates()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1225246"></a>

## FEmbeddedCommunication::Init

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 75 · prototype

```
void FEmbeddedCommunication::Init()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199430)

Комментарий исходника

```
called early in UE lifecycle - RunOnGameThread can be called before this is called
```

<a id="sym-1225247"></a>

## FEmbeddedCommunication::ForceTick

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 78 · prototype

```
void FEmbeddedCommunication::ForceTick(int ID,float MinTimeSlice=0.1f,float MaxTimeSlice=0.5f)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199431)

Комментарий исходника

```
force some ticking to happen - used to process messages during otherwise blocking operations like boot
```

<a id="sym-1225248"></a>

## FEmbeddedCommunication::RunOnGameThread

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 81 · prototype

```
void FEmbeddedCommunication::RunOnGameThread(int Priority,TFunction<void ()> Lambda)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199443)

Комментарий исходника

```
queue up a function to call on game thread
```

<a id="sym-1225249"></a>

## FEmbeddedCommunication::WakeGameThread

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 84 · prototype

```
void FEmbeddedCommunication::WakeGameThread()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199444)

Комментарий исходника

```
wake up the game thread to process something put onto the game thread
```

<a id="sym-1225250"></a>

## FEmbeddedCommunication::TickGameThread

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 87 · prototype

```
bool FEmbeddedCommunication::TickGameThread(float DeltaTime)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199445)

Комментарий исходника

```
called from game thread to pull off
```

<a id="sym-1225251"></a>

## FEmbeddedCommunication::KeepAwake

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 91 · prototype

```
void FEmbeddedCommunication::KeepAwake(FName Requester,bool bNeedsRendering)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199432)

Комментарий исходника

```
tell UE to stay awake (or allow it to sleep when nothing to do). Repeated calls with the same Requester are
allowed, but bNeedsRendering must match
```

<a id="sym-1225252"></a>

## FEmbeddedCommunication::AllowSleep

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 92 · prototype

```
void FEmbeddedCommunication::AllowSleep(FName Requester)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199433)

<a id="sym-1225253"></a>

## FEmbeddedCommunication::UELogFatal

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 94 · prototype

```
void FEmbeddedCommunication::UELogFatal(const TCHAR * String)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199435)

<a id="sym-1225254"></a>

## FEmbeddedCommunication::UELogError

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 95 · prototype

```
void FEmbeddedCommunication::UELogError(const TCHAR * String)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199436)

<a id="sym-1225255"></a>

## FEmbeddedCommunication::UELogWarning

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 96 · prototype

```
void FEmbeddedCommunication::UELogWarning(const TCHAR * String)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199437)

<a id="sym-1225256"></a>

## FEmbeddedCommunication::UELogDisplay

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 97 · prototype

```
void FEmbeddedCommunication::UELogDisplay(const TCHAR * String)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199438)

<a id="sym-1225257"></a>

## FEmbeddedCommunication::UELogLog

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 98 · prototype

```
void FEmbeddedCommunication::UELogLog(const TCHAR * String)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199439)

<a id="sym-1225258"></a>

## FEmbeddedCommunication::UELogVerbose

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 99 · prototype

```
void FEmbeddedCommunication::UELogVerbose(const TCHAR * String)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199440)

<a id="sym-1225259"></a>

## FEmbeddedCommunication::IsAwakeForTicking

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 101 · prototype

```
bool FEmbeddedCommunication::IsAwakeForTicking()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199441)

<a id="sym-1225260"></a>

## FEmbeddedCommunication::IsAwakeForRendering

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 102 · prototype

```
bool FEmbeddedCommunication::IsAwakeForRendering()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199442)

<a id="sym-1225261"></a>

## FEmbeddedCommunication::GetDebugInfo

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 104 · prototype

```
FString FEmbeddedCommunication::GetDebugInfo()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199446)

<a id="sym-1225262"></a>

## FEmbeddedKeepAwake::FEmbeddedKeepAwake

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 115 · function

```
FEmbeddedKeepAwake::FEmbeddedKeepAwake(FName InRequester,bool bInNeedsRendering)
```

AST · строки 115–120

```
116 Инициализирует — : Requester(InRequester) , bNeedsRendering(bInNeedsRendering)
119 Вызывает FEmbeddedCommunication::KeepAwake(Requester, bNeedsRendering)
```

<a id="sym-1225263"></a>

## FEmbeddedKeepAwake::FEmbeddedKeepAwake

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 122 · function

```
FEmbeddedKeepAwake::FEmbeddedKeepAwake(const FEmbeddedKeepAwake & Other)
```

AST · строки 122–131

```
123 Инициализирует — : Requester(Other.Requester) , bNeedsRendering(Other.bNeedsRendering) , bIsValid(Other.bIsValid)
127 Если (bIsValid)
129   Вызывает FEmbeddedCommunication::KeepAwake(Requester, bNeedsRendering)
```

<a id="sym-1225264"></a>

## FEmbeddedKeepAwake::FEmbeddedKeepAwake

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 133 · function

```
FEmbeddedKeepAwake::FEmbeddedKeepAwake(FEmbeddedKeepAwake && Other)
```

AST · строки 133–142

```
135 Записывает в Requester значение Other.Requester
136 Записывает в bNeedsRendering значение Other.bNeedsRendering
137 Записывает в bIsValid значение Other.bIsValid
139 Записывает в Other.Requester значение NAME_None
140 Записывает в Other.bNeedsRendering значение false
141 Записывает в Other.bIsValid значение false
```

<a id="sym-1225265"></a>

## FEmbeddedKeepAwake::~FEmbeddedKeepAwake

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 144 · function

```
FEmbeddedKeepAwake::~FEmbeddedKeepAwake()
```

AST · строки 144–150

```
146 Если (bIsValid)
148   Вызывает FEmbeddedCommunication::AllowSleep(Requester)
```

<a id="sym-1225266"></a>

## FEmbeddedKeepAwake::operator =

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 152 · function

```
FEmbeddedKeepAwake & FEmbeddedKeepAwake::operator =(const FEmbeddedKeepAwake & Other)
```

Границы Ctags · строки 152–171

```
154 Объявляет — bool bOldIsValid = bIsValid;
155 Объявляет — FName OldRequester = Requester;
157 Записывает в Requester значение Other.Requester
158 Записывает в bNeedsRendering значение Other.bNeedsRendering
159 Записывает в bIsValid значение Other.bIsValid
160 Если (bIsValid)
162   Вызывает FEmbeddedCommunication::KeepAwake(Requester, bNeedsRendering)
165 Если (bOldIsValid)
167   Вызывает FEmbeddedCommunication::AllowSleep(OldRequester)
170 Возвращает *this
```

<a id="sym-1225267"></a>

## FEmbeddedKeepAwake::operator =

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 173 · function

```
FEmbeddedKeepAwake & FEmbeddedKeepAwake::operator =(FEmbeddedKeepAwake && Other)
```

Границы Ctags · строки 173–188

```
175 Если (bIsValid)
177   Вызывает FEmbeddedCommunication::AllowSleep(Requester)
180 Записывает в Requester значение Other.Requester
181 Записывает в bNeedsRendering значение Other.bNeedsRendering
182 Записывает в bIsValid значение Other.bIsValid
184 Записывает в Other.Requester значение NAME_None
185 Записывает в Other.bNeedsRendering значение false
186 Записывает в Other.bIsValid значение false
187 Возвращает *this
```

<a id="sym-1225268"></a>

## FEmbeddedKeepAwake::GetNeedsRendering

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 190 · function

```
bool FEmbeddedKeepAwake::GetNeedsRendering() const
```

AST · строки 190–190

```
190 Возвращает bNeedsRendering
```

<a id="sym-1225269"></a>

## FEmbeddedKeepAwake::GetRequester

Source/Runtime/Core/Public/Misc/EmbeddedCommunication.h, строка 191 · function

```
FName FEmbeddedKeepAwake::GetRequester() const
```

AST · строки 191–191

```
191 Возвращает Requester
```

<a id="sym-1225270"></a>

## FEngineBuildSettings::IsPerforceBuild

Source/Runtime/Core/Public/Misc/EngineBuildSettings.h, строка 15 · prototype

```
bool FEngineBuildSettings::IsPerforceBuild()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199455)

Комментарий исходника

```
@return True if the build was gotten from perforce
```

<a id="sym-1225271"></a>

## FEngineBuildSettings::IsInternalBuild

Source/Runtime/Core/Public/Misc/EngineBuildSettings.h, строка 20 · prototype

```
bool FEngineBuildSettings::IsInternalBuild()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199454)

Комментарий исходника

```
@return True if the build is for internal projects only
```

<a id="sym-1225272"></a>

## FEngineBuildSettings::IsSourceDistribution

Source/Runtime/Core/Public/Misc/EngineBuildSettings.h, строка 25 · prototype

```
bool FEngineBuildSettings::IsSourceDistribution()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199456)

Комментарий исходника

```
@return True if the current installation is a source distribution.
```

<a id="sym-1225273"></a>

## FEngineBuildSettings::IsSourceDistribution

Source/Runtime/Core/Public/Misc/EngineBuildSettings.h, строка 30 · prototype

```
bool FEngineBuildSettings::IsSourceDistribution(const FString & RootDir)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199457)

Комментарий исходника

```
@return True if a given engine distribution contains source (as opposed to, say, Launcher builds)
```

<a id="sym-1225274"></a>

## FEngineNetworkCustomVersion::FEngineNetworkCustomVersion

Source/Runtime/Core/Public/Misc/EngineNetworkCustomVersion.h, строка 69 · prototype

```
FEngineNetworkCustomVersion::FEngineNetworkCustomVersion()
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1225275"></a>

## FGameNetworkCustomVersion::FGameNetworkCustomVersion

Source/Runtime/Core/Public/Misc/EngineNetworkCustomVersion.h, строка 87 · prototype

```
FGameNetworkCustomVersion::FGameNetworkCustomVersion()
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1225276"></a>

## FEngineVersion::FEngineVersion

Source/Runtime/Core/Public/Misc/EngineVersion.h, строка 16 · prototype

```
FEngineVersion::FEngineVersion()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225277"></a>

## FEngineVersion::FEngineVersion

Source/Runtime/Core/Public/Misc/EngineVersion.h, строка 19 · prototype

```
FEngineVersion::FEngineVersion(uint16 InMajor,uint16 InMinor,uint16 InPatch,uint32 InChangelist,const FString & InBranch)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199465)

Комментарий исходника

```
Constructs a version from the given components.
```

<a id="sym-1225278"></a>

## FEngineVersion::Set

Source/Runtime/Core/Public/Misc/EngineVersion.h, строка 22 · prototype

```
void FEngineVersion::Set(uint16 InMajor,uint16 InMinor,uint16 InPatch,uint32 InChangelist,const FString & InBranch)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199466)

Комментарий исходника

```
Sets the version to the given values.
```

<a id="sym-1225279"></a>

## FEngineVersion::Empty

Source/Runtime/Core/Public/Misc/EngineVersion.h, строка 25 · prototype

```
void FEngineVersion::Empty()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199467)

Комментарий исходника

```
Clears the object.
```

<a id="sym-1225280"></a>

## FEngineVersion::ExactMatch

Source/Runtime/Core/Public/Misc/EngineVersion.h, строка 28 · prototype

```
bool FEngineVersion::ExactMatch(const FEngineVersion & Other) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199468)

Комментарий исходника

```
Checks whether this engine version is an exact match for another engine version
```

<a id="sym-1225281"></a>

## FEngineVersion::IsCompatibleWith

Source/Runtime/Core/Public/Misc/EngineVersion.h, строка 31 · prototype

```
bool FEngineVersion::IsCompatibleWith(const FEngineVersionBase & Other) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199469)

Комментарий исходника

```
Checks compatibility with another version object.
```

<a id="sym-1225282"></a>

## FEngineVersion::ToString

Source/Runtime/Core/Public/Misc/EngineVersion.h, строка 34 · prototype

```
FString FEngineVersion::ToString(EVersionComponent LastComponent=EVersionComponent::Branch) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199470)

Комментарий исходника

```
Generates a version string
```

<a id="sym-1225283"></a>

## FEngineVersion::Parse

Source/Runtime/Core/Public/Misc/EngineVersion.h, строка 37 · prototype

```
bool FEngineVersion::Parse(const FString & Text,FEngineVersion & OutVersion)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199471)

Комментарий исходника

```
Parses a version object from a string. Returns true on success.
```

<a id="sym-1225284"></a>

## FEngineVersion::Current

Source/Runtime/Core/Public/Misc/EngineVersion.h, строка 40 · prototype

```
const FEngineVersion & FEngineVersion::Current()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199473)

Комментарий исходника

```
Gets the current engine version
```

<a id="sym-1225285"></a>

## FEngineVersion::CompatibleWith

Source/Runtime/Core/Public/Misc/EngineVersion.h, строка 43 · prototype

```
const FEngineVersion & FEngineVersion::CompatibleWith()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199474)

Комментарий исходника

```
Gets the earliest version which this engine maintains strict API and package compatibility with
```

<a id="sym-1225286"></a>

## FEngineVersion::TearDown

Source/Runtime/Core/Public/Misc/EngineVersion.h, строка 46 · prototype

```
void FEngineVersion::TearDown()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199475)

Комментарий исходника

```
Clears the current and compatible-with engine versions
```

<a id="sym-1225287"></a>

## FEngineVersion::GetBranch

Source/Runtime/Core/Public/Misc/EngineVersion.h, строка 53 · function

```
const FString FEngineVersion::GetBranch() const
```

AST · строки 53–56

```
55 Возвращает Branch.Replace( TEXT( "+" ), TEXT( "/" ) )
```

<a id="sym-1225288"></a>

## FEngineVersion::GetBranchDescriptor

Source/Runtime/Core/Public/Misc/EngineVersion.h, строка 58 · prototype

```
const FString & FEngineVersion::GetBranchDescriptor() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199476)

<a id="sym-1225289"></a>

## FEngineVersionBase::FEngineVersionBase

Source/Runtime/Core/Public/Misc/EngineVersionBase.h, строка 33 · prototype

```
FEngineVersionBase::FEngineVersionBase()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225290"></a>

## FEngineVersionBase::FEngineVersionBase

Source/Runtime/Core/Public/Misc/EngineVersionBase.h, строка 36 · prototype

```
FEngineVersionBase::FEngineVersionBase(uint16 InMajor,uint16 InMinor,uint16 InPatch=0,uint32 InChangelist=0)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199458)

Комментарий исходника

```
Constructs a version from the given components.
```

<a id="sym-1225291"></a>

## FEngineVersionBase::GetChangelist

Source/Runtime/Core/Public/Misc/EngineVersionBase.h, строка 39 · prototype

```
uint32 FEngineVersionBase::GetChangelist() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199459)

Комментарий исходника

```
Returns the changelist number corresponding to this version.
```

<a id="sym-1225292"></a>

## FEngineVersionBase::GetMajor

Source/Runtime/Core/Public/Misc/EngineVersionBase.h, строка 42 · function

```
UE_FORCEINLINE_HINT uint16 FEngineVersionBase::GetMajor() const
```

AST · строки 42–45

```
44 Возвращает Major
```

<a id="sym-1225293"></a>

## FEngineVersionBase::GetMinor

Source/Runtime/Core/Public/Misc/EngineVersionBase.h, строка 48 · function

```
UE_FORCEINLINE_HINT uint16 FEngineVersionBase::GetMinor() const
```

AST · строки 48–51

```
50 Возвращает Minor
```

<a id="sym-1225294"></a>

## FEngineVersionBase::GetPatch

Source/Runtime/Core/Public/Misc/EngineVersionBase.h, строка 54 · function

```
UE_FORCEINLINE_HINT uint16 FEngineVersionBase::GetPatch() const
```

AST · строки 54–57

```
56 Возвращает Patch
```

<a id="sym-1225295"></a>

## FEngineVersionBase::IsLicenseeVersion

Source/Runtime/Core/Public/Misc/EngineVersionBase.h, строка 60 · prototype

```
bool FEngineVersionBase::IsLicenseeVersion() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199460)

Комментарий исходника

```
Checks if the changelist number represents licensee changelist number.
```

<a id="sym-1225296"></a>

## FEngineVersionBase::IsEmpty

Source/Runtime/Core/Public/Misc/EngineVersionBase.h, строка 63 · prototype

```
bool FEngineVersionBase::IsEmpty() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199461)

Комментарий исходника

```
Returns whether the current version is empty.
```

<a id="sym-1225297"></a>

## FEngineVersionBase::HasChangelist

Source/Runtime/Core/Public/Misc/EngineVersionBase.h, строка 66 · prototype

```
bool FEngineVersionBase::HasChangelist() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199462)

Комментарий исходника

```
Returns whether the engine version has a changelist component.
```

<a id="sym-1225298"></a>

## FEngineVersionBase::GetNewest

Source/Runtime/Core/Public/Misc/EngineVersionBase.h, строка 69 · prototype

```
EVersionComparison FEngineVersionBase::GetNewest(const FEngineVersionBase & First,const FEngineVersionBase & Second,EVersionComponent * OutComponent)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199463)

Комментарий исходника

```
Returns the newest of two versions, and the component at which they differ
```

<a id="sym-1225299"></a>

## FEngineVersionBase::EncodeLicenseeChangelist

Source/Runtime/Core/Public/Misc/EngineVersionBase.h, строка 72 · prototype

```
uint32 FEngineVersionBase::EncodeLicenseeChangelist(uint32 Changelist)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199464)

Комментарий исходника

```
Encodes a licensee changelist number (by setting the top bit)
```

<a id="sym-1225300"></a>

## EnumHasAllFlags

Source/Runtime/Core/Public/Misc/EnumClassFlags.h, строка 30 · function

```
UE_REWRITE bool EnumHasAllFlags(Enum Flags,Enum Contains)
```

AST · строки 30–34

```
32 Операция — using UnderlyingType = __underlying_type(Enum);
33 Возвращает ((UnderlyingType)Flags & (UnderlyingType)Contains) == (UnderlyingType)Contains
```

<a id="sym-1225301"></a>

## EnumHasAnyFlags

Source/Runtime/Core/Public/Misc/EnumClassFlags.h, строка 37 · function

```
UE_REWRITE bool EnumHasAnyFlags(Enum Flags,Enum Contains)
```

AST · строки 37–41

```
39 Операция — using UnderlyingType = __underlying_type(Enum);
40 Возвращает ((UnderlyingType)Flags & (UnderlyingType)Contains) != 0
```

<a id="sym-1225302"></a>

## EnumOnlyContainsFlags

Source/Runtime/Core/Public/Misc/EnumClassFlags.h, строка 57 · function

```
UE_REWRITE bool EnumOnlyContainsFlags(Enum Flags,Enum Contains)
```

Возвращает результат EnumHasAllFlags с аргументами Contains, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает EnumHasAllFlags(Contains, Flags)
```

<a id="sym-1225303"></a>

## EnumHasOneFlag

Source/Runtime/Core/Public/Misc/EnumClassFlags.h, строка 71 · function

```
UE_REWRITE bool EnumHasOneFlag(Enum Flags)
```

AST · строки 71–75

```
73 Операция — using UnderlyingType = __underlying_type(Enum);
74 Возвращает ((UnderlyingType)Flags != 0) && (((UnderlyingType)Flags & ((UnderlyingType)Flags - 1)) == 0)
```

<a id="sym-1225304"></a>

## EnumHasAnyOneFlag

Source/Runtime/Core/Public/Misc/EnumClassFlags.h, строка 86 · function

```
UE_REWRITE bool EnumHasAnyOneFlag(Enum Flags,Enum OneOfFlags)
```

AST · строки 86–90

```
88 Операция — using UnderlyingType = __underlying_type(Enum);
89 Возвращает EnumHasOneFlag((Enum)((UnderlyingType)Flags & (UnderlyingType)OneOfFlags))
```

<a id="sym-1225305"></a>

## EnumAddFlags

Source/Runtime/Core/Public/Misc/EnumClassFlags.h, строка 93 · function

```
UE_REWRITE void EnumAddFlags(Enum & Flags,Enum FlagsToAdd)
```

AST · строки 93–97

```
95 Операция — using UnderlyingType = __underlying_type(Enum);
96 Записывает в Flags значение (Enum)((UnderlyingType)Flags | (UnderlyingType)FlagsToAdd)
```

<a id="sym-1225306"></a>

## EnumRemoveFlags

Source/Runtime/Core/Public/Misc/EnumClassFlags.h, строка 100 · function

```
UE_REWRITE void EnumRemoveFlags(Enum & Flags,Enum FlagsToRemove)
```

AST · строки 100–104

```
102 Операция — using UnderlyingType = __underlying_type(Enum);
103 Записывает в Flags значение (Enum)((UnderlyingType)Flags & ~(UnderlyingType)FlagsToRemove)
```

<a id="sym-1225307"></a>

## EnumLowestSetFlag

Source/Runtime/Core/Public/Misc/EnumClassFlags.h, строка 107 · function

```
UE_REWRITE Enum EnumLowestSetFlag(Enum Flags)
```

AST · строки 107–118

```
109 Операция — using UnderlyingType = __underlying_type(Enum);
110 Ветка препроцессора — #ifdef _MSC_VER
111   Операция — #pragma warning(push)
112   Операция — #pragma warning(disable : 4146) // unary minus operator applied to unsigned type, result still unsigned
114 Возвращает Flags & (Enum)(-(UnderlyingType)Flags)
115 Ветка препроцессора — #ifdef _MSC_VER
116   Операция — #pragma warning(pop)
```

<a id="sym-1225308"></a>

## EnumRemoveLowestSetFlag

Source/Runtime/Core/Public/Misc/EnumClassFlags.h, строка 121 · function

```
UE_REWRITE Enum EnumRemoveLowestSetFlag(Enum Flags)
```

AST · строки 121–125

```
123 Операция — using UnderlyingType = __underlying_type(Enum);
124 Возвращает (Enum)((UnderlyingType)Flags & ((UnderlyingType)Flags - 1))
```

<a id="sym-1225309"></a>

## EnumNumSetFlags

Source/Runtime/Core/Public/Misc/EnumClassFlags.h, строка 128 · function

```
UE_NODEBUG int EnumNumSetFlags(Enum Flags)
```

AST · строки 128–140

```
130 Операция — using UnderlyingType = __underlying_type(Enum);
132 Объявляет — int Result = 0;
133 Объявляет — UnderlyingType Int = (UnderlyingType)Flags;
134 Цикл с условием — while (Int != 0)
136   Операция — ++Result
137   Обновляет Int операцией &= с Int - 1
139 Возвращает Result
```

<a id="sym-1225310"></a>

## EnumToUnderlyingType

Source/Runtime/Core/Public/Misc/EnumClassFlags.h, строка 144 · function

```
UE_NODEBUG auto EnumToUnderlyingType(Enum E)
```

AST · строки 144–147

```
146 Возвращает (__underlying_type(Enum))E
```

<a id="sym-1225311"></a>

## NEnumRangePrivate::TEnumContiguousIterator::TEnumContiguousIterator

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 107 · function

```
UE_FORCEINLINE_HINT NEnumRangePrivate::TEnumContiguousIterator::TEnumContiguousIterator(IntType InValue)
```

Границы Ctags · строки 107–110

```
109 Пустое тело функции.
```

<a id="sym-1225312"></a>

## NEnumRangePrivate::TEnumContiguousIterator::operator ++

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 112 · function

```
TEnumContiguousIterator & NEnumRangePrivate::TEnumContiguousIterator::operator ++()
```

Границы Ctags · строки 112–116

```
114 Операция — ++Value
115 Возвращает *this
```

<a id="sym-1225313"></a>

## NEnumRangePrivate::TEnumContiguousIterator::operator *

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 118 · function

```
UE_FORCEINLINE_HINT EnumType NEnumRangePrivate::TEnumContiguousIterator::operator *() const
```

AST · строки 118–121

```
120 Возвращает (EnumType)Value
```

<a id="sym-1225314"></a>

## NEnumRangePrivate::operator !=

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 126 · function

```
UE_FORCEINLINE_HINT bool NEnumRangePrivate::operator !=(const TEnumContiguousIterator & Lhs,const TEnumContiguousIterator & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.Value и правого операнда Rhs.Value.

AST · строки 126–129

```
128 Возвращает Lhs.Value != Rhs.Value
```

<a id="sym-1225315"></a>

## NEnumRangePrivate::TEnumValueArrayIterator::TEnumValueArrayIterator

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 135 · function

```
UE_FORCEINLINE_HINT NEnumRangePrivate::TEnumValueArrayIterator::TEnumValueArrayIterator(const EnumType * InPtr)
```

Границы Ctags · строки 135–138

```
137 Пустое тело функции.
```

<a id="sym-1225316"></a>

## NEnumRangePrivate::TEnumValueArrayIterator::operator ++

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 140 · function

```
TEnumValueArrayIterator & NEnumRangePrivate::TEnumValueArrayIterator::operator ++()
```

Границы Ctags · строки 140–144

```
142 Операция — ++Ptr
143 Возвращает *this
```

<a id="sym-1225317"></a>

## NEnumRangePrivate::TEnumValueArrayIterator::operator *

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 146 · function

```
UE_FORCEINLINE_HINT EnumType NEnumRangePrivate::TEnumValueArrayIterator::operator *() const
```

AST · строки 146–149

```
148 Возвращает *Ptr
```

<a id="sym-1225318"></a>

## NEnumRangePrivate::operator !=

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 154 · function

```
UE_FORCEINLINE_HINT bool NEnumRangePrivate::operator !=(const TEnumValueArrayIterator & Lhs,const TEnumValueArrayIterator & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.Ptr и правого операнда Rhs.Ptr.

AST · строки 154–157

```
156 Возвращает Lhs.Ptr != Rhs.Ptr
```

<a id="sym-1225319"></a>

## NEnumRangePrivate::TEnumRange_Impl::TEnumRange_Impl

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 165 · function

```
NEnumRangePrivate::TEnumRange_Impl::TEnumRange_Impl()
```

AST · строки 165–169

```
166 Инициализирует — : BeginValue(TEnumRangeTraits<EnumType>::Begin) , EndValue(TEnumRangeTraits<EnumType>::End)
168 Пустое тело функции.
```

<a id="sym-1225320"></a>

## NEnumRangePrivate::TEnumRange_Impl::TEnumRange_Impl

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 175 · function

```
NEnumRangePrivate::TEnumRange_Impl::TEnumRange_Impl(const EnumType InFirstValue,const EnumType InLastValue)
```

AST · строки 175–184

```
176 Инициализирует — : BeginValue(static_cast<IntType>(InFirstValue)) , EndValue(static_cast<IntType>(InLastValue) + 1)
179 Вызывает checkf( BeginValue < EndValue && BeginValue >= TEnumRangeTraits<EnumType>::Begin && EndValue <= TEnumRangeTraits<EnumType>::End, TEXT("The provided first and last enum values must be within the available range specified in the ENUM_RANGE macro."))
```

<a id="sym-1225321"></a>

## NEnumRangePrivate::TEnumRange_Impl::begin

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 186 · function

```
TEnumContiguousIterator<EnumType> NEnumRangePrivate::TEnumRange_Impl::begin() const
```

AST · строки 186–186

```
186 Возвращает TEnumContiguousIterator<EnumType>(BeginValue)
```

<a id="sym-1225322"></a>

## NEnumRangePrivate::TEnumRange_Impl::end

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 187 · function

```
TEnumContiguousIterator<EnumType> NEnumRangePrivate::TEnumRange_Impl::end() const
```

AST · строки 187–187

```
187 Возвращает TEnumContiguousIterator<EnumType>(EndValue )
```

<a id="sym-1225323"></a>

## NEnumRangePrivate::TEnumRange_Impl::TEnumRange_Impl

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 197 · prototype

```
UE_FORCEINLINE_HINT NEnumRangePrivate::TEnumRange_Impl::TEnumRange_Impl()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225324"></a>

## NEnumRangePrivate::TEnumRange_Impl::TEnumRange_Impl

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 199 · prototype

```
UE_FORCEINLINE_HINT NEnumRangePrivate::TEnumRange_Impl::TEnumRange_Impl(const EnumType InFirstValue,const EnumType InLastValue)
```

Явное объявление · строки 199–199

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1225325"></a>

## NEnumRangePrivate::TEnumRange_Impl::begin

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 201 · function

```
TEnumValueArrayIterator<EnumType> NEnumRangePrivate::TEnumRange_Impl::begin() const
```

AST · строки 201–201

```
201 Возвращает TEnumValueArrayIterator<EnumType>(TEnumRangeTraits<EnumType>::template GetPointer<void>(false))
```

<a id="sym-1225326"></a>

## NEnumRangePrivate::TEnumRange_Impl::end

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 202 · function

```
TEnumValueArrayIterator<EnumType> NEnumRangePrivate::TEnumRange_Impl::end() const
```

AST · строки 202–202

```
202 Возвращает TEnumValueArrayIterator<EnumType>(TEnumRangeTraits<EnumType>::template GetPointer<void>(true ))
```

<a id="sym-1225327"></a>

## UE::EnumFlags::Private::TIterator::TIterator

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 213 · function

```
UE_FORCEINLINE_HINT UE::EnumFlags::Private::TIterator::TIterator(EnumType InFlags)
```

Границы Ctags · строки 213–216

```
215 Пустое тело функции.
```

<a id="sym-1225328"></a>

## UE::EnumFlags::Private::TIterator::operator ++

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 218 · function

```
TIterator & UE::EnumFlags::Private::TIterator::operator ++()
```

Границы Ctags · строки 218–223

```
220 Объявляет — const IntType PoppedBit = Flags & (~Flags + 1);
221 Обновляет Flags операцией ^= с PoppedBit
222 Возвращает *this
```

<a id="sym-1225329"></a>

## UE::EnumFlags::Private::TIterator::operator *

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 225 · function

```
EnumType UE::EnumFlags::Private::TIterator::operator *() const
```

AST · строки 225–229

```
227 Объявляет — const IntType Result = Flags & (~Flags + 1);
228 Возвращает (EnumType)Result
```

<a id="sym-1225330"></a>

## UE::EnumFlags::Private::operator !=

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 234 · function

```
UE_FORCEINLINE_HINT bool UE::EnumFlags::Private::operator !=(const TIterator & Lhs,const TIterator & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.Flags и правого операнда Rhs.Flags.

AST · строки 234–237

```
236 Возвращает Lhs.Flags != Rhs.Flags
```

<a id="sym-1225331"></a>

## UE::EnumFlags::Private::TRange::TRange

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 243 · function

```
UE::EnumFlags::Private::TRange::TRange(EnumType InFlags)
```

AST · строки 243–243

```
243 Инициализирует — : Flags(InFlags)
243 Пустое тело функции.
```

<a id="sym-1225332"></a>

## UE::EnumFlags::Private::TRange::begin

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 245 · function

```
Private::TIterator<EnumType> UE::EnumFlags::Private::TRange::begin() const
```

AST · строки 245–245

```
245 Возвращает Private::TIterator<EnumType>(Flags)
```

<a id="sym-1225333"></a>

## UE::EnumFlags::Private::TRange::end

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 246 · function

```
Private::TIterator<EnumType> UE::EnumFlags::Private::TRange::end() const
```

AST · строки 246–246

```
246 Возвращает Private::TIterator<EnumType>(EnumType(0))
```

<a id="sym-1225334"></a>

## MakeFlagsRange

Source/Runtime/Core/Public/Misc/EnumRange.h, строка 285 · function

```
UE::EnumFlags::Private::TRange<EnumType> MakeFlagsRange(EnumType Flags)
```

AST · строки 285–288

```
287 Возвращает UE::EnumFlags::Private::TRange<EnumType>(Flags)
```

<a id="sym-1225335"></a>

## TEnumerateRef::TEnumerateRef

Source/Runtime/Core/Public/Misc/EnumerateRange.h, строка 13 · function

```
TEnumerateRef::TEnumerateRef(ElementType & InRef,SizeType InIndex)
```

AST · строки 13–17

```
14 Инициализирует — : Ref (InRef) , Index(InIndex)
16 Пустое тело функции.
```

<a id="sym-1225336"></a>

## TEnumerateRef::GetIndex

Source/Runtime/Core/Public/Misc/EnumerateRange.h, строка 19 · function

```
SizeType TEnumerateRef::GetIndex() const
```

AST · строки 19–22

```
21 Возвращает this->Index
```

<a id="sym-1225337"></a>

## TEnumerateRef::operator *

Source/Runtime/Core/Public/Misc/EnumerateRange.h, строка 24 · function

```
ElementType & TEnumerateRef::operator *() const
```

Границы Ctags · строки 24–27

```
26 Возвращает this->Ref
```

<a id="sym-1225338"></a>

## TEnumerateRef::operator ->

Source/Runtime/Core/Public/Misc/EnumerateRange.h, строка 29 · function

```
ElementType * TEnumerateRef::operator ->() const
```

Применяет унарный оператор & к this->Ref и возвращает результат.

AST · строки 29–32

```
31 Возвращает &this->Ref
```

<a id="sym-1225339"></a>

## TEnumerateRef::operator TEnumerateRef<const ElementType>

Source/Runtime/Core/Public/Misc/EnumerateRange.h, строка 34 · function

```
TEnumerateRef::operator TEnumerateRef<const ElementType>() const
```

Границы Ctags · строки 34–37

```
36 Возвращает { Ref, Index }
```

<a id="sym-1225340"></a>

## UE::Core::Private::TEnumerateIter::operator *

Source/Runtime/Core/Public/Misc/EnumerateRange.h, строка 55 · function

```
TEnumerateRef<std::remove_reference_t<decltype(* std::declval<const IteratorType &> ()) >,SizeType> UE::Core::Private::TEnumerateIter::operator *() const
```

AST · строки 55–58

```
57 Возвращает { *this->Iterator, this->Index }
```

<a id="sym-1225341"></a>

## UE::Core::Private::TEnumerateIter::operator !=

Source/Runtime/Core/Public/Misc/EnumerateRange.h, строка 61 · function

```
bool UE::Core::Private::TEnumerateIter::operator !=(EndIteratorType End) const
```

Результат определяет оператор != для левого операнда this->Iterator и правого операнда End.

AST · строки 61–64

```
63 Возвращает this->Iterator != End
```

<a id="sym-1225342"></a>

## UE::Core::Private::TEnumerateIter::operator ++

Source/Runtime/Core/Public/Misc/EnumerateRange.h, строка 66 · function

```
void UE::Core::Private::TEnumerateIter::operator ++()
```

AST · строки 66–70

```
68 Операция — ++this->Iterator
69 Операция — ++this->Index
```

<a id="sym-1225343"></a>

## TEnumerateRange::begin

Source/Runtime/Core/Public/Misc/EnumerateRange.h, строка 79 · function

```
UE::Core::Private::TEnumerateIter<decltype(std::begin (Range)) ,SizeType> TEnumerateRange::begin() const
```

AST · строки 79–82

```
81 Возвращает { std::begin(Range) }
```

<a id="sym-1225344"></a>

## TEnumerateRange::end

Source/Runtime/Core/Public/Misc/EnumerateRange.h, строка 84 · function

```
auto TEnumerateRange::end() const
```

Возвращает результат std::end с аргументами Range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает std::end(Range)
```

<a id="sym-1225345"></a>

## EnumerateRange

Source/Runtime/Core/Public/Misc/EnumerateRange.h, строка 108 · function

```
TEnumerateRange<RangeType,decltype(GetNum (Range)) > EnumerateRange(RangeType && Range)
```

AST · строки 108–111

```
110 Возвращает { (RangeType&&)Range }
```

<a id="sym-1225346"></a>

## EnumerateRange

Source/Runtime/Core/Public/Misc/EnumerateRange.h, строка 113 · function

```
TEnumerateRange<T (&)[N],int32> EnumerateRange(T (& Range)[N])
```

AST · строки 113–117

```
115 Операция — static_assert(N <= MAX_int32, "Array size is not supported by Enumerate");
116 Возвращает { Range }
```

<a id="sym-1225347"></a>

## FExec::~FExec

Source/Runtime/Core/Public/Misc/Exec.h, строка 31 · prototype

```
FExec::~FExec()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199492)

<a id="sym-1225348"></a>

## FExec::Exec

Source/Runtime/Core/Public/Misc/Exec.h, строка 44 · prototype

```
bool FExec::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1200.md#sym-1199493) · [вариант 2](symbols-1200.md#sym-1199494)

Комментарий исходника

```
Exec handler

@param	InWorld	World context
@param	Cmd		Command to parse
@param	Ar		Output device to log to

@return	true if command was handled, false otherwise
```

<a id="sym-1225349"></a>

## FExec::Exec

Source/Runtime/Core/Public/Misc/Exec.h, строка 50 · prototype

```
bool FExec::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1200.md#sym-1199493) · [вариант 2](symbols-1200.md#sym-1199494)

Комментарий исходника

```
final override of Exec that asserts if called
```

<a id="sym-1225350"></a>

## FExec::Exec

Source/Runtime/Core/Public/Misc/Exec.h, строка 55 · prototype

```
bool FExec::Exec(UWorld * InWorld,const TCHAR * Cmd)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199495)

Комментарий исходника

```
final override of Exec to replace overrides where a default value for Ar is provided
```

<a id="sym-1225351"></a>

## FExec::Exec_Runtime

Source/Runtime/Core/Public/Misc/Exec.h, строка 61 · function

```
bool FExec::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-1225352"></a>

## FExec::Exec_Dev

Source/Runtime/Core/Public/Misc/Exec.h, строка 64 · function

```
bool FExec::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-1225353"></a>

## FExec::Exec_Editor

Source/Runtime/Core/Public/Misc/Exec.h, строка 67 · function

```
bool FExec::Exec_Editor(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-1225354"></a>

## ExpressionParser::Lex

Source/Runtime/Core/Public/Misc/ExpressionParser.h, строка 33 · prototype

```
TLexResultType<CharType> ExpressionParser::Lex(const CharType * InExpression,const TTokenDefinitions<CharType> & TokenDefinitions)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199541)

Комментарий исходника

```
Lex the specified string, using the specified grammar
```

<a id="sym-1225355"></a>

## ExpressionParser::Compile

Source/Runtime/Core/Public/Misc/ExpressionParser.h, строка 37 · prototype

```
TCompileResultType<CharType> ExpressionParser::Compile(const CharType * InExpression,const TTokenDefinitions<CharType> & TokenDefinitions,const FExpressionGrammar & InGrammar)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199542)

Комментарий исходника

```
Compile the specified expression into an array of Reverse-Polish order nodes for evaluation, according to our grammar definition
```

<a id="sym-1225356"></a>

## ExpressionParser::Compile

Source/Runtime/Core/Public/Misc/ExpressionParser.h, строка 41 · prototype

```
TCompileResultType<CharType> ExpressionParser::Compile(TArray<TExpressionToken<CharType>> InTokens,const FExpressionGrammar & InGrammar)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199543)

Комментарий исходника

```
Compile the specified tokens into an array of Reverse-Polish order nodes for evaluation, according to our grammar definition
```

<a id="sym-1225357"></a>

## ExpressionParser::Evaluate

Source/Runtime/Core/Public/Misc/ExpressionParser.h, строка 45 · prototype

```
FExpressionResult ExpressionParser::Evaluate(const CharType * InExpression,const TTokenDefinitions<CharType> & InTokenDefinitions,const FExpressionGrammar & InGrammar,const TIOperatorEvaluationEnvironment<CharType> & InEnvironment)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199544)

Комментарий исходника

```
Evaluate the specified expression using the specified token definitions, grammar definition, and evaluation environment
```

<a id="sym-1225358"></a>

## ExpressionParser::Evaluate

Source/Runtime/Core/Public/Misc/ExpressionParser.h, строка 49 · prototype

```
FExpressionResult ExpressionParser::Evaluate(const TArray<TCompiledToken<CharType>> & CompiledTokens,const TIOperatorEvaluationEnvironment<CharType> & InEnvironment)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199545)

Комментарий исходника

```
Evaluate the specified pre-compiled tokens using an evaluation environment
```

<a id="sym-1225359"></a>

## ExpressionParser::Evaluate

Source/Runtime/Core/Public/Misc/ExpressionParser.h, строка 53 · function

```
FExpressionResult ExpressionParser::Evaluate(const CharType * InExpression,const TTokenDefinitions<CharType> & InTokenDefinitions,const FExpressionGrammar & InGrammar,const TOperatorJumpTable<ContextType> & InJumpTable,const ContextType * InContext=nullptr)
```

AST · строки 53–57

```
55 Объявляет — TOperatorEvaluationEnvironment<ContextType> Env(InJumpTable, InContext);
56 Возвращает Evaluate(InExpression, InTokenDefinitions, InGrammar, Env)
```

<a id="sym-1225360"></a>

## ExpressionParser::Evaluate

Source/Runtime/Core/Public/Misc/ExpressionParser.h, строка 60 · function

```
FExpressionResult ExpressionParser::Evaluate(const TArray<FCompiledToken> & CompiledTokens,const TOperatorJumpTable<ContextType> & InJumpTable,const ContextType * InContext=nullptr)
```

AST · строки 60–64

```
62 Объявляет — TOperatorEvaluationEnvironment<ContextType> Env(InJumpTable, InContext);
63 Возвращает Evaluate(CompiledTokens, Env)
```

<a id="sym-1225361"></a>

## FExpressionError::FExpressionError

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 28 · function

```
FExpressionError::FExpressionError(const FText & InText)
```

AST · строки 28–31

```
29 Инициализирует — : Text(InText)
30 Пустое тело функции.
```

<a id="sym-1225362"></a>

## TStringToken::TStringToken

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 41 · prototype

```
TStringToken::TStringToken()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225363"></a>

## TStringToken::GetString

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 44 · function

```
TString<CharType> TStringToken::GetString() const
```

AST · строки 44–47

```
46 Возвращает TString<CharType>::ConstructFromPtrSize(TokenStart, (int32)(TokenEnd - TokenStart))
```

<a id="sym-1225364"></a>

## TStringToken::IsValid

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 50 · function

```
bool TStringToken::IsValid() const
```

Результат определяет оператор != для левого операнда TokenEnd и правого операнда TokenStart.

AST · строки 50–53

```
52 Возвращает TokenEnd != TokenStart
```

<a id="sym-1225365"></a>

## TStringToken::GetTokenStartPos

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 56 · function

```
const CharType * TStringToken::GetTokenStartPos() const
```

AST · строки 56–59

```
58 Возвращает TokenStart
```

<a id="sym-1225366"></a>

## TStringToken::GetTokenEndPos

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 62 · function

```
const CharType * TStringToken::GetTokenEndPos() const
```

AST · строки 62–65

```
64 Возвращает TokenEnd
```

<a id="sym-1225367"></a>

## TStringToken::GetCharacterIndex

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 68 · function

```
int32 TStringToken::GetCharacterIndex() const
```

AST · строки 68–71

```
70 Возвращает CharacterIndex
```

<a id="sym-1225368"></a>

## TStringToken::GetLineNumber

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 74 · function

```
int32 TStringToken::GetLineNumber() const
```

AST · строки 74–77

```
76 Возвращает LineNumber
```

<a id="sym-1225369"></a>

## TStringToken::Accumulate

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 80 · function

```
void TStringToken::Accumulate(const TStringToken & InToken)
```

AST · строки 80–86

```
82 Если (InToken.TokenEnd > TokenEnd)
84   Записывает в TokenEnd значение InToken.TokenEnd
```

<a id="sym-1225370"></a>

## TStringToken::TStringToken

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 91 · function

```
TStringToken::TStringToken(const CharType * InStart,int32 Line=0,int32 Character=0)
```

AST · строки 91–97

```
92 Инициализирует — : TokenStart(InStart) , TokenEnd(InStart) , LineNumber(Line) , CharacterIndex(Character)
96 Пустое тело функции.
```

<a id="sym-1225371"></a>

## TTokenStream::ParseToken

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 129 · prototype

```
TOptional<TStringToken<CharType>> TTokenStream::ParseToken(TFunctionRef<EParseState (CharType)> Pred,TStringToken<CharType> * Accumulate=nullptr) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199503)

Комментарий исходника

```
Parse out a token using the supplied predicate.
Will keep consuming characters into the resulting token provided the predicate returns EParseState::Continue or EParseState::StopAfter.
Optionally supply a token to accumulate into
Returns a string token for the stream, or empty on error
```

<a id="sym-1225372"></a>

## TTokenStream::ParseToken

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 132 · prototype

```
TOptional<TStringToken<CharType>> TTokenStream::ParseToken(const CharType * Symbol,TStringToken<CharType> * Accumulate=nullptr) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199506)

Комментарий исходника

```
Attempt parse out the specified pre-defined string from the current read position (or accumulating into the specified existing token)
```

<a id="sym-1225373"></a>

## TTokenStream::ParseTokenIgnoreCase

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 133 · prototype

```
TOptional<TStringToken<CharType>> TTokenStream::ParseTokenIgnoreCase(const CharType * Symbol,TStringToken<CharType> * Accumulate=nullptr) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199507)

<a id="sym-1225374"></a>

## TTokenStream::ParseSymbol

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 136 · prototype

```
TOptional<TStringToken<CharType>> TTokenStream::ParseSymbol(TStringToken<CharType> * Accumulate=nullptr) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199504)

Комментарий исходника

```
Return a string token for the next character in the stream (or accumulating into the specified existing token)
```

<a id="sym-1225375"></a>

## TTokenStream::ParseSymbol

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 139 · prototype

```
TOptional<TStringToken<CharType>> TTokenStream::ParseSymbol(CharType Symbol,TStringToken<CharType> * Accumulate=nullptr) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199505)

Комментарий исходника

```
Attempt parse out the specified pre-defined string from the current read position (or accumulating into the specified existing token)
```

<a id="sym-1225376"></a>

## TTokenStream::ParseWhitespace

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 142 · prototype

```
TOptional<TStringToken<CharType>> TTokenStream::ParseWhitespace(TStringToken<CharType> * Accumulate=nullptr) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199508)

Комментарий исходника

```
Parse a whitespace token
```

<a id="sym-1225377"></a>

## TTokenStream::GenerateToken

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 145 · prototype

```
TOptional<TStringToken<CharType>> TTokenStream::GenerateToken(int32 NumChars,TStringToken<CharType> * Accumulate=nullptr) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199510)

Комментарий исходника

```
Generate a token for the specified number of chars, at the current read position (or end of Accumulate)
```

<a id="sym-1225378"></a>

## TTokenStream::TTokenStream

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 149 · prototype

```
TTokenStream::TTokenStream(const CharType * In)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199496)

Комментарий исходника

```
Constructor. The stream is only valid for the lifetime of the string provided
```

<a id="sym-1225379"></a>

## TTokenStream::PeekChar

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 152 · prototype

```
CharType TTokenStream::PeekChar(int32 Offset=0) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199498)

Комментарий исходника

```
Peek at the character at the specified offset from the current read position
```

<a id="sym-1225380"></a>

## TTokenStream::CharsRemaining

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 155 · prototype

```
int32 TTokenStream::CharsRemaining() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199499)

Комментарий исходника

```
Get the number of characters remaining in the stream after the current read position
```

<a id="sym-1225381"></a>

## TTokenStream::IsReadPosValid

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 158 · prototype

```
bool TTokenStream::IsReadPosValid(const CharType * InPos,int32 MinNumChars=1) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199497)

Комментарий исходника

```
Check if it is valid to read (the optional number of characters) from the specified position
```

<a id="sym-1225382"></a>

## TTokenStream::IsEmpty

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 161 · prototype

```
bool TTokenStream::IsEmpty() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199500)

Комментарий исходника

```
Check if the stream is empty
```

<a id="sym-1225383"></a>

## TTokenStream::GetPosition

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 164 · prototype

```
int32 TTokenStream::GetPosition() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199501)

Комментарий исходника

```
Get the current read position from the start of the stream
```

<a id="sym-1225384"></a>

## TTokenStream::GetStart

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 166 · function

```
const CharType * TTokenStream::GetStart() const
```

AST · строки 166–169

```
168 Возвращает Start
```

<a id="sym-1225385"></a>

## TTokenStream::GetRead

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 170 · function

```
const CharType * TTokenStream::GetRead() const
```

AST · строки 170–173

```
172 Возвращает ReadPos
```

<a id="sym-1225386"></a>

## TTokenStream::GetEnd

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 174 · function

```
const CharType * TTokenStream::GetEnd() const
```

AST · строки 174–177

```
176 Возвращает End
```

<a id="sym-1225387"></a>

## TTokenStream::GetErrorContext

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 180 · prototype

```
FString TTokenStream::GetErrorContext() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199502)

Комментарий исходника

```
Get the error context from the current read position
```

<a id="sym-1225388"></a>

## TTokenStream::SetReadPos

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 183 · prototype

```
void TTokenStream::SetReadPos(const TStringToken<CharType> & Token)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199511)

Комментарий исходника

```
Set the current read position to the character proceeding the specified token
```

<a id="sym-1225389"></a>

## FExpressionNode::FExpressionNode

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 220 · prototype

```
FExpressionNode::FExpressionNode()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225390"></a>

## FExpressionNode::FExpressionNode

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 227 · prototype

```
FExpressionNode::FExpressionNode(T In)
```

[Разбор связанной реализации](symbols-1226.md#sym-1225471)

<a id="sym-1225391"></a>

## FExpressionNode::~FExpressionNode

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 229 · prototype

```
FExpressionNode::~FExpressionNode()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199521)

<a id="sym-1225392"></a>

## FExpressionNode::FExpressionNode

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 232 · prototype

```
FExpressionNode::FExpressionNode(FExpressionNode && In)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199522)

Комментарий исходника

```
Movable, but non copyable
```

<a id="sym-1225393"></a>

## FExpressionNode::FExpressionNode

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 233 · prototype

```
FExpressionNode::FExpressionNode(const FExpressionNode &)
```

Явное объявление · строки 233–233

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1225394"></a>

## FExpressionNode::operator =

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 234 · prototype

```
FExpressionNode & FExpressionNode::operator =(FExpressionNode && In)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199523)

<a id="sym-1225395"></a>

## FExpressionNode::operator =

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 235 · prototype

```
FExpressionNode & FExpressionNode::operator =(const FExpressionNode &)
```

Явное объявление · строки 235–235

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1225396"></a>

## FExpressionNode::GetTypeId

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 238 · prototype

```
const FGuid & FExpressionNode::GetTypeId() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199524)

Комментарий исходника

```
Get the type identifier of this node
```

<a id="sym-1225397"></a>

## FExpressionNode::Cast

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 242 · prototype

```
const T * FExpressionNode::Cast() const
```

[Разбор связанной реализации](symbols-1226.md#sym-1225472)

Комментарий исходника

```
Cast this node to the specified type. Will return nullptr if the types do not match.
```

<a id="sym-1225398"></a>

## FExpressionNode::Copy

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 245 · prototype

```
FExpressionNode FExpressionNode::Copy() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199527)

Комментарий исходника

```
Copy this node and its wrapped data
```

<a id="sym-1225399"></a>

## FExpressionNode::GetData

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 252 · prototype

```
Impl::IExpressionNodeStorage * FExpressionNode::GetData()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199525)

Комментарий исходника

```
Helper accessor to the data interface. Returns null for empty containers.
```

<a id="sym-1225400"></a>

## FExpressionNode::GetData

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 253 · prototype

```
const Impl::IExpressionNodeStorage * FExpressionNode::GetData() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199526)

<a id="sym-1225401"></a>

## TExpressionToken::TExpressionToken

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 265 · function

```
TExpressionToken::TExpressionToken(const TStringToken<CharType> & InContext,FExpressionNode InNode)
```

AST · строки 265–269

```
266 Инициализирует — : Node(MoveTemp(InNode)) , Context(InContext)
268 Пустое тело функции.
```

<a id="sym-1225402"></a>

## TCompiledToken::TCompiledToken

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 282 · function

```
TCompiledToken::TCompiledToken(EType InType,TExpressionToken<CharType> InToken,TOptional<int32> InShortCircuitIndex=TOptional<int32> ())
```

AST · строки 282–287

```
283 Инициализирует — : TExpressionToken<CharType>(MoveTemp(InToken)) , Type(InType) , ShortCircuitIndex(InShortCircuitIndex)
286 Пустое тело функции.
```

<a id="sym-1225403"></a>

## operator ==

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 300 · function

```
bool operator ==(const FOperatorFunctionID & A,const FOperatorFunctionID & B)
```

AST · строки 300–305

```
302 Возвращает A.OperatorType == B.OperatorType && A.LeftOperandType == B.LeftOperandType && A.RightOperandType == B.RightOperandType
```

<a id="sym-1225404"></a>

## GetTypeHash

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 307 · function

```
uint32 GetTypeHash(const FOperatorFunctionID & In)
```

AST · строки 307–311

```
309 Объявляет — const uint32 Hash = HashCombine(GetTypeHash(In.OperatorType), GetTypeHash(In.LeftOperandType));
310 Возвращает HashCombine(GetTypeHash(In.RightOperandType), Hash)
```

<a id="sym-1225405"></a>

## TOperatorJumpTable::ExecPreUnary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 319 · prototype

```
FExpressionResult TOperatorJumpTable::ExecPreUnary(const TExpressionToken<CharType> & Operator,const TExpressionToken<CharType> & R,const ContextType * Context) const
```

[Разбор связанной реализации](symbols-1226.md#sym-1225475)

Комментарий исходника

```
Execute the specified token as a unary operator, if such an overload exists
```

<a id="sym-1225406"></a>

## TOperatorJumpTable::ExecPostUnary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 321 · prototype

```
FExpressionResult TOperatorJumpTable::ExecPostUnary(const TExpressionToken<CharType> & Operator,const TExpressionToken<CharType> & L,const ContextType * Context) const
```

[Разбор связанной реализации](symbols-1226.md#sym-1225476)

Комментарий исходника

```
Execute the specified token as a unary operator, if such an overload exists
```

<a id="sym-1225407"></a>

## TOperatorJumpTable::ExecBinary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 323 · prototype

```
FExpressionResult TOperatorJumpTable::ExecBinary(const TExpressionToken<CharType> & Operator,const TExpressionToken<CharType> & L,const TExpressionToken<CharType> & R,const ContextType * Context) const
```

[Разбор связанной реализации](symbols-1226.md#sym-1225473)

Комментарий исходника

```
Execute the specified token as a binary operator, if such an overload exists
```

<a id="sym-1225408"></a>

## TOperatorJumpTable::ShouldShortCircuit

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 325 · prototype

```
bool TOperatorJumpTable::ShouldShortCircuit(const TExpressionToken<CharType> & Operator,const TExpressionToken<CharType> & L,const ContextType * Context) const
```

[Разбор связанной реализации](symbols-1226.md#sym-1225474)

Комментарий исходника

```
Check whether we should short circuit the specified operator
```

<a id="sym-1225409"></a>

## TOperatorJumpTable::MapPreUnary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 348 · prototype

```
void TOperatorJumpTable::MapPreUnary(FuncType InFunc)
```

[Разбор связанной реализации](symbols-1226.md#sym-1225477)

Комментарий исходника

```
Map an expression node to a pre-unary operator with the specified implementation.

The callable type must match the declaration Ret(Operand[, Context]), where:
 	Ret 	= Any DEFINE_EXPRESSION_NODE_TYPE type, OR FExpressionResult
 	Operand = Any DEFINE_EXPRESSION_NODE_TYPE type
 	Context = (optional) const ptr to user-supplied arbitrary context

Examples that binds a '!' token to a function that attempts to do a boolean 'not':
	JumpTable.MapPreUnary<FExclamation>([](bool A){ return !A; });
	JumpTable.MapPreUnary<FExclamation>([](bool A, FMyContext* Ctxt){ if (Ctxt->IsBooleanNotOpEnabled()) { return !A; } else { return A; } });
	JumpTable.MapPreUnary<FExclamation>([](bool A, const FMyContext* Ctxt) -> FExpressionResult {

		if (Ctxt->IsBooleanNotOpEnabled())
		{
			return MakeValue(!A);
		}
		return MakeError(FExpressionError(LOCTEXT("NotNotEnabled", "Boolean not is not enabled.")));
	});
```

<a id="sym-1225410"></a>

## TOperatorJumpTable::MapPostUnary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 355 · prototype

```
void TOperatorJumpTable::MapPostUnary(FuncType InFunc)
```

[Разбор связанной реализации](symbols-1226.md#sym-1225478)

Комментарий исходника

```
Map an expression node to a post-unary operator with the specified implementation.
The same function signature rules apply here as with MapPreUnary.
```

<a id="sym-1225411"></a>

## TOperatorJumpTable::MapBinary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 389 · prototype

```
void TOperatorJumpTable::MapBinary(FuncType InFunc)
```

[Разбор связанной реализации](symbols-1226.md#sym-1225479)

Комментарий исходника

```
Map an expression node to a binary operator with the specified implementation.

The callable type must match the declaration Ret(OperandL, OperandR, [, Context]), where:
 	Ret 		= Any DEFINE_EXPRESSION_NODE_TYPE type, OR FExpressionResult
 	OperandL	= Any DEFINE_EXPRESSION_NODE_TYPE type
 	OperandR	= Any DEFINE_EXPRESSION_NODE_TYPE type
 	Context 	= (optional) const ptr to user-supplied arbitrary context

Examples that binds a '/' token to a function that attempts to do a division:
	JumpTable.MapUnary<FForwardSlash>([](double A, double B){ return A / B; }); // Runtime exception on div/0 
	JumpTable.MapUnary<FForwardSlash>([](double A, double B, FMyContext* Ctxt){
		if (!Ctxt->IsMathEnabled())
		{
			return A;
		}
		return A / B; // Runtime exception on div/0 
	});
	JumpTable.MapUnary<FForwardSlash>([](double A, double B, const FMyContext* Ctxt) -> FExpressionResult {
		if (!Ctxt->IsMathEnabled())
		{
			return MakeError(FExpressionError(LOCTEXT("MathNotEnabled", "Math is not enabled.")));
		}
		else if (B == 0)
		{
			return MakeError(FExpressionError(LOCTEXT("DivisionByZero", "Division by zero.")));	
		}

		return MakeValue(!A);
	});
```

<a id="sym-1225412"></a>

## TOperatorJumpTable::MapShortCircuit

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 392 · prototype

```
void TOperatorJumpTable::MapShortCircuit(FuncType InFunc)
```

[Разбор связанной реализации](symbols-1226.md#sym-1225480)

<a id="sym-1225413"></a>

## TIOperatorEvaluationEnvironment::ExecPreUnary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 414 · prototype

```
FExpressionResult TIOperatorEvaluationEnvironment::ExecPreUnary(const TExpressionToken<CharType> & Operator,const TExpressionToken<CharType> & R) const
```

Явное объявление · строки 414–414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225414"></a>

## TIOperatorEvaluationEnvironment::ExecPostUnary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 416 · prototype

```
FExpressionResult TIOperatorEvaluationEnvironment::ExecPostUnary(const TExpressionToken<CharType> & Operator,const TExpressionToken<CharType> & L) const
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225415"></a>

## TIOperatorEvaluationEnvironment::ExecBinary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 418 · prototype

```
FExpressionResult TIOperatorEvaluationEnvironment::ExecBinary(const TExpressionToken<CharType> & Operator,const TExpressionToken<CharType> & L,const TExpressionToken<CharType> & R) const
```

Явное объявление · строки 418–418

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225416"></a>

## TIOperatorEvaluationEnvironment::ShouldShortCircuit

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 420 · prototype

```
bool TIOperatorEvaluationEnvironment::ShouldShortCircuit(const TExpressionToken<CharType> & Operator,const TExpressionToken<CharType> & L) const
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225417"></a>

## TOperatorEvaluationEnvironment::TOperatorEvaluationEnvironment

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 425 · function

```
TOperatorEvaluationEnvironment::TOperatorEvaluationEnvironment(const TOperatorJumpTable<ContextType,CharType> & InOperators,const ContextType * InContext)
```

AST · строки 425–429

```
426 Инициализирует — : Operators(InOperators) , Context(InContext)
428 Пустое тело функции.
```

<a id="sym-1225418"></a>

## TOperatorEvaluationEnvironment::ExecPreUnary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 431 · function

```
FExpressionResult TOperatorEvaluationEnvironment::ExecPreUnary(const TExpressionToken<CharType> & Operator,const TExpressionToken<CharType> & R) const
```

Возвращает результат Operators.ExecPreUnary с аргументами Operator, R, Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает Operators.ExecPreUnary(Operator, R, Context)
```

<a id="sym-1225419"></a>

## TOperatorEvaluationEnvironment::ExecPostUnary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 435 · function

```
FExpressionResult TOperatorEvaluationEnvironment::ExecPostUnary(const TExpressionToken<CharType> & Operator,const TExpressionToken<CharType> & L) const
```

Возвращает результат Operators.ExecPostUnary с аргументами Operator, L, Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает Operators.ExecPostUnary(Operator, L, Context)
```

<a id="sym-1225420"></a>

## TOperatorEvaluationEnvironment::ExecBinary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 439 · function

```
FExpressionResult TOperatorEvaluationEnvironment::ExecBinary(const TExpressionToken<CharType> & Operator,const TExpressionToken<CharType> & L,const TExpressionToken<CharType> & R) const
```

Возвращает результат Operators.ExecBinary с аргументами Operator, L, R, Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–442

```
441 Возвращает Operators.ExecBinary(Operator, L, R, Context)
```

<a id="sym-1225421"></a>

## TOperatorEvaluationEnvironment::ShouldShortCircuit

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 443 · function

```
bool TOperatorEvaluationEnvironment::ShouldShortCircuit(const TExpressionToken<CharType> & Operator,const TExpressionToken<CharType> & L) const
```

Возвращает результат Operators.ShouldShortCircuit с аргументами Operator, L, Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–446

```
445 Возвращает Operators.ShouldShortCircuit(Operator, L, Context)
```

<a id="sym-1225422"></a>

## TExpressionTokenConsumer::TExpressionTokenConsumer

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 459 · prototype

```
TExpressionTokenConsumer::TExpressionTokenConsumer(const CharType * InExpression)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199512)

Комментарий исходника

```
Construction from a raw string. The consumer is only valid as long as the string is valid
```

<a id="sym-1225423"></a>

## TExpressionTokenConsumer::TExpressionTokenConsumer

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 462 · prototype

```
TExpressionTokenConsumer::TExpressionTokenConsumer(TExpressionTokenConsumer &&)
```

Явное объявление · строки 462–462

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1225424"></a>

## TExpressionTokenConsumer::TExpressionTokenConsumer

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 463 · prototype

```
TExpressionTokenConsumer::TExpressionTokenConsumer(const TExpressionTokenConsumer &)
```

Явное объявление · строки 463–463

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1225425"></a>

## TExpressionTokenConsumer::operator =

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 464 · prototype

```
TExpressionTokenConsumer & TExpressionTokenConsumer::operator =(TExpressionTokenConsumer &&)
```

Явное объявление · строки 464–464

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1225426"></a>

## TExpressionTokenConsumer::operator =

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 465 · prototype

```
TExpressionTokenConsumer & TExpressionTokenConsumer::operator =(const TExpressionTokenConsumer &)
```

Явное объявление · строки 465–465

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1225427"></a>

## TExpressionTokenConsumer::~TExpressionTokenConsumer

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 466 · prototype

```
TExpressionTokenConsumer::~TExpressionTokenConsumer()
```

Явное объявление · строки 466–466

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225428"></a>

## TExpressionTokenConsumer::Extract

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 469 · prototype

```
TArray<TExpressionToken<CharType>> TExpressionTokenConsumer::Extract()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199513)

Комментарий исходника

```
Extract the list of tokens from this consumer
```

<a id="sym-1225429"></a>

## TExpressionTokenConsumer::Add

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 474 · prototype

```
void TExpressionTokenConsumer::Add(const TStringToken<CharType> & SourceToken,FExpressionNode && Node)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199514)

Комментарий исходника

```
Add an expression node to the consumer, specifying the FStringToken this node relates to.
Adding a node to the consumer will move its stream read position to the end of the added token.
```

<a id="sym-1225430"></a>

## TExpressionTokenConsumer::GetStream

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 477 · prototype

```
TTokenStream<CharType> & TExpressionTokenConsumer::GetStream()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199515)

Комментарий исходника

```
Get the expression stream
```

<a id="sym-1225431"></a>

## TTokenDefinitions::TTokenDefinitions

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 501 · prototype

```
TTokenDefinitions::TTokenDefinitions()
```

Явное объявление · строки 501–501

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225432"></a>

## TTokenDefinitions::IgnoreWhitespace

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 504 · prototype

```
void TTokenDefinitions::IgnoreWhitespace()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199516)

Комментарий исходника

```
Define the grammar to ignore whitespace between tokens, unless explicitly included in a token
```

<a id="sym-1225433"></a>

## TTokenDefinitions::DefineToken

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 507 · prototype

```
void TTokenDefinitions::DefineToken(TFunction<TExpressionDefinition<CharType>> && Definition)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199517)

Комментарий исходника

```
Define a token by way of a function to be invoked to attempt to parse a token from a stream
```

<a id="sym-1225434"></a>

## TTokenDefinitions::DoesIgnoreWhitespace

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 510 · prototype

```
bool TTokenDefinitions::DoesIgnoreWhitespace()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199518)

Комментарий исходника

```
Check if the grammar ignores whitespace
```

<a id="sym-1225435"></a>

## TTokenDefinitions::ConsumeTokens

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 513 · prototype

```
TOptional<FExpressionError> TTokenDefinitions::ConsumeTokens(TExpressionTokenConsumer<CharType> & Consumer) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199520)

Комментарий исходника

```
Consume a token for the specified consumer
```

<a id="sym-1225436"></a>

## TTokenDefinitions::ConsumeToken

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 516 · prototype

```
TOptional<FExpressionError> TTokenDefinitions::ConsumeToken(TExpressionTokenConsumer<CharType> & Consumer) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199519)

<a id="sym-1225437"></a>

## FOpParameters::FOpParameters

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 547 · function

```
FOpParameters::FOpParameters(int32 InPrecedence,EAssociativity InAssociativity,bool bInCanShortCircuit)
```

AST · строки 547–552

```
548 Инициализирует — : Precedence(InPrecedence) , Associativity(InAssociativity) , bCanShortCircuit(bInCanShortCircuit)
551 Пустое тело функции.
```

<a id="sym-1225438"></a>

## FExpressionGrammar::DefineGrouping

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 561 · function

```
void FExpressionGrammar::DefineGrouping()
```

AST · строки 561–564

```
563 Вызывает Groupings.Add(TGetExpressionNodeTypeId<StartGroupType>::GetTypeId(), TGetExpressionNodeTypeId<EndGroupType>::GetTypeId())
```

<a id="sym-1225439"></a>

## FExpressionGrammar::DefinePreUnaryOperator

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 568 · function

```
void FExpressionGrammar::DefinePreUnaryOperator()
```

AST · строки 568–571

```
570 Вызывает PreUnaryOperators.Add(TGetExpressionNodeTypeId<ExpressionNodeType>::GetTypeId())
```

<a id="sym-1225440"></a>

## FExpressionGrammar::DefinePostUnaryOperator

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 575 · function

```
void FExpressionGrammar::DefinePostUnaryOperator()
```

AST · строки 575–578

```
577 Вызывает PostUnaryOperators.Add(TGetExpressionNodeTypeId<ExpressionNodeType>::GetTypeId())
```

<a id="sym-1225441"></a>

## FExpressionGrammar::DefineBinaryOperator

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 588 · function

```
void FExpressionGrammar::DefineBinaryOperator(int32 InPrecedence,EAssociativity InAssociativity=EAssociativity::RightToLeft,bool bCanShortCircuit=false)
```

AST · строки 588–604

```
590 Ветка препроцессора — #if DO_CHECK
591   Цикл — for (TMap<FGuid, FOpParameters>::TConstIterator It(BinaryOperators); It; ++It)
593     Объявляет — const FOpParameters& CurValue = It.Value();
595     Если (CurValue.Precedence == InPrecedence)
598       Вызывает check(CurValue.Associativity == InAssociativity)
603 Вызывает BinaryOperators.Add(TGetExpressionNodeTypeId<ExpressionNodeType>::GetTypeId(), FOpParameters(InPrecedence, InAssociativity, bCanShortCircuit))
```

<a id="sym-1225442"></a>

## FExpressionGrammar::GetGrouping

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 609 · prototype

```
const FGuid * FExpressionGrammar::GetGrouping(const FGuid & TypeId) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199528)

Комментарий исходника

```
Retrieve the corresponding grouping token for the specified open group type, or nullptr if it's not a group token
```

<a id="sym-1225443"></a>

## FExpressionGrammar::HasPreUnaryOperator

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 612 · prototype

```
bool FExpressionGrammar::HasPreUnaryOperator(const FGuid & TypeId) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199529)

Комментарий исходника

```
Check if this grammar defines a pre-unary operator for the specified symbol
```

<a id="sym-1225444"></a>

## FExpressionGrammar::HasPostUnaryOperator

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 615 · prototype

```
bool FExpressionGrammar::HasPostUnaryOperator(const FGuid & TypeId) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199530)

Комментарий исходника

```
Check if this grammar defines a post-unary operator for the specified symbol
```

<a id="sym-1225445"></a>

## FExpressionGrammar::GetBinaryOperatorDefParameters

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.h, строка 618 · prototype

```
const FOpParameters * FExpressionGrammar::GetBinaryOperatorDefParameters(const FGuid & TypeId) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199531)

Комментарий исходника

```
Get the binary operator precedence and associativity parameters, for the specified symbol, if any
```

<a id="sym-1225446"></a>

## Impl::IExpressionNodeStorage::~IExpressionNodeStorage

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 19 · prototype

```
Impl::IExpressionNodeStorage::~IExpressionNodeStorage()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225447"></a>

## Impl::IExpressionNodeStorage::Reseat

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 21 · prototype

```
void Impl::IExpressionNodeStorage::Reseat(uint8 * Dst)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225448"></a>

## Impl::IExpressionNodeStorage::MoveAssign

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 23 · prototype

```
void Impl::IExpressionNodeStorage::MoveAssign(uint8 * Dst)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225449"></a>

## Impl::IExpressionNodeStorage::Copy

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 25 · prototype

```
FExpressionNode Impl::IExpressionNodeStorage::Copy() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225450"></a>

## Impl::FInlineDataStorage::FInlineDataStorage

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 36 · function

```
Impl::FInlineDataStorage::FInlineDataStorage(T InValue)
```

AST · строки 36–39

```
37 Инициализирует — : Value(MoveTemp(InValue))
38 Пустое тело функции.
```

<a id="sym-1225451"></a>

## Impl::FInlineDataStorage::Access

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 41 · function

```
const T * Impl::FInlineDataStorage::Access() const
```

Применяет унарный оператор & к Value и возвращает результат.

AST · строки 41–44

```
43 Возвращает &Value
```

<a id="sym-1225452"></a>

## Impl::FInlineDataStorage::Reseat

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 46 · function

```
void Impl::FInlineDataStorage::Reseat(uint8 * Dst)
```

AST · строки 46–49

```
48 Операция — ::new((void*)Dst) FInlineDataStorage(MoveTemp(Value))
```

<a id="sym-1225453"></a>

## Impl::FInlineDataStorage::MoveAssign

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 51 · function

```
void Impl::FInlineDataStorage::MoveAssign(uint8 * Dst)
```

AST · строки 51–54

```
53 Записывает в reinterpret_cast<FInlineDataStorage*>(Dst)->Value значение MoveTemp(Value)
```

<a id="sym-1225454"></a>

## Impl::FInlineDataStorage::Copy

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 56 · function

```
FExpressionNode Impl::FInlineDataStorage::Copy() const
```

AST · строки 56–59

```
58 Возвращает Value
```

<a id="sym-1225455"></a>

## Impl::FHeapDataStorage::FHeapDataStorage

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 70 · function

```
Impl::FHeapDataStorage::FHeapDataStorage(T InValue)
```

AST · строки 70–73

```
71 Инициализирует — : Value(MakeUnique<T>(MoveTemp(InValue)))
72 Пустое тело функции.
```

<a id="sym-1225456"></a>

## Impl::FHeapDataStorage::Access

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 75 · function

```
const T * Impl::FHeapDataStorage::Access() const
```

Возвращает результат Value.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает Value.Get()
```

<a id="sym-1225457"></a>

## Impl::FHeapDataStorage::Reseat

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 80 · function

```
void Impl::FHeapDataStorage::Reseat(uint8 * Dst)
```

AST · строки 80–83

```
82 Операция — ::new((void*)Dst) FHeapDataStorage(MoveTemp(*this))
```

<a id="sym-1225458"></a>

## Impl::FHeapDataStorage::MoveAssign

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 85 · function

```
void Impl::FHeapDataStorage::MoveAssign(uint8 * Dst)
```

AST · строки 85–88

```
87 Записывает в reinterpret_cast<FHeapDataStorage*>(Dst)->Value значение MoveTemp(Value)
```

<a id="sym-1225459"></a>

## Impl::FHeapDataStorage::Copy

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 89 · function

```
FExpressionNode Impl::FHeapDataStorage::Copy() const
```

AST · строки 89–92

```
91 Возвращает *Value
```

<a id="sym-1225460"></a>

## Impl::ForwardReturnType

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 167 · function

```
FExpressionResult Impl::ForwardReturnType(T && Result)
```

AST · строки 167–170

```
169 Возвращает MakeValue(MoveTemp(Result))
```

<a id="sym-1225461"></a>

## Impl::ForwardReturnType

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 171 · function

```
FExpressionResult Impl::ForwardReturnType(FExpressionResult && Result)
```

Возвращает результат MoveTemp с аргументами Result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает MoveTemp(Result)
```

<a id="sym-1225462"></a>

## Impl::WrapUnaryFunction

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 178 · function

```
TOperatorJumpTable<ContextType>::FUnaryFunction Impl::WrapUnaryFunction(FuncType In)
```

AST · строки 178–203

```
180 Объявляет — constexpr uint32 NumArgs = Impl::TCallableInfo<FuncType>::NumArgs;
182 Если (NumArgs == 1)
185   Возвращает [=](const FExpressionNode& InOperand, const ContextType* Context) { return ForwardReturnType(In(*InOperand.Cast<OperandType>())); }
190 Иначе
190   Если (NumArgs == 2)
192     Возвращает [=](const FExpressionNode& InOperand, const ContextType* Context) { return ForwardReturnType(In(*InOperand.Cast<OperandType>(), Context)); }
197   Иначе
200     Операция — static_assert(sizeof(OperandType) == 0, "FuncType has an unexpected number of parameters");
201     Возвращает nullptr
```

<a id="sym-1225463"></a>

## Impl::WrapUnaryFunction::__anon71b1765c0102

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 186 · function

```
Impl::WrapUnaryFunction::__anon71b1765c0102(const FExpressionNode& InOperand, const ContextType* Context)
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [=]
187 Возвращает ForwardReturnType(In(*InOperand.Cast<OperandType>()))
```

<a id="sym-1225464"></a>

## Impl::WrapUnaryFunction::__anon71b1765c0202

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 193 · function

```
Impl::WrapUnaryFunction::__anon71b1765c0202(const FExpressionNode& InOperand, const ContextType* Context)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [=]
194 Возвращает ForwardReturnType(In(*InOperand.Cast<OperandType>(), Context))
```

<a id="sym-1225465"></a>

## Impl::WrapBinaryFunction

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 207 · function

```
TOperatorJumpTable<ContextType>::FBinaryFunction Impl::WrapBinaryFunction(FuncType In)
```

AST · строки 207–232

```
209 Объявляет — constexpr uint32 NumArgs = Impl::TCallableInfo<FuncType>::NumArgs;
211 Если (NumArgs == 2)
214   Возвращает [=](const FExpressionNode& InLeftOperand, const FExpressionNode& InRightOperand, const ContextType* Context) { return ForwardReturnType(In(*InLeftOperand.Cast<LeftOperandType>(), *InRightOperand.Cast<RightOperandType>())); }
219 Иначе
219   Если (NumArgs == 3)
221     Возвращает [=](const FExpressionNode& InLeftOperand, const FExpressionNode& InRightOperand, const ContextType* Context) { return ForwardReturnType(In(*InLeftOperand.Cast<LeftOperandType>(), *InRightOperand.Cast<RightOperandType>(), Context)); }
226   Иначе
229     Операция — static_assert(sizeof(LeftOperandType) == 0, "FuncType has an unexpected number of parameters");
230     Возвращает nullptr
```

<a id="sym-1225466"></a>

## Impl::WrapBinaryFunction::__anon71b1765c0302

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 215 · function

```
Impl::WrapBinaryFunction::__anon71b1765c0302(const FExpressionNode& InLeftOperand, const FExpressionNode& InRightOperand, const ContextType* Context)
```

Лямбда AST · строки 215–217

```
214 Захват лямбды — [=]
216 Возвращает ForwardReturnType(In(*InLeftOperand.Cast<LeftOperandType>(), *InRightOperand.Cast<RightOperandType>()))
```

<a id="sym-1225467"></a>

## Impl::WrapBinaryFunction::__anon71b1765c0402

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 222 · function

```
Impl::WrapBinaryFunction::__anon71b1765c0402(const FExpressionNode& InLeftOperand, const FExpressionNode& InRightOperand, const ContextType* Context)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [=]
223 Возвращает ForwardReturnType(In(*InLeftOperand.Cast<LeftOperandType>(), *InRightOperand.Cast<RightOperandType>(), Context))
```

<a id="sym-1225468"></a>

## Impl::WrapShortCircuitFunction

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 236 · function

```
TOperatorJumpTable<ContextType>::FShortCircuit Impl::WrapShortCircuitFunction(FuncType In)
```

AST · строки 236–261

```
238 Объявляет — constexpr uint32 NumArgs = Impl::TCallableInfo<FuncType>::NumArgs;
240 Если (NumArgs == 1)
243   Возвращает [=](const FExpressionNode& InOperand, const ContextType* Context) { return In(*InOperand.Cast<OperandType>()); }
248 Иначе
248   Если (NumArgs == 2)
250     Возвращает [=](const FExpressionNode& InOperand, const ContextType* Context) { return In(*InOperand.Cast<OperandType>(), Context); }
255   Иначе
258     Операция — static_assert(sizeof(OperandType) == 0, "FuncType has an unexpected number of parameters");
259     Возвращает nullptr
```

<a id="sym-1225469"></a>

## Impl::WrapShortCircuitFunction::__anon71b1765c0502

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 244 · function

```
Impl::WrapShortCircuitFunction::__anon71b1765c0502(const FExpressionNode& InOperand, const ContextType* Context)
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [=]
245 Возвращает In(*InOperand.Cast<OperandType>())
```

<a id="sym-1225470"></a>

## Impl::WrapShortCircuitFunction::__anon71b1765c0602

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 251 · function

```
Impl::WrapShortCircuitFunction::__anon71b1765c0602(const FExpressionNode& InOperand, const ContextType* Context)
```

Лямбда AST · строки 251–253

```
250 Захват лямбды — [=]
252 Возвращает In(*InOperand.Cast<OperandType>(), Context)
```

<a id="sym-1225471"></a>

## FExpressionNode::FExpressionNode

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 268 · function

```
FExpressionNode::FExpressionNode(T In)
```

AST · строки 268–273

```
269 Инициализирует — : TypeId(TGetExpressionNodeTypeId<T>::GetTypeId())
272 Операция — ::new((void*)InlineBytes) typename Impl::TStorageTypeDeduction<T, MaxStackAllocationSize>::Type(MoveTemp(In))
```

<a id="sym-1225472"></a>

## FExpressionNode::Cast

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 276 · function

```
const T * FExpressionNode::Cast() const
```

AST · строки 276–283

```
278 Если (TypeId == TGetExpressionNodeTypeId<T>::GetTypeId())
280   Возвращает reinterpret_cast<const typename Impl::TStorageTypeDeduction<T, MaxStackAllocationSize>::Type*>(InlineBytes)->Access()
282 Возвращает nullptr
```

<a id="sym-1225473"></a>

## TOperatorJumpTable::ExecBinary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 288 · function

```
FExpressionResult TOperatorJumpTable::ExecBinary(const TExpressionToken<CharType> & Operator,const TExpressionToken<CharType> & L,const TExpressionToken<CharType> & R,const ContextType * Context) const
```

AST · строки 288–301

```
290 Объявляет — FOperatorFunctionID ID = { Operator.Node.GetTypeId(), L.Node.GetTypeId(), R.Node.GetTypeId() };
291 Если (const auto* Func = BinaryOps.Find(ID))
293   Возвращает (*Func)(L.Node, R.Node, Context)
296 Объявляет — FFormatOrderedArguments Args;
297 Вызывает Args.Add(FText::FromString(Operator.Context.GetString()))
298 Вызывает Args.Add(FText::FromString(L.Context.GetString()))
299 Вызывает Args.Add(FText::FromString(R.Context.GetString()))
300 Возвращает MakeError(FText::Format(LOCTEXT("BinaryExecutionError", "Binary operator {0} cannot operate on {1} and {2}"), Args))
```

<a id="sym-1225474"></a>

## TOperatorJumpTable::ShouldShortCircuit

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 304 · function

```
bool TOperatorJumpTable::ShouldShortCircuit(const TExpressionToken<CharType> & Operator,const TExpressionToken<CharType> & L,const ContextType * Context) const
```

AST · строки 304–313

```
306 Объявляет — FOperatorFunctionID ID = { Operator.Node.GetTypeId(), L.Node.GetTypeId(), FGuid() };
307 Если (const auto* Func = BinaryShortCircuits.Find(ID))
309   Возвращает (*Func)(L.Node, Context)
312 Возвращает false
```

<a id="sym-1225475"></a>

## TOperatorJumpTable::ExecPreUnary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 316 · function

```
FExpressionResult TOperatorJumpTable::ExecPreUnary(const TExpressionToken<CharType> & Operator,const TExpressionToken<CharType> & R,const ContextType * Context) const
```

AST · строки 316–328

```
318 Объявляет — FOperatorFunctionID ID = { Operator.Node.GetTypeId(), FGuid(), R.Node.GetTypeId() };
319 Если (const auto* Func = PreUnaryOps.Find(ID))
321   Возвращает (*Func)(R.Node, Context)
324 Объявляет — FFormatOrderedArguments Args;
325 Вызывает Args.Add(FText::FromString(Operator.Context.GetString()))
326 Вызывает Args.Add(FText::FromString(R.Context.GetString()))
327 Возвращает MakeError(FText::Format(LOCTEXT("PreUnaryExecutionError", "Pre-unary operator {0} cannot operate on {1}"), Args))
```

<a id="sym-1225476"></a>

## TOperatorJumpTable::ExecPostUnary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 331 · function

```
FExpressionResult TOperatorJumpTable::ExecPostUnary(const TExpressionToken<CharType> & Operator,const TExpressionToken<CharType> & L,const ContextType * Context) const
```

AST · строки 331–343

```
333 Объявляет — FOperatorFunctionID ID = { Operator.Node.GetTypeId(), L.Node.GetTypeId(), FGuid() };
334 Если (const auto* Func = PostUnaryOps.Find(ID))
336   Возвращает (*Func)(L.Node, Context)
339 Объявляет — FFormatOrderedArguments Args;
340 Вызывает Args.Add(FText::FromString(Operator.Context.GetString()))
341 Вызывает Args.Add(FText::FromString(L.Context.GetString()))
342 Возвращает MakeError(FText::Format(LOCTEXT("PostUnaryExecutionError", "Post-unary operator {0} cannot operate on {1}"), Args))
```

<a id="sym-1225477"></a>

## TOperatorJumpTable::MapPreUnary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 347 · function

```
void TOperatorJumpTable::MapPreUnary(FuncType InFunc)
```

AST · строки 347–358

```
349 Операция — using OperandType = std::decay_t<typename Impl::TCallableInfo<FuncType>::Arg1>;
351 Объявляет — FOperatorFunctionID ID = { TGetExpressionNodeTypeId<OperatorType>::GetTypeId(), FGuid(), TGetExpressionNodeTypeId<OperandType>::GetTypeId() };
357 Вызывает PreUnaryOps.Add(ID, Impl::WrapUnaryFunction<OperandType, ContextType>(InFunc))
```

<a id="sym-1225478"></a>

## TOperatorJumpTable::MapPostUnary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 362 · function

```
void TOperatorJumpTable::MapPostUnary(FuncType InFunc)
```

AST · строки 362–373

```
364 Операция — using OperandType = std::decay_t<typename Impl::TCallableInfo<FuncType>::Arg1>;
366 Объявляет — FOperatorFunctionID ID = { TGetExpressionNodeTypeId<OperatorType>::GetTypeId(), TGetExpressionNodeTypeId<OperandType>::GetTypeId(), FGuid() };
372 Вызывает PostUnaryOps.Add(ID, Impl::WrapUnaryFunction<OperandType, ContextType>(InFunc))
```

<a id="sym-1225479"></a>

## TOperatorJumpTable::MapBinary

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 377 · function

```
void TOperatorJumpTable::MapBinary(FuncType InFunc)
```

AST · строки 377–389

```
379 Операция — using LeftOperandType = std::decay_t<typename Impl::TCallableInfo<FuncType>::Arg1>;
380 Операция — using RightOperandType = std::decay_t<typename Impl::TCallableInfo<FuncType>::Arg2>;
382 Объявляет — FOperatorFunctionID ID = { TGetExpressionNodeTypeId<OperatorType>::GetTypeId(), TGetExpressionNodeTypeId<LeftOperandType>::GetTypeId(), TGetExpressionNodeTypeId<RightOperandType>::GetTypeId() };
388 Вызывает BinaryOps.Add(ID, Impl::WrapBinaryFunction<LeftOperandType, RightOperandType, ContextType>(InFunc))
```

<a id="sym-1225480"></a>

## TOperatorJumpTable::MapShortCircuit

Source/Runtime/Core/Public/Misc/ExpressionParserTypes.inl, строка 393 · function

```
void TOperatorJumpTable::MapShortCircuit(FuncType InFunc)
```

AST · строки 393–404

```
395 Операция — using OperandType = std::decay_t<typename Impl::TCallableInfo<FuncType>::Arg1>;
397 Объявляет — FOperatorFunctionID ID = { TGetExpressionNodeTypeId<OperatorType>::GetTypeId(), TGetExpressionNodeTypeId<OperandType>::GetTypeId(), FGuid() };
403 Вызывает BinaryShortCircuits.Add(ID, Impl::WrapShortCircuitFunction<OperandType, ContextType>(InFunc))
```

<a id="sym-1225481"></a>

## FFbxErrorToken::Create

Source/Runtime/Core/Public/Misc/FbxErrors.h, строка 189 · function

```
TSharedRef<FFbxErrorToken> FFbxErrorToken::Create(const FName & InErrorName)
```

AST · строки 189–192

```
191 Возвращает MakeShareable(new FFbxErrorToken(InErrorName))
```

<a id="sym-1225482"></a>

## FFbxErrorToken::FFbxErrorToken

Source/Runtime/Core/Public/Misc/FbxErrors.h, строка 196 · prototype

```
FFbxErrorToken::FFbxErrorToken(const FName & InErrorName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199602)

Комментарий исходника

```
Private constructor
```

<a id="sym-1225483"></a>

## FFeedbackContext::Serialize

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 33 · prototype

```
void FFeedbackContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199605)

<a id="sym-1225484"></a>

## FFeedbackContext::Serialize

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 34 · prototype

```
void FFeedbackContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199606)

<a id="sym-1225485"></a>

## FFeedbackContext::SerializeRecord

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 35 · prototype

```
void FFeedbackContext::SerializeRecord(const UE::FLogRecord & Record)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199607)

<a id="sym-1225486"></a>

## FFeedbackContext::YesNof

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 38 · prototype

```
bool FFeedbackContext::YesNof(const FText & Question)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199613)

Комментарий исходника

```
Ask the user a binary question, returning their answer
```

<a id="sym-1225487"></a>

## FFeedbackContext::ReceivedUserCancel

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 45 · function

```
bool FFeedbackContext::ReceivedUserCancel()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-1225488"></a>

## FFeedbackContext::GetScopeStack

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 48 · function

```
UE_FORCEINLINE_HINT const FSlowTaskStack & FFeedbackContext::GetScopeStack() const
```

Границы Ctags · строки 48–51

```
50 Возвращает ScopeStack
```

<a id="sym-1225489"></a>

## FFeedbackContext::DECLARE_EVENT_OneParam

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 53 · prototype

```
FFeedbackContext::DECLARE_EVENT_OneParam(FFeedbackContext,FOnStartSlowTask,const FText & TaskName)
```

Явное объявление · строки 53–53

```
Объявляет событие. Аргументы объявления — (FFeedbackContext,FOnStartSlowTask,const FText & TaskName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1225490"></a>

## FFeedbackContext::OnStartSlowTask

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 54 · function

```
FOnStartSlowTask & FFeedbackContext::OnStartSlowTask()
```

Границы Ctags · строки 54–54

```
54 Возвращает StartSlowTaskEvent
```

<a id="sym-1225491"></a>

## FFeedbackContext::DECLARE_EVENT_TwoParams

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 56 · prototype

```
FFeedbackContext::DECLARE_EVENT_TwoParams(FFeedbackContext,FOnFinalizeSlowTask,const FText & TaskName,double DurationInSeconds)
```

Явное объявление · строки 56–56

```
Объявляет событие. Аргументы объявления — (FFeedbackContext,FOnFinalizeSlowTask,const FText & TaskName,double DurationInSeconds). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1225492"></a>

## FFeedbackContext::OnFinalizeSlowTask

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 57 · function

```
FOnFinalizeSlowTask & FFeedbackContext::OnFinalizeSlowTask()
```

Границы Ctags · строки 57–57

```
57 Возвращает FinalizeSlowTaskEvent
```

<a id="sym-1225493"></a>

## FFeedbackContext::DECLARE_EVENT_TwoParams

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 59 · prototype

```
FFeedbackContext::DECLARE_EVENT_TwoParams(FFeedbackContext,FOnStartSlowTaskWithGuid,FGuid Guid,const FText & TaskName)
```

Явное объявление · строки 59–59

```
Объявляет событие. Аргументы объявления — (FFeedbackContext,FOnStartSlowTaskWithGuid,FGuid Guid,const FText & TaskName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1225494"></a>

## FFeedbackContext::OnStartSlowTaskWithGuid

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 60 · function

```
FOnStartSlowTaskWithGuid & FFeedbackContext::OnStartSlowTaskWithGuid()
```

Границы Ctags · строки 60–60

```
60 Возвращает StartSlowTaskWithGuidEvent
```

<a id="sym-1225495"></a>

## FFeedbackContext::DECLARE_EVENT_TwoParams

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 62 · prototype

```
FFeedbackContext::DECLARE_EVENT_TwoParams(FFeedbackContext,FOnFinalizeSlowTaskWithGuid,FGuid Guid,const FText & TaskName)
```

Явное объявление · строки 62–62

```
Объявляет событие. Аргументы объявления — (FFeedbackContext,FOnFinalizeSlowTaskWithGuid,FGuid Guid,const FText & TaskName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1225496"></a>

## FFeedbackContext::OnFinalizeSlowTaskWithGuid

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 63 · function

```
FOnFinalizeSlowTaskWithGuid & FFeedbackContext::OnFinalizeSlowTaskWithGuid()
```

Границы Ctags · строки 63–63

```
63 Возвращает FinalizeSlowTaskWithGuidEvent
```

<a id="sym-1225497"></a>

## FFeedbackContext::BeginSlowTask

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 66 · prototype

```
void FFeedbackContext::BeginSlowTask(const FText & Task,bool ShowProgressDialog,bool bShowCancelButton=false)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199616)

Комментарий исходника

```
** Legacy API - not deprecated as it's still in heavy use, but superceded by FScopedSlowTask ***
```

<a id="sym-1225498"></a>

## FFeedbackContext::UpdateProgress

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 67 · prototype

```
void FFeedbackContext::UpdateProgress(int32 Numerator,int32 Denominator)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199617)

<a id="sym-1225499"></a>

## FFeedbackContext::StatusUpdate

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 68 · prototype

```
void FFeedbackContext::StatusUpdate(int32 Numerator,int32 Denominator,const FText & StatusText)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199618)

<a id="sym-1225500"></a>

## FFeedbackContext::StatusForceUpdate

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 69 · prototype

```
void FFeedbackContext::StatusForceUpdate(int32 Numerator,int32 Denominator,const FText & StatusText)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199619)

<a id="sym-1225501"></a>

## FFeedbackContext::EndSlowTask

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 70 · prototype

```
void FFeedbackContext::EndSlowTask()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199620)

<a id="sym-1225502"></a>

## FFeedbackContext::StartSlowTask

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 78 · function

```
void FFeedbackContext::StartSlowTask(const FText & Task,bool bShowCancelButton=false)
```

AST · строки 78–86

```
80 Записывает в TaskName значение Task
81 Записывает в TaskGuid значение FGuid::NewGuid()
82 Записывает в TaskStartTime значение FPlatformTime::Seconds()
83 Записывает в GIsSlowTask значение true
84 Вызывает StartSlowTaskEvent.Broadcast(TaskName)
85 Вызывает StartSlowTaskWithGuidEvent.Broadcast(TaskGuid, TaskName)
```

<a id="sym-1225503"></a>

## FFeedbackContext::FinalizeSlowTask

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 91 · function

```
void FFeedbackContext::FinalizeSlowTask()
```

AST · строки 91–97

```
93 Объявляет — const double TaskDuration = FPlatformTime::Seconds() - TaskStartTime;
94 Вызывает FinalizeSlowTaskEvent.Broadcast(TaskName, TaskDuration)
95 Вызывает FinalizeSlowTaskWithGuidEvent.Broadcast(TaskGuid, TaskName)
96 Записывает в GIsSlowTask значение false
```

<a id="sym-1225504"></a>

## FFeedbackContext::ProgressReported

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 104 · function

```
void FFeedbackContext::ProgressReported(const float TotalProgressInterp,FText DisplayMessage)
```

AST · строки 104–110

```
106 Если (TotalProgressInterp > 0)
108   Вызывает FCoreDelegates::ApplicationHeartbeat.Broadcast()
```

<a id="sym-1225505"></a>

## FFeedbackContext::IsPlayingInEditor

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 113 · prototype

```
bool FFeedbackContext::IsPlayingInEditor() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199621)

Комментарий исходника

```
Called to check whether we are playing in editor when starting a slow task
```

<a id="sym-1225506"></a>

## FFeedbackContext::ResolveVerbosity

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 115 · prototype

```
ELogVerbosity::Type FFeedbackContext::ResolveVerbosity(ELogVerbosity::Type Verbosity) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199608)

<a id="sym-1225507"></a>

## FFeedbackContext::FormatLine

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 117 · prototype

```
void FFeedbackContext::FormatLine(FStringBuilderBase & Out,const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time,ELogVerbosity::Type * OutVerbosity=nullptr) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199609)

<a id="sym-1225508"></a>

## FFeedbackContext::FormatRecordLine

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 118 · prototype

```
void FFeedbackContext::FormatRecordLine(FStringBuilderBase & Out,const UE::FLogRecord & Record,ELogVerbosity::Type * OutVerbosity=nullptr) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199610)

<a id="sym-1225509"></a>

## FFeedbackContext::GetContext

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 121 · function

```
FContextSupplier * FFeedbackContext::GetContext() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 121–121

```
121 Возвращает nullptr
```

<a id="sym-1225510"></a>

## FFeedbackContext::SetContext

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 122 · function

```
void FFeedbackContext::SetContext(FContextSupplier * InContext)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1225511"></a>

## FFeedbackContext::ShowBuildProgressWindow

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 125 · function

```
TWeakPtr<class SBuildProgressWidget> FFeedbackContext::ShowBuildProgressWindow()
```

AST · строки 125–125

```
125 Возвращает TWeakPtr<class SBuildProgressWidget>()
```

<a id="sym-1225512"></a>

## FFeedbackContext::CloseBuildProgressWindow

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 126 · function

```
void FFeedbackContext::CloseBuildProgressWindow()
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1225513"></a>

## FFeedbackContext::FFeedbackContext

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 133 · prototype

```
FFeedbackContext::FFeedbackContext()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199603)

<a id="sym-1225514"></a>

## FFeedbackContext::~FFeedbackContext

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 134 · prototype

```
FFeedbackContext::~FFeedbackContext()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199604)

<a id="sym-1225515"></a>

## FFeedbackContext::GetWarnings

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 137 · function

```
void FFeedbackContext::GetWarnings(TArray<FString> & OutWarnings) const
```

AST · строки 137–141

```
139 Объявляет — FScopeLock WarningsAndErrorsLock(&WarningsAndErrorsCritical);
140 Записывает в OutWarnings значение Warnings
```

<a id="sym-1225516"></a>

## FFeedbackContext::GetNumWarnings

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 142 · function

```
int32 FFeedbackContext::GetNumWarnings() const
```

Возвращает результат Warnings.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Warnings.Num()
```

<a id="sym-1225517"></a>

## FFeedbackContext::GetErrors

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 148 · function

```
void FFeedbackContext::GetErrors(TArray<FString> & OutErrors) const
```

AST · строки 148–152

```
150 Объявляет — FScopeLock WarningsAndErrorsLock(&WarningsAndErrorsCritical);
151 Записывает в OutErrors значение Errors
```

<a id="sym-1225518"></a>

## FFeedbackContext::GetNumErrors

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 153 · function

```
int32 FFeedbackContext::GetNumErrors() const
```

Возвращает результат Errors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает Errors.Num()
```

<a id="sym-1225519"></a>

## FFeedbackContext::GetErrorsAndWarningsAndEmpty

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 159 · function

```
void FFeedbackContext::GetErrorsAndWarningsAndEmpty(TArray<FString> & OutWarningsAndErrors)
```

AST · строки 159–164

```
161 Объявляет — FScopeLock WarningsAndErrorsLock(&WarningsAndErrorsCritical);
162 Записывает в OutWarningsAndErrors значение MoveTemp(Errors)
163 Обновляет OutWarningsAndErrors операцией += с MoveTemp(Warnings)
```

<a id="sym-1225520"></a>

## FFeedbackContext::ClearWarningsAndErrors

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 166 · function

```
void FFeedbackContext::ClearWarningsAndErrors()
```

AST · строки 166–171

```
168 Объявляет — FScopeLock WarningsAndErrorsLock(&WarningsAndErrorsCritical);
169 Вызывает Errors.Empty()
170 Вызывает Warnings.Empty()
```

<a id="sym-1225521"></a>

## FFeedbackContext::AddToHistory

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 174 · prototype

```
void FFeedbackContext::AddToHistory(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199611)

<a id="sym-1225522"></a>

## FFeedbackContext::AddRecordToHistory

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 175 · prototype

```
void FFeedbackContext::AddRecordToHistory(const UE::FLogRecord & Record)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199612)

<a id="sym-1225523"></a>

## FFeedbackContext::FFeedbackContext

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 177 · prototype

```
FFeedbackContext::FFeedbackContext(const FFeedbackContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1225524"></a>

## FFeedbackContext::operator =

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 178 · prototype

```
FFeedbackContext & FFeedbackContext::operator =(const FFeedbackContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1225525"></a>

## FFeedbackContext::GetScopeStackSharedPtr

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 211 · function

```
const TSharedPtr<FSlowTaskStack> & FFeedbackContext::GetScopeStackSharedPtr() const
```

Границы Ctags · строки 211–218

```
213 Если (!ScopeStackSharedPtr)
215   Записывает в ScopeStackSharedPtr значение MakeShareable(const_cast<FSlowTaskStack*>(&ScopeStack), [](FSlowTaskStack*){})
217 Возвращает ScopeStackSharedPtr
```

<a id="sym-1225526"></a>

## FFeedbackContext::GetScopeStackSharedPtr::__anon8f6300390102

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 215 · function

```
FFeedbackContext::GetScopeStackSharedPtr::__anon8f6300390102(FSlowTaskStack*)
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — []
215 Пустое тело функции.
```

<a id="sym-1225527"></a>

## FFeedbackContext::RequestUpdateUI

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 223 · prototype

```
void FFeedbackContext::RequestUpdateUI(bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199614)

Комментарий исходника

```
Ask that the UI be updated as a result of the scope stack changing
```

<a id="sym-1225528"></a>

## FFeedbackContext::UpdateUI

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 226 · prototype

```
void FFeedbackContext::UpdateUI()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199615)

Комментарий исходника

```
Update the UI as a result of the scope stack changing
```

<a id="sym-1225529"></a>

## FFeedbackContext::AddWarning

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 232 · function

```
void FFeedbackContext::AddWarning(const FString & InWarning)
```

AST · строки 232–236

```
234 Объявляет — FScopeLock WarningsAndErrorsLock(&WarningsAndErrorsCritical);
235 Вызывает Warnings.Add(InWarning)
```

<a id="sym-1225530"></a>

## FFeedbackContext::AddWarning

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 237 · function

```
void FFeedbackContext::AddWarning(FString && InWarning)
```

AST · строки 237–241

```
239 Объявляет — FScopeLock WarningsAndErrorsLock(&WarningsAndErrorsCritical);
240 Вызывает Warnings.Add(MoveTemp(InWarning))
```

<a id="sym-1225531"></a>

## FFeedbackContext::AddError

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 247 · function

```
void FFeedbackContext::AddError(const FString & InError)
```

AST · строки 247–251

```
249 Объявляет — FScopeLock WarningsAndErrorsLock(&WarningsAndErrorsCritical);
250 Вызывает Errors.Add(InError)
```

<a id="sym-1225532"></a>

## FFeedbackContext::AddError

Source/Runtime/Core/Public/Misc/FeedbackContext.h, строка 252 · function

```
void FFeedbackContext::AddError(FString && InError)
```

AST · строки 252–256

```
254 Объявляет — FScopeLock WarningsAndErrorsLock(&WarningsAndErrorsCritical);
255 Вызывает Errors.Add(MoveTemp(InError))
```

<a id="sym-1225533"></a>

## FFeedbackContextMarkup::ParseCommand

Source/Runtime/Core/Public/Misc/FeedbackContextMarkup.h, строка 30 · prototype

```
bool FFeedbackContextMarkup::ParseCommand(const FString & Line,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199622)

Комментарий исходника

```
Markup stack manipulation.
```

<a id="sym-1225534"></a>

## FFeedbackContextMarkup::PipeProcessOutput

Source/Runtime/Core/Public/Misc/FeedbackContextMarkup.h, строка 33 · prototype

```
bool FFeedbackContextMarkup::PipeProcessOutput(const FText & Description,const FString & URL,const FString & Params,FFeedbackContext * Warn,int32 * OutExitCode)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199623)

Комментарий исходника

```
Utility functions for dealing with external processes.
```

<a id="sym-1225535"></a>

## FFeedbackContextMarkup::ReadToken

Source/Runtime/Core/Public/Misc/FeedbackContextMarkup.h, строка 38 · prototype

```
bool FFeedbackContextMarkup::ReadToken(const TCHAR * & Text,const TCHAR * Token)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199624)

Комментарий исходника

```
Try to read a single exact-match token from the input stream. Must be followed by whitespace or EOL.
```

<a id="sym-1225536"></a>

## FFeedbackContextMarkup::ReadProgress

Source/Runtime/Core/Public/Misc/FeedbackContextMarkup.h, строка 41 · prototype

```
bool FFeedbackContextMarkup::ReadProgress(const TCHAR * & Text,int32 & OutNumerator,int32 & OutDenominator)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199625)

Комментарий исходника

```
Read a progress value from the input stream. Valid forms are <Numerator>/<Denominator> or <Value>%
```

<a id="sym-1225537"></a>

## FFeedbackContextMarkup::ReadInteger

Source/Runtime/Core/Public/Misc/FeedbackContextMarkup.h, строка 44 · prototype

```
bool FFeedbackContextMarkup::ReadInteger(const TCHAR * & Text,uint32 & OutInteger)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199626)

Комментарий исходника

```
Read an integer from the input stream
```

<a id="sym-1225538"></a>

## FFeedbackContextMarkup::ReadString

Source/Runtime/Core/Public/Misc/FeedbackContextMarkup.h, строка 47 · prototype

```
bool FFeedbackContextMarkup::ReadString(const TCHAR * & Text,FString & OutString)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199627)

Комментарий исходника

```
Read a string from the input stream
```

<a id="sym-1225539"></a>

## FFeedbackContextMarkup::SkipWhitespace

Source/Runtime/Core/Public/Misc/FeedbackContextMarkup.h, строка 50 · prototype

```
const TCHAR * FFeedbackContextMarkup::SkipWhitespace(const TCHAR * Text)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199628)

Комментарий исходника

```
Skip over a sequence of whitespace characters in the input stream and returns a pointer to the next character
```

<a id="sym-1225540"></a>

## TFieldPtrAccessor::TFieldPtrAccessor

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 43 · function

```
TFieldPtrAccessor::TFieldPtrAccessor(TFunction<T * ()> InGet,TFunction<void (T *)> InSet)
```

AST · строки 43–47

```
44 Инициализирует — : Get(MoveTemp(InGet)) , Set(MoveTemp(InSet))
46 Пустое тело функции.
```

<a id="sym-1225541"></a>

## TFieldPtrAccessor::__anonf86234860102

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 52 · function

```
T * TFieldPtrAccessor::__anonf86234860102()
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — [this]
52 Возвращает CapturedValue
```

<a id="sym-1225542"></a>

## TFieldPtrAccessor::__anonf86234860202

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 53 · function

```
TFieldPtrAccessor::__anonf86234860202(T* InPtr)
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [this]
53 Записывает в CapturedValue значение InPtr
```

<a id="sym-1225543"></a>

## TFieldPtrAccessor::TFieldPtrAccessor

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 50 · function

```
TFieldPtrAccessor::TFieldPtrAccessor(T * InValue=nullptr)
```

AST · строки 50–55

```
51 Инициализирует — : CapturedValue(InValue) , Get([this]()-> T* { return CapturedValue; }) , Set([this](T* InPtr) { CapturedValue = InPtr; })
54 Пустое тело функции.
```

<a id="sym-1225544"></a>

## TFieldPtrAccessor::__anonf86234860302

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 60 · function

```
T * TFieldPtrAccessor::__anonf86234860302()
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this]
60 Возвращает CapturedValue
```

<a id="sym-1225545"></a>

## TFieldPtrAccessor::__anonf86234860402

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 61 · function

```
TFieldPtrAccessor::__anonf86234860402(T* InPtr)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [this]
61 Записывает в CapturedValue значение InPtr
```

<a id="sym-1225546"></a>

## TFieldPtrAccessor::TFieldPtrAccessor

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 58 · function

```
TFieldPtrAccessor::TFieldPtrAccessor(const TFieldPtrAccessor & Other)
```

AST · строки 58–63

```
59 Инициализирует — : CapturedValue(Other.Get()) , Get([this]()-> T* { return CapturedValue; }) , Set([this](T* InPtr) { CapturedValue = InPtr; })
62 Пустое тело функции.
```

<a id="sym-1225547"></a>

## TFieldPtrAccessor::operator =

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 65 · prototype

```
TFieldPtrAccessor & TFieldPtrAccessor::operator =(const TFieldPtrAccessor & Other)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1225548"></a>

## TFieldPtrAccessor::operator =

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 66 · prototype

```
TFieldPtrAccessor & TFieldPtrAccessor::operator =(TFieldPtrAccessor &&)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1225549"></a>

## TFieldPtrAccessor::operator ->

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 68 · function

```
T * TFieldPtrAccessor::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Get()
```

<a id="sym-1225550"></a>

## TFieldPtrAccessor::operator bool

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 73 · function

```
TFieldPtrAccessor::operator bool() const
```

Границы Ctags · строки 73–76

```
75 Возвращает Get() != nullptr
```

<a id="sym-1225551"></a>

## TFieldPtrAccessor::operator T*

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 78 · function

```
TFieldPtrAccessor::operator T*() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78–81

```
80 Возвращает Get()
```

<a id="sym-1225552"></a>

## TFieldPtrAccessor::operator OtherT*

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 84 · function

```
TFieldPtrAccessor::operator OtherT*() const
```

Границы Ctags · строки 84–87

```
86 Возвращает (OtherT*)Get()
```

<a id="sym-1225553"></a>

## TFieldPtrAccessor::operator !

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 89 · function

```
bool TFieldPtrAccessor::operator !() const
```

AST · строки 89–92

```
91 Возвращает Get() == nullptr
```

<a id="sym-1225554"></a>

## TFieldPtrAccessor::operator ==

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 94 · function

```
bool TFieldPtrAccessor::operator ==(const T * OtherPtr) const
```

AST · строки 94–97

```
96 Возвращает Get() == OtherPtr
```

<a id="sym-1225555"></a>

## TFieldPtrAccessor::operator !=

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 99 · function

```
bool TFieldPtrAccessor::operator !=(const T * OtherPtr) const
```

AST · строки 99–102

```
101 Возвращает Get() != OtherPtr
```

<a id="sym-1225556"></a>

## TFieldPtrAccessor::operator =

Source/Runtime/Core/Public/Misc/FieldAccessor.h, строка 104 · function

```
TFieldPtrAccessor & TFieldPtrAccessor::operator =(T * OtherPtr)
```

Границы Ctags · строки 104–108

```
106 Вызывает Set(OtherPtr)
107 Возвращает *this
```

<a id="sym-1225557"></a>

## FFileHelper::BufferToString

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 70 · prototype

```
void FFileHelper::BufferToString(FString & Result,const uint8 * Buffer,int32 Size)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199632)

Комментарий исходника

```
Load a text file to an FString.
Supports all combination of ANSI/Unicode files and platforms.
```

<a id="sym-1225558"></a>

## FFileHelper::LoadFileToArray

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 79 · prototype

```
bool FFileHelper::LoadFileToArray(TArray<uint8> & Result,const TCHAR * Filename,uint32 Flags=0)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199629)

Комментарий исходника

```
Load a binary file to a dynamic array with two uninitialized bytes at end as padding.

@param Result    Receives the contents of the file
@param Filename  The file to read
@param Flags     Flags to pass to IFileManager::CreateFileReader
```

<a id="sym-1225559"></a>

## FFileHelper::LoadFileToArray

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 88 · prototype

```
bool FFileHelper::LoadFileToArray(TArray64<uint8> & Result,const TCHAR * Filename,uint32 Flags=0)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199630)

Комментарий исходника

```
Load a binary file to a dynamic array with two uninitialized bytes at end as padding.

@param Result    Receives the contents of the file
@param Filename  The file to read
@param Flags     Flags to pass to IFileManager::CreateFileReader
```

<a id="sym-1225560"></a>

## FFileHelper::LoadFileInBlocks

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 112 · prototype

```
bool FFileHelper::LoadFileInBlocks(FStringView Filename,TFunctionRef<void (FMemoryView)> BlockVisitor,int64 Offset=0,int64 Size=-1,uint32 Flags=0,int64 BlockSize=0)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199631)

Комментарий исходника

```
Load a binary file a block at a time into a buffer and call the visitor each time the buffer is populated
with a new block. This uses less memory and has higher cache coherency than loading the entire file into
a block of bytes, and is more performant than reading the file a byte at a time. Useful for e.g. hashing or
parsing.

@param Filename The file to read
@param BlockVisitor Function called repeatedly with each sequential block.
       Size of the input might change for performance and should not be assumed. Possibly the entire file will
       be passed in a single block. If LoadFileInBlocks returns true, the sum of sizes in each call to
       BlockVisitor equals the size of the requested range of the the file on disk. If the requested range
       has size 0, LoadFileInBlocks will return true and the BlockVisitor will not be called.
@param Offset Start of the range of bytes to read from the file. If less than zero or larger than filesize,
       it will be silently clamped to the [0,FileSize] range. This may result in LoadFileInBlocks returning true
       but using an empty range and not calling BlockVisitor.
@param Length of the range of bytes to read from the file. If less than zero, all bytes between Offset and end
       of file are read. If larger than the size of the range between Offset and end of file, it will be
       silently shortened to the size of the range.
@param Flags Flags to pass to IFileManager::CreateFileReader
@param BlockSize Size of the internally-allocated buffer to read bytes into and pass to each call to
       BlockVisitor. Sizes <= 0 use the default-selected block size for the current platform.
```

<a id="sym-1225561"></a>

## FFileHelper::LoadFileToString

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 121 · prototype

```
bool FFileHelper::LoadFileToString(FString & Result,FArchive & Reader,EHashOptions VerifyFlags=EHashOptions::None)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199633)

Комментарий исходника

```
Loads a text file from an FArchive to an FString. Supports all combination of ANSI/Unicode files and platforms.

@param Result       String representation of the loaded file
@param Reader       The archive to load from
@param VerifyFlags  Flags controlling the hash verification behavior ( see EHashOptions )
```

<a id="sym-1225562"></a>

## FFileHelper::LoadFileToString

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 130 · prototype

```
bool FFileHelper::LoadFileToString(FString & Result,const TCHAR * Filename,EHashOptions VerifyFlags=EHashOptions::None,uint32 ReadFlags=0)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199634)

Комментарий исходника

```
Load a text file to an FString. Supports all combination of ANSI/Unicode files and platforms.

@param Result       String representation of the loaded file
@param Filename     Name of the file to load
@param VerifyFlags  Flags controlling the hash verification behavior ( see EHashOptions )
```

<a id="sym-1225563"></a>

## FFileHelper::LoadFileToString

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 140 · prototype

```
bool FFileHelper::LoadFileToString(FString & Result,IPlatformFile * PlatformFile,const TCHAR * Filename,EHashOptions VerifyFlags=EHashOptions::None,uint32 ReadFlags=0)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199636)

Комментарий исходника

```
Load a text file to an FString. Supports all combination of ANSI/Unicode files and platforms.

@param Result       String representation of the loaded file
@param PlatformFile PlatformFile interface to use
@param Filename     Name of the file to load
@param VerifyFlags  Flags controlling the hash verification behavior ( see EHashOptions )
```

<a id="sym-1225564"></a>

## FFileHelper::LoadFileToStringAsync

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 155 · prototype

```
UE::Tasks::TTask<TValueOrError<FString,FFileSystemError>> FFileHelper::LoadFileToStringAsync(const TCHAR * Filename,FLoadFileAsyncOptions Options)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199638)

Комментарий исходника

```
Asynchronously load a text file to an FString. Supports all combination of ANSI/Unicode files and platforms.

@param Filename     Name of the file to load
@param Options	   Additional options to control behavior, use designated initializers for customization.

e.g. 
@code
FFileHelper::LoadFileToStringAsync(TEXT("foo.txt"), {});
FFileHelper::LoadFileToStringAsync(TEXT("foo.txt"),
		{ .OverridePlatformFile = MyPlatformFile, .FileOpenFlags = IPlatformFile::EOpenReadFlags::NoBuffering });
@endcode
```

<a id="sym-1225565"></a>

## FFileHelper::LoadFileToStringArray

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 163 · prototype

```
bool FFileHelper::LoadFileToStringArray(TArray<FString> & Result,const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199643)

Комментарий исходника

```
Load a text file to an array of strings. Supports all combination of ANSI/Unicode files and platforms.

@param Result       String representation of the loaded file
@param Filename     Name of the file to load
```

<a id="sym-1225566"></a>

## FFileHelper::LoadFileToStringArrayWithPredicate

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 172 · prototype

```
bool FFileHelper::LoadFileToStringArrayWithPredicate(TArray<FString> & Result,const TCHAR * Filename,TFunctionRef<bool (const FString &)> Predicate)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199645)

Комментарий исходника

```
Load a text file to an array of strings, filtered by a user-defined predicate. Supports all combination of ANSI/Unicode files and platforms.

@param Result       String representation of the loaded file
@param Filename     Name of the file to load
@param Predicate    Condition for whether or not to add the line to the array
```

<a id="sym-1225567"></a>

## FFileHelper::LoadFileToStringWithLineVisitor

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 180 · prototype

```
bool FFileHelper::LoadFileToStringWithLineVisitor(const TCHAR * Filename,TFunctionRef<void (FStringView Line)> Visitor)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199650)

Комментарий исходника

```
Load a text file and invoke a visitor for each line. Supports all combination of ANSI/Unicode files and platforms.

@param Filename     Name of the file to load
@param Visitor      Visitor to invoke for each non-empty line in the file
```

<a id="sym-1225568"></a>

## FFileHelper::SaveArrayToFile

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 185 · prototype

```
bool FFileHelper::SaveArrayToFile(TArrayView64<const uint8> Array,const TCHAR * Filename,IFileManager * FileManager=& IFileManager::Get (),uint32 WriteFlags=0)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199651)

Комментарий исходника

```
Save a binary array to a file.
```

<a id="sym-1225569"></a>

## FFileHelper::SaveArrayToFile

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 190 · prototype

```
bool FFileHelper::SaveArrayToFile(const TArray64<uint8> & Array,const TCHAR * Filename,IFileManager * FileManager=& IFileManager::Get (),uint32 WriteFlags=0)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199652)

Комментарий исходника

```
Save a binary array to a file.
```

<a id="sym-1225570"></a>

## FFileHelper::SaveStringToFile

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 196 · prototype

```
bool FFileHelper::SaveStringToFile(FStringView String,const TCHAR * Filename,EEncodingOptions EncodingOptions=EEncodingOptions::AutoDetect,IFileManager * FileManager=& IFileManager::Get (),uint32 WriteFlags=0)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199653)

Комментарий исходника

```
Write the FString to a file.
Supports all combination of ANSI/Unicode files and platforms.
```

<a id="sym-1225571"></a>

## FFileHelper::SaveStringArrayToFile

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 202 · prototype

```
bool FFileHelper::SaveStringArrayToFile(const TArray<FString> & Lines,const TCHAR * Filename,EEncodingOptions EncodingOptions=EEncodingOptions::AutoDetect,IFileManager * FileManager=& IFileManager::Get (),uint32 WriteFlags=0)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199654)

Комментарий исходника

```
Write the FString to a file.
Supports all combination of ANSI/Unicode files and platforms.
```

<a id="sym-1225572"></a>

## FFileHelper::CreateBitmap

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 225 · prototype

```
bool FFileHelper::CreateBitmap(const TCHAR * Pattern,int32 DataWidth,int32 DataHeight,const struct FColor * Data,FIntRect * SubRectangle=NULL,IFileManager * FileManager=& IFileManager::Get (),FString * OutFilename=NULL,bool bInWriteAlpha=false,EColorChannel ColorChannel=EColorChannel::All)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199657)

Комментарий исходника

```
Saves a 24/32Bit BMP file to disk for debug image dump purposes

for general image saving (to BMP or any other format); use FImageUtils::SaveImage instead
CreateBitmap is mainly for debug dump images

note this also calls SendDataToPCViaUnrealConsole
  and uses GenerateNextBitmapFilename if Pattern does not have ".bmp" on it

@param Pattern filename with path, must not be 0, if with "bmp" extension (e.g. "out.bmp") the filename stays like this, if without (e.g. "out") automatic index numbers are addended (e.g. "out00002.bmp")
@param DataWidth - Width of the bitmap supplied in Data >0
@param DataHeight - Height of the bitmap supplied in Data >0
@param Data must not be 0
@param SubRectangle optional, specifies a sub-rectangle of the source image to save out. If NULL, the whole bitmap is saved
@param FileManager must not be 0
@param OutFilename optional, if specified filename will be output
@param bInWriteAlpha optional, specifies whether to write out the alpha channel. Will force BMP V4 format.
@param ColorChannel optional, specifies a specific channel to write out (will be written out to all channels gray scale).

@return true if success
```

<a id="sym-1225573"></a>

## FFileHelper::GenerateNextBitmapFilename

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 237 · prototype

```
bool FFileHelper::GenerateNextBitmapFilename(const FString & Pattern,const FString & Extension,FString & OutFilename,IFileManager * FileManager=& IFileManager::Get ())
```

[Разбор связанной реализации](symbols-1200.md#sym-1199655)

Комментарий исходника

```
Generates the next unique bitmap filename with a specified extension

@param Pattern		Filename with path, but without extension.
@param Extension		File extension to be appended
@param OutFilename	Reference to an FString where the newly generated filename will be placed
@param FileManager	Reference to a IFileManager (or the global instance by default)

@return true if success
```

<a id="sym-1225574"></a>

## FFileHelper::GenerateDateTimeBasedBitmapFilename

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 248 · prototype

```
void FFileHelper::GenerateDateTimeBasedBitmapFilename(const FString & Pattern,const FString & Extension,FString & OutFilename)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199656)

Комментарий исходника

```
Generates the next unique bitmap filename with a specified extension

@param Pattern		Filename with path, but without extension.
@param Extension		File extension to be appended
@param OutFilename	Reference to an FString where the newly generated filename will be placed

@return true if success
```

<a id="sym-1225575"></a>

## FFileHelper::LoadANSITextFileToStrings

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 260 · prototype

```
bool FFileHelper::LoadANSITextFileToStrings(const TCHAR * InFilename,IFileManager * InFileManager,TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199658)

Комментарий исходника

```
Load the given ANSI text file to an array of strings - one FString per line of the file.
Intended for use in simple text parsing actions

@param	InFilename			The text file to read, full path
@param	InFileManager		The filemanager to use - NULL will use &IFileManager::Get()
@param	OutStrings			The array of FStrings to fill in

@return	bool				true if successful, false if not
```

<a id="sym-1225576"></a>

## FFileHelper::IsFilenameValidForSaving

Source/Runtime/Core/Public/Misc/FileHelper.h, строка 269 · prototype

```
bool FFileHelper::IsFilenameValidForSaving(const FString & Filename,FText & OutError)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199659)

Комментарий исходника

```
Checks to see if a filename is valid for saving.
A filename must be under FPlatformMisc::GetMaxPathLength() to be saved

@param Filename	Filename, with or without path information, to check.
@param OutError	If an error occurs, this is the reason why
```

<a id="sym-1225577"></a>

## TFilterCollection::~TFilterCollection

Source/Runtime/Core/Public/Misc/FilterCollection.h, строка 23 · function

```
TFilterCollection::~TFilterCollection()
```

AST · строки 23–34

```
25 Цикл — for( auto Iterator = ChildFilters.CreateIterator(); Iterator; ++Iterator )
27   Объявляет — const TSharedPtr< IFilter< ItemType > >& Filter = *Iterator;
29   Если ( Filter.IsValid() )
31     Вызывает Filter->OnChanged().RemoveAll( this )
```

<a id="sym-1225578"></a>

## TFilterCollection::Add

Source/Runtime/Core/Public/Misc/FilterCollection.h, строка 42 · function

```
int32 TFilterCollection::Add(const TSharedPtr<IFilter<ItemType>> & Filter)
```

AST · строки 42–60

```
44 Объявляет — int32 ExistingIdx;
45 Если ( ChildFilters.Find(Filter, ExistingIdx) )
48   Возвращает ExistingIdx
51 Если ( Filter.IsValid() )
53   Вызывает Filter->OnChanged().AddSP( this, &TFilterCollection::OnChildFilterChanged )
56 Объявляет — int32 Result = ChildFilters.Add( Filter );
57 Вызывает ChangedEvent.Broadcast()
59 Возвращает Result
```

<a id="sym-1225579"></a>

## TFilterCollection::Remove

Source/Runtime/Core/Public/Misc/FilterCollection.h, строка 68 · function

```
int32 TFilterCollection::Remove(const TSharedPtr<IFilter<ItemType>> & Filter)
```

AST · строки 68–84

```
70 Если (Filter.IsValid())
72   Вызывает Filter->OnChanged().RemoveAll(this)
75 Объявляет — int32 Result = ChildFilters.Remove( Filter );
78 Если (Result > 0)
80   Вызывает ChangedEvent.Broadcast()
83 Возвращает Result
```

<a id="sym-1225580"></a>

## TFilterCollection::GetFilterAtIndex

Source/Runtime/Core/Public/Misc/FilterCollection.h, строка 92 · function

```
TSharedPtr<IFilter<ItemType>> TFilterCollection::GetFilterAtIndex(int32 Index)
```

Возвращает результат индексирования ChildFilters значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа ChildFilters.

AST · строки 92–95

```
94 Возвращает ChildFilters[Index]
```

<a id="sym-1225581"></a>

## TFilterCollection::Num

Source/Runtime/Core/Public/Misc/FilterCollection.h, строка 98 · function

```
UE_FORCEINLINE_HINT int32 TFilterCollection::Num() const
```

Возвращает результат ChildFilters.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает ChildFilters.Num()
```

<a id="sym-1225582"></a>

## TFilterCollection::PassesAllFilters

Source/Runtime/Core/Public/Misc/FilterCollection.h, строка 109 · function

```
bool TFilterCollection::PassesAllFilters(ItemType InItem) const
```

AST · строки 109–120

```
111 Перебор — for (const TSharedPtr<IFilter<ItemType>>& Filter : ChildFilters)
113   Если ( !Filter->PassesFilter( InItem ) )
115     Возвращает false
119 Возвращает true
```

<a id="sym-1225583"></a>

## TFilterCollection::DECLARE_EVENT

Source/Runtime/Core/Public/Misc/FilterCollection.h, строка 123 · prototype

```
TFilterCollection::DECLARE_EVENT(TFilterCollection<ItemType>,FChangedEvent)
```

Явное объявление · строки 123–123

```
Объявляет событие. Аргументы объявления — (TFilterCollection<ItemType>,FChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1225584"></a>

## TFilterCollection::OnChanged

Source/Runtime/Core/Public/Misc/FilterCollection.h, строка 124 · function

```
FChangedEvent & TFilterCollection::OnChanged()
```

Границы Ctags · строки 124–124

```
124 Возвращает ChangedEvent
```

<a id="sym-1225585"></a>

## TFilterCollection::begin

Source/Runtime/Core/Public/Misc/FilterCollection.h, строка 130 · function

```
UE_REWRITE RangedForIteratorType TFilterCollection::begin()
```

Возвращает результат ChildFilters.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает ChildFilters.begin()
```

<a id="sym-1225586"></a>

## TFilterCollection::begin

Source/Runtime/Core/Public/Misc/FilterCollection.h, строка 131 · function

```
UE_REWRITE RangedForConstIteratorType TFilterCollection::begin() const
```

Возвращает результат ChildFilters.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает ChildFilters.begin()
```

<a id="sym-1225587"></a>

## TFilterCollection::end

Source/Runtime/Core/Public/Misc/FilterCollection.h, строка 132 · function

```
UE_REWRITE RangedForIteratorType TFilterCollection::end()
```

Возвращает результат ChildFilters.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает ChildFilters.end()
```

<a id="sym-1225588"></a>

## TFilterCollection::end

Source/Runtime/Core/Public/Misc/FilterCollection.h, строка 133 · function

```
UE_REWRITE RangedForConstIteratorType TFilterCollection::end() const
```

Возвращает результат ChildFilters.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает ChildFilters.end()
```

<a id="sym-1225589"></a>

## TFilterCollection::OnChildFilterChanged

Source/Runtime/Core/Public/Misc/FilterCollection.h, строка 141 · function

```
void TFilterCollection::OnChildFilterChanged()
```

Передаёт управление ChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-1225590"></a>

## FFnv::MemFnv32

Source/Runtime/Core/Public/Misc/Fnv.h, строка 17 · prototype

```
uint32 FFnv::MemFnv32(const void * Data,int32 Length,uint32 FNV=0)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199662)

Комментарий исходника

```
generates FNV hash of the memory area
```

<a id="sym-1225591"></a>

## FFnv::MemFnv64

Source/Runtime/Core/Public/Misc/Fnv.h, строка 18 · prototype

```
uint64 FFnv::MemFnv64(const void * Data,int32 Length,uint64 FNV=0)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199663)

<a id="sym-1225592"></a>

## FForkProcessHelper::IsForkRequested

Source/Runtime/Core/Public/Misc/Fork.h, строка 49 · prototype

```
bool FForkProcessHelper::IsForkRequested()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199669)

Комментарий исходника

```
Returns true if the server process was launched with the intention to fork.
This could be a process on a fork-supported platform that will launch real child processes. (-WaitAndFork is set)
Or it could be a process that will simulate forking by tranforming itself into a child process via fake forking (-FakeForking is set)
```

<a id="sym-1225593"></a>

## FForkProcessHelper::IsForkedMultithreadInstance

Source/Runtime/Core/Public/Misc/Fork.h, строка 56 · prototype

```
bool FForkProcessHelper::IsForkedMultithreadInstance()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199671)

Комментарий исходника

```
Are we a forked process that supports multithreading
This only becomes true after its safe to be multithread.
Since a process can be forked mid-tick, there is a period of time where IsForkedChildProcess is true but IsForkedMultithreadInstance will be false
```

<a id="sym-1225594"></a>

## FForkProcessHelper::IsForkedChildProcess

Source/Runtime/Core/Public/Misc/Fork.h, строка 61 · prototype

```
bool FForkProcessHelper::IsForkedChildProcess()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199666)

Комментарий исходника

```
Is this a process that was forked
```

<a id="sym-1225595"></a>

## FForkProcessHelper::SetIsForkedChildProcess

Source/Runtime/Core/Public/Misc/Fork.h, строка 66 · prototype

```
void FForkProcessHelper::SetIsForkedChildProcess(uint16 ChildIndex=1)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199667)

Комментарий исходника

```
Sets the forked child process flag and index given to this child process
```

<a id="sym-1225596"></a>

## FForkProcessHelper::GetForkedChildProcessIndex

Source/Runtime/Core/Public/Misc/Fork.h, строка 71 · prototype

```
uint16 FForkProcessHelper::GetForkedChildProcessIndex()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199668)

Комментарий исходника

```
Returns the unique index of this forked child process. Index 0 is for the master server
```

<a id="sym-1225597"></a>

## FForkProcessHelper::OnForkingOccured

Source/Runtime/Core/Public/Misc/Fork.h, строка 76 · prototype

```
void FForkProcessHelper::OnForkingOccured()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199670)

Комментарий исходника

```
Event triggered when a fork occurred on the child process and its safe to create real threads
```

<a id="sym-1225598"></a>

## FForkProcessHelper::SupportsMultithreadingPostFork

Source/Runtime/Core/Public/Misc/Fork.h, строка 84 · prototype

```
bool FForkProcessHelper::SupportsMultithreadingPostFork()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199672)

Комментарий исходника

```
Tells if we allow multithreading on forked processes.
Default is set to false but can be configured to always be true via DEFAULT_MULTITHREAD_FORKED_PROCESSES
Enabled via -PostForkThreading
Disabled via -DisablePostForkThreading
```

<a id="sym-1225599"></a>

## FForkProcessHelper::CreateForkableThread

Source/Runtime/Core/Public/Misc/Fork.h, строка 94 · prototype

```
FRunnableThread * FForkProcessHelper::CreateForkableThread(class FRunnable * InRunnable,const TCHAR * InThreadName,uint32 InStackSize=0,EThreadPriority InThreadPri=TPri_Normal,uint64 InThreadAffinityMask=FPlatformAffinity::GetNoAffinityMask (),EThreadCreateFlags InCreateFlags=EThreadCreateFlags::None,bool bAllowPreFork=false)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193902)

Комментарий исходника

```
Creates a thread according to the environment it's in:
In environments with SupportsMultithreading: create a real thread that will tick the runnable object itself
In environments without multithreading: create a fake thread that is ticked by the main thread.
 In environments without multithreading but that allows multithreading post-fork: 
	If called on the original master process: will create a forkable thread that is ticked in the main thread pre-fork but becomes a real thread post-fork
     If called on a forked child process: will create a real thread immediately
```

<a id="sym-1225600"></a>

## FForkProcessHelper::LowLevelPreFork

Source/Runtime/Core/Public/Misc/Fork.h, строка 110 · prototype

```
void FForkProcessHelper::LowLevelPreFork()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199673)

Комментарий исходника

```
Performs low-level cross-platform actions that should happen immediately BEFORE forking in a well-specified order.
Runs after any higher level code like calling into game-level constructs or anything that may allocate memory.
E.g. notifies GMalloc to optimize for memory sharing across parent/child process
Note: This will be called multiple times on the parent before each fork.
```

<a id="sym-1225601"></a>

## FForkProcessHelper::LowLevelPostForkParent

Source/Runtime/Core/Public/Misc/Fork.h, строка 117 · prototype

```
void FForkProcessHelper::LowLevelPostForkParent()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199674)

Комментарий исходника

```
Performs low-level cross-platform actions that should happen immediately AFTER forking in the PARENT process in a well-specified order.
Runs before any higher level code like calling into game-level constructs.
E.g. notifies GMalloc to optimize for memory sharing across parent/child process
```

<a id="sym-1225602"></a>

## FForkProcessHelper::LowLevelPostForkChild

Source/Runtime/Core/Public/Misc/Fork.h, строка 124 · prototype

```
void FForkProcessHelper::LowLevelPostForkChild(uint16 ChildIndex=1)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199675)

Комментарий исходника

```
Performs low-level cross-platform actions that should happen immediately AFTER forking in the CHILD process in a well-specified order.
Runs before any higher level code like calling into game-level constructs.
E.g. notifies GMalloc to optimize for memory sharing across parent/child process
```

<a id="sym-1225603"></a>

## FFrameNumber::FFrameNumber

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 19 · function

```
FFrameNumber::FFrameNumber()
```

AST · строки 19–21

```
20 Инициализирует — : Value(0)
21 Пустое тело функции.
```

<a id="sym-1225604"></a>

## FFrameNumber::FFrameNumber

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 27 · function

```
FFrameNumber::FFrameNumber(T InValue)
```

AST · строки 27–29

```
28 Инициализирует — : Value(InValue)
29 Пустое тело функции.
```

<a id="sym-1225605"></a>

## FFrameNumber::Serialize

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 40 · prototype

```
bool FFrameNumber::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199676)

<a id="sym-1225606"></a>

## FFrameNumber::operator +=

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 42 · function

```
FFrameNumber & FFrameNumber::operator +=(FFrameNumber RHS)
```

Границы Ctags · строки 42–42

```
42 Обновляет Value операцией += с RHS.Value
42 Возвращает *this
```

<a id="sym-1225607"></a>

## FFrameNumber::operator -=

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 43 · function

```
FFrameNumber & FFrameNumber::operator -=(FFrameNumber RHS)
```

Границы Ctags · строки 43–43

```
43 Обновляет Value операцией -= с RHS.Value
43 Возвращает *this
```

<a id="sym-1225608"></a>

## FFrameNumber::operator %=

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 44 · function

```
FFrameNumber & FFrameNumber::operator %=(FFrameNumber RHS)
```

Границы Ctags · строки 44–44

```
44 Обновляет Value операцией %= с RHS.Value
44 Возвращает *this
```

<a id="sym-1225609"></a>

## FFrameNumber::operator ++

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 46 · function

```
FFrameNumber & FFrameNumber::operator ++()
```

Границы Ctags · строки 46–46

```
46 Операция — ++Value
46 Возвращает *this
```

<a id="sym-1225610"></a>

## FFrameNumber::operator --

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 47 · function

```
FFrameNumber & FFrameNumber::operator --()
```

Границы Ctags · строки 47–47

```
47 Операция — --Value
47 Возвращает *this
```

<a id="sym-1225611"></a>

## FFrameNumber::operator ++

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 49 · function

```
FFrameNumber FFrameNumber::operator ++(int32)
```

AST · строки 49–49

```
49 Объявляет — FFrameNumber Ret = *this;
49 Операция — ++Value
49 Возвращает Ret
```

<a id="sym-1225612"></a>

## FFrameNumber::operator --

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 50 · function

```
FFrameNumber FFrameNumber::operator --(int32)
```

AST · строки 50–50

```
50 Объявляет — FFrameNumber Ret = *this;
50 Операция — --Value
50 Возвращает Ret
```

<a id="sym-1225613"></a>

## operator ==

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 52 · function

```
bool operator ==(FFrameNumber A,FFrameNumber B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 52–52

```
52 Возвращает A.Value == B.Value
```

<a id="sym-1225614"></a>

## operator !=

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 53 · function

```
bool operator !=(FFrameNumber A,FFrameNumber B)
```

Результат определяет оператор != для левого операнда A.Value и правого операнда B.Value.

AST · строки 53–53

```
53 Возвращает A.Value != B.Value
```

<a id="sym-1225615"></a>

## operator <

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 55 · function

```
bool operator <(FFrameNumber A,FFrameNumber B)
```

Результат определяет оператор < для левого операнда A.Value и правого операнда B.Value.

AST · строки 55–55

```
55 Возвращает A.Value < B.Value
```

<a id="sym-1225616"></a>

## operator >

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 56 · function

```
bool operator >(FFrameNumber A,FFrameNumber B)
```

Результат определяет оператор > для левого операнда A.Value и правого операнда B.Value.

AST · строки 56–56

```
56 Возвращает A.Value > B.Value
```

<a id="sym-1225617"></a>

## operator <=

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 57 · function

```
bool operator <=(FFrameNumber A,FFrameNumber B)
```

Результат определяет оператор <= для левого операнда A.Value и правого операнда B.Value.

AST · строки 57–57

```
57 Возвращает A.Value <= B.Value
```

<a id="sym-1225618"></a>

## operator >=

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 58 · function

```
bool operator >=(FFrameNumber A,FFrameNumber B)
```

Результат определяет оператор >= для левого операнда A.Value и правого операнда B.Value.

AST · строки 58–58

```
58 Возвращает A.Value >= B.Value
```

<a id="sym-1225619"></a>

## operator +

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 60 · function

```
FFrameNumber operator +(FFrameNumber A,FFrameNumber B)
```

Возвращает результат FFrameNumber с аргументами A.Value + B.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает FFrameNumber(A.Value + B.Value)
```

<a id="sym-1225620"></a>

## operator -

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 61 · function

```
FFrameNumber operator -(FFrameNumber A,FFrameNumber B)
```

Возвращает результат FFrameNumber с аргументами A.Value - B.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает FFrameNumber(A.Value - B.Value)
```

<a id="sym-1225621"></a>

## operator %

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 62 · function

```
FFrameNumber operator %(FFrameNumber A,FFrameNumber B)
```

Возвращает результат FFrameNumber с аргументами A.Value % B.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает FFrameNumber(A.Value % B.Value)
```

<a id="sym-1225622"></a>

## operator -

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 64 · function

```
FFrameNumber operator -(FFrameNumber A)
```

Возвращает результат FFrameNumber с аргументами -A.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает FFrameNumber(-A.Value)
```

<a id="sym-1225623"></a>

## operator *

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 66 · function

```
FFrameNumber operator *(FFrameNumber A,float Scalar)
```

AST · строки 66–66

```
66 Возвращает FFrameNumber(static_cast<int32>(FMath::Clamp(FMath::FloorToDouble(double(A.Value) * Scalar), (double)TNumericLimits<int32>::Min(), (double)TNumericLimits<int32>::Max())))
```

<a id="sym-1225624"></a>

## operator /

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 67 · function

```
FFrameNumber operator /(FFrameNumber A,float Scalar)
```

AST · строки 67–67

```
67 Возвращает FFrameNumber(static_cast<int32>(FMath::Clamp(FMath::FloorToDouble(double(A.Value) / Scalar), (double)TNumericLimits<int32>::Min(), (double)TNumericLimits<int32>::Max())))
```

<a id="sym-1225625"></a>

## GetTypeHash

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 69 · function

```
uint32 GetTypeHash(FFrameNumber A)
```

AST · строки 69–72

```
71 Возвращает A.Value
```

<a id="sym-1225626"></a>

## TNumericLimits::Min

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 85 · function

```
NumericType TNumericLimits::Min()
```

AST · строки 85–88

```
87 Возвращает MIN_int32
```

<a id="sym-1225627"></a>

## TNumericLimits::Max

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 90 · function

```
NumericType TNumericLimits::Max()
```

AST · строки 90–93

```
92 Возвращает MAX_int32
```

<a id="sym-1225628"></a>

## TNumericLimits::Lowest

Source/Runtime/Core/Public/Misc/FrameNumber.h, строка 95 · function

```
NumericType TNumericLimits::Lowest()
```

Возвращает результат Min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает Min()
```

<a id="sym-1225629"></a>

## FFrameRate::FFrameRate

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 25 · function

```
FFrameRate::FFrameRate()
```

AST · строки 25–27

```
26 Инициализирует — : Numerator(60000), Denominator(1)
27 Пустое тело функции.
```

<a id="sym-1225630"></a>

## FFrameRate::FFrameRate

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 29 · function

```
FFrameRate::FFrameRate(uint32 InNumerator,uint32 InDenominator)
```

AST · строки 29–31

```
30 Инициализирует — : Numerator(InNumerator), Denominator(InDenominator)
31 Пустое тело функции.
```

<a id="sym-1225631"></a>

## FFrameRate::IsValid

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 48 · function

```
bool FFrameRate::IsValid() const
```

Результат определяет оператор > для левого операнда Denominator и правого операнда 0.

AST · строки 48–51

```
50 Возвращает Denominator > 0
```

<a id="sym-1225632"></a>

## FFrameRate::AsInterval

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 58 · prototype

```
double FFrameRate::AsInterval() const
```

[Разбор связанной реализации](symbols-1226.md#sym-1225656)

Комментарий исходника

```
Get the decimal representation of this framerate's interval

@return The time in seconds for a single frame under this frame rate
```

<a id="sym-1225633"></a>

## FFrameRate::AsDecimal

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 65 · prototype

```
double FFrameRate::AsDecimal() const
```

[Разбор связанной реализации](symbols-1226.md#sym-1225657)

Комментарий исходника

```
Get the decimal representation of this framerate

@return The number of frames per second
```

<a id="sym-1225634"></a>

## FFrameRate::AsSeconds

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 73 · prototype

```
double FFrameRate::AsSeconds(FFrameTime FrameNumber) const
```

[Разбор связанной реализации](symbols-1226.md#sym-1225658)

Комментарий исходника

```
Convert the specified frame number to a floating-point number of seconds based on this framerate

@param FrameNumber         The frame number to convert
@return The number of seconds that the specified frame number represents
```

<a id="sym-1225635"></a>

## FFrameRate::AsFrameTime

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 81 · prototype

```
FFrameTime FFrameRate::AsFrameTime(double InTimeSeconds) const
```

[Разбор связанной реализации](symbols-1226.md#sym-1225659)

Комментарий исходника

```
Convert the specified time in seconds to a frame number by rounding down to the nearest integer.

@param InTimeSeconds       The time to convert in seconds
@return A frame number that represents the supplied time. Rounded down to the nearest integer.
```

<a id="sym-1225636"></a>

## FFrameRate::AsFrameNumber

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 89 · prototype

```
FFrameNumber FFrameRate::AsFrameNumber(double InTimeSeconds) const
```

[Разбор связанной реализации](symbols-1226.md#sym-1225660)

Комментарий исходника

```
Convert the specified time in seconds to a frame number by rounding down to the nearest integer.

@param InTimeSeconds       The time to convert in seconds
@return A frame number that represents the supplied time. Rounded down to the nearest integer.
```

<a id="sym-1225637"></a>

## FFrameRate::IsMultipleOf

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 94 · prototype

```
bool FFrameRate::IsMultipleOf(FFrameRate Other) const
```

[Разбор связанной реализации](symbols-1226.md#sym-1225664)

Комментарий исходника

```
Check whether this frame rate is a multiple of another
```

<a id="sym-1225638"></a>

## FFrameRate::IsFactorOf

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 99 · prototype

```
bool FFrameRate::IsFactorOf(FFrameRate Other) const
```

[Разбор связанной реализации](symbols-1226.md#sym-1225665)

Комментарий исходника

```
Check whether this frame rate is a factor of another
```

<a id="sym-1225639"></a>

## FFrameRate::TransformTime

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 109 · prototype

```
FFrameTime FFrameRate::TransformTime(FFrameTime SourceTime,FFrameRate SourceRate,FFrameRate DestinationRate)
```

[Разбор связанной реализации](symbols-1226.md#sym-1225662)

Комментарий исходника

```
Convert the specified time from one framerate to another framerate

@param SourceTime         The frame number to convert
@param SourceRate         The source frame rate
@param DestinationRate    The destination frame rate
@return A frame time in the destination frame rate
```

<a id="sym-1225640"></a>

## FFrameRate::Snap

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 119 · prototype

```
FFrameTime FFrameRate::Snap(FFrameTime SourceTime,FFrameRate SourceRate,FFrameRate SnapToRate)
```

[Разбор связанной реализации](symbols-1226.md#sym-1225663)

Комментарий исходника

```
Snap a time specified in one framerate, to another

@param SourceTime         The frame number to convert
@param SourceRate         The source frame rate
@param SnapToRate         The destination frame rate
@return A frame time in the destination frame rate
```

<a id="sym-1225641"></a>

## FFrameRate::ToPrettyText

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 125 · prototype

```
FText FFrameRate::ToPrettyText() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199690)

Комментарий исходника

```
Convert this frame rate to a prettified text string.
@note: Does not check against decorated frame rate names in FCommonFrameRates
```

<a id="sym-1225642"></a>

## FFrameRate::ComputeGridSpacing

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 137 · prototype

```
bool FFrameRate::ComputeGridSpacing(const float PixelsPerSecond,double & OutMajorInterval,int32 & OutMinorDivisions,float MinTickPx=30.f,float DesiredMajorTickPx=120.f) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199691)

Комментарий исходника

```
Compute a desirable grid spacing for the specified screen units

@param PixelsPerSecond    The number of pixels representing a second of time
@param OutMajorInterval   (Out) The interval in seconds at which to draw major grid lines
@param OutMinorDivisions  (Out) The number of divisions to draw between major tick lines
@param MinTickPx          (Optional) The smallest size in pixels that is desirable between ticks
@param DesiredMajorTickPx (Optional) The desired size to compute major tick lines from
@return True if a valid grid spacing was computed, false otherwise.
```

<a id="sym-1225643"></a>

## FFrameRate::MaxSeconds

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 142 · prototype

```
double FFrameRate::MaxSeconds() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199689)

Комментарий исходника

```
Get the maximum number of seconds representable with this framerate
```

<a id="sym-1225644"></a>

## FFrameRate::Reciprocal

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 147 · function

```
FFrameRate FFrameRate::Reciprocal() const
```

Возвращает результат FFrameRate с аргументами Denominator, Numerator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает FFrameRate(Denominator, Numerator)
```

<a id="sym-1225645"></a>

## operator ==

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 152 · function

```
bool operator ==(const FFrameRate & A,const FFrameRate & B)
```

AST · строки 152–155

```
154 Возвращает A.Numerator == B.Numerator && A.Denominator == B.Denominator
```

<a id="sym-1225646"></a>

## operator !=

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 157 · function

```
bool operator !=(const FFrameRate & A,const FFrameRate & B)
```

AST · строки 157–160

```
159 Возвращает A.Numerator != B.Numerator || A.Denominator != B.Denominator
```

<a id="sym-1225647"></a>

## operator *

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 162 · function

```
FFrameRate operator *(FFrameRate A,FFrameRate B)
```

Возвращает результат FFrameRate с аргументами A.Numerator * B.Numerator, A.Denominator * B.Denominator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает FFrameRate(A.Numerator * B.Numerator, A.Denominator * B.Denominator)
```

<a id="sym-1225648"></a>

## operator /

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 167 · function

```
FFrameRate operator /(FFrameRate A,FFrameRate B)
```

Возвращает результат FFrameRate с аргументами A.Numerator * B.Denominator, A.Denominator * B.Numerator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает FFrameRate(A.Numerator * B.Denominator, A.Denominator * B.Numerator)
```

<a id="sym-1225649"></a>

## operator /

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 172 · function

```
double operator /(FFrameNumber Frame,FFrameRate Rate)
```

AST · строки 172–175

```
174 Возвращает Rate.AsSeconds(FFrameTime(Frame))
```

<a id="sym-1225650"></a>

## operator /

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 177 · function

```
TRange<double> operator /(const TRange<FFrameNumber> & FrameRange,FFrameRate Rate)
```

AST · строки 177–195

```
179 Объявляет — TRangeBound<FFrameNumber> LowerBound = FrameRange.GetLowerBound();
180 Объявляет — TRangeBound<FFrameNumber> UpperBound = FrameRange.GetUpperBound();
182 Возвращает TRange<double>( LowerBound.IsOpen() ? TRangeBound<double>::Open() : LowerBound.IsInclusive() ? TRangeBound<double>::Inclusive(Rate.AsSeconds(LowerBound.GetValue())) : TRangeBound<double>::Inclusive(Rate.AsSeconds(LowerBound.GetValue()+1)), UpperBound.IsOpen() ? TRangeBound<double>::Open() : UpperBound.IsInclusive() ? TRangeBound<double>::Exclusive(Rate.AsSeconds(UpperBound.GetValue()+1)) : TRangeBound<double>::Exclusive(Rate.AsSeconds(UpperBound.GetValue())) )
```

<a id="sym-1225651"></a>

## operator /

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 197 · function

```
double operator /(FFrameTime FrameTime,FFrameRate Rate)
```

Возвращает результат Rate.AsSeconds с аргументами FrameTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает Rate.AsSeconds(FrameTime)
```

<a id="sym-1225652"></a>

## operator *

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 202 · function

```
FFrameTime operator *(double TimeInSeconds,FFrameRate Rate)
```

Возвращает результат Rate.AsFrameTime с аргументами TimeInSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает Rate.AsFrameTime(TimeInSeconds)
```

<a id="sym-1225653"></a>

## operator *

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 207 · function

```
FFrameTime operator *(float TimeInSeconds,FFrameRate Rate)
```

Возвращает результат Rate.AsFrameTime с аргументами TimeInSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает Rate.AsFrameTime(TimeInSeconds)
```

<a id="sym-1225654"></a>

## GetTypeHash

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 212 · function

```
uint32 GetTypeHash(const FFrameRate & Rate)
```

AST · строки 212–215

```
214 Возвращает HashCombine(GetTypeHash(Rate.Numerator), GetTypeHash(Rate.Denominator))
```

<a id="sym-1225655"></a>

## FFrameRate::Serialize

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 219 · prototype

```
bool FFrameRate::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199695)

<a id="sym-1225656"></a>

## FFrameRate::AsInterval

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 222 · function

```
double FFrameRate::AsInterval() const
```

AST · строки 222–225

```
224 Возвращает double(Denominator) / double(Numerator)
```

<a id="sym-1225657"></a>

## FFrameRate::AsDecimal

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 227 · function

```
double FFrameRate::AsDecimal() const
```

AST · строки 227–230

```
229 Возвращает double(Numerator) / double(Denominator)
```

<a id="sym-1225658"></a>

## FFrameRate::AsSeconds

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 232 · function

```
double FFrameRate::AsSeconds(FFrameTime FrameTime) const
```

AST · строки 232–238

```
234 Объявляет — const int64 IntegerPart = FrameTime.GetFrame().Value * int64(Denominator);
235 Объявляет — const double FloatPart = FrameTime.GetSubFrame() * double(Denominator);
237 Возвращает (double(IntegerPart) + FloatPart) / Numerator
```

<a id="sym-1225659"></a>

## FFrameRate::AsFrameTime

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 240 · function

```
FFrameTime FFrameRate::AsFrameTime(double TimeInSeconds) const
```

AST · строки 240–256

```
243 Объявляет — const double TimeAsFrame = (TimeInSeconds * Numerator) / Denominator;
244 Объявляет — FFrameNumber FrameNumber = static_cast<int32>(FMath::Clamp(FMath::FloorToDouble(TimeAsFrame), static_cast<double>(TNumericLimits<int32>::Min()), static_cast<double>(TNumericLimits<int32>::Max())));
246 Объявляет — float SubFrame = static_cast<float>(TimeAsFrame - FMath::FloorToDouble(TimeAsFrame));
247 Объявляет — const int32 TruncatedSubFrame = FMath::TruncToInt(SubFrame);
248 Обновляет SubFrame операцией -= с static_cast<float>(TruncatedSubFrame)
249 Обновляет FrameNumber.Value операцией += с TruncatedSubFrame
250 Если (SubFrame > 0.f)
252   Записывает в SubFrame значение FMath::Min(SubFrame, FFrameTime::MaxSubframe)
255 Возвращает FFrameTime(FrameNumber, SubFrame)
```

<a id="sym-1225660"></a>

## FFrameRate::AsFrameNumber

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 258 · function

```
FFrameNumber FFrameRate::AsFrameNumber(double TimeInSeconds) const
```

AST · строки 258–263

```
261 Объявляет — const double TimeAsFrame = (static_cast<double>(TimeInSeconds) * Numerator) / Denominator;
262 Возвращает static_cast<int32>(FMath::Clamp(FMath::FloorToDouble(TimeAsFrame + static_cast<double>(FMath::TruncToInt(static_cast<float>(TimeAsFrame - FMath::FloorToDouble(TimeAsFrame))))), static_cast<double>(TNumericLimits<int32>::Min()), static_cast<double>(TNumericLimits<int32>::Max())))
```

<a id="sym-1225661"></a>

## ConvertFrameTime

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 265 · function

```
FFrameTime ConvertFrameTime(FFrameTime SourceTime,FFrameRate SourceRate,FFrameRate DestinationRate)
```

AST · строки 265–300

```
267 Если (SourceRate == DestinationRate)
269   Возвращает SourceTime
275 Вызывает check(SourceRate.Numerator != 0)
279 Объявляет — volatile int64 NewNumerator = static_cast<int64>(DestinationRate.Numerator) * SourceRate.Denominator;
280 Объявляет — volatile int64 NewDenominator = static_cast<int64>(DestinationRate.Denominator) * SourceRate.Numerator;
282 Объявляет — double NewNumerator_d = double(NewNumerator);
283 Объявляет — double NewDenominator_d = double(NewDenominator);
286 Объявляет — int64 IntegerPart = ( (int64)(SourceTime.GetFrame().Value) * NewNumerator ) / NewDenominator;
287 Объявляет — const double IntegerFloatPart = ((double(SourceTime.GetFrame().Value) * double(NewNumerator)) / double(NewDenominator)) - double(IntegerPart);
288 Объявляет — const double FloatPart = ((SourceTime.GetSubFrame() * NewNumerator_d) / NewDenominator_d) + IntegerFloatPart;
289 Объявляет — const double FloatPartFloored = FMath::FloorToDouble(FloatPart);
290 Объявляет — const int64 FloatAsInt = int64(FloatPartFloored);
291 Обновляет IntegerPart операцией += с FloatAsInt
292 Объявляет — float SubFrame = static_cast<float>(FloatPart - FloatPartFloored);
293 Если (SubFrame > 0.f)
295   Записывает в SubFrame значение FMath::Min(SubFrame, FFrameTime::MaxSubframe)
298 Записывает в IntegerPart значение FMath::Clamp<int64>(IntegerPart,TNumericLimits<int32>::Min(),TNumericLimits<int32>::Max())
299 Возвращает FFrameTime(static_cast<int32>(IntegerPart), SubFrame)
```

<a id="sym-1225662"></a>

## FFrameRate::TransformTime

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 302 · function

```
FFrameTime FFrameRate::TransformTime(FFrameTime SourceTime,FFrameRate SourceRate,FFrameRate DestinationRate)
```

Возвращает результат ConvertFrameTime с аргументами SourceTime, SourceRate, DestinationRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает ConvertFrameTime(SourceTime, SourceRate, DestinationRate)
```

<a id="sym-1225663"></a>

## FFrameRate::Snap

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 307 · function

```
FFrameTime FFrameRate::Snap(FFrameTime SourceTime,FFrameRate SourceRate,FFrameRate SnapToRate)
```

AST · строки 307–310

```
309 Возвращает ConvertFrameTime(ConvertFrameTime(SourceTime, SourceRate, SnapToRate).RoundToFrame(), SnapToRate, SourceRate)
```

<a id="sym-1225664"></a>

## FFrameRate::IsMultipleOf

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 312 · function

```
bool FFrameRate::IsMultipleOf(FFrameRate Other) const
```

AST · строки 312–318

```
314 Объявляет — int64 CommonValueA = int64(Numerator) * Other.Denominator;
315 Объявляет — int64 CommonValueB = int64(Other.Numerator) * Denominator;
317 Возвращает CommonValueA <= CommonValueB && CommonValueB % CommonValueA == 0
```

<a id="sym-1225665"></a>

## FFrameRate::IsFactorOf

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 320 · function

```
bool FFrameRate::IsFactorOf(FFrameRate Other) const
```

Возвращает результат Other.IsMultipleOf с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает Other.IsMultipleOf(*this)
```

<a id="sym-1225666"></a>

## ParseFrameRate

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 329 · prototype

```
TValueOrError<FFrameRate,FExpressionError> ParseFrameRate(const TCHAR * FrameRateString)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199692)

Комментарий исходника

```
Attempt to parse a frame rate from a string
Note: user code may need to #include "Misc/ExpressionParserTypes.h"
```

<a id="sym-1225667"></a>

## TryParseString

Source/Runtime/Core/Public/Misc/FrameRate.h, строка 334 · prototype

```
bool TryParseString(FFrameRate & OutFrameRate,const TCHAR * InString)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199693)

Комментарий исходника

```
Common Lex::TryParseString overload for FFrameRate
```

<a id="sym-1225668"></a>

## FFrameTime::FFrameTime

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 23 · prototype

```
FFrameTime::FFrameTime()
```

[Разбор связанной реализации](symbols-1226.md#sym-1225697)

Комментарий исходника

```
Default constructor initializing to zero
```

<a id="sym-1225669"></a>

## FFrameTime::FFrameTime

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 29 · prototype

```
FFrameTime::FFrameTime(T InFrameNumber)
```

[Разбор связанной реализации](symbols-1226.md#sym-1225698)

Комментарий исходника

```
Implicit construction from a single integer, while disallowing implicit conversion from any other numeric type
```

<a id="sym-1225670"></a>

## FFrameTime::FFrameTime

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 34 · prototype

```
FFrameTime::FFrameTime(FFrameNumber InFrameNumber)
```

[Разбор связанной реализации](symbols-1226.md#sym-1225699)

Комментарий исходника

```
Implicit construction from a type-safe frame number
```

<a id="sym-1225671"></a>

## FFrameTime::FFrameTime

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 39 · prototype

```
FFrameTime::FFrameTime(FFrameNumber InFrameNumber,float InSubFrame)
```

[Разбор связанной реализации](symbols-1226.md#sym-1225700)

Комментарий исходника

```
Construction from a frame number and a sub frame
```

<a id="sym-1225672"></a>

## FFrameTime::operator =

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 44 · prototype

```
FFrameTime & FFrameTime::operator =(FFrameNumber InFrameNumber)
```

[Разбор связанной реализации](symbols-1226.md#sym-1225702)

Комментарий исходника

```
Assignment from a type-safe frame number
```

<a id="sym-1225673"></a>

## FFrameTime::Serialize

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 49 · prototype

```
bool FFrameTime::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1226.md#sym-1225701)

Комментарий исходника

```
Serializes the given FrameTime from or into the specified archive
```

<a id="sym-1225674"></a>

## FFrameTime::GetFrame

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 56 · function

```
UE_FORCEINLINE_HINT FFrameNumber FFrameTime::GetFrame() const
```

AST · строки 56–59

```
58 Возвращает FrameNumber
```

<a id="sym-1225675"></a>

## FFrameTime::GetSubFrame

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 64 · function

```
UE_FORCEINLINE_HINT float FFrameTime::GetSubFrame() const
```

AST · строки 64–67

```
66 Возвращает SubFrame
```

<a id="sym-1225676"></a>

## FFrameTime::FloorToFrame

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 72 · prototype

```
FFrameNumber FFrameTime::FloorToFrame() const
```

Комментарий исходника

```
Return the first frame number less than or equal to this frame time
```

<a id="sym-1225677"></a>

## FFrameTime::CeilToFrame

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 77 · prototype

```
FFrameNumber FFrameTime::CeilToFrame() const
```

Комментарий исходника

```
Return the next frame number greater than or equal to this frame time
```

<a id="sym-1225678"></a>

## FFrameTime::RoundToFrame

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 82 · prototype

```
FFrameNumber FFrameTime::RoundToFrame() const
```

Комментарий исходника

```
Round to the nearest frame number
```

<a id="sym-1225679"></a>

## FFrameTime::AsDecimal

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 88 · prototype

```
double FFrameTime::AsDecimal() const
```

Комментарий исходника

```
Retrieve a decimal representation of this frame time
Sub frames are always added to the current frame number, so for negative frame times, a time of -10 [sub frame 0.25] will yield a decimal value of -9.75.
```

<a id="sym-1225680"></a>

## FFrameTime::FromDecimal

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 94 · prototype

```
FFrameTime FFrameTime::FromDecimal(double InDecimalFrame)
```

[Разбор связанной реализации](symbols-1226.md#sym-1225707)

Комментарий исходника

```
Convert a decimal representation to a frame time
Note that sub frames are always positive, so negative decimal representations result in an inverted sub frame and floored frame number
```

<a id="sym-1225681"></a>

## operator <<

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 114 · function

```
FArchive & operator <<(FArchive & Ar,FFrameTime & FrameTime)
```

Границы Ctags · строки 114–118

```
116 Вызывает FrameTime.Serialize(Ar)
117 Возвращает Ar
```

<a id="sym-1225682"></a>

## operator ==

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 120 · function

```
UE_FORCEINLINE_HINT bool operator ==(FFrameTime A,FFrameTime B)
```

AST · строки 120–123

```
122 Возвращает A.FrameNumber == B.FrameNumber && A.SubFrame == B.SubFrame
```

<a id="sym-1225683"></a>

## operator !=

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 126 · function

```
UE_FORCEINLINE_HINT bool operator !=(FFrameTime A,FFrameTime B)
```

AST · строки 126–129

```
128 Возвращает A.FrameNumber != B.FrameNumber || A.SubFrame != B.SubFrame
```

<a id="sym-1225684"></a>

## operator >

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 132 · function

```
UE_FORCEINLINE_HINT bool operator >(FFrameTime A,FFrameTime B)
```

AST · строки 132–135

```
134 Возвращает A.FrameNumber > B.FrameNumber || ( A.FrameNumber == B.FrameNumber && A.SubFrame > B.SubFrame )
```

<a id="sym-1225685"></a>

## operator >=

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 138 · function

```
UE_FORCEINLINE_HINT bool operator >=(FFrameTime A,FFrameTime B)
```

AST · строки 138–141

```
140 Возвращает A.FrameNumber > B.FrameNumber || ( A.FrameNumber == B.FrameNumber && A.SubFrame >= B.SubFrame )
```

<a id="sym-1225686"></a>

## operator <

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 144 · function

```
UE_FORCEINLINE_HINT bool operator <(FFrameTime A,FFrameTime B)
```

AST · строки 144–147

```
146 Возвращает A.FrameNumber < B.FrameNumber || ( A.FrameNumber == B.FrameNumber && A.SubFrame < B.SubFrame )
```

<a id="sym-1225687"></a>

## operator <=

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 150 · function

```
UE_FORCEINLINE_HINT bool operator <=(FFrameTime A,FFrameTime B)
```

AST · строки 150–153

```
152 Возвращает A.FrameNumber < B.FrameNumber || ( A.FrameNumber == B.FrameNumber && A.SubFrame <= B.SubFrame )
```

<a id="sym-1225688"></a>

## operator +=

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 156 · function

```
FFrameTime & operator +=(FFrameTime & LHS,FFrameTime RHS)
```

Границы Ctags · строки 156–165

```
158 Объявляет — float NewSubFrame = LHS.SubFrame + RHS.SubFrame;
159 Объявляет — const int64 NewFrameNumber = int64(LHS.FrameNumber.Value) + int64(RHS.FrameNumber.Value) + FMath::FloorToInt(NewSubFrame);
161 Записывает в LHS.FrameNumber значение static_cast<int32>(NewFrameNumber)
162 Записывает в LHS.SubFrame значение FMath::Frac(NewSubFrame)
164 Возвращает LHS
```

<a id="sym-1225689"></a>

## operator +

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 168 · function

```
FFrameTime operator +(FFrameTime A,FFrameTime B)
```

AST · строки 168–174

```
170 Объявляет — const float NewSubFrame = A.SubFrame + B.SubFrame;
171 Объявляет — const int64 NewFrameNumber = int64(A.FrameNumber.Value) + int64(B.FrameNumber.Value) + FMath::FloorToInt(NewSubFrame);
173 Возвращает FFrameTime(static_cast<int32>(NewFrameNumber), FMath::Frac(NewSubFrame))
```

<a id="sym-1225690"></a>

## operator -=

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 177 · function

```
FFrameTime & operator -=(FFrameTime & LHS,FFrameTime RHS)
```

Границы Ctags · строки 177–189

```
181 Объявляет — const float NewSubFrame = LHS.SubFrame - RHS.SubFrame;
182 Объявляет — const float FlooredSubFrame = FMath::FloorToFloat(NewSubFrame);
183 Объявляет — const int64 NewFrameNumber = int64(LHS.FrameNumber.Value) - int64(RHS.FrameNumber.Value) + FMath::TruncToInt(FlooredSubFrame);
185 Записывает в LHS.FrameNumber.Value значение static_cast<int32>(NewFrameNumber)
186 Записывает в LHS.SubFrame значение NewSubFrame - FlooredSubFrame
188 Возвращает LHS
```

<a id="sym-1225691"></a>

## operator -

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 192 · function

```
FFrameTime operator -(FFrameTime A,FFrameTime B)
```

AST · строки 192–201

```
196 Объявляет — const float NewSubFrame = A.SubFrame - B.SubFrame;
197 Объявляет — const float FlooredSubFrame = FMath::FloorToFloat(NewSubFrame);
198 Объявляет — const int64 NewFrameNumber = int64(A.FrameNumber.Value) - int64(B.FrameNumber.Value) + FMath::TruncToInt(FlooredSubFrame);
200 Возвращает FFrameTime(static_cast<int32>(NewFrameNumber), NewSubFrame - FlooredSubFrame)
```

<a id="sym-1225692"></a>

## operator %

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 204 · function

```
FFrameTime operator %(FFrameTime A,FFrameTime B)
```

AST · строки 204–221

```
206 Вызывает check(B.FrameNumber.Value != 0 || B.GetSubFrame() != 0.f)
208 Если (A.SubFrame == 0.f && B.SubFrame == 0.f)
210   Возвращает FFrameTime(A.FrameNumber % B.FrameNumber)
212 Иначе
214   Объявляет — FFrameTime Result = A;
215   Цикл с условием — while (Result >= B)
217     Записывает в Result значение Result - B
219   Возвращает Result
```

<a id="sym-1225693"></a>

## operator -

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 224 · function

```
FFrameTime operator -(FFrameTime A)
```

AST · строки 224–229

```
226 Возвращает A.GetSubFrame() == 0.f ? FFrameTime(-A.FrameNumber) : FFrameTime(-A.FrameNumber - 1, 1.f-A.GetSubFrame())
```

<a id="sym-1225694"></a>

## operator *

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 232 · function

```
UE_FORCEINLINE_HINT FFrameTime operator *(FFrameTime A,double Scalar)
```

AST · строки 232–235

```
234 Возвращает FFrameTime::FromDecimal(A.AsDecimal() * Scalar)
```

<a id="sym-1225695"></a>

## operator *

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 237 · function

```
UE_FORCEINLINE_HINT FFrameTime operator *(double Scalar,FFrameTime A)
```

AST · строки 237–240

```
239 Возвращает FFrameTime::FromDecimal(A.AsDecimal() * Scalar)
```

<a id="sym-1225696"></a>

## operator /

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 242 · function

```
UE_FORCEINLINE_HINT FFrameTime operator /(FFrameTime A,double Scalar)
```

AST · строки 242–245

```
244 Возвращает FFrameTime::FromDecimal(A.AsDecimal() / Scalar)
```

<a id="sym-1225697"></a>

## FFrameTime::FFrameTime

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 249 · function

```
FFrameTime::FFrameTime()
```

AST · строки 249–251

```
250 Инициализирует — : FrameNumber(0), SubFrame(0.f)
251 Пустое тело функции.
```

<a id="sym-1225698"></a>

## FFrameTime::FFrameTime

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 255 · function

```
FFrameTime::FFrameTime(T InFrameNumber)
```

AST · строки 255–257

```
256 Инициализирует — : FrameNumber(InFrameNumber), SubFrame(0.f)
257 Пустое тело функции.
```

<a id="sym-1225699"></a>

## FFrameTime::FFrameTime

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 260 · function

```
FFrameTime::FFrameTime(FFrameNumber InFrameNumber)
```

AST · строки 260–262

```
261 Инициализирует — : FrameNumber(InFrameNumber), SubFrame(0.f)
262 Пустое тело функции.
```

<a id="sym-1225700"></a>

## FFrameTime::FFrameTime

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 265 · function

```
FFrameTime::FFrameTime(FFrameNumber InFrameNumber,float InSubFrame)
```

AST · строки 265–272

```
266 Инициализирует — : FrameNumber(InFrameNumber), SubFrame(InSubFrame)
270 Записывает в SubFrame значение FMath::Clamp(InSubFrame + 0.5f - 0.5f, 0.f, MaxSubframe)
271 Вызывает checkSlow(SubFrame >= 0.f && SubFrame < 1.f)
```

<a id="sym-1225701"></a>

## FFrameTime::Serialize

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 275 · function

```
bool FFrameTime::Serialize(FArchive & Ar)
```

AST · строки 275–280

```
277 Операция — Ar << FrameNumber
278 Операция — Ar << SubFrame
279 Возвращает true
```

<a id="sym-1225702"></a>

## FFrameTime::operator =

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 283 · function

```
FFrameTime & FFrameTime::operator =(FFrameNumber InFrameNumber)
```

Границы Ctags · строки 283–288

```
285 Записывает в FrameNumber значение InFrameNumber
286 Записывает в SubFrame значение 0.f
287 Возвращает *this
```

<a id="sym-1225703"></a>

## FFrameTime::FloorToFrame

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 290 · function

```
UE_FORCEINLINE_HINT FFrameNumber FFrameTime::FloorToFrame() const
```

AST · строки 290–293

```
292 Возвращает FrameNumber
```

<a id="sym-1225704"></a>

## FFrameTime::CeilToFrame

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 296 · function

```
UE_FORCEINLINE_HINT FFrameNumber FFrameTime::CeilToFrame() const
```

AST · строки 296–299

```
298 Возвращает SubFrame == 0.f ? FrameNumber : FrameNumber+1
```

<a id="sym-1225705"></a>

## FFrameTime::RoundToFrame

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 302 · function

```
UE_FORCEINLINE_HINT FFrameNumber FFrameTime::RoundToFrame() const
```

AST · строки 302–305

```
304 Возвращает SubFrame < .5f ? FrameNumber : FrameNumber+1
```

<a id="sym-1225706"></a>

## FFrameTime::AsDecimal

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 308 · function

```
UE_FORCEINLINE_HINT double FFrameTime::AsDecimal() const
```

AST · строки 308–311

```
310 Возвращает double(FrameNumber.Value) + SubFrame
```

<a id="sym-1225707"></a>

## FFrameTime::FromDecimal

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 313 · function

```
FFrameTime FFrameTime::FromDecimal(double InDecimalFrame)
```

AST · строки 313–320

```
315 Объявляет — int32 NewFrame = static_cast<int32>(FMath::Clamp(FMath::FloorToDouble(InDecimalFrame), (double)TNumericLimits<int32>::Min(), (double)TNumericLimits<int32>::Max()));
318 Объявляет — double Fraction = InDecimalFrame - FMath::FloorToDouble(InDecimalFrame);
319 Возвращает FFrameTime(NewFrame, FMath::Clamp((float)Fraction, 0.0f, MaxSubframe))
```

<a id="sym-1225708"></a>

## LexToString

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 323 · function

```
FString LexToString(const FFrameTime InTime)
```

AST · строки 323–326

```
325 Возвращает FString::Printf(TEXT("Frame: %d Subframe: %f"), InTime.GetFrame().Value, InTime.GetSubFrame())
```

<a id="sym-1225709"></a>

## LexToShortString

Source/Runtime/Core/Public/Misc/FrameTime.h, строка 329 · function

```
FString LexToShortString(const FFrameTime InTime)
```

AST · строки 329–332

```
331 Возвращает FString::Printf(TEXT("%d.%f"), InTime.GetFrame().Value, InTime.GetSubFrame())
```

<a id="sym-1225710"></a>

## TFrameValue::TFrameValue

Source/Runtime/Core/Public/Misc/FrameValue.h, строка 22 · function

```
TFrameValue::TFrameValue(const ValueType & InValue)
```

AST · строки 22–26

```
23 Инициализирует — : FrameSet(GFrameCounter) , Value(InValue)
25 Пустое тело функции.
```

<a id="sym-1225711"></a>

## TFrameValue::TFrameValue

Source/Runtime/Core/Public/Misc/FrameValue.h, строка 28 · function

```
TFrameValue::TFrameValue(ValueType && InValue)
```

AST · строки 28–32

```
29 Инициализирует — : FrameSet(GFrameCounter) , Value(MoveTemp(InValue))
31 Пустое тело функции.
```

<a id="sym-1225712"></a>

## TFrameValue::TFrameValue

Source/Runtime/Core/Public/Misc/FrameValue.h, строка 35 · function

```
TFrameValue::TFrameValue()
```

AST · строки 35–38

```
36 Инициализирует — : FrameSet(GFrameCounter)
37 Пустое тело функции.
```

<a id="sym-1225713"></a>

## TFrameValue::TFrameValue

Source/Runtime/Core/Public/Misc/FrameValue.h, строка 41 · function

```
TFrameValue::TFrameValue(const TFrameValue & InValue)
```

AST · строки 41–45

```
42 Инициализирует — : FrameSet(GFrameCounter)
44 Записывает в Value значение InValue.Value
```

<a id="sym-1225714"></a>

## TFrameValue::TFrameValue

Source/Runtime/Core/Public/Misc/FrameValue.h, строка 47 · function

```
TFrameValue::TFrameValue(TFrameValue && InValue)
```

AST · строки 47–51

```
48 Инициализирует — : FrameSet(GFrameCounter)
50 Записывает в Value значение MoveTemp(InValue.Value)
```

<a id="sym-1225715"></a>

## TFrameValue::operator =

Source/Runtime/Core/Public/Misc/FrameValue.h, строка 53 · function

```
TFrameValue & TFrameValue::operator =(const TFrameValue & InValue)
```

Границы Ctags · строки 53–58

```
55 Записывает в Value значение InValue.Value
56 Записывает в FrameSet значение GFrameCounter
57 Возвращает *this
```

<a id="sym-1225716"></a>

## TFrameValue::operator =

Source/Runtime/Core/Public/Misc/FrameValue.h, строка 60 · function

```
TFrameValue & TFrameValue::operator =(TFrameValue && InValue)
```

Границы Ctags · строки 60–65

```
62 Записывает в Value значение MoveTemp(InValue.Value)
63 Записывает в FrameSet значение GFrameCounter
64 Возвращает *this
```

<a id="sym-1225717"></a>

## TFrameValue::operator =

Source/Runtime/Core/Public/Misc/FrameValue.h, строка 67 · function

```
TFrameValue & TFrameValue::operator =(const ValueType & InValue)
```

Границы Ctags · строки 67–72

```
69 Записывает в Value значение InValue
70 Записывает в FrameSet значение GFrameCounter
71 Возвращает *this
```

<a id="sym-1225718"></a>

## TFrameValue::operator =

Source/Runtime/Core/Public/Misc/FrameValue.h, строка 74 · function

```
TFrameValue & TFrameValue::operator =(ValueType && InValue)
```

Границы Ctags · строки 74–79

```
76 Записывает в Value значение MoveTemp(InValue)
77 Записывает в FrameSet значение GFrameCounter
78 Возвращает *this
```

<a id="sym-1225719"></a>

## TFrameValue::IsSet

Source/Runtime/Core/Public/Misc/FrameValue.h, строка 83 · function

```
bool TFrameValue::IsSet() const
```

AST · строки 83–86

```
85 Возвращает Value.IsSet() && FrameSet == GFrameCounter
```

<a id="sym-1225720"></a>

## TFrameValue::GetValue

Source/Runtime/Core/Public/Misc/FrameValue.h, строка 88 · function

```
const ValueType & TFrameValue::GetValue() const
```

Границы Ctags · строки 88–92

```
90 Вызывает checkf(FrameSet == GFrameCounter, TEXT("Cannot get value on a different frame"))
91 Возвращает Value.GetValue()
```

<a id="sym-1225721"></a>

## TFrameValue::TryGetValue

Source/Runtime/Core/Public/Misc/FrameValue.h, строка 94 · function

```
ValueType TFrameValue::TryGetValue(ValueType UnsetValue) const
```

AST · строки 94–97

```
96 Возвращает IsSet() ? Value.GetValue() : MoveTemp(UnsetValue)
```

<a id="sym-1225722"></a>

## TFrameValue::TryGetValue

Source/Runtime/Core/Public/Misc/FrameValue.h, строка 99 · function

```
ValueType TFrameValue::TryGetValue(ValueType UnsetValue)
```

AST · строки 99–104

```
101 Объявляет — ValueType Result = IsSet() ? MoveTemp(Value.GetValue()) : MoveTemp(UnsetValue);
102 Вызывает Value.Reset()
103 Возвращает Result
```

<a id="sym-1225723"></a>

## UETypeName_Private::FSubstr::operator []

Source/Runtime/Core/Public/Misc/GeneratedTypeName.h, строка 31 · function

```
char UETypeName_Private::FSubstr::operator [](uint32 Index) const
```

Возвращает результат индексирования Ptr значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptr.

AST · строки 31–34

```
33 Возвращает Ptr[Index]
```

<a id="sym-1225724"></a>

## UETypeName_Private::FSubstr::Len

Source/Runtime/Core/Public/Misc/GeneratedTypeName.h, строка 36 · function

```
uint32 UETypeName_Private::FSubstr::Len() const
```

AST · строки 36–39

```
38 Возвращает Length
```

<a id="sym-1225725"></a>

## UETypeName_Private::FSubstr::PopFront

Source/Runtime/Core/Public/Misc/GeneratedTypeName.h, строка 41 · function

```
FSubstr UETypeName_Private::FSubstr::PopFront(int Num=1) const
```

AST · строки 41–44

```
43 Возвращает { Ptr + Num, Len() - Num }
```

<a id="sym-1225726"></a>

## UETypeName_Private::FSubstr::PopBack

Source/Runtime/Core/Public/Misc/GeneratedTypeName.h, строка 46 · function

```
FSubstr UETypeName_Private::FSubstr::PopBack(int Num=1) const
```

AST · строки 46–49

```
48 Возвращает { Ptr, Len() - Num }
```

<a id="sym-1225727"></a>

## UETypeName_Private::FSubstr::PopFrontAll

Source/Runtime/Core/Public/Misc/GeneratedTypeName.h, строка 51 · function

```
FSubstr UETypeName_Private::FSubstr::PopFrontAll(char Ch) const
```

AST · строки 51–54

```
53 Возвращает (Len() > 0 && Ptr[0] == Ch) ? PopFront().PopFrontAll(Ch) : *this
```

<a id="sym-1225728"></a>

## UETypeName_Private::FSubstr::PopFrontAllNot

Source/Runtime/Core/Public/Misc/GeneratedTypeName.h, строка 56 · function

```
FSubstr UETypeName_Private::FSubstr::PopFrontAllNot(char Ch) const
```

AST · строки 56–59

```
58 Возвращает (Len() > 0 && Ptr[0] != Ch) ? PopFront().PopFrontAllNot(Ch) : *this
```

<a id="sym-1225729"></a>

## UETypeName_Private::FSubstr::PopBackAll

Source/Runtime/Core/Public/Misc/GeneratedTypeName.h, строка 61 · function

```
FSubstr UETypeName_Private::FSubstr::PopBackAll(char Ch) const
```

AST · строки 61–64

```
63 Возвращает (Len() > 0 && Ptr[Len() - 1] == Ch) ? PopBack().PopBackAll(Ch) : *this
```

<a id="sym-1225730"></a>

## UETypeName_Private::FSubstr::PopBackAllNot

Source/Runtime/Core/Public/Misc/GeneratedTypeName.h, строка 66 · function

```
FSubstr UETypeName_Private::FSubstr::PopBackAllNot(char Ch) const
```

AST · строки 66–69

```
68 Возвращает (Len() > 0 && Ptr[Len() - 1] != Ch) ? PopBack().PopBackAllNot(Ch) : *this
```

<a id="sym-1225731"></a>

## UETypeName_Private::GetTypeSubstr

Source/Runtime/Core/Public/Misc/GeneratedTypeName.h, строка 74 · function

```
FSubstr UETypeName_Private::GetTypeSubstr()
```

AST · строки 74–83

```
76 Возвращает FSubstr{ SIG, sizeof(SIG) - 1 } .PopFrontAllNot(SIG_STARTCHAR) .PopBackAllNot(SIG_ENDCHAR) .PopFront() .PopBack() .PopFrontAll(' ') .PopBackAll(' ')
```

<a id="sym-1225732"></a>

## UETypeName_Private::TypeSubstrToCharArray

Source/Runtime/Core/Public/Misc/GeneratedTypeName.h, строка 92 · function

```
TCharArray<sizeof...(Indices)> UETypeName_Private::TypeSubstrToCharArray(TIntegerSequence<uint32,Indices...>)
```

AST · строки 92–95

```
94 Возвращает TCharArray<sizeof...(Indices)> { { (TCHAR)GetTypeSubstr<T>()[Indices]... } }
```

<a id="sym-1225733"></a>

## GetGeneratedTypeName

Source/Runtime/Core/Public/Misc/GeneratedTypeName.h, строка 111 · function

```
const TCHAR * GetGeneratedTypeName()
```

AST · строки 111–115

```
113 Объявляет — static constexpr auto Result = UETypeName_Private::TypeSubstrToCharArray<T>(TMakeIntegerSequence<uint32, UETypeName_Private::GetTypeSubstr<T>().Len()>());
114 Возвращает Result.Array
```

<a id="sym-1225734"></a>

## FGrowableMallocBase::FGrowableMallocBase

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 42 · function

```
FGrowableMallocBase::FGrowableMallocBase()
```

AST · строки 42–47

```
43 Инициализирует — : TotalAllocated(0) , TotalWaste(0) , CurrentAllocs(0) , TotalAllocs(0)
47 Пустое тело функции.
```

<a id="sym-1225735"></a>

## FGrowableMallocBase::~FGrowableMallocBase

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 48 · prototype

```
FGrowableMallocBase::~FGrowableMallocBase()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225736"></a>

## FGrowableMallocBase::GetWasteApproximation

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 53 · function

```
uint64 FGrowableMallocBase::GetWasteApproximation()
```

AST · строки 53–57

```
55 Объявляет — double Waste = (static_cast<double>(TotalWaste) / static_cast<double>(TotalAllocs)) * static_cast<double>(CurrentAllocs);
56 Возвращает (uint64)Waste
```

<a id="sym-1225737"></a>

## FGrowableMallocChunk::CreateInternalMemory

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 89 · prototype

```
uint64 FGrowableMallocChunk::CreateInternalMemory(uint64 Size)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225738"></a>

## FGrowableMallocChunk::DestroyInternalMemory

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 97 · prototype

```
void FGrowableMallocChunk::DestroyInternalMemory()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225739"></a>

## FGrowableMallocChunk::CreateAllocationStruct

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 102 · prototype

```
FGrowableAllocationBase * FGrowableMallocChunk::CreateAllocationStruct()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225740"></a>

## FGrowableMallocChunk::DestroyAllocationStruct

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 107 · function

```
void FGrowableMallocChunk::DestroyAllocationStruct(FGrowableAllocationBase * Allocation)
```

AST · строки 107–110

```
109 Операция — delete Allocation
```

<a id="sym-1225741"></a>

## FGrowableMallocChunk::InitializeAllocationStruct

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 116 · prototype

```
void FGrowableMallocChunk::InitializeAllocationStruct(FGrowableAllocationBase * Allocation)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225742"></a>

## FGrowableMallocChunk::DoesChunkContainAllocation

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 121 · prototype

```
bool FGrowableMallocChunk::DoesChunkContainAllocation(const FGrowableAllocationBase * Allocation)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225743"></a>

## FGrowableMallocChunk::DoesChunkContainAddress

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 126 · prototype

```
bool FGrowableMallocChunk::DoesChunkContainAddress(const void * Address)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225744"></a>

## FGrowableMallocChunk::FGrowableMallocChunk

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 132 · function

```
FGrowableMallocChunk::FGrowableMallocChunk(uint64 InSize,uint32 Type,FCriticalSection * InCriticalSection)
```

AST · строки 132–139

```
133 Инициализирует — : MemoryType(Type) , HeapSize(InSize) , UsedMemorySize(0) , MaxFreeEntrySize(MaxFreeEntrySizeDirty) , CriticalSection(InCriticalSection)
138 Пустое тело функции.
```

<a id="sym-1225745"></a>

## FGrowableMallocChunk::Initialize

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 141 · function

```
void FGrowableMallocChunk::Initialize()
```

AST · строки 141–148

```
144 Записывает в HeapSize значение CreateInternalMemory(HeapSize)
146 Записывает в FreeList значение new FFreeEntry(NULL, 0, HeapSize)
147 Записывает в MaxFreeEntrySize значение FreeList->BlockSize
```

<a id="sym-1225746"></a>

## FGrowableMallocChunk::~FGrowableMallocChunk

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 153 · prototype

```
FGrowableMallocChunk::~FGrowableMallocChunk()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225747"></a>

## FGrowableMallocChunk::Destroy

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 155 · function

```
void FGrowableMallocChunk::Destroy()
```

AST · строки 155–159

```
157 Вызывает checkf(IsEmpty(), TEXT("Chunk was not empty when it was destroyed!"))
158 Вызывает DestroyInternalMemory()
```

<a id="sym-1225748"></a>

## FGrowableMallocChunk::CanFitEntry

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 167 · function

```
bool FGrowableMallocChunk::CanFitEntry(uint32 Size,uint32 Alignment)
```

AST · строки 167–202

```
170 Если (MaxFreeEntrySize == MaxFreeEntrySizeDirty)
172   Записывает в MaxFreeEntrySize значение 0
173   Цикл — for (FFreeEntry* Entry = FreeList; Entry; Entry = Entry->Next)
175     Записывает в MaxFreeEntrySize значение FMath::Max(Entry->BlockSize, MaxFreeEntrySize)
180 Если (Size > MaxFreeEntrySize)
182   Возвращает false
186 Если (Size + Alignment - 1 <= MaxFreeEntrySize)
188   Возвращает true
192 Объявляет — bool bResult = false;
193 Цикл — for (FFreeEntry *Entry = FreeList; Entry; Entry = Entry->Next)
195   Если (Entry->CanFit(Size, Alignment))
197     Записывает в bResult значение true
198     Выходит из ближайшего цикла или switch — break;
201 Возвращает bResult
```

<a id="sym-1225749"></a>

## FGrowableMallocChunk::IsEmpty

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 206 · function

```
bool FGrowableMallocChunk::IsEmpty()
```

Результат определяет оператор == для левого операнда UsedMemorySize и правого операнда 0.

AST · строки 206–209

```
208 Возвращает UsedMemorySize == 0
```

<a id="sym-1225750"></a>

## FGrowableMallocChunk::Malloc

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 211 · function

```
FGrowableAllocationBase * FGrowableMallocChunk::Malloc(uint32 Size,uint32 Alignment,uint32 MinAllocationSize,int32 OwnerType)
```

AST · строки 211–278

```
213 Вызывает checkSlow(Alignment != 0)
216 Объявляет — FScopeLock ScopeLock(CriticalSection);
219 Объявляет — const uint32 AlignedSize = Align<uint32>(Size, Alignment);
222 Объявляет — const uint32 WastedSize = AlignedSize - Size;
223 Обновляет TotalWaste операцией += с WastedSize
224 Операция — CurrentAllocs++
225 Операция — TotalAllocs++
228 Объявляет — FFreeEntry* Prev = NULL;
229 Объявляет — FFreeEntry* FindEntry = NULL;
231 Цикл — for (FFreeEntry* Entry = FreeList; Entry; Entry = Entry->Next)
233   Если (Entry->CanFit(AlignedSize, Alignment))
235     Записывает в FindEntry значение Entry
236     Выходит из ближайшего цикла или switch — break;
238   Записывает в Prev значение Entry
241 Если (FindEntry != NULL)
243   Если (FindEntry->BlockSize == MaxFreeEntrySize)
246     Записывает в MaxFreeEntrySize значение MaxFreeEntrySizeDirty
249   Обновляет UsedMemorySize операцией += с AlignedSize
250   Объявляет — bool bDelete;
251   Объявляет — uint32 Padding;
252   Объявляет — uint32 Offset = FindEntry->Split(AlignedSize, Alignment, bDelete, Padding, MinAllocationSize);
253   Если (bDelete)
255     Объявляет — FFreeEntry*& PrevRef = Prev ? Prev->Next : FreeList;
256     Записывает в PrevRef значение FindEntry->Next
257     Операция — delete FindEntry
260   Объявляет — FGrowableAllocationBase* Allocation = CreateAllocationStruct();
261   Записывает в Allocation->Size значение AlignedSize
262   Записывает в Allocation->Padding значение Padding
263   Записывает в Allocation->Offset значение Offset
264   Ветка препроцессора — #if !UE_BUILD_SHIPPING
265     Записывает в Allocation->OwnerType значение OwnerType
267   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, GetAddressForTracking(Offset), Size))
268   Вызывает MemoryTrace_Alloc(uint64(GetAddressForTracking(Offset)), Size, Alignment, EMemoryTraceRootHeap::SystemMemory)
271   Вызывает InitializeAllocationStruct(Allocation)
272   Возвращает Allocation
276 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Failed to allocate GPU memory (Size: %d)"), AlignedSize)
277 Возвращает nullptr
```

<a id="sym-1225751"></a>

## FGrowableMallocChunk::Free

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 280 · function

```
bool FGrowableMallocChunk::Free(FGrowableAllocationBase * Memory)
```

AST · строки 280–353

```
283 Объявляет — FScopeLock ScopeLock(CriticalSection);
285 Объявляет — uint64 Padding = Memory->Padding;
286 Объявляет — uint64 Size = Memory->Size;
287 Объявляет — uint64 AllocationSize = Padding + Size;
288 Объявляет — uint32 Offset = Memory->Offset;
290 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, GetAddressForTracking(Offset)))
291 Вызывает MemoryTrace_Free(uint64(GetAddressForTracking(Offset)), EMemoryTraceRootHeap::SystemMemory)
294 Вызывает DestroyAllocationStruct(Memory)
296 Обновляет UsedMemorySize операцией -= с Size
297 Операция — CurrentAllocs--
300 Объявляет — FFreeEntry* Prev = NULL;
301 Объявляет — FFreeEntry* Entry = FreeList;
302 Цикл с условием — while (Entry && Offset > Entry->Location)
304   Записывает в Prev значение Entry
305   Записывает в Entry значение Entry->Next
309 Если (Entry && (Offset + Size) == Entry->Location)
312   Обновляет Entry->Location операцией -= с uint32(AllocationSize)
313   Обновляет Entry->BlockSize операцией += с uint32(AllocationSize)
316   Если (Prev && (Prev->Location + Prev->BlockSize) == Entry->Location)
318     Обновляет Prev->BlockSize операцией += с Entry->BlockSize
319     Записывает в Prev->Next значение Entry->Next
320     Записывает в MaxFreeEntrySize значение FMath::Max(MaxFreeEntrySize, Prev->BlockSize)
321     Операция — delete Entry
323   Иначе
325     Записывает в MaxFreeEntrySize значение FMath::Max(MaxFreeEntrySize, Entry->BlockSize)
327   Возвращает true
331 Если (Prev && (Prev->Location + Prev->BlockSize + Padding) == Offset)
334   Обновляет Prev->BlockSize операцией += с uint32(AllocationSize)
337   Если (Entry && (Prev->Location + Prev->BlockSize) == Entry->Location)
339     Обновляет Prev->BlockSize операцией += с Entry->BlockSize
340     Записывает в Prev->Next значение Entry->Next
341     Операция — delete Entry
343   Записывает в MaxFreeEntrySize значение FMath::Max(MaxFreeEntrySize, Prev->BlockSize)
344   Возвращает true
348 Объявляет — FFreeEntry* NewFree = new FFreeEntry(Entry, uint32(Offset - Padding), AllocationSize);
349 Объявляет — FFreeEntry*& PrevRef = Prev ? Prev->Next : FreeList;
350 Записывает в PrevRef значение NewFree
351 Записывает в MaxFreeEntrySize значение FMath::Max(MaxFreeEntrySize, NewFree->BlockSize)
352 Возвращает true
```

<a id="sym-1225752"></a>

## FGrowableMallocChunk::GetAllocationInfo

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 355 · function

```
void FGrowableMallocChunk::GetAllocationInfo(uint64 & Used,uint64 & Free)
```

AST · строки 355–360

```
358 Записывает в Used значение UsedMemorySize
359 Записывает в Free значение HeapSize - UsedMemorySize
```

<a id="sym-1225753"></a>

## FGrowableMallocChunk::ShowFullAllocationList

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 362 · function

```
void FGrowableMallocChunk::ShowFullAllocationList()
```

AST · строки 362–399

```
364 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Full Free List:\n"))
366 Объявляет — TMap<uint64, uint32> FreeBlockSizeHistogram;
368 Объявляет — uint32 Count = 0;
369 Объявляет — uint64 Total = 0;
371 Объявляет — FFreeEntry* Entry = FreeList;
373 Цикл с условием — while (Entry)
375   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT(" Location: %d Size: %d\n"), Entry->Location, Entry->BlockSize)
376   Если (FreeBlockSizeHistogram.Contains(Entry->BlockSize))
378     Операция — FreeBlockSizeHistogram.FindChecked(Entry->BlockSize)++
380   Иначе
382     Записывает в FreeBlockSizeHistogram.Add(Entry->BlockSize) значение 1
385   Операция — Count++
386   Обновляет Total операцией += с Entry->BlockSize
388   Записывает в Entry значение Entry->Next
391 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Num Blocks: %d Total Size: %d\n"), Count, Total)
393 Цикл — for (auto It = FreeBlockSizeHistogram.CreateIterator(); It; ++It)
395   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT(" %d, %d\n"), It.Key(), It.Value())
```

<a id="sym-1225754"></a>

## FGrowableMallocChunk::GetAddressForTracking

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 402 · prototype

```
void * FGrowableMallocChunk::GetAddressForTracking(uint32 Offset)
```

Явное объявление · строки 402–402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225755"></a>

## FGrowableMallocChunk::FFreeEntry::FFreeEntry

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 409 · function

```
FGrowableMallocChunk::FFreeEntry::FFreeEntry(FFreeEntry * NextEntry,uint32 InLocation,uint64 InSize)
```

AST · строки 409–414

```
410 Инициализирует — : Location(InLocation) , BlockSize(uint32(InSize)) , Next(NextEntry)
413 Пустое тело функции.
```

<a id="sym-1225756"></a>

## FGrowableMallocChunk::FFreeEntry::CanFit

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 422 · function

```
bool FGrowableMallocChunk::FFreeEntry::CanFit(uint64 AlignedSize,uint32 Alignment)
```

AST · строки 422–429

```
425 Объявляет — uint32 AlignedLocation = Align(Location, Alignment);
428 Возвращает (AlignedSize + (AlignedLocation - Location)) <= BlockSize
```

<a id="sym-1225757"></a>

## FGrowableMallocChunk::FFreeEntry::Split

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 439 · function

```
uint32 FGrowableMallocChunk::FFreeEntry::Split(uint64 UsedSize,uint32 Alignment,bool & bDelete,uint32 & Padding,uint32 MinSize)
```

AST · строки 439–467

```
442 Вызывает check((UsedSize & (Alignment - 1)) == 0)
445 Объявляет — uint32 FreeLoc = Align(Location, Alignment);
448 Записывает в Padding значение FreeLoc - Location
449 Объявляет — uint64 AllocationSize = UsedSize + uint64(Padding);
452 Если (BlockSize - AllocationSize >= MinSize)
455   Обновляет Location операцией += с uint32(AllocationSize)
456   Обновляет BlockSize операцией -= с uint32(AllocationSize)
457   Записывает в bDelete значение false
460 Иначе
462   Записывает в bDelete значение true
466 Возвращает FreeLoc
```

<a id="sym-1225758"></a>

## TGenericGrowableAllocator::TGenericGrowableAllocator

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 520 · function

```
TGenericGrowableAllocator::TGenericGrowableAllocator(uint64 InitialSize,uint32 InType,uint32 InSubAllocationAlignment,FName InStatRegionName,const FName * InOwnerTypeToStatIdMap,void * InUserData)
```

AST · строки 520–532

```
521 Инициализирует — : SubAllocationAlignment(InSubAllocationAlignment) , MemoryType(InType) , StatRegionName(InStatRegionName) , OwnerTypeToStatIdMap(InOwnerTypeToStatIdMap) , UserData(InUserData)
528 Если (InitialSize > 0)
530   Вызывает CreateAllocChunk(InitialSize)
```

<a id="sym-1225759"></a>

## TGenericGrowableAllocator::~TGenericGrowableAllocator

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 538 · function

```
TGenericGrowableAllocator::~TGenericGrowableAllocator()
```

AST · строки 538–557

```
541 Цикл — for (int32 Index = 0; Index < AllocChunks.Num(); Index++)
543   Объявляет — ChunkAllocatorType* Chunk = AllocChunks[Index];
544   Если (Chunk)
546     Ветка препроцессора — #if !UE_BUILD_SHIPPING
547       Если (!Chunk->IsEmpty())
549         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Trying to free a non-empty chunk."))
550         Вызывает DumpMemoryInfo()
554     Вызывает RemoveAllocChunk(Chunk)
```

<a id="sym-1225760"></a>

## TGenericGrowableAllocator::Malloc

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 560 · function

```
GrowableAllocationBaseType * TGenericGrowableAllocator::Malloc(uint32 Size,uint32 Alignment,int32 OwnerType)
```

AST · строки 560–632

```
563 Записывает в Alignment значение FPlatformMath::Max<uint32>(Alignment, SubAllocationAlignment)
566 Объявляет — FScopeLock ScopeLock(&CriticalSection);
568 Объявляет — ChunkAllocatorType *AvailableChunk = NULL;
571 Объявляет — const uint32 AlignedSize = Align<uint32>(Size, Alignment);
574 Объявляет — const uint32 WastedSize = AlignedSize - Size;
575 Обновляет TotalAllocated операцией += с Size
576 Обновляет TotalWaste операцией += с WastedSize
577 Операция — CurrentAllocs++
578 Операция — TotalAllocs++
581 Цикл — for (int32 ChunkIndex = 0; ChunkIndex < AllocChunks.Num(); ChunkIndex++)
583   Объявляет — ChunkAllocatorType* Chunk = AllocChunks[ChunkIndex];
584   Если (Chunk && Chunk->CanFitEntry(AlignedSize, Alignment))
586     Записывает в AvailableChunk значение Chunk
587     Выходит из ближайшего цикла или switch — break;
592 Если (AvailableChunk == nullptr)
594   Записывает в AvailableChunk значение CreateAllocChunk(AlignedSize)
598 Объявляет — GrowableAllocationBaseType* Result = nullptr;
599 Если (AvailableChunk)
601   Записывает в Result значение (GrowableAllocationBaseType*)AvailableChunk->Malloc(AlignedSize, Alignment, SubAllocationAlignment, OwnerType)
604 Если (AvailableChunk == nullptr || Result == nullptr)
606   Вызывает OutOfMemory(AlignedSize)
607   Возвращает nullptr
610 Ветка препроцессора — #if ALLOCATION_HISTOGRAM
611   Операция — TotalAllocationsHistogram.FindOrAdd(AlignedSize)++
612   Операция — PeakAllocationsHistogram.FindOrAdd(AlignedSize)++
615   Объявляет — AllocationInfo& TypeAllocInfo = PerTypeAllocationInfo.FindOrAdd(Result->OwnerType);
617   Операция — TypeAllocInfo.Counts.Allocations++
618   Обновляет TypeAllocInfo.TotalAllocated операцией += с Result->Size
619   Ветка препроцессора — #if ALLOCATION_HISTOGRAM_DETAILED
620     Операция — TypeAllocInfo.AllocationHistogram.FindOrAdd(Result->Size).Allocations++
624 Ветка препроцессора — #if STATS
625   Если (OwnerTypeToStatIdMap)
627     Вызывает INC_MEMORY_STAT_BY_FName(OwnerTypeToStatIdMap[Result->OwnerType], Result->Size)
631 Возвращает Result
```

<a id="sym-1225761"></a>

## TGenericGrowableAllocator::Free

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 634 · function

```
bool TGenericGrowableAllocator::Free(GrowableAllocationBaseType * Memory)
```

AST · строки 634–688

```
636 Если (Memory == nullptr)
638   Возвращает true
642 Объявляет — FScopeLock ScopeLock(&CriticalSection);
645 Цикл — for (int32 ChunkIndex = 0; ChunkIndex < AllocChunks.Num(); ChunkIndex++)
647   Объявляет — ChunkAllocatorType* Chunk = AllocChunks[ChunkIndex];
648   Если (Chunk && Chunk->DoesChunkContainAllocation(Memory))
650     Ветка препроцессора — #if ALLOCATION_HISTOGRAM
651       Операция — PeakAllocationsHistogram[Memory->Size]--
654       Объявляет — AllocationInfo& TypeAllocInfo = PerTypeAllocationInfo.FindOrAdd(Memory->OwnerType);
656       Обновляет TypeAllocInfo.TotalAllocated операцией -= с Memory->Size
657       Операция — TypeAllocInfo.Counts.Frees++
658       Ветка препроцессора — #if ALLOCATION_HISTOGRAM_DETAILED
659         Операция — TypeAllocInfo.AllocationHistogram[Memory->Size].Frees++
663     Ветка препроцессора — #if STATS
664       Если (OwnerTypeToStatIdMap)
666         Вызывает DEC_MEMORY_STAT_BY_FName(OwnerTypeToStatIdMap[Memory->OwnerType], Memory->Size)
670     Вызывает Chunk->Free(Memory)
671     Операция — CurrentAllocs--
674     Если (Chunk->IsEmpty())
677       Вызывает RemoveAllocChunk(Chunk)
681     Возвращает true
686 Вызывает UE_LOGF(LogCore, Fatal, "Tried to free invalid pointer")
687 Возвращает false
```

<a id="sym-1225762"></a>

## TGenericGrowableAllocator::GetAllocationInfo

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 691 · function

```
void TGenericGrowableAllocator::GetAllocationInfo(uint32 & Chunks,uint64 & Used,uint64 & Free)
```

AST · строки 691–711

```
694 Объявляет — FScopeLock ScopeLock(&CriticalSection);
696 Записывает в Chunks значение 0
698 Цикл — for (int32 ChunkIndex = 0; ChunkIndex < AllocChunks.Num(); ChunkIndex++)
700   Объявляет — ChunkAllocatorType* Chunk = AllocChunks[ChunkIndex];
701   Если (Chunk)
703     Объявляет — uint64 ChunkUsed = 0;
704     Объявляет — uint64 ChunkFree = 0;
705     Вызывает Chunk->GetAllocationInfo(ChunkUsed, ChunkFree)
706     Обновляет Used операцией += с ChunkUsed
707     Обновляет Free операцией += с ChunkFree
708     Операция — Chunks++
```

<a id="sym-1225763"></a>

## TGenericGrowableAllocator::DoesAllocatorContainAddress

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 713 · function

```
bool TGenericGrowableAllocator::DoesAllocatorContainAddress(const void * Address)
```

AST · строки 713–728

```
716 Объявляет — FScopeLock ScopeLock(&CriticalSection);
719 Цикл — for (int32 ChunkIndex = 0; ChunkIndex < AllocChunks.Num(); ChunkIndex++)
721   Объявляет — ChunkAllocatorType* Chunk = AllocChunks[ChunkIndex];
722   Если (Chunk && Chunk->DoesChunkContainAddress(Address))
724     Возвращает true
727 Возвращает false
```

<a id="sym-1225764"></a>

## TGenericGrowableAllocator::ShowAllocationInfo

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 730 · function

```
void TGenericGrowableAllocator::ShowAllocationInfo()
```

AST · строки 730–735

```
732 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("   Allocator has %d chunks\n"), AllocChunks.Num())
733 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("   Allocator average allocation size is %d (%lld over %lld allocs)\n"), (uint32)((float)TotalAllocated / (float)TotalAllocs), TotalAllocated, TotalAllocs)
734 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("   Allocator average waste (on top of allocation) size is %d (%lld over %lld allocs)\n"), (uint32)((float)TotalWaste / (float)TotalAllocs), TotalWaste, TotalAllocs)
```

<a id="sym-1225765"></a>

## TGenericGrowableAllocator::ShowFullAllocationInfo

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 737 · function

```
void TGenericGrowableAllocator::ShowFullAllocationInfo()
```

AST · строки 737–761

```
740 Объявляет — FScopeLock ScopeLock(&CriticalSection);
742 Ветка препроцессора — #if ALLOCATION_HISTOGRAM
743   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Total Allocations Histogram:\n"))
744   Цикл — for (auto It = TotalAllocationsHistogram.CreateIterator(); It; ++It)
746     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT(" %d, %d\n"), It.Key(), It.Value())
750 Объявляет — int32 NumChunks = 0;
752 Цикл — for (int32 ChunkIndex = 0; ChunkIndex < AllocChunks.Num(); ChunkIndex++)
754   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("\n-----------------\nChunk %d\n"),ChunkIndex)
755   Объявляет — ChunkAllocatorType* Chunk = AllocChunks[ChunkIndex];
756   Если (Chunk)
758     Вызывает Chunk->ShowFullAllocationList()
```

<a id="sym-1225766"></a>

## TGenericGrowableAllocator::DumpMemoryInfo

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 763 · function

```
void TGenericGrowableAllocator::DumpMemoryInfo()
```

AST · строки 763–787

```
765 Ветка препроцессора — #if ALLOCATION_HISTOGRAM
767   Цикл — for (auto InfoIt = PerTypeAllocationInfo.CreateConstIterator(); InfoIt; ++InfoIt)
769     Объявляет — const AllocationInfo& Info = InfoIt.Value();
771     Если (OwnerTypeToStatIdMap)
773       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("      '%s': Total: %lld Allocs: %d Frees: %d\n"), *OwnerTypeToStatIdMap[InfoIt.Key()].ToString(), Info.TotalAllocated, Info.Counts.Allocations, Info.Counts.Frees)
775     Иначе
777       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("      'OwnerType %d': %lld Allocs: %d Frees: %d\n"), InfoIt.Key(), Info.TotalAllocated, Info.Counts.Allocations, Info.Counts.Frees)
779     Ветка препроцессора — #if ALLOCATION_HISTOGRAM_DETAILED
780       Цикл — for (auto HistoIt = Info.AllocationHistogram.CreateConstIterator(); HistoIt; ++HistoIt)
782         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("           %d, %lld, %lld\n"), HistoIt.Key(), HistoIt.Value().Allocations, HistoIt.Value().Frees)
```

<a id="sym-1225767"></a>

## TGenericGrowableAllocator::UpdateMemoryStatMaxSizes

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 792 · function

```
void TGenericGrowableAllocator::UpdateMemoryStatMaxSizes()
```

AST · строки 792–794

```
793 Пустое тело функции.
```

<a id="sym-1225768"></a>

## TGenericGrowableAllocator::CreateAllocChunk

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 801 · function

```
ChunkAllocatorType * TGenericGrowableAllocator::CreateAllocChunk(uint64 Size)
```

AST · строки 801–823

```
803 Объявляет — ChunkAllocatorType* NewChunk = new ChunkAllocatorType(Size, MemoryType, &CriticalSection, UserData);
804 Вызывает NewChunk->Initialize()
805 Вызывает INC_MEMORY_STAT_BY_FName(StatRegionName, NewChunk->HeapSize)
808 Объявляет — int32 EmptyEntryIdx = AllocChunks.Find(NULL);
809 Если (EmptyEntryIdx == INDEX_NONE)
811   Записывает в EmptyEntryIdx значение AllocChunks.Add(NewChunk)
813 Иначе
815   Записывает в AllocChunks[EmptyEntryIdx] значение NewChunk
818 Ветка препроцессора — #if STATS
819   Вызывает UpdateMemoryStatMaxSizes()
822 Возвращает NewChunk
```

<a id="sym-1225769"></a>

## TGenericGrowableAllocator::RemoveAllocChunk

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 832 · function

```
void TGenericGrowableAllocator::RemoveAllocChunk(ChunkAllocatorType * Chunk)
```

AST · строки 832–848

```
834 Вызывает checkSlow(Chunk)
836 Вызывает DEC_MEMORY_STAT_BY_FName(StatRegionName, Chunk->HeapSize)
839 Объявляет — int32 FoundIdx = AllocChunks.Find(Chunk);
840 Вызывает check(AllocChunks.IsValidIndex(FoundIdx))
841 Записывает в AllocChunks[FoundIdx] значение NULL
842 Вызывает Chunk->Destroy()
843 Операция — delete Chunk
845 Ветка препроцессора — #if STATS
846   Вызывает UpdateMemoryStatMaxSizes()
```

<a id="sym-1225770"></a>

## TGenericGrowableAllocator::OutOfMemory

Source/Runtime/Core/Public/Misc/GenericGrowableAllocator.h, строка 852 · function

```
void TGenericGrowableAllocator::OutOfMemory(uint32 Size)
```

AST · строки 852–858

```
854 Ветка препроцессора — #if !UE_BUILD_SHIPPING
855   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FGrowableAllocator: OOM allocating %dbytes %fMB"), Size, static_cast<float>(Size) / 1024.0f / 1024.0f)
856   Вызывает UE_LOGF(LogCore, Fatal, "FGrowableAllocator: OOM allocating %dbytes %fMB", Size, static_cast<float>(Size) / 1024.0f / 1024.0f)
```

<a id="sym-1225771"></a>

## FGuid::FGuid

Source/Runtime/Core/Public/Misc/Guid.h, строка 116 · function

```
FGuid::FGuid()
```

AST · строки 116–121

```
117 Инициализирует — : A(0) , B(0) , C(0) , D(0)
121 Пустое тело функции.
```

<a id="sym-1225772"></a>

## FGuid::FGuid

Source/Runtime/Core/Public/Misc/Guid.h, строка 131 · function

```
FGuid::FGuid(uint32 InA,uint32 InB,uint32 InC,uint32 InD)
```

AST · строки 131–133

```
132 Инициализирует — : A(InA), B(InB), C(InC), D(InD)
133 Пустое тело функции.
```

<a id="sym-1225773"></a>

## FGuid::FGuid

Source/Runtime/Core/Public/Misc/Guid.h, строка 135 · function

```
FGuid::FGuid(const FString & InGuidStr)
```

AST · строки 135–141

```
137 Если (!Parse(InGuidStr, *this))
139   Вызывает Invalidate()
```

<a id="sym-1225774"></a>

## operator ==

Source/Runtime/Core/Public/Misc/Guid.h, строка 152 · function

```
bool operator ==(const FGuid & X,const FGuid & Y)
```

AST · строки 152–155

```
154 Возвращает ((X.A ^ Y.A) | (X.B ^ Y.B) | (X.C ^ Y.C) | (X.D ^ Y.D)) == 0
```

<a id="sym-1225775"></a>

## operator !=

Source/Runtime/Core/Public/Misc/Guid.h, строка 164 · function

```
bool operator !=(const FGuid & X,const FGuid & Y)
```

AST · строки 164–167

```
166 Возвращает ((X.A ^ Y.A) | (X.B ^ Y.B) | (X.C ^ Y.C) | (X.D ^ Y.D)) != 0
```

<a id="sym-1225776"></a>

## operator <

Source/Runtime/Core/Public/Misc/Guid.h, строка 176 · function

```
bool operator <(const FGuid & X,const FGuid & Y)
```

AST · строки 176–182

```
178 Возвращает ((X.A < Y.A) ? true : ((X.A > Y.A) ? false : ((X.B < Y.B) ? true : ((X.B > Y.B) ? false : ((X.C < Y.C) ? true : ((X.C > Y.C) ? false : ((X.D < Y.D) ? true : ((X.D > Y.D) ? false : false))))))))
```

<a id="sym-1225777"></a>

## FGuid::operator []

Source/Runtime/Core/Public/Misc/Guid.h, строка 190 · function

```
uint32 & FGuid::operator [](int32 Index)
```

Границы Ctags · строки 190–204

```
192 Вызывает checkSlow(Index >= 0)
193 Вызывает checkSlow(Index < 4)
195 Выбор ветви — switch(Index)
197   Ветка 0
197     Возвращает A
198   Ветка 1
198     Возвращает B
199   Ветка 2
199     Возвращает C
200   Ветка 3
200     Возвращает D
203 Возвращает A
```

<a id="sym-1225778"></a>

## FGuid::operator []

Source/Runtime/Core/Public/Misc/Guid.h, строка 212 · function

```
const uint32 & FGuid::operator [](int32 Index) const
```

Границы Ctags · строки 212–226

```
214 Вызывает checkSlow(Index >= 0)
215 Вызывает checkSlow(Index < 4)
217 Выбор ветви — switch(Index)
219   Ветка 0
219     Возвращает A
220   Ветка 1
220     Возвращает B
221   Ветка 2
221     Возвращает C
222   Ветка 3
222     Возвращает D
225 Возвращает A
```

<a id="sym-1225779"></a>

## FGuid::Serialize

Source/Runtime/Core/Public/Misc/Guid.h, строка 244 · function

```
bool FGuid::Serialize(FArchive & Ar)
```

AST · строки 244–248

```
246 Операция — Ar << *this
247 Возвращает true
```

<a id="sym-1225780"></a>

## LexToString

Source/Runtime/Core/Public/Misc/Guid.h, строка 253 · function

```
FString LexToString(const FGuid & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает Value.ToString()
```

<a id="sym-1225781"></a>

## LexFromString

Source/Runtime/Core/Public/Misc/Guid.h, строка 258 · function

```
void LexFromString(FGuid & Result,const TCHAR * String)
```

Передаёт управление FGuid::Parse с аргументами String, Result. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает FGuid::Parse(String, Result)
```

<a id="sym-1225782"></a>

## FGuid::Serialize

Source/Runtime/Core/Public/Misc/Guid.h, строка 263 · function

```
bool FGuid::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 263–267

```
265 Операция — Slot << *this
266 Возвращает true
```

<a id="sym-1225783"></a>

## FGuid::ExportTextItem

Source/Runtime/Core/Public/Misc/Guid.h, строка 282 · prototype

```
bool FGuid::ExportTextItem(FString & ValueStr,FGuid const & DefaultValue,UObject * Parent,int32 PortFlags,class UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199696)

Комментарий исходника

```
Exports the GUIDs value to a string.

@param ValueStr Will hold the string value.
@param DefaultValue The default value.
@param Parent Not used.
@param PortFlags Not used.
@param ExportRootScope Not used.
@return true on success, false otherwise.
@see ImportTextItem
```

<a id="sym-1225784"></a>

## FGuid::ImportTextItem

Source/Runtime/Core/Public/Misc/Guid.h, строка 294 · prototype

```
bool FGuid::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199697)

Комментарий исходника

```
Imports the GUIDs value from a text buffer.

@param Buffer The text buffer to import from.
@param PortFlags Not used.
@param Parent Not used.
@param ErrorText The output device for error logging.
@return true on success, false otherwise.
@see ExportTextItem
```

<a id="sym-1225785"></a>

## FGuid::Invalidate

Source/Runtime/Core/Public/Misc/Guid.h, строка 301 · function

```
void FGuid::Invalidate()
```

AST · строки 301–304

```
303 Записывает в A значение B = C = D = 0
```

<a id="sym-1225786"></a>

## FGuid::IsValid

Source/Runtime/Core/Public/Misc/Guid.h, строка 314 · function

```
bool FGuid::IsValid() const
```

AST · строки 314–317

```
316 Возвращает ((A | B | C | D) != 0)
```

<a id="sym-1225787"></a>

## FGuid::ToString

Source/Runtime/Core/Public/Misc/Guid.h, строка 325 · function

```
FString FGuid::ToString(EGuidFormats Format=EGuidFormats::Digits) const
```

AST · строки 325–330

```
327 Объявляет — FString Out;
328 Вызывает AppendString(Out, Format)
329 Возвращает Out
```

<a id="sym-1225788"></a>

## FGuid::AppendString

Source/Runtime/Core/Public/Misc/Guid.h, строка 337 · prototype

```
void FGuid::AppendString(FString & Out,EGuidFormats Format=EGuidFormats::Digits) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199698)

Комментарий исходника

```
Converts this GUID to its string representation using the specified format.

@param Format The string format to use.
```

<a id="sym-1225789"></a>

## FGuid::AppendString

Source/Runtime/Core/Public/Misc/Guid.h, строка 342 · prototype

```
void FGuid::AppendString(FAnsiStringBuilderBase & Builder,EGuidFormats Format=EGuidFormats::DigitsWithHyphensLower) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199699)

Комментарий исходника

```
Appends this GUID to the string builder using the specified format.
```

<a id="sym-1225790"></a>

## FGuid::AppendString

Source/Runtime/Core/Public/Misc/Guid.h, строка 343 · prototype

```
void FGuid::AppendString(FUtf8StringBuilderBase & Builder,EGuidFormats Format=EGuidFormats::DigitsWithHyphensLower) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199700)

<a id="sym-1225791"></a>

## FGuid::AppendString

Source/Runtime/Core/Public/Misc/Guid.h, строка 344 · prototype

```
void FGuid::AppendString(FWideStringBuilderBase & Builder,EGuidFormats Format=EGuidFormats::DigitsWithHyphensLower) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199701)

<a id="sym-1225792"></a>

## GetTypeHash

Source/Runtime/Core/Public/Misc/Guid.h, строка 354 · function

```
uint32 GetTypeHash(const FGuid & Guid)
```

AST · строки 354–357

```
356 Возвращает uint32(CityHash64((char*)&Guid, sizeof(FGuid)))
```

<a id="sym-1225793"></a>

## FGuid::NewGuid

Source/Runtime/Core/Public/Misc/Guid.h, строка 366 · prototype

```
FGuid FGuid::NewGuid()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199702)

Комментарий исходника

```
Returns a new GUID.

@return A new GUID.
```

<a id="sym-1225794"></a>

## FGuid::NewDeterministicGuid

Source/Runtime/Core/Public/Misc/Guid.h, строка 371 · prototype

```
FGuid FGuid::NewDeterministicGuid(FStringView ObjectPath,uint64 Seed=0)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199703)

Комментарий исходника

```
Create a guid by hashing the given path; this guid will be deterministic when called in multiple cook processes
and will thus avoid cook indeterminism caused by FGuid::NewGuid. ObjectPath and Seed must be deterministic.
```

<a id="sym-1225795"></a>

## FGuid::NewGuidFromHash

Source/Runtime/Core/Public/Misc/Guid.h, строка 375 · prototype

```
FGuid FGuid::NewGuidFromHash(const FBlake3Hash & Hash)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199704)

Комментарий исходника

```
Create a guid from a calculated Blake3 Hash
```

<a id="sym-1225796"></a>

## FGuid::NewGuidFromHashBytes

Source/Runtime/Core/Public/Misc/Guid.h, строка 383 · prototype

```
FGuid FGuid::NewGuidFromHashBytes(const void * HashData,int64 DataLen)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199705)

Комментарий исходника

```
Uses the first 16 bytes from HashData to create a Guid. The first 16 bytes of HashData should be premixed to
include all cryptographically necessary bytes from the hash to describe larger dataset, so that changing
any byte of the dataset will change the first 16 bytes of HashData. If HashData is less than 16 bytes, it is
padded with 0 to create the guid.
```

<a id="sym-1225797"></a>

## FGuid::Combine

Source/Runtime/Core/Public/Misc/Guid.h, строка 390 · prototype

```
FGuid FGuid::Combine(const FGuid & GuidA,const FGuid & GuidB)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199706)

Комментарий исходника

```
Returns a GUID which is a combination of the two provided ones.

@return The combined GUID.
```

<a id="sym-1225798"></a>

## FGuid::CombineValid

Source/Runtime/Core/Public/Misc/Guid.h, строка 397 · prototype

```
FGuid FGuid::CombineValid(const FGuid & GuidA,const FGuid & GuidB)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199707)

Комментарий исходника

```
Returns a GUID which is a combination of the two provided ones, ignoring any invalid ones in the process.

@return The combined GUID, invalid if both inputs are invalid.
```

<a id="sym-1225799"></a>

## FGuid::Parse

Source/Runtime/Core/Public/Misc/Guid.h, строка 407 · prototype

```
bool FGuid::Parse(const TCHAR * GuidString,FGuid & OutGuid)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199708)

Комментарий исходника

```
Converts a string to a GUID.

@param GuidString The string to convert.
@param OutGuid Will contain the parsed GUID.
@return true if the string was converted successfully, false otherwise.
@see ParseExact, ToString
```

<a id="sym-1225800"></a>

## FGuid::Parse

Source/Runtime/Core/Public/Misc/Guid.h, строка 408 · prototype

```
bool FGuid::Parse(const FString & GuidString,FGuid & OutGuid)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199709)

<a id="sym-1225801"></a>

## FGuid::Parse

Source/Runtime/Core/Public/Misc/Guid.h, строка 409 · prototype

```
bool FGuid::Parse(FStringView GuidString,FGuid & OutGuid)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199710)

<a id="sym-1225802"></a>

## FGuid::ParseExact

Source/Runtime/Core/Public/Misc/Guid.h, строка 420 · prototype

```
bool FGuid::ParseExact(const TCHAR * GuidString,EGuidFormats Format,FGuid & OutGuid)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199711)

Комментарий исходника

```
Converts a string with the specified format to a GUID.

@param GuidString The string to convert.
@param Format The string format to parse.
@param OutGuid Will contain the parsed GUID.
@return true if the string was converted successfully, false otherwise.
@see Parse, ToString
```

<a id="sym-1225803"></a>

## FGuid::ParseExact

Source/Runtime/Core/Public/Misc/Guid.h, строка 421 · prototype

```
bool FGuid::ParseExact(const FString & GuidString,EGuidFormats Format,FGuid & OutGuid)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199712)

<a id="sym-1225804"></a>

## FGuid::ParseExact

Source/Runtime/Core/Public/Misc/Guid.h, строка 422 · prototype

```
bool FGuid::ParseExact(FStringView GuidString,EGuidFormats Format,FGuid & OutGuid)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199713)

<a id="sym-1225805"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Misc/Guid.h, строка 440 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FGuid)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1225806"></a>

## operator <<

Source/Runtime/Core/Public/Misc/Guid.h, строка 445 · function

```
TStringBuilderBase<CharType> & operator <<(TStringBuilderBase<CharType> & Builder,const FGuid & Value)
```

Границы Ctags · строки 445–449

```
447 Вызывает Value.AppendString(Builder)
448 Возвращает Builder
```

<a id="sym-1225807"></a>

## FHashBuilder::FHashBuilder

Source/Runtime/Core/Public/Misc/HashBuilder.h, строка 20 · function

```
FHashBuilder::FHashBuilder(uint32 InHash=0)
```

AST · строки 20–22

```
21 Инициализирует — : Hash(~InHash)
22 Пустое тело функции.
```

<a id="sym-1225808"></a>

## FHashBuilder::AppendRaw

Source/Runtime/Core/Public/Misc/HashBuilder.h, строка 24 · function

```
FHashBuilder & FHashBuilder::AppendRaw(const void * Data,int64 Num)
```

Границы Ctags · строки 24–28

```
26 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(CityHash64(static_cast<const char*>(Data), static_cast<int32>(Num))))
27 Возвращает *this
```

<a id="sym-1225809"></a>

## FHashBuilder::AppendRaw

Source/Runtime/Core/Public/Misc/HashBuilder.h, строка 31 · function

```
UE_FORCEINLINE_HINT typename TEnableIf<TIsPODType<T>::Value,FHashBuilder &>::Type FHashBuilder::AppendRaw(const T & InData)
```

AST · строки 31–34

```
33 Возвращает AppendRaw(&InData, sizeof(T))
```

<a id="sym-1225810"></a>

## FHashBuilder::Append

Source/Runtime/Core/Public/Misc/HashBuilder.h, строка 37 · function

```
FHashBuilder & FHashBuilder::Append(const T & InData)
```

Границы Ctags · строки 37–48

```
39 Если (TModels_V<CGetTypeHashable, T>)
41   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InData))
42   Возвращает *this
44 Иначе
46   Возвращает AppendRaw(InData)
```

<a id="sym-1225811"></a>

## FHashBuilder::Append

Source/Runtime/Core/Public/Misc/HashBuilder.h, строка 51 · function

```
FHashBuilder & FHashBuilder::Append(const TArray<T> & InArray)
```

Границы Ctags · строки 51–58

```
53 Перебор — for (const T& Value: InArray)
55   Вызывает Append(Value)
57 Возвращает *this
```

<a id="sym-1225812"></a>

## FHashBuilder::Append

Source/Runtime/Core/Public/Misc/HashBuilder.h, строка 61 · function

```
FHashBuilder & FHashBuilder::Append(const TSet<T> & InSet)
```

Границы Ctags · строки 61–68

```
63 Перебор — for (const T& Value: InSet)
65   Вызывает Append(Value)
67 Возвращает *this
```

<a id="sym-1225813"></a>

## FHashBuilder::Append

Source/Runtime/Core/Public/Misc/HashBuilder.h, строка 71 · function

```
FHashBuilder & FHashBuilder::Append(const TMap<T,U> & InMap)
```

Границы Ctags · строки 71–79

```
73 Перебор — for (const TPair<T, U>& Value: InMap)
75   Вызывает Append(Value.Key)
76   Вызывает Append(Value.Value)
78 Возвращает *this
```

<a id="sym-1225814"></a>

## FHashBuilder::operator <<

Source/Runtime/Core/Public/Misc/HashBuilder.h, строка 82 · function

```
UE_FORCEINLINE_HINT FHashBuilder & FHashBuilder::operator <<(const T & InData)
```

Возвращает результат Append с аргументами InData. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–85

```
84 Возвращает Append(InData)
```

<a id="sym-1225815"></a>

## FHashBuilder::GetHash

Source/Runtime/Core/Public/Misc/HashBuilder.h, строка 87 · function

```
UE_FORCEINLINE_HINT uint32 FHashBuilder::GetHash() const
```

AST · строки 87–90

```
89 Возвращает ~Hash
```

<a id="sym-1225816"></a>

## FHierarchicalLogArchive::FHierarchicalLogArchive

Source/Runtime/Core/Public/Misc/HierarchicalLogArchive.h, строка 16 · prototype

```
FHierarchicalLogArchive::FHierarchicalLogArchive(FArchive & InInnerArchive)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199729)

<a id="sym-1225817"></a>

## FHierarchicalLogArchive::FIndentScope::FIndentScope

Source/Runtime/Core/Public/Misc/HierarchicalLogArchive.h, строка 20 · function

```
FHierarchicalLogArchive::FIndentScope::FIndentScope(FHierarchicalLogArchive * InAr=nullptr)
```

AST · строки 20–27

```
21 Инициализирует — : Ar(InAr)
23 Если (Ar)
25   Операция — Ar->Indentation++
```

<a id="sym-1225818"></a>

## FHierarchicalLogArchive::FIndentScope::FIndentScope

Source/Runtime/Core/Public/Misc/HierarchicalLogArchive.h, строка 29 · prototype

```
FHierarchicalLogArchive::FIndentScope::FIndentScope(const FIndentScope & InOther)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1225819"></a>

## FHierarchicalLogArchive::FIndentScope::FIndentScope

Source/Runtime/Core/Public/Misc/HierarchicalLogArchive.h, строка 31 · function

```
FHierarchicalLogArchive::FIndentScope::FIndentScope(FIndentScope && InOther)
```

AST · строки 31–35

```
32 Инициализирует — : Ar(InOther.Ar)
34 Записывает в InOther.Ar значение nullptr
```

<a id="sym-1225820"></a>

## FHierarchicalLogArchive::FIndentScope::~FIndentScope

Source/Runtime/Core/Public/Misc/HierarchicalLogArchive.h, строка 37 · function

```
FHierarchicalLogArchive::FIndentScope::~FIndentScope()
```

AST · строки 37–44

```
39 Если (Ar)
41   Вызывает check(Ar->Indentation)
42   Операция — Ar->Indentation--
```

<a id="sym-1225821"></a>

## FHierarchicalLogArchive::Print

Source/Runtime/Core/Public/Misc/HierarchicalLogArchive.h, строка 49 · function

```
void FHierarchicalLogArchive::Print(const TCHAR * InLine)
```

Передаёт управление WriteLine с аргументами InLine, false. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает WriteLine(InLine, false)
```

<a id="sym-1225822"></a>

## FHierarchicalLogArchive::PrintIndent

Source/Runtime/Core/Public/Misc/HierarchicalLogArchive.h, строка 54 · function

```
FIndentScope FHierarchicalLogArchive::PrintIndent(const TCHAR * InLine)
```

AST · строки 54–58

```
56 Вызывает WriteLine(InLine, true)
57 Возвращает FIndentScope(this)
```

<a id="sym-1225823"></a>

## FHierarchicalLogArchive::Printf

Source/Runtime/Core/Public/Misc/HierarchicalLogArchive.h, строка 61 · function

```
void FHierarchicalLogArchive::Printf(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args)
```

AST · строки 61–64

```
63 Вызывает WriteLine(FString::Printf(Fmt, Args...), false)
```

<a id="sym-1225824"></a>

## FHierarchicalLogArchive::PrintfIndent

Source/Runtime/Core/Public/Misc/HierarchicalLogArchive.h, строка 67 · function

```
FIndentScope FHierarchicalLogArchive::PrintfIndent(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args)
```

AST · строки 67–71

```
69 Вызывает WriteLine(FString::Printf(Fmt, Args...), true)
70 Возвращает FIndentScope(this)
```

<a id="sym-1225825"></a>

## FHierarchicalLogArchive::WriteLine

Source/Runtime/Core/Public/Misc/HierarchicalLogArchive.h, строка 74 · prototype

```
void FHierarchicalLogArchive::WriteLine(const FString & InLine,bool bIndent=false)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199730)

<a id="sym-1225826"></a>

## ICompressionFormat::GetCompressionFormatName

Source/Runtime/Core/Public/Misc/ICompressionFormat.h, строка 16 · prototype

```
FName ICompressionFormat::GetCompressionFormatName()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225827"></a>

## ICompressionFormat::Compress

Source/Runtime/Core/Public/Misc/ICompressionFormat.h, строка 19 · function

```
bool ICompressionFormat::Compress(void * CompressedBuffer,int32 & CompressedSize,const void * UncompressedBuffer,int32 UncompressedSize,int32 CompressionData,ECompressionFlags Flags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-1225828"></a>

## ICompressionFormat::Compress

Source/Runtime/Core/Public/Misc/ICompressionFormat.h, строка 22 · function

```
bool ICompressionFormat::Compress(void * CompressedBuffer,int64 & CompressedSize,const void * UncompressedBuffer,int64 UncompressedSize,uintptr_t CompressionData,ECompressionFlags Flags)
```

AST · строки 22–33

```
24 Если (!IntFitsIn<int32>(UncompressedSize) || !IntFitsIn<int32>(CompressedSize) || !IntFitsIn<int32>(CompressionData))
28   Возвращает false
30 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
31 Возвращает Compress(CompressedBuffer, (int32&)CompressedSize, UncompressedBuffer, (int32)UncompressedSize, (int32)CompressionData, Flags)
32 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1225829"></a>

## ICompressionFormat::Uncompress

Source/Runtime/Core/Public/Misc/ICompressionFormat.h, строка 36 · function

```
bool ICompressionFormat::Uncompress(void * UncompressedBuffer,int32 & UncompressedSize,const void * CompressedBuffer,int32 CompressedSize,int32 CompressionData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-1225830"></a>

## ICompressionFormat::Uncompress

Source/Runtime/Core/Public/Misc/ICompressionFormat.h, строка 39 · function

```
bool ICompressionFormat::Uncompress(void * UncompressedBuffer,int64 UncompressedSize,const void * CompressedBuffer,int64 CompressedSize,uintptr_t CompressionData)
```

AST · строки 39–50

```
41 Если (!IntFitsIn<int32>(UncompressedSize) || !IntFitsIn<int32>(CompressedSize) || !IntFitsIn<int32>(CompressionData))
45   Возвращает false
47 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
48 Возвращает Uncompress(UncompressedBuffer, (int32&)UncompressedSize, CompressedBuffer, (int32)CompressedSize, (int32)CompressionData)
49 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1225831"></a>

## ICompressionFormat::GetCompressedBufferSize

Source/Runtime/Core/Public/Misc/ICompressionFormat.h, строка 53 · function

```
int32 ICompressionFormat::GetCompressedBufferSize(int32 UncompressedSize,int32 CompressionData)
```

AST · строки 53–53

```
53 Возвращает -1
```

<a id="sym-1225832"></a>

## ICompressionFormat::GetCompressedBufferSize

Source/Runtime/Core/Public/Misc/ICompressionFormat.h, строка 55 · function

```
bool ICompressionFormat::GetCompressedBufferSize(int64 & OutBufferSize,int64 UncompressedSize,uintptr_t CompressionData)
```

AST · строки 55–68

```
57 Если (!IntFitsIn<int32>(UncompressedSize) || !IntFitsIn<int32>(CompressionData))
60   Вызывает checkf(0, TEXT("%s::GetCompressedBufferSize can't handle 64 bits - format needs to upgrade to the new API."), *GetCompressionFormatName().ToString())
61   Возвращает false
64 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
65 Записывает в OutBufferSize значение GetCompressedBufferSize((int32)UncompressedSize, (int32)CompressionData)
66 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
67 Возвращает true
```

<a id="sym-1225833"></a>

## ICompressionFormat::GetVersion

Source/Runtime/Core/Public/Misc/ICompressionFormat.h, строка 70 · prototype

```
uint32 ICompressionFormat::GetVersion()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225834"></a>

## ICompressionFormat::GetDDCKeySuffix

Source/Runtime/Core/Public/Misc/ICompressionFormat.h, строка 71 · prototype

```
FString ICompressionFormat::GetDDCKeySuffix()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225835"></a>

## ICompressionFormat::DoesOwnWorthDecompressingCheck

Source/Runtime/Core/Public/Misc/ICompressionFormat.h, строка 78 · prototype

```
bool ICompressionFormat::DoesOwnWorthDecompressingCheck()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225836"></a>

## IEngineCrypto::GetFeatureName

Source/Runtime/Core/Public/Misc/IEngineCrypto.h, строка 17 · function

```
FName IEngineCrypto::GetFeatureName()
```

AST · строки 17–21

```
19 Объявляет — static const FName Name("EngineCryptoFeature");
20 Возвращает Name
```

<a id="sym-1225837"></a>

## IEngineCrypto::Shutdown

Source/Runtime/Core/Public/Misc/IEngineCrypto.h, строка 26 · prototype

```
void IEngineCrypto::Shutdown()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225838"></a>

## IEngineCrypto::CreateRSAKey

Source/Runtime/Core/Public/Misc/IEngineCrypto.h, строка 31 · prototype

```
FRSAKeyHandle IEngineCrypto::CreateRSAKey(const TArrayView<const uint8> InPublicExponent,const TArrayView<const uint8> InPrivateExponent,const TArrayView<const uint8> InModulus)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225839"></a>

## IEngineCrypto::DestroyRSAKey

Source/Runtime/Core/Public/Misc/IEngineCrypto.h, строка 36 · prototype

```
void IEngineCrypto::DestroyRSAKey(FRSAKeyHandle InKey)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225840"></a>

## IEngineCrypto::GetKeySize

Source/Runtime/Core/Public/Misc/IEngineCrypto.h, строка 41 · prototype

```
int32 IEngineCrypto::GetKeySize(FRSAKeyHandle InKey)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225841"></a>

## IEngineCrypto::GetMaxDataSize

Source/Runtime/Core/Public/Misc/IEngineCrypto.h, строка 46 · prototype

```
int32 IEngineCrypto::GetMaxDataSize(FRSAKeyHandle InKey)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225842"></a>

## IEngineCrypto::EncryptPublic

Source/Runtime/Core/Public/Misc/IEngineCrypto.h, строка 51 · prototype

```
int32 IEngineCrypto::EncryptPublic(const TArrayView<const uint8> InSource,TArray<uint8> & OutDestination,FRSAKeyHandle InKey)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225843"></a>

## IEngineCrypto::EncryptPrivate

Source/Runtime/Core/Public/Misc/IEngineCrypto.h, строка 56 · prototype

```
int32 IEngineCrypto::EncryptPrivate(const TArrayView<const uint8> InSource,TArray<uint8> & OutDestination,FRSAKeyHandle InKey)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225844"></a>

## IEngineCrypto::DecryptPublic

Source/Runtime/Core/Public/Misc/IEngineCrypto.h, строка 61 · prototype

```
int32 IEngineCrypto::DecryptPublic(const TArrayView<const uint8> InSource,TArray<uint8> & OutDestination,FRSAKeyHandle InKey)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225845"></a>

## IEngineCrypto::DecryptPrivate

Source/Runtime/Core/Public/Misc/IEngineCrypto.h, строка 66 · prototype

```
int32 IEngineCrypto::DecryptPrivate(const TArrayView<const uint8> InSource,TArray<uint8> & OutDestination,FRSAKeyHandle InKey)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225846"></a>

## IFilter::~IFilter

Source/Runtime/Core/Public/Misc/IFilter.h, строка 17 · prototype

```
IFilter::~IFilter()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225847"></a>

## IFilter::GetName

Source/Runtime/Core/Public/Misc/IFilter.h, строка 20 · function

```
FString IFilter::GetName() const
```

AST · строки 20–20

```
20 Возвращает FString{}
```

<a id="sym-1225848"></a>

## IFilter::PassesFilter

Source/Runtime/Core/Public/Misc/IFilter.h, строка 23 · prototype

```
bool IFilter::PassesFilter(TItemType InItem) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225849"></a>

## IFilter::DECLARE_EVENT

Source/Runtime/Core/Public/Misc/IFilter.h, строка 26 · prototype

```
IFilter::DECLARE_EVENT(IFilter<TItemType>,FChangedEvent)
```

Явное объявление · строки 26–26

```
Объявляет событие. Аргументы объявления — (IFilter<TItemType>,FChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1225850"></a>

## IFilter::OnChanged

Source/Runtime/Core/Public/Misc/IFilter.h, строка 27 · prototype

```
FChangedEvent & IFilter::OnChanged()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225851"></a>

## ILifeCycle::IsStarted

Source/Runtime/Core/Public/Misc/ILifeCycle.h, строка 19 · prototype

```
bool ILifeCycle::IsStarted() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225852"></a>

## ILifeCycle::Start

Source/Runtime/Core/Public/Misc/ILifeCycle.h, строка 27 · prototype

```
bool ILifeCycle::Start()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225853"></a>

## ILifeCycle::Stop

Source/Runtime/Core/Public/Misc/ILifeCycle.h, строка 35 · prototype

```
bool ILifeCycle::Stop()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225854"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Misc/IQueuedWork.h, строка 26 · prototype

```
ENUM_CLASS_FLAGS(EQueuedWorkFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1225855"></a>

## IQueuedWorkInternalData::Retract

Source/Runtime/Core/Public/Misc/IQueuedWork.h, строка 41 · prototype

```
bool IQueuedWorkInternalData::Retract()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225856"></a>

## IQueuedWorkInternalData::~IQueuedWorkInternalData

Source/Runtime/Core/Public/Misc/IQueuedWork.h, строка 49 · prototype

```
IQueuedWorkInternalData::~IQueuedWorkInternalData()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225857"></a>

## IQueuedWork::DoThreadedWork

Source/Runtime/Core/Public/Misc/IQueuedWork.h, строка 68 · prototype

```
void IQueuedWork::DoThreadedWork()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225858"></a>

## IQueuedWork::Abandon

Source/Runtime/Core/Public/Misc/IQueuedWork.h, строка 76 · prototype

```
void IQueuedWork::Abandon()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225859"></a>

## IQueuedWork::GetQueuedWorkFlags

Source/Runtime/Core/Public/Misc/IQueuedWork.h, строка 81 · function

```
EQueuedWorkFlags IQueuedWork::GetQueuedWorkFlags() const
```

AST · строки 81–81

```
81 Возвращает EQueuedWorkFlags::None
```

<a id="sym-1225860"></a>

## IQueuedWork::GetRequiredMemory

Source/Runtime/Core/Public/Misc/IQueuedWork.h, строка 86 · function

```
int64 IQueuedWork::GetRequiredMemory() const
```

AST · строки 86–89

```
88 Возвращает -1 /* Negative value means unknown */
```

<a id="sym-1225861"></a>

## IQueuedWork::GetDebugName

Source/Runtime/Core/Public/Misc/IQueuedWork.h, строка 94 · function

```
const TCHAR * IQueuedWork::GetDebugName() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 94–97

```
96 Возвращает nullptr
```

<a id="sym-1225862"></a>

## IQueuedWork::~IQueuedWork

Source/Runtime/Core/Public/Misc/IQueuedWork.h, строка 105 · prototype

```
IQueuedWork::~IQueuedWork()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225863"></a>

## FTransactionContext::FTransactionContext

Source/Runtime/Core/Public/Misc/ITransaction.h, строка 44 · function

```
FTransactionContext::FTransactionContext()
```

AST · строки 44–51

```
45 Инициализирует — : TransactionId() , OperationId() , Title() , Context() , PrimaryObject(nullptr)
50 Пустое тело функции.
```

<a id="sym-1225864"></a>

## FTransactionContext::FTransactionContext

Source/Runtime/Core/Public/Misc/ITransaction.h, строка 53 · function

```
FTransactionContext::FTransactionContext(const FGuid & InTransactionId,const FGuid & InOperationId,const FText & InSessionTitle,const TCHAR * InContext,UObject * InPrimaryObject)
```

AST · строки 53–60

```
54 Инициализирует — : TransactionId(InTransactionId) , OperationId(InOperationId) , Title(InSessionTitle) , Context(InContext) , PrimaryObject(InPrimaryObject)
59 Пустое тело функции.
```

<a id="sym-1225865"></a>

## FTransactionContext::IsValid

Source/Runtime/Core/Public/Misc/ITransaction.h, строка 62 · function

```
bool FTransactionContext::IsValid() const
```

AST · строки 62–65

```
64 Возвращает TransactionId.IsValid() && OperationId.IsValid()
```

<a id="sym-1225866"></a>

## ITransaction::BeginOperation

Source/Runtime/Core/Public/Misc/ITransaction.h, строка 91 · prototype

```
void ITransaction::BeginOperation()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225867"></a>

## ITransaction::EndOperation

Source/Runtime/Core/Public/Misc/ITransaction.h, строка 94 · prototype

```
void ITransaction::EndOperation()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225868"></a>

## ITransaction::Finalize

Source/Runtime/Core/Public/Misc/ITransaction.h, строка 97 · prototype

```
void ITransaction::Finalize()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225869"></a>

## ITransaction::Apply

Source/Runtime/Core/Public/Misc/ITransaction.h, строка 100 · prototype

```
void ITransaction::Apply()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225870"></a>

## ITransaction::GetContext

Source/Runtime/Core/Public/Misc/ITransaction.h, строка 103 · prototype

```
FTransactionContext ITransaction::GetContext() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225871"></a>

## ITransaction::IsTransient

Source/Runtime/Core/Public/Misc/ITransaction.h, строка 111 · prototype

```
bool ITransaction::IsTransient() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225872"></a>

## ITransaction::ContainsPieObjects

Source/Runtime/Core/Public/Misc/ITransaction.h, строка 114 · prototype

```
bool ITransaction::ContainsPieObjects() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225873"></a>

## ITransaction::SaveArray

Source/Runtime/Core/Public/Misc/ITransaction.h, строка 130 · prototype

```
void ITransaction::SaveArray(UObject * Object,class FScriptArray * Array,int32 Index,int32 Count,int32 Oper,int32 ElementSize,uint32 ElementAlignment,STRUCT_DC DefaultConstructor,STRUCT_AR Serializer,STRUCT_DTOR Destructor)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225874"></a>

## ITransaction::SaveObject

Source/Runtime/Core/Public/Misc/ITransaction.h, строка 139 · prototype

```
void ITransaction::SaveObject(UObject * Object)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225875"></a>

## ITransaction::StoreUndo

Source/Runtime/Core/Public/Misc/ITransaction.h, строка 148 · prototype

```
void ITransaction::StoreUndo(UObject * Object,TUniquePtr<FChange> CustomChange)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225876"></a>

## ITransaction::SetPrimaryObject

Source/Runtime/Core/Public/Misc/ITransaction.h, строка 155 · prototype

```
void ITransaction::SetPrimaryObject(UObject * Object)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225877"></a>

## ITransaction::SnapshotObject

Source/Runtime/Core/Public/Misc/ITransaction.h, строка 163 · prototype

```
void ITransaction::SnapshotObject(UObject * Object,TArrayView<const FProperty * > Properties)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225878"></a>

## ITransaction::ContainsObject

Source/Runtime/Core/Public/Misc/ITransaction.h, строка 168 · prototype

```
bool ITransaction::ContainsObject(const UObject * Object) const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1225879"></a>

## TInlineValue::TInlineValue

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 27 · function

```
TInlineValue::TInlineValue()
```

AST · строки 27–30

```
28 Инициализирует — : bIsValid(false), bInline(true)
29 Пустое тело функции.
```

<a id="sym-1225880"></a>

## TInlineValue::TInlineValue

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 39 · function

```
TInlineValue::TInlineValue(T && In)
```

AST · строки 39–43

```
40 Инициализирует — : bIsValid(false)
42 Вызывает InitializeFrom<typename TDecay<T>::Type>(Forward<T>(In))
```

<a id="sym-1225881"></a>

## TInlineValue::TInlineValue

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 49 · function

```
TInlineValue::TInlineValue(EInPlace,ArgTypes &&...Args)
```

AST · строки 49–53

```
50 Инициализирует — : bIsValid(false)
52 Вызывает InitializeFrom<BaseType>(Forward<ArgTypes>(Args)...)
```

<a id="sym-1225882"></a>

## TInlineValue::~TInlineValue

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 58 · function

```
TInlineValue::~TInlineValue()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает Reset()
```

<a id="sym-1225883"></a>

## TInlineValue::TInlineValue

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 66 · function

```
TInlineValue::TInlineValue(TInlineValue && In)
```

AST · строки 66–70

```
67 Инициализирует — : bIsValid(false), bInline(true)
69 Записывает в *this значение MoveTemp(In)
```

<a id="sym-1225884"></a>

## TInlineValue::operator =

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 71 · function

```
TInlineValue & TInlineValue::operator =(TInlineValue && In)
```

Границы Ctags · строки 71–75

```
73 Вызывает Reset(MoveTemp(In))
74 Возвращает *this
```

<a id="sym-1225885"></a>

## TInlineValue::TInlineValue

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 80 · prototype

```
TInlineValue::TInlineValue(const TInlineValue & In)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1225886"></a>

## TInlineValue::operator =

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 81 · prototype

```
TInlineValue & TInlineValue::operator =(const TInlineValue & In)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1225887"></a>

## TInlineValue::operator =

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 87 · function

```
TEnableIf<TPointerIsConvertibleFromTo<typename TDecay<T>::Type,BaseType>::Value,TInlineValue &>::Type TInlineValue::operator =(T && In)
```

AST · строки 87–91

```
89 Записывает в *this значение TInlineValue(Forward<T>(In))
90 Возвращает *this
```

<a id="sym-1225888"></a>

## TInlineValue::Reset

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 96 · function

```
void TInlineValue::Reset(TInlineValue && In)
```

AST · строки 96–109

```
98 Вызывает Reset()
100 Если (In.bIsValid)
103   Записывает в bIsValid значение true
104   Записывает в In.bIsValid значение false
106   Записывает в bInline значение In.bInline
107   Записывает в Data значение In.Data
```

<a id="sym-1225889"></a>

## TInlineValue::Reset

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 114 · function

```
void TInlineValue::Reset()
```

AST · строки 114–124

```
116 Если (bIsValid)
118   Объявляет — BaseType& Value = GetValue();
120   Записывает в bIsValid значение false
121   Вызывает Value.~BaseType()
122   Вызывает ConditionallyDestroyAllocation()
```

<a id="sym-1225890"></a>

## TInlineValue::Emplace

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 130 · function

```
void TInlineValue::Emplace(ArgsType &&...Args)
```

AST · строки 130–135

```
132 Операция — static_assert(TPointerIsConvertibleFromTo<T, BaseType>::Value, "T must derive from BaseType.");
133 Вызывает Reset()
134 Вызывает InitializeFrom<T>(Forward<ArgsType>(Args)...)
```

<a id="sym-1225891"></a>

## TInlineValue::IsValid

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 140 · function

```
UE_FORCEINLINE_HINT bool TInlineValue::IsValid() const
```

AST · строки 140–143

```
142 Возвращает bIsValid
```

<a id="sym-1225892"></a>

## TInlineValue::GetValue

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 149 · function

```
BaseType & TInlineValue::GetValue() const
```

Границы Ctags · строки 149–153

```
151 Вызывает checkf(bIsValid, TEXT("It is an error to call GetValue() on an invalid TInlineValue. Please either check IsValid() or use Get(DefaultValue) instead."))
152 Возвращает bInline ? (BaseType&)Data : **((BaseType**)&Data)
```

<a id="sym-1225893"></a>

## TInlineValue::Get

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 159 · function

```
UE_FORCEINLINE_HINT const BaseType & TInlineValue::Get(const BaseType & Default) const
```

Границы Ctags · строки 159–162

```
161 Возвращает bIsValid ? GetValue() : Default
```

<a id="sym-1225894"></a>

## TInlineValue::GetPtr

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 168 · function

```
UE_FORCEINLINE_HINT BaseType * TInlineValue::GetPtr(BaseType * Default=nullptr) const
```

AST · строки 168–171

```
170 Возвращает bIsValid ? &GetValue() : Default
```

<a id="sym-1225895"></a>

## TInlineValue::operator *

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 173 · function

```
UE_FORCEINLINE_HINT BaseType & TInlineValue::operator *() const
```

Возвращает результат GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 173–173

```
173 Возвращает GetValue()
```

<a id="sym-1225896"></a>

## TInlineValue::operator ->

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 174 · function

```
UE_FORCEINLINE_HINT BaseType * TInlineValue::operator ->() const
```

AST · строки 174–174

```
174 Возвращает &GetValue()
```

<a id="sym-1225897"></a>

## TInlineValue::Reserve

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 180 · function

```
void * TInlineValue::Reserve(uint32 InSize,uint32 InAlignment)
```

AST · строки 180–190

```
182 Вызывает Reset()
184 Записывает в bInline значение InSize <= MaxInlineSize && InAlignment <= DefaultAlignment
186 Вызывает ConditionallyAllocateObject(InSize, InAlignment)
187 Записывает в bIsValid значение true
189 Возвращает &GetValue()
```

<a id="sym-1225898"></a>

## TInlineValue::InitializeFrom

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 195 · function

```
void TInlineValue::InitializeFrom(ArgsType &&...Args)
```

AST · строки 195–207

```
197 Записывает в bInline значение sizeof(T) <= MaxInlineSize && alignof(T) <= DefaultAlignment
200 Вызывает ConditionallyAllocateObject(sizeof(T), alignof(T))
201 Записывает в bIsValid значение true
204 Операция — ::new((void*)&GetValue()) T(Forward<ArgsType>(Args)...)
206 Вызывает checkf((void*)&GetValue() == (BaseType*)((T*)&GetValue()), TEXT("TInlineValue cannot operate with multiple inheritance objects."))
```

<a id="sym-1225899"></a>

## TInlineValue::ConditionallyAllocateObject

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 209 · function

```
void TInlineValue::ConditionallyAllocateObject(uint32 Size,uint32 Alignment)
```

AST · строки 209–217

```
211 Если (!bInline)
214   Объявляет — BaseType* Allocation = (BaseType*)FMemory::Malloc(Size, Alignment);
215   Записывает в *((BaseType**)&Data) значение Allocation
```

<a id="sym-1225900"></a>

## TInlineValue::ConditionallyDestroyAllocation

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 219 · function

```
void TInlineValue::ConditionallyDestroyAllocation()
```

AST · строки 219–225

```
221 Если (!bInline)
223   Вызывает FMemory::Free(*((void**)&Data))
```

<a id="sym-1225901"></a>

## MakeInlineValue

Source/Runtime/Core/Public/Misc/InlineValue.h, строка 245 · function

```
TInlineValue<BaseType,MaxInlineSize,DefaultAlignment> MakeInlineValue(ArgsType...Args)
```

AST · строки 245–248

```
247 Возвращает TInlineValue<BaseType, MaxInlineSize, DefaultAlignment>(UserType(Forward<ArgsType>(Args)...))
```

<a id="sym-1225902"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInteractiveProcess,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1225903"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 25 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnInteractiveProcessCompleted,int32,bool)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnInteractiveProcessCompleted,int32,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1225904"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 32 · prototype

```
DECLARE_DELEGATE_OneParam(FOnInteractiveProcessOutput,const FString &)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnInteractiveProcessOutput,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1225905"></a>

## FInteractiveProcess::FInteractiveProcess

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 49 · prototype

```
FInteractiveProcess::FInteractiveProcess(const FString & InURL,const FString & InParams,bool InHidden,bool LongTime=false)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199733)

Комментарий исходника

```
Creates a new interactive process.

@param InURL The URL of the executable to launch.
@param InParams The command line parameters.
@param InHidden Whether the window of the process should be hidden.
```

<a id="sym-1225906"></a>

## FInteractiveProcess::FInteractiveProcess

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 59 · prototype

```
FInteractiveProcess::FInteractiveProcess(const FString & InURL,const FString & InParams,const FString & InWorkingDir,bool InHidden,bool LongTime=false)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199734)

Комментарий исходника

```
Creates a new interactive process.

@param InURL The URL of the executable to launch.
@param InParams The command line parameters.
@param InWorkingDir The URL of the working dir where the executable should launch.
@param InHidden Whether the window of the process should be hidden.
```

<a id="sym-1225907"></a>

## FInteractiveProcess::~FInteractiveProcess

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 62 · prototype

```
FInteractiveProcess::~FInteractiveProcess()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199735)

Комментарий исходника

```
Destructor.
```

<a id="sym-1225908"></a>

## FInteractiveProcess::GetDuration

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 69 · prototype

```
FTimespan FInteractiveProcess::GetDuration() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199736)

Комментарий исходника

```
Gets the duration of time that the task has been running.

@return Time duration.
```

<a id="sym-1225909"></a>

## FInteractiveProcess::GetProcessHandle

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 76 · function

```
FProcHandle FInteractiveProcess::GetProcessHandle() const
```

AST · строки 76–79

```
78 Возвращает ProcessHandle
```

<a id="sym-1225910"></a>

## FInteractiveProcess::IsRunning

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 86 · function

```
bool FInteractiveProcess::IsRunning() const
```

Результат определяет оператор != для левого операнда Thread и правого операнда nullptr.

AST · строки 86–89

```
88 Возвращает Thread != nullptr
```

<a id="sym-1225911"></a>

## FInteractiveProcess::Launch

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 96 · prototype

```
bool FInteractiveProcess::Launch()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199737)

Комментарий исходника

```
Launches the process

@return True if succeed
```

<a id="sym-1225912"></a>

## FInteractiveProcess::OnCanceled

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 103 · function

```
FSimpleDelegate & FInteractiveProcess::OnCanceled()
```

Границы Ctags · строки 103–106

```
105 Возвращает CanceledDelegate
```

<a id="sym-1225913"></a>

## FInteractiveProcess::OnCompleted

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 114 · function

```
FOnInteractiveProcessCompleted & FInteractiveProcess::OnCompleted()
```

Границы Ctags · строки 114–117

```
116 Возвращает CompletedDelegate
```

<a id="sym-1225914"></a>

## FInteractiveProcess::OnOutput

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 124 · function

```
FOnInteractiveProcessOutput & FInteractiveProcess::OnOutput()
```

Границы Ctags · строки 124–127

```
126 Возвращает OutputDelegate
```

<a id="sym-1225915"></a>

## FInteractiveProcess::SendWhenReady

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 134 · prototype

```
void FInteractiveProcess::SendWhenReady(const FString & Message)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199740)

Комментарий исходника

```
Sends the string message when process is ready

@param Message to be sent
```

<a id="sym-1225916"></a>

## FInteractiveProcess::SendWhenReady

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 141 · prototype

```
void FInteractiveProcess::SendWhenReady(const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199741)

Комментарий исходника

```
Sends the data message when process is ready

@param Data to be sent
```

<a id="sym-1225917"></a>

## FInteractiveProcess::GetReturnCode

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 148 · function

```
int FInteractiveProcess::GetReturnCode() const
```

AST · строки 148–151

```
150 Возвращает ReturnCode
```

<a id="sym-1225918"></a>

## FInteractiveProcess::Cancel

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 158 · function

```
void FInteractiveProcess::Cancel(bool InKillTree=false)
```

AST · строки 158–162

```
160 Записывает в bCanceling значение true
161 Записывает в bKillTree значение InKillTree
```

<a id="sym-1225919"></a>

## FInteractiveProcess::Init

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 166 · function

```
bool FInteractiveProcess::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 166–169

```
168 Возвращает true
```

<a id="sym-1225920"></a>

## FInteractiveProcess::Run

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 171 · prototype

```
uint32 FInteractiveProcess::Run()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199742)

<a id="sym-1225921"></a>

## FInteractiveProcess::Stop

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 173 · function

```
void FInteractiveProcess::Stop()
```

Передаёт управление Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает Cancel()
```

<a id="sym-1225922"></a>

## FInteractiveProcess::Exit

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 178 · function

```
void FInteractiveProcess::Exit()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1225923"></a>

## FInteractiveProcess::ProcessOutput

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 187 · prototype

```
void FInteractiveProcess::ProcessOutput(const FString & Output)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199738)

Комментарий исходника

```
Processes the given output string.

@param Output The output string to process.
```

<a id="sym-1225924"></a>

## FInteractiveProcess::SendMessageToProcessIf

Source/Runtime/Core/Public/Misc/InteractiveProcess.h, строка 192 · prototype

```
void FInteractiveProcess::SendMessageToProcessIf()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199739)

Комментарий исходника

```
Takes the first message to be sent from MessagesToProcess, if there is one, and sends it to process
```

<a id="sym-1225925"></a>

## FIntrusiveUnsetOptionalState::FIntrusiveUnsetOptionalState

Source/Runtime/Core/Public/Misc/IntrusiveUnsetOptionalState.h, строка 86 · prototype

```
FIntrusiveUnsetOptionalState::FIntrusiveUnsetOptionalState()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225926"></a>

## HasIntrusiveUnsetOptionalState

Source/Runtime/Core/Public/Misc/IntrusiveUnsetOptionalState.h, строка 90 · function

```
bool HasIntrusiveUnsetOptionalState()
```

AST · строки 90–102

```
94 Если (requires{ { T::bHasIntrusiveUnsetOptionalState } -> UE::CDecaysTo<bool>; requires UE::CSameAs<const typename T::IntrusiveUnsetOptionalStateType, const T>; })
96   Возвращает T::bHasIntrusiveUnsetOptionalState
98 Иначе
100   Возвращает false
```

<a id="sym-1225927"></a>

## FKeyChain::FKeyChain

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 20 · prototype

```
FKeyChain::FKeyChain()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1225928"></a>

## FKeyChain::FKeyChain

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 22 · function

```
FKeyChain::FKeyChain(const FKeyChain & Other)
```

AST · строки 22–31

```
24 Вызывает SetSigningKey(Other.GetSigningKey())
25 Вызывает SetEncryptionKeys(Other.GetEncryptionKeys())
27 Если (Other.GetPrincipalEncryptionKey())
29   Вызывает SetPrincipalEncryptionKey(GetEncryptionKeys().Find(Other.GetPrincipalEncryptionKey()->Guid))
```

<a id="sym-1225929"></a>

## FKeyChain::FKeyChain

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 33 · function

```
FKeyChain::FKeyChain(FKeyChain && Other)
```

AST · строки 33–46

```
35 Вызывает SetSigningKey(Other.GetSigningKey())
36 Вызывает SetEncryptionKeys(MoveTemp(Other.GetEncryptionKeys()))
38 Если (Other.GetPrincipalEncryptionKey())
40   Вызывает SetPrincipalEncryptionKey(GetEncryptionKeys().Find(Other.GetPrincipalEncryptionKey()->Guid))
43 Вызывает Other.SetSigningKey(InvalidRSAKeyHandle)
44 Вызывает Other.SetPrincipalEncryptionKey(nullptr)
45 Вызывает Other.SetEncryptionKeys(TMap<FGuid, FNamedAESKey>())
```

<a id="sym-1225930"></a>

## FKeyChain::operator =

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 48 · function

```
FKeyChain & FKeyChain::operator =(const FKeyChain & Other)
```

Границы Ctags · строки 48–63

```
50 Вызывает SetSigningKey(Other.GetSigningKey())
51 Вызывает SetEncryptionKeys(Other.GetEncryptionKeys())
53 Если (Other.GetPrincipalEncryptionKey())
55   Вызывает SetPrincipalEncryptionKey(GetEncryptionKeys().Find(Other.GetPrincipalEncryptionKey()->Guid))
57 Иначе
59   Вызывает SetPrincipalEncryptionKey(nullptr)
62 Возвращает *this
```

<a id="sym-1225931"></a>

## FKeyChain::operator =

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 65 · function

```
FKeyChain & FKeyChain::operator =(FKeyChain && Other)
```

Границы Ctags · строки 65–84

```
67 Вызывает SetSigningKey(Other.GetSigningKey())
68 Вызывает SetEncryptionKeys(MoveTemp(Other.GetEncryptionKeys()))
70 Если (Other.GetPrincipalEncryptionKey())
72   Вызывает SetPrincipalEncryptionKey(GetEncryptionKeys().Find(Other.GetPrincipalEncryptionKey()->Guid))
74 Иначе
76   Вызывает SetPrincipalEncryptionKey(nullptr)
79 Вызывает Other.SetSigningKey(InvalidRSAKeyHandle)
80 Вызывает Other.SetPrincipalEncryptionKey(nullptr)
81 Вызывает Other.SetEncryptionKeys(TMap<FGuid, FNamedAESKey>())
83 Возвращает *this
```

<a id="sym-1225932"></a>

## FKeyChain::GetSigningKey

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 86 · function

```
FRSAKeyHandle FKeyChain::GetSigningKey() const
```

AST · строки 86–86

```
86 Возвращает SigningKey
```

<a id="sym-1225933"></a>

## FKeyChain::SetSigningKey

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 87 · function

```
void FKeyChain::SetSigningKey(FRSAKeyHandle key)
```

Выполняет присваивание SigningKey из key. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–87

```
87 Записывает в SigningKey значение key
```

<a id="sym-1225934"></a>

## FKeyChain::GetPrincipalEncryptionKey

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 89 · function

```
const FNamedAESKey * FKeyChain::GetPrincipalEncryptionKey() const
```

AST · строки 89–89

```
89 Возвращает MasterEncryptionKey
```

<a id="sym-1225935"></a>

## FKeyChain::SetPrincipalEncryptionKey

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 90 · function

```
void FKeyChain::SetPrincipalEncryptionKey(const FNamedAESKey * key)
```

Выполняет присваивание MasterEncryptionKey из key. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в MasterEncryptionKey значение key
```

<a id="sym-1225936"></a>

## FKeyChain::GetEncryptionKeys

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 92 · function

```
const TMap<FGuid,FNamedAESKey> & FKeyChain::GetEncryptionKeys() const
```

Границы Ctags · строки 92–92

```
92 Возвращает EncryptionKeys
```

<a id="sym-1225937"></a>

## FKeyChain::GetEncryptionKeys

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 93 · function

```
TMap<FGuid,FNamedAESKey> & FKeyChain::GetEncryptionKeys()
```

Границы Ctags · строки 93–93

```
93 Возвращает EncryptionKeys
```

<a id="sym-1225938"></a>

## FKeyChain::SetEncryptionKeys

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 95 · function

```
void FKeyChain::SetEncryptionKeys(const TMap<FGuid,FNamedAESKey> & keys)
```

Выполняет присваивание EncryptionKeys из keys. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в EncryptionKeys значение keys
```

<a id="sym-1225939"></a>

## KeyChainUtilities::ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 113 · prototype

```
KeyChainUtilities::ENUM_CLASS_FLAGS(EKeyChainLoadFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1225940"></a>

## KeyChainUtilities::FKeyChainLoadResult::Success

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 121 · function

```
FKeyChainLoadResult KeyChainUtilities::FKeyChainLoadResult::Success()
```

AST · строки 121–126

```
123 Объявляет — FKeyChainLoadResult Result;
124 Записывает в Result.bSuccess значение true
125 Возвращает Result
```

<a id="sym-1225941"></a>

## KeyChainUtilities::FKeyChainLoadResult::Error

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 128 · function

```
FKeyChainLoadResult KeyChainUtilities::FKeyChainLoadResult::Error(const FString & Message)
```

AST · строки 128–134

```
130 Объявляет — FKeyChainLoadResult Result;
131 Записывает в Result.bSuccess значение false
132 Записывает в Result.ErrorMessage значение Message
133 Возвращает Result
```

<a id="sym-1225942"></a>

## KeyChainUtilities::FKeyChainLoadResult::IsOk

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 136 · function

```
bool KeyChainUtilities::FKeyChainLoadResult::IsOk() const
```

AST · строки 136–136

```
136 Возвращает bSuccess
```

<a id="sym-1225943"></a>

## KeyChainUtilities::FKeyChainLoadResult::operator bool

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 137 · function

```
KeyChainUtilities::FKeyChainLoadResult::operator bool() const
```

Границы Ctags · строки 137–137

```
137 Возвращает bSuccess
```

<a id="sym-1225944"></a>

## KeyChainUtilities::ParseRSAKeyFromJson

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 140 · function

```
FRSAKeyHandle KeyChainUtilities::ParseRSAKeyFromJson(TSharedPtr<FJsonObject> InObj)
```

AST · строки 140–165

```
142 Объявляет — TSharedPtr<FJsonObject> PublicKey = InObj->GetObjectField(TEXT("PublicKey"));
143 Объявляет — TSharedPtr<FJsonObject> PrivateKey = InObj->GetObjectField(TEXT("PrivateKey"));
145 Объявляет — FString PublicExponentBase64, PrivateExponentBase64, PublicModulusBase64, PrivateModulusBase64;
147 Если (PublicKey->TryGetStringField(TEXT("Exponent"), PublicExponentBase64) && PublicKey->TryGetStringField(TEXT("Modulus"), PublicModulusBase64) && PrivateKey->TryGetStringField(TEXT("Exponent"), PrivateExponentBase64) && PrivateKey->TryGetStringField(TEXT("Modulus"), PrivateModulusBase64))
152   Вызывает check(PublicModulusBase64 == PrivateModulusBase64)
154   Объявляет — TArray<uint8> PublicExponent, PrivateExponent, Modulus;
155   Вызывает FBase64::Decode(PublicExponentBase64, PublicExponent)
156   Вызывает FBase64::Decode(PrivateExponentBase64, PrivateExponent)
157   Вызывает FBase64::Decode(PublicModulusBase64, Modulus)
159   Возвращает FRSA::CreateKey(PublicExponent, PrivateExponent, Modulus)
161 Иначе
163   Возвращает nullptr
```

<a id="sym-1225945"></a>

## KeyChainUtilities::LoadKeyChainFromFileEx

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 174 · function

```
FKeyChainLoadResult KeyChainUtilities::LoadKeyChainFromFileEx(const FString & InFilename,FKeyChain & OutCryptoSettings,EKeyChainLoadFlags Flags=EKeyChainLoadFlags::Default)
```

AST · строки 174–259

```
177 Объявляет — FArchive* File = IFileManager::Get().CreateFileReader(*InFilename);
178 Если (!File)
180   Возвращает FKeyChainLoadResult::Error(FString::Printf(TEXT("Crypto keys file '%s' does not exist"), *InFilename))
184 Объявляет — TSharedPtr<FJsonObject> RootObject;
185 Объявляет — TSharedRef<TJsonReader<UTF8CHAR>> Reader = TJsonReaderFactory<UTF8CHAR>::Create(File);
186 Если (!FJsonSerializer::Deserialize(Reader, RootObject) || !RootObject.IsValid())
188   Операция — delete File
189   Возвращает FKeyChainLoadResult::Error(FString::Printf(TEXT("Failed to parse JSON from '%s'"), *InFilename))
191 Операция — delete File
193 Объявляет — const bool bLoadSigningKeys = EnumHasAnyFlags(Flags, EKeyChainLoadFlags::LoadSigningKeys);
196 Объявляет — const TSharedPtr<FJsonObject>* EncryptionKeyObject;
197 Если (RootObject->TryGetObjectField(TEXT("EncryptionKey"), EncryptionKeyObject))
199   Объявляет — FString EncryptionKeyBase64;
200   Если ((*EncryptionKeyObject)->TryGetStringField(TEXT("Key"), EncryptionKeyBase64))
202     Если (EncryptionKeyBase64.Len() > 0)
204       Объявляет — TArray<uint8> Key;
205       Вызывает FBase64::Decode(EncryptionKeyBase64, Key)
206       Вызывает checkf(Key.Num() == sizeof(FAES::FAESKey::Key), TEXT("Primary encryption key has invalid size: %d bytes (expected %d) in file '%s'"), Key.Num(), (int32)sizeof(FAES::FAESKey::Key), *InFilename)
207       Объявляет — FNamedAESKey NewKey;
208       Записывает в NewKey.Name значение TEXT("Default")
209       Записывает в NewKey.Guid значение FGuid()
210       Вызывает FMemory::Memcpy(NewKey.Key.Key, &Key[0], sizeof(FAES::FAESKey::Key))
211       Вызывает OutCryptoSettings.GetEncryptionKeys().Add(NewKey.Guid, NewKey)
217 Объявляет — const TSharedPtr<FJsonObject>* SigningKey = nullptr;
218 Если (RootObject->TryGetObjectField(TEXT("SigningKey"), SigningKey))
220   Если (bLoadSigningKeys)
223     Объявляет — FRSAKeyHandle KeyHandle = ParseRSAKeyFromJson(*SigningKey);
224     Если (KeyHandle == InvalidRSAKeyHandle)
226       Возвращает FKeyChainLoadResult::Error(TEXT("Failed to load RSA signing key (engine crypto may not be initialized)"))
228     Вызывает OutCryptoSettings.SetSigningKey(KeyHandle)
234 Объявляет — const TArray<TSharedPtr<FJsonValue>>* SecondaryEncryptionKeyArray = nullptr;
235 Если (RootObject->TryGetArrayField(TEXT("SecondaryEncryptionKeys"), SecondaryEncryptionKeyArray))
237   Перебор — for (TSharedPtr<FJsonValue> EncryptionKeyValue : *SecondaryEncryptionKeyArray)
239     Объявляет — FNamedAESKey NewKey;
240     Объявляет — TSharedPtr<FJsonObject> SecondaryEncryptionKeyObject = EncryptionKeyValue->AsObject();
241     Вызывает FGuid::Parse(SecondaryEncryptionKeyObject->GetStringField(TEXT("Guid")), NewKey.Guid)
242     Записывает в NewKey.Name значение SecondaryEncryptionKeyObject->GetStringField(TEXT("Name"))
243     Объявляет — FString KeyBase64 = SecondaryEncryptionKeyObject->GetStringField(TEXT("Key"));
245     Объявляет — TArray<uint8> Key;
246     Вызывает FBase64::Decode(KeyBase64, Key)
247     Вызывает checkf(Key.Num() == sizeof(FAES::FAESKey::Key), TEXT("Secondary encryption key '%s' (%s) has invalid size: %d bytes (expected %d) in file '%s'"), *NewKey.Name, *NewKey.Guid.ToString(), Key.Num(), (int32)sizeof(FAES::FAESKey::Key), *InFilename)
248     Вызывает FMemory::Memcpy(NewKey.Key.Key, &Key[0], sizeof(FAES::FAESKey::Key))
250     Вызывает checkf(!OutCryptoSettings.GetEncryptionKeys().Contains(NewKey.Guid) || OutCryptoSettings.GetEncryptionKeys()[NewKey.Guid].Key == NewKey.Key, TEXT("Duplicate encryption key GUID %s with conflicting key values in file '%s'"), *NewKey.Guid.ToString(), *InFilename)
251     Вызывает OutCryptoSettings.GetEncryptionKeys().Add(NewKey.Guid, NewKey)
255 Объявляет — FGuid EncryptionKeyOverrideGuid;
256 Вызывает OutCryptoSettings.SetPrincipalEncryptionKey(OutCryptoSettings.GetEncryptionKeys().Find(EncryptionKeyOverrideGuid))
258 Возвращает FKeyChainLoadResult::Success()
```

<a id="sym-1225946"></a>

## KeyChainUtilities::LoadKeyChainFromFile

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 265 · function

```
void KeyChainUtilities::LoadKeyChainFromFile(const FString & InFilename,FKeyChain & OutCryptoSettings)
```

AST · строки 265–272

```
268 Объявляет — FKeyChainLoadResult Result = LoadKeyChainFromFileEx(InFilename, OutCryptoSettings, EKeyChainLoadFlags::Default);
271 Вызывает checkf(Result.IsOk(), TEXT("Failed to load keychain from '%s': %s"), *InFilename, *Result.ErrorMessage)
```

<a id="sym-1225947"></a>

## KeyChainUtilities::ApplyEncryptionKeys

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 275 · function

```
void KeyChainUtilities::ApplyEncryptionKeys(const FKeyChain & KeyChain)
```

AST · строки 275–290

```
277 Если (KeyChain.GetEncryptionKeys().Contains(FGuid()))
279   Объявляет — FAES::FAESKey DefaultKey = KeyChain.GetEncryptionKeys()[FGuid()].Key;
280   Вызывает FCoreDelegates::GetPakEncryptionKeyDelegate().BindLambda([DefaultKey](uint8 OutKey[32]) { FMemory::Memcpy(OutKey, DefaultKey.Key, sizeof(DefaultKey.Key)); })
283 Перебор — for (const TMap<FGuid, FNamedAESKey>::ElementType& Key : KeyChain.GetEncryptionKeys())
285   Если (Key.Key.IsValid())
287     Вызывает FCoreDelegates::GetRegisterEncryptionKeyMulticastDelegate().Broadcast(Key.Key, Key.Value.Key)
```

<a id="sym-1225948"></a>

## KeyChainUtilities::ApplyEncryptionKeys::__anon877cf4970102

Source/Runtime/Core/Public/Misc/KeyChainUtilities.h, строка 280 · function

```
KeyChainUtilities::ApplyEncryptionKeys::__anon877cf4970102(uint8 OutKey[32])
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — [DefaultKey]
280 Вызывает FMemory::Memcpy(OutKey, DefaultKey.Key, sizeof(DefaultKey.Key))
```

<a id="sym-1225949"></a>

## LWCSerializerPrivate::IsPreLWC

Source/Runtime/Core/Public/Misc/LargeWorldCoordinatesSerializer.h, строка 13 · function

```
bool LWCSerializerPrivate::IsPreLWC(const FArchive & Ar)
```

AST · строки 13–13

```
13 Возвращает Ar.UEVer() < EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES
```

<a id="sym-1225950"></a>

## LWCSerializerPrivate::IsPreLWC

Source/Runtime/Core/Public/Misc/LargeWorldCoordinatesSerializer.h, строка 14 · function

```
bool LWCSerializerPrivate::IsPreLWC(const FStructuredArchive::FSlot & Slot)
```

AST · строки 14–14

```
14 Возвращает IsPreLWC(Slot.GetUnderlyingArchive())
```

<a id="sym-1225951"></a>

## LWCSerializerPrivate::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Misc/LargeWorldCoordinatesSerializer.h, строка 18 · function

```
std::enable_if_t<std::is_floating_point_v<typename FType::FReal>,bool> LWCSerializerPrivate::SerializeFromMismatchedTag(FType & Target,FName StructTag,FArSlot & ArSlot,FName BaseTag,FName ThisTag,FName AltTag)
```

AST · строки 18–35

```
20 Если (StructTag == ThisTag || (StructTag == BaseTag && (TIsUECoreVariant<FType, double>::Value || IsPreLWC(ArSlot))))
23   Возвращает Target.Serialize(ArSlot)
25 Иначе
25   Если (StructTag == AltTag || StructTag == BaseTag)
28     Объявляет — FAltType AsAlt;
29     Объявляет — const bool bResult = AsAlt.Serialize(ArSlot);
30     Записывает в Target значение static_cast<FType>(AsAlt)
31     Возвращает bResult
34 Возвращает false
```

<a id="sym-1225952"></a>

## LWCSerializerPrivate::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Misc/LargeWorldCoordinatesSerializer.h, строка 39 · function

```
std::enable_if_t<std::is_integral_v<typename FType::IntType>,bool> LWCSerializerPrivate::SerializeFromMismatchedTag(FType & Target,FName StructTag,FArSlot & ArSlot,FName BaseTag,FName ThisTag,FName AltTag)
```

AST · строки 39–56

```
41 Если (StructTag == ThisTag || (StructTag == BaseTag && (TIsUECoreVariant<FType, int32>::Value || TIsUECoreVariant<FType, uint32>::Value)))
44   Возвращает Target.Serialize(ArSlot)
46 Иначе
46   Если (StructTag == AltTag || StructTag == BaseTag)
49     Объявляет — FAltType AsAlt;
50     Объявляет — const bool bResult = AsAlt.Serialize(ArSlot);
51     Записывает в Target значение static_cast<FType>(AsAlt)
52     Возвращает bResult
55 Возвращает false
```

<a id="sym-1225953"></a>

## TLargeWorldRenderScalar::GetTileSize

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 23 · function

```
UE_FORCEINLINE_HINT TScalar TLargeWorldRenderScalar::GetTileSize()
```

AST · строки 23–26

```
25 Возвращает static_cast<TScalar>(UE_LWC_RENDER_TILE_SIZE)
```

<a id="sym-1225954"></a>

## TLargeWorldRenderScalar::GetTileFor

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 28 · prototype

```
FVector3f TLargeWorldRenderScalar::GetTileFor(FVector InPosition)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199743)

<a id="sym-1225955"></a>

## TLargeWorldRenderScalar::MakeTile

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 30 · function

```
TScalar TLargeWorldRenderScalar::MakeTile(double InValue)
```

AST · строки 30–33

```
32 Возвращает static_cast<TScalar>(FMath::FloorToDouble(InValue / GetTileSize() + 0.5))
```

<a id="sym-1225956"></a>

## TLargeWorldRenderScalar::MakeQuantizedTile

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 35 · function

```
TScalar TLargeWorldRenderScalar::MakeQuantizedTile(double InValue,double InQuantization)
```

AST · строки 35–38

```
37 Возвращает static_cast<TScalar>(FMath::FloorToDouble((InValue / GetTileSize()) * InQuantization + 0.5) / InQuantization)
```

<a id="sym-1225957"></a>

## TLargeWorldRenderScalar::MakeTile

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 40 · function

```
VectorType TLargeWorldRenderScalar::MakeTile(const FVector & InValue)
```

AST · строки 40–43

```
42 Возвращает VectorType(MakeTile(InValue.X), MakeTile(InValue.Y), MakeTile(InValue.Z))
```

<a id="sym-1225958"></a>

## TLargeWorldRenderScalar::MakeQuantizedTile

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 45 · function

```
VectorType TLargeWorldRenderScalar::MakeQuantizedTile(const FVector & InValue,double InQuantization)
```

AST · строки 45–48

```
47 Возвращает VectorType(MakeQuantizedTile(InValue.X, InQuantization), MakeQuantizedTile(InValue.Y, InQuantization), MakeQuantizedTile(InValue.Z, InQuantization))
```

<a id="sym-1225959"></a>

## TLargeWorldRenderScalar::SafeCastMatrix

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 50 · prototype

```
FMatrix44f TLargeWorldRenderScalar::SafeCastMatrix(const FMatrix & Matrix)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199745)

<a id="sym-1225960"></a>

## TLargeWorldRenderScalar::MakeToRelativeWorldMatrix

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 51 · prototype

```
FMatrix44f TLargeWorldRenderScalar::MakeToRelativeWorldMatrix(const FVector Origin,const FMatrix & ToWorld)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199746)

<a id="sym-1225961"></a>

## TLargeWorldRenderScalar::MakeToRelativeWorldMatrixDouble

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 52 · prototype

```
FMatrix TLargeWorldRenderScalar::MakeToRelativeWorldMatrixDouble(const FVector Origin,const FMatrix & ToWorld)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199747)

<a id="sym-1225962"></a>

## TLargeWorldRenderScalar::MakeFromRelativeWorldMatrix

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 53 · prototype

```
FMatrix44f TLargeWorldRenderScalar::MakeFromRelativeWorldMatrix(const FVector Origin,const FMatrix & FromWorld)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199748)

<a id="sym-1225963"></a>

## TLargeWorldRenderScalar::MakeFromRelativeWorldMatrixDouble

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 54 · prototype

```
FMatrix TLargeWorldRenderScalar::MakeFromRelativeWorldMatrixDouble(const FVector Origin,const FMatrix & FromWorld)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199749)

<a id="sym-1225964"></a>

## TLargeWorldRenderScalar::MakeClampedToRelativeWorldMatrix

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 55 · prototype

```
FMatrix44f TLargeWorldRenderScalar::MakeClampedToRelativeWorldMatrix(const FVector Origin,const FMatrix & ToWorld)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199750)

<a id="sym-1225965"></a>

## TLargeWorldRenderScalar::MakeClampedToRelativeWorldMatrixDouble

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 56 · prototype

```
FMatrix TLargeWorldRenderScalar::MakeClampedToRelativeWorldMatrixDouble(const FVector Origin,const FMatrix & ToWorld)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199751)

<a id="sym-1225966"></a>

## TLargeWorldRenderScalar::GetTile

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 59 · function

```
TResult TLargeWorldRenderScalar::GetTile() const
```

AST · строки 59–59

```
59 Возвращает static_cast<TResult>(Tile)
```

<a id="sym-1225967"></a>

## TLargeWorldRenderScalar::GetOffset

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 61 · function

```
TResult TLargeWorldRenderScalar::GetOffset() const
```

AST · строки 61–61

```
61 Возвращает static_cast<TResult>(Offset)
```

<a id="sym-1225968"></a>

## TLargeWorldRenderScalar::GetTileOffset

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 62 · function

```
double TLargeWorldRenderScalar::GetTileOffset() const
```

AST · строки 62–62

```
62 Возвращает static_cast<double>(Tile) * GetTileSize()
```

<a id="sym-1225969"></a>

## TLargeWorldRenderScalar::GetAbsolute

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 63 · function

```
double TLargeWorldRenderScalar::GetAbsolute() const
```

AST · строки 63–63

```
63 Возвращает GetTileOffset() + Offset
```

<a id="sym-1225970"></a>

## TLargeWorldRenderScalar::TLargeWorldRenderScalar

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 65 · function

```
TLargeWorldRenderScalar::TLargeWorldRenderScalar()
```

AST · строки 65–65

```
65 Инициализирует — : Tile(static_cast<TScalar>(0.0)), Offset(static_cast<TScalar>(0.0))
65 Пустое тело функции.
```

<a id="sym-1225971"></a>

## TLargeWorldRenderScalar::TLargeWorldRenderScalar

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 66 · function

```
TLargeWorldRenderScalar::TLargeWorldRenderScalar(TScalar InTile,TScalar InOffset)
```

AST · строки 66–66

```
66 Инициализирует — : Tile(static_cast<TScalar>(InTile)), Offset(static_cast<TScalar>(InOffset))
66 Пустое тело функции.
```

<a id="sym-1225972"></a>

## TLargeWorldRenderScalar::TLargeWorldRenderScalar

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 69 · function

```
TLargeWorldRenderScalar::TLargeWorldRenderScalar(const TLargeWorldRenderScalar<TInputScalar> & In)
```

AST · строки 69–71

```
70 Инициализирует — : TLargeWorldRenderScalar(In.Tile, In.Offset)
71 Пустое тело функции.
```

<a id="sym-1225973"></a>

## TLargeWorldRenderScalar::TLargeWorldRenderScalar

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 73 · function

```
TLargeWorldRenderScalar::TLargeWorldRenderScalar(double InAbsolute)
```

AST · строки 73–79

```
76 Записывает в Tile значение MakeTile(InAbsolute)
77 Записывает в Offset значение static_cast<TScalar>(InAbsolute - GetTileOffset())
78 Вызывает Validate(InAbsolute)
```

<a id="sym-1225974"></a>

## TLargeWorldRenderScalar::Validate

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 82 · prototype

```
void TLargeWorldRenderScalar::Validate(double InAbsolute)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1200.md#sym-1199752) · [вариант 2](symbols-1200.md#sym-1199753)

Употребления имени в той же области · [строка 78](symbols-1226.md#sym-1225973)

<a id="sym-1225975"></a>

## TLargeWorldRenderPosition::GetTile

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 98 · function

```
UE::Math::TVector<TResult> TLargeWorldRenderPosition::GetTile() const
```

AST · строки 98–98

```
98 Возвращает UE::Math::TVector<TResult>(static_cast<TResult>(Tile.X), static_cast<TResult>(Tile.Y), static_cast<TResult>(Tile.Z))
```

<a id="sym-1225976"></a>

## TLargeWorldRenderPosition::GetTileOffset

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 100 · function

```
FVector TLargeWorldRenderPosition::GetTileOffset() const
```

AST · строки 100–106

```
102 Объявляет — LWCScalarType X(Tile.X, Offset.X);
103 Объявляет — LWCScalarType Y(Tile.Y, Offset.Y);
104 Объявляет — LWCScalarType Z(Tile.Z, Offset.Z);
105 Возвращает FVector(X.GetTileOffset(), Y.GetTileOffset(), Z.GetTileOffset())
```

<a id="sym-1225977"></a>

## TLargeWorldRenderPosition::GetOffset

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 109 · function

```
UE::Math::TVector<TResult> TLargeWorldRenderPosition::GetOffset() const
```

AST · строки 109–109

```
109 Возвращает UE::Math::TVector<TResult>(static_cast<TResult>(Offset.X), static_cast<TResult>(Offset.Y), static_cast<TResult>(Offset.Z))
```

<a id="sym-1225978"></a>

## TLargeWorldRenderPosition::GetAbsolute

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 111 · function

```
FVector TLargeWorldRenderPosition::GetAbsolute() const
```

AST · строки 111–117

```
113 Объявляет — LWCScalarType X(Tile.X, Offset.X);
114 Объявляет — LWCScalarType Y(Tile.Y, Offset.Y);
115 Объявляет — LWCScalarType Z(Tile.Z, Offset.Z);
116 Возвращает FVector(X.GetAbsolute(), Y.GetAbsolute(), Z.GetAbsolute())
```

<a id="sym-1225979"></a>

## TLargeWorldRenderPosition::TLargeWorldRenderPosition

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 120 · function

```
TLargeWorldRenderPosition::TLargeWorldRenderPosition(const UE::Math::TVector<TInputScalar> & InWorldPosition)
```

AST · строки 120–127

```
122 Объявляет — LWCScalarType X(InWorldPosition.X);
123 Объявляет — LWCScalarType Y(InWorldPosition.Y);
124 Объявляет — LWCScalarType Z(InWorldPosition.Z);
125 Записывает в Tile значение VectorType(X.template GetTile<TScalar>(), Y.template GetTile<TScalar>(), Z.template GetTile<TScalar>())
126 Записывает в Offset значение VectorType(X.template GetOffset<TScalar>(), Y.template GetOffset<TScalar>(), Z.template GetOffset<TScalar>())
```

<a id="sym-1225980"></a>

## TLargeWorldRenderPosition::TLargeWorldRenderPosition

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 130 · function

```
TLargeWorldRenderPosition::TLargeWorldRenderPosition(const UE::Math::TVector4<TInputScalar> & InWorldPosition)
```

AST · строки 130–132

```
131 Инициализирует — : TLargeWorldRenderPosition(UE::Math::TVector<TInputScalar>(InWorldPosition.X, InWorldPosition.Y, InWorldPosition.Z))
132 Пустое тело функции.
```

<a id="sym-1225981"></a>

## TLargeWorldRenderPosition::TLargeWorldRenderPosition

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 135 · function

```
TLargeWorldRenderPosition::TLargeWorldRenderPosition(const UE::Math::TVector<TInputScalar> & InTilePosition,const UE::Math::TVector<TInputScalar> & InRelativePosition)
```

AST · строки 135–139

```
137 Записывает в Tile значение VectorType(InTilePosition.X, InTilePosition.Y, InTilePosition.Z)
138 Записывает в Offset значение VectorType(InRelativePosition.X, InRelativePosition.Y, InRelativePosition.Z)
```

<a id="sym-1225982"></a>

## TLargeWorldRenderPosition::TLargeWorldRenderPosition

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 142 · function

```
TLargeWorldRenderPosition::TLargeWorldRenderPosition(const TLargeWorldRenderPosition<TInputScalar> & In)
```

AST · строки 142–144

```
143 Инициализирует — : TLargeWorldRenderPosition(In.Tile, In.Offset)
144 Пустое тело функции.
```

<a id="sym-1225983"></a>

## TLargeWorldRenderPosition::TLargeWorldRenderPosition

Source/Runtime/Core/Public/Misc/LargeWorldRenderPosition.h, строка 146 · function

```
TLargeWorldRenderPosition::TLargeWorldRenderPosition()
```

AST · строки 146–148

```
147 Инициализирует — : Tile(0, 0, 0), Offset(0, 0, 0)
148 Пустое тело функции.
```

<a id="sym-1225984"></a>

## FLazySingleton::Construct

Source/Runtime/Core/Public/Misc/LazySingleton.h, строка 11 · function

```
void FLazySingleton::Construct(void * Place)
```

AST · строки 11–11

```
11 Операция — ::new (Place) T
```

<a id="sym-1225985"></a>

## FLazySingleton::Destruct

Source/Runtime/Core/Public/Misc/LazySingleton.h, строка 12 · function

```
void FLazySingleton::Destruct(T * Instance)
```

AST · строки 12–12

```
12 Вызывает Instance->~T()
```

<a id="sym-1225986"></a>

## TLazySingleton::Get

Source/Runtime/Core/Public/Misc/LazySingleton.h, строка 58 · function

```
T & TLazySingleton::Get()
```

Границы Ctags · строки 58–61

```
60 Возвращает GetLazy(Construct<T>).GetValue()
```

<a id="sym-1225987"></a>

## TLazySingleton::TearDown

Source/Runtime/Core/Public/Misc/LazySingleton.h, строка 64 · function

```
void TLazySingleton::TearDown()
```

AST · строки 64–67

```
66 Возвращает GetLazy(nullptr).Reset()
```

<a id="sym-1225988"></a>

## TLazySingleton::TryGet

Source/Runtime/Core/Public/Misc/LazySingleton.h, строка 70 · function

```
T * TLazySingleton::TryGet()
```

AST · строки 70–73

```
72 Возвращает GetLazy(Construct<T>).TryGetValue()
```

<a id="sym-1225989"></a>

## TLazySingleton::GetLazy

Source/Runtime/Core/Public/Misc/LazySingleton.h, строка 76 · function

```
TLazySingleton & TLazySingleton::GetLazy(void (* Constructor)(void *))
```

Границы Ctags · строки 76–80

```
78 Объявляет — static TLazySingleton Singleton(Constructor);
79 Возвращает Singleton
```

<a id="sym-1225990"></a>

## TLazySingleton::TLazySingleton

Source/Runtime/Core/Public/Misc/LazySingleton.h, строка 85 · function

```
TLazySingleton::TLazySingleton(void (* Constructor)(void *))
```

AST · строки 85–93

```
87 Если (Constructor)
89   Вызывает Constructor(Data)
92 Записывает в Ptr значение Constructor ? (T*)Data : nullptr
```

<a id="sym-1225991"></a>

## TLazySingleton::~TLazySingleton

Source/Runtime/Core/Public/Misc/LazySingleton.h, строка 96 · function

```
TLazySingleton::~TLazySingleton()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает Reset()
```

<a id="sym-1225992"></a>

## TLazySingleton::TryGetValue

Source/Runtime/Core/Public/Misc/LazySingleton.h, строка 102 · function

```
T * TLazySingleton::TryGetValue()
```

AST · строки 102–105

```
104 Возвращает Ptr
```

<a id="sym-1225993"></a>

## TLazySingleton::GetValue

Source/Runtime/Core/Public/Misc/LazySingleton.h, строка 107 · function

```
T & TLazySingleton::GetValue()
```

Границы Ctags · строки 107–111

```
109 Вызывает check(Ptr)
110 Возвращает *Ptr
```

<a id="sym-1225994"></a>

## TLazySingleton::Reset

Source/Runtime/Core/Public/Misc/LazySingleton.h, строка 113 · function

```
void TLazySingleton::Reset()
```

AST · строки 113–120

```
115 Если (Ptr)
117   Вызывает Destruct(Ptr)
118   Записывает в Ptr значение nullptr
```

<a id="sym-1225995"></a>

## FLocalTimestampDirectoryVisitor::FLocalTimestampDirectoryVisitor

Source/Runtime/Core/Public/Misc/LocalTimestampDirectoryVisitor.h, строка 35 · prototype

```
FLocalTimestampDirectoryVisitor::FLocalTimestampDirectoryVisitor(IPlatformFile & InFileInterface,const TArray<FString> & InDirectoriesToIgnore,const TArray<FString> & InDirectoriesToNotRecurse,bool bInCacheDirectories=false,bool bInMakeLowerCase=false)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199754)

Комментарий исходника

```
Creates and initializes a new instance.

@param InFileInterface - The platform file interface to use.
@param InDirectoriesToIgnore - The list of directories to ignore.
@param InDirectoriesToNotRecurse - The list of directories to not visit recursively.
@param bInCacheDirectories - Whether to cache the directories.
@param bInMakeLowerCase - Whether to lower case filenames and directories.
```

<a id="sym-1225996"></a>

## FLocalTimestampDirectoryVisitor::~FLocalTimestampDirectoryVisitor

Source/Runtime/Core/Public/Misc/LocalTimestampDirectoryVisitor.h, строка 36 · prototype

```
FLocalTimestampDirectoryVisitor::~FLocalTimestampDirectoryVisitor()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199755)

<a id="sym-1225997"></a>

## FLocalTimestampDirectoryVisitor::Visit

Source/Runtime/Core/Public/Misc/LocalTimestampDirectoryVisitor.h, строка 42 · prototype

```
bool FLocalTimestampDirectoryVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199756)

<a id="sym-1225998"></a>

## CaptureExpressionsAndValues

Source/Runtime/Core/Public/Misc/LowLevelTestAdapter.h, строка 23 · function

```
FString CaptureExpressionsAndValues(const FString & InExpressions,ArgTypes &&...InExpressionsValues)
```

AST · строки 23–52

```
25 Объявляет — auto Args = { InExpressionsValues... };
26 Объявляет — auto Iter = Args.begin();
28 Объявляет — TStringBuilder<64> Result;
30 Объявляет — FString RemainingExpressions = InExpressions;
31 Объявляет — FString Expression;
32 Цикл с условием — while (RemainingExpressions.Split(TEXT(","), &Expression, &RemainingExpressions))
34   Если (Iter == Args.end())
36     Выходит из ближайшего цикла или switch — break;
38   Иначе
38     Если (Iter != Args.begin())
40       Операция — Result << TEXT(", ")
42   Операция — Result << Expression.TrimStartAndEnd() << TEXT(" = ") << *Iter++
45 Если (Iter != Args.end() && !RemainingExpressions.TrimStartAndEnd().IsEmpty())
47   Операция — Result << TEXT(", ") << RemainingExpressions << TEXT(" = ") << *Iter
50 Операция — Result << TEXT("\n")
51 Возвращает FString(Result.ToString())
```

<a id="sym-1225999"></a>

## FRWAccessDetector::FRWAccessDetector

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 52 · function

```
FRWAccessDetector::FRWAccessDetector()
```

AST · строки 52–54

```
53 Инициализирует — : AtomicValue(0)
54 Пустое тело функции.
```

<a id="sym-1226000"></a>

## FRWAccessDetector::~FRWAccessDetector

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 56 · function

```
FRWAccessDetector::~FRWAccessDetector()
```

AST · строки 56–59

```
58 Вызывает checkf(AtomicValue.load(std::memory_order_relaxed) == 0, TEXT("Detector cannot be destroyed while other threads access it"))
```

